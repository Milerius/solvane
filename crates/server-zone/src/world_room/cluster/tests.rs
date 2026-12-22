use super::*;
use crate::{aoi::tests::peer, delivery};
use kernel::{AccountId, ClassId, SpaceId};
use server_db::DbReactor;
use sim_core::{CombatRoom, WAYSTONES, player_state};
use tokio::time::advance;

fn region() -> Result<Cluster> {
    let db = DbReactor::in_memory().map_err(|_| UNAVAILABLE)?;
    Ok(Cluster::new(Accounts::new(db), false))
}

fn node(cluster: &Cluster, zone: Zone) -> Node {
    Node {
        key: ShardKey::field("orelia", zone, 0),
        cluster: cluster.clone(),
    }
}

#[test]
fn reservations_count_toward_the_450_player_split_and_preserve_room_for_returns() -> Result {
    let mut d = Directory::default();
    let key = ShardKey::field("orelia", Zone::Valdoria, 0);
    for id in 1..450 {
        d.routes.bind(CharId(id), key, id);
    }
    assert_eq!(d.field(key.realm, Zone::Valdoria, 0)?, key);
    d.lanes.entry(key).or_default().incoming = 1;
    let sibling = d.field(key.realm, Zone::Valdoria, 0)?;
    assert_eq!(sibling.shard, Shard::Field(Zone::Valdoria, 1));
    assert_eq!(key.capacity(), 512);
    assert_eq!(d.load(key), 450);
    d.routes.bind(CharId(1), sibling, 1000);
    d.routes.release(CharId(1), 1);
    assert_eq!(d.routes.seat(CharId(1)), Some((sibling, 1000)));
    assert_eq!(d.crowd().total_online, 449);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn replicas_expire_after_two_ticks_and_never_reach_a_dungeon_or_another_copy() -> Result {
    let cluster = region()?;
    let field = node(&cluster, Zone::Solmere);
    cluster.lock()?.lanes.entry(field.key).or_default();
    let mut source = Routing::default();
    source.node = Some(field);
    let mut target = Routing::default();
    let mut place = node(&cluster, Zone::Valdoria);
    let room = FreeWorldActor::new(cluster.0.accounts.clone());
    let mut resident = peer(1, 25, 4);
    resident.region = kernel::RegionId::Solmere;
    // A neighbor cannot see an uncommitted crossing even if the source is
    // blocked on a full destination queue.
    // Bots belong to one lane for the whole continent and never cross.
    let traveler = peer(sim_core::BOT_ID_START, 17, 0);
    source.publish(
        &[resident, peer(2, 17, 0), traveler],
        room.world.resource::<CombatRoom>(),
    );
    target.node = Some(place.clone());
    let ids: Vec<_> = target.neighbors().pages[0]
        .iter()
        .map(|p| p.char_id.0)
        .collect();
    assert_eq!(ids, [1, sim_core::BOT_ID_START]);
    advance(PERIOD * 2).await;
    assert_eq!(target.neighbors().pages.len(), 1);
    place.key.shard = Shard::Dungeon(1);
    target.node = Some(place.clone());
    assert_eq!(target.neighbors().pages, []);
    place.key.shard = Shard::Field(Zone::Valdoria, 1);
    target.node = Some(place);
    assert_eq!(target.neighbors().pages, []);
    target.node = Some(node(&cluster, Zone::Valdoria));
    advance(PERIOD).await;
    assert_eq!(target.neighbors().pages, []);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn idle_dungeon_unloads_at_sixty_seconds_and_can_be_reopened() -> Result {
    let cluster = region()?;
    let key = ShardKey {
        realm: "orelia",
        shard: Shard::Dungeon(1),
    };
    {
        let mut d = cluster.lock()?;
        cluster.open(&mut d, key, None)?;
    }
    tokio::task::yield_now().await;
    advance(Duration::from_millis(59_900)).await;
    tokio::task::yield_now().await;
    assert_eq!(cluster.lock()?.private, 1);
    advance(PERIOD).await;
    for _ in 0..8 {
        tokio::task::yield_now().await;
        if cluster.lock()?.private == 0 {
            break;
        }
    }
    assert!(!cluster.lock()?.lanes.contains_key(&key));
    {
        let mut d = cluster.lock()?;
        cluster.open(&mut d, key, None)?;
        assert_eq!(d.private, 1);
    }
    cluster.shutdown().await
}

struct Crossing {
    cluster: Cluster,
    room: FreeWorldActor,
    dest: Node,
    _reader: delivery::Inbox,
}

async fn congestion() -> Result<Crossing> {
    let cluster = region()?;
    let origin = node(&cluster, Zone::Valdoria);
    let dest = node(&cluster, Zone::Solmere);
    let (out, reader) = delivery::channel(16);
    {
        let mut d = cluster.lock()?;
        d.lanes.entry(origin.key).or_default().admissions = 1;
        d.lanes.entry(dest.key).or_default().incoming = CONTROLS;
        d.links.insert(
            1,
            Link {
                key: origin.key,
                expected: None,
                joined: false,
                out: out.clone(),
            },
        );
    }
    let mut room = FreeWorldActor::new(cluster.0.accounts.clone());
    room.routing.node = Some(origin);
    room.connect(1, out, None);
    room.join(1, "Mira", ClassId::AEGISWARDEN, [0; 12], None)
        .await?;
    room.flush_positions().await;
    sim_core::restore_position(
        &mut room.world,
        CharId(1),
        SpaceId::Exterior,
        WAYSTONES[1].1,
        341,
        7,
    )
    .ok_or(UNAVAILABLE)?;
    room.checkpoint_socket(1);
    room.routing.mark(1);
    room.transfer_boundaries().await?;
    room.flush_positions().await;
    Ok(Crossing {
        cluster,
        room,
        dest,
        _reader: reader,
    })
}

#[tokio::test(start_paused = true)]
async fn control_starvation_holds_only_this_seat_without_leaking_a_tentative_checkpoint() -> Result
{
    let Crossing {
        cluster,
        mut room,
        dest,
        _reader,
    } = congestion().await?;
    let id = CharId(1);
    let db = &cluster.0.accounts.db;
    assert!(room.routing.paused(id));
    assert!(!room.routing.ready(&Event::RefreshSatchel(AccountId(1), id)));
    assert!(
        room.routing
            .ready(&Event::RefreshSatchel(AccountId(2), CharId(2)))
    );
    assert!(room.routing.ready(&Event::RevokeAccount(AccountId(1), 1)));
    let old = db
        .position(AccountId(1), id)
        .await
        .map_err(|_| UNAVAILABLE)?
        .ok_or(UNAVAILABLE)?;
    assert_ne!(old.pos, WAYSTONES[1].1);
    cluster
        .lock()?
        .lanes
        .get_mut(&dest.key)
        .ok_or(UNAVAILABLE)?
        .incoming = 0;
    room.transfer_boundaries().await?;
    assert!(!room.routing.paused(id));
    assert!(room.sessions.is_empty());
    assert!(player_state(&mut room.world, id).is_none());
    let batch = {
        let mut d = cluster.lock()?;
        assert_eq!(d.inflight, 0);
        assert_eq!(d.routes.seat(id), Some((dest.key, 1)));
        d.lanes
            .get_mut(&dest.key)
            .and_then(|l| l.transfers.pop_front())
            .ok_or(UNAVAILABLE)?
    };
    let mut receiving = FreeWorldActor::new(cluster.0.accounts.clone());
    receiving.routing.node = Some(dest);
    receiving.install(batch).await?;
    let arrival = player_state(&mut receiving.world, id).ok_or(UNAVAILABLE)?;
    assert_eq!(
        (arrival.pos, arrival.yaw_mrad, arrival.attuned_mask),
        (WAYSTONES[1].1, 341, 7)
    );
    assert_eq!(receiving.sessions.len(), 1);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn full_destination_times_out_before_any_commit() -> Result {
    let Crossing {
        cluster,
        mut room,
        _reader,
        ..
    } = congestion().await?;
    let db = &cluster.0.accounts.db;
    let id = CharId(1);
    let old = db
        .position(AccountId(1), id)
        .await
        .map_err(|_| UNAVAILABLE)?;
    advance(Duration::from_secs(5)).await;
    room.transfer_boundaries().await?;
    room.flush_positions().await;
    assert!(room.sessions.is_empty());
    assert!(cluster.lock()?.routes.seat(id).is_none());
    assert_eq!(
        db.position(AccountId(1), id)
            .await
            .map_err(|_| UNAVAILABLE)?,
        old
    );
    assert_eq!(
        db.shard_lease(id)
            .await
            .map_err(|_| UNAVAILABLE)?
            .ok_or(UNAVAILABLE)?
            .generation,
        1
    );
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn late_shards_use_the_previous_skiff_phase_even_after_the_leader_publishes() -> Result {
    use sim_core::{FreeWorldClock, SkiffState};
    let cluster = region()?;
    let mut first = FreeWorldActor::new(cluster.0.accounts.clone());
    let mut late = FreeWorldActor::new(cluster.0.accounts.clone());
    first.routing.node = Some(node(&cluster, Zone::Solmere));
    late.routing.node = Some(node(&cluster, Zone::Dawnbreak));
    for _ in 0..8 {
        advance(PERIOD).await;
        first.tick(None);
    }
    late.tick(None);
    assert_eq!(late.world.resource::<FreeWorldClock>().tick, 8);
    assert_eq!(
        first.world.resource::<SkiffState>(),
        late.world.resource::<SkiffState>()
    );
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn held_replica_is_immutable_when_the_publisher_recycles_rows() -> Result {
    let cluster = region()?;
    let field = node(&cluster, Zone::Solmere);
    cluster.lock()?.lanes.entry(field.key).or_default();
    let mut source = Routing::default();
    source.node = Some(field);
    let mut target = Routing::default();
    target.node = Some(node(&cluster, Zone::Valdoria));
    let combat = CombatRoom::default();
    let mut resident = peer(9, 20, 0);
    resident.region = kernel::RegionId::Solmere;
    source.publish(std::slice::from_ref(&resident), &combat);
    let pinned = target.neighbors();
    for x in 21..27 {
        resident.pos.x_mm = x;
        resident.name = format!("New{x}");
        source.publish(std::slice::from_ref(&resident), &combat);
        assert_eq!(target.neighbors().pages[0][0], resident);
        assert_eq!(pinned.pages[0][0].pos.x_mm, 20);
        assert_eq!(pinned.pages[0][0].name, "Player009");
    }
    source.publish(&[], &combat);
    assert_eq!(target.neighbors().pages[0].len(), 0);
    assert_eq!(pinned.pages[0].len(), 1);
    Ok(())
}
