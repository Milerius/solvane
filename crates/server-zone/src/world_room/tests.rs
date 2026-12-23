use super::*;
mod expiry;
mod lobby;
mod mainland;
mod mounts;
mod party_floor;
mod persistence;
mod pressure;
mod resume;
mod settlement;
mod spectators;
use crate::quests;
use i18n::Locale;
use kernel::{CellCoord, ClassId};
use proto::{WorldClientIntent as Intent, decode_world_client, encode_world_server};
use sim_core::{ActorIdentity, WorldTransform, snapshot_for_viewer};

// SQLite runs on a separate OS thread. Keep paused Tokio time from
// skipping to the next tick or socket timeout while waiting for its reply.
pub(super) fn hold_clock_for_writer() -> oneshot::Sender<()> {
    let (guard, release) = oneshot::channel();
    tokio::task::spawn_blocking(move || release.blocking_recv());
    guard
}

#[test]
fn roster_ids_skip_the_entire_swarm_without_aliasing() -> Result<(), &'static str> {
    assert_eq!(live_character(CharId(900_000))?, CharId(900_000));
    assert_eq!(live_character(CharId(900_001))?, CharId(900_061));
    for saved in (900_000..=900_062).map(CharId) {
        let live = live_character(saved)?;
        assert!(!sim_core::is_bot_id(live));
        assert_eq!(saved_character(live), saved);
    }
    assert!(live_character(CharId(u64::MAX)).is_err());
    Ok(())
}

#[test]
fn a_speaker_in_another_space_is_absent_and_expired_entries_are_released()
-> Result<(), &'static str> {
    use sim_core::{EmoteKind, SpaceMembership};
    let mut world = spawn_valdoria_world();
    let viewer = CharId(1);
    let speaker = CharId(2);
    for id in [viewer, speaker] {
        sim_core::add_free_player(&mut world, id, "Mira".into(), ClassId::HEARTHDRUID);
    }
    let phrase = world
        .resource_mut::<EmoteLedger>()
        .trigger_emote(speaker, EmoteKind::Bow, 0)?;
    let active = world.resource::<EmoteLedger>().active_emotes(1);
    assert_eq!(
        visible_emotes(
            &active,
            &snapshot_for_viewer(&mut world, viewer),
            &std::collections::BTreeSet::new()
        ),
        [phrase]
    );
    for (actor, mut peer) in world
        .query::<(&ActorIdentity, &mut SpaceMembership)>()
        .iter_mut(&mut world)
    {
        if actor.char_id == speaker {
            peer.space = kernel::SpaceId::ShrineInterior;
        }
    }
    assert_eq!(
        visible_emotes(
            &active,
            &snapshot_for_viewer(&mut world, viewer),
            &std::collections::BTreeSet::new()
        ),
        []
    );
    world
        .resource_mut::<EmoteLedger>()
        .expire(sim_core::EMOTE_DISPLAY_TICKS);
    assert_eq!(world.resource::<EmoteLedger>(), &EmoteLedger::default());
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn capacity_is_reclaimed_when_a_stalled_reader_is_evicted() {
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let (out, mut stalled) = crate::delivery::channel(1);
    let id = 42;
    room.connect(id, out, None);
    room.request(
        id,
        WorldClientEnvelope {
            version: WORLD_PROTOCOL_VERSION,
            seq: 1,
            intent: Intent::Join {
                name: "Mira".into(),
                class: ClassId::AEGISWARDEN,
                appearance: [0; 12],
                equipment: None,
                locale: Locale::En,
            },
        },
    )
    .await;
    let guest = room.accounts.db.get_account(kernel::AccountId(1)).await;
    assert_eq!(guest.map(|a| a.characters[0].id), Ok(CharId(1)));
    assert_eq!(room.sessions[&id].character, Some(CharId(1)));
    let (other, _reader) = crate::delivery::channel(1);
    for n in 2..=MAX_SESSIONS {
        room.connect(n as u64 + 100, other.clone(), None);
    }
    let (pending, mut replies) = crate::delivery::channel(1);
    let arriving = 999;
    room.connect(arriving, pending.clone(), None);
    assert_eq!(replies.try_recv(), Ok(rejected(0, "world_full")));
    assert_eq!(room.sessions.len(), MAX_SESSIONS);
    // Welcome still fills the stalled reader's only slot at the next broadcast.
    room.request(
        id,
        WorldClientEnvelope {
            version: WORLD_PROTOCOL_VERSION,
            seq: 2,
            intent: Intent::Steer { dir_x: 1, dir_z: 0 },
        },
    )
    .await;
    room.tick(None);
    assert!(room.sessions.contains_key(&id));
    tokio::time::advance(Duration::from_millis(2001)).await;
    room.tick(None);
    assert!(matches!(stalled.try_recv(), Ok(Reply::Welcome { .. })));
    assert!(stalled.is_closed());
    assert_eq!(snapshot_free_world(&mut room.world), []);
    assert_eq!(room.sessions.len(), MAX_SESSIONS - 1);
    room.connect(arriving, pending, None);
    assert!(room.sessions.contains_key(&arriving));
}
type Reader = crate::delivery::Inbox;

async fn send(room: &mut FreeWorldActor, socket: SocketId, intent: Intent) {
    let frame = WorldClientEnvelope {
        version: WORLD_PROTOCOL_VERSION,
        seq: room.sessions[&socket].last_seq + 1,
        intent,
    };
    // Include both postcard codecs in the actor tests.
    let bytes = proto::encode_world_client(&frame).unwrap();
    room.request(socket, decode_world_client(&bytes).unwrap())
        .await;
}

async fn guest(room: &mut FreeWorldActor, id: SocketId, class: ClassId) -> Reader {
    let (out, mut reader) = crate::delivery::channel(32);
    room.connect(id, out, None);
    send(
        room,
        id,
        Intent::Join {
            name: format!("Mage{id}"),
            class,
            appearance: kernel::dye_catalog::default_appearance(class).to_bytes(),
            equipment: None,
            locale: Locale::En,
        },
    )
    .await;
    let Ok(Reply::Welcome { char_id, mobs, .. }) = reader.try_recv() else {
        panic!("missing welcome");
    };
    place(room, char_id, mobs[0].pos);
    reader
}

fn place(room: &mut FreeWorldActor, char_id: CharId, pos: kernel::WorldPos) {
    room.world
        .query::<(&ActorIdentity, &mut WorldTransform)>()
        .iter_mut(&mut room.world)
        .find(|(player, _)| player.char_id == char_id)
        .unwrap()
        .1
        .pos = pos;
}

fn update(reader: &mut Reader) -> BattleSnapshot {
    let bytes = encode_world_server(&reader.try_recv().unwrap()).unwrap();
    let Reply::BattleUpdate(Some(frame)) = proto::decode_world_server(&bytes).unwrap() else {
        panic!("missing battle");
    };
    frame
}

fn coords(p: CellCoord) -> (i8, i8) {
    (i8::try_from(p.x).unwrap(), i8::try_from(p.y).unwrap())
}

#[tokio::test]
async fn solo_placement_tackle_weakness_status_and_reward() {
    use proto::BattlePhase;
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut reader = guest(&mut room, 1, ClassId::BRIARHEX).await;
    // Test the base tackle threshold and damage without the starter kit.
    for slot in auth::EquipSlot::ALL {
        room.accounts
            .db
            .equip_item(AccountId(1), CharId(1), slot, None)
            .await
            .unwrap();
    }
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let b = update(&mut reader);
    assert_eq!(b.phase, BattlePhase::Placement);
    let [start, other, ..] = b.placement_slots;
    for pos in [other, start] {
        let (gx, gz) = coords(pos);
        send(&mut room, 1, Intent::CombatPlace { gx, gz }).await;
        assert_eq!(update(&mut reader).units[0].pos, pos);
    }
    send(&mut room, 1, Intent::CombatReady).await;
    assert_eq!(update(&mut reader).phase, BattlePhase::Active);
    send(&mut room, 1, Intent::FaceDirection(proto::Facing::North)).await;
    let turned = update(&mut reader);
    assert_eq!(turned.units[0].facing, proto::Facing::North);
    assert_eq!(turned.units[0].ap, 6);
    assert_eq!(turned.challenge_id, b.challenge_id);
    let mut b = turned;
    for _ in 0..80 {
        if b.phase == BattlePhase::Finished {
            break;
        }
        send(&mut room, 1, crate::tests::choose(&b)).await;
        b = update(&mut reader);
    }
    assert_eq!(b.phase, BattlePhase::Finished);
    assert_eq!(b.outcome.unwrap().progression.seals, [1, 0, 0]);
}

#[tokio::test(start_paused = true)]
async fn both_owners_receive_every_update_and_full_private_receipts() {
    let _clock = hold_clock_for_writer();
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut ally = guest(&mut room, 2, ClassId::RIFTWEAVER).await;
    let mut watcher = guest(&mut room, 3, ClassId::RIFTWEAVER).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let b = update(&mut host);
    send(&mut room, 2, Intent::JoinBattle(0)).await;
    let party = update(&mut host);
    assert_eq!(party.units.len(), 5);
    assert_eq!(
        crate::tests::public_units(update(&mut ally).units.clone()),
        crate::tests::public_units(party.units.clone())
    );
    let (gx, gz) = coords(b.placement_slots[3]);
    send(&mut room, 2, Intent::CombatPlace { gx, gz }).await;
    assert_eq!(
        crate::tests::public_units(update(&mut host).units.clone()),
        crate::tests::public_units(update(&mut ally).units.clone())
    );
    send(&mut room, 1, Intent::CombatReady).await;
    assert!(!update(&mut host).hero_turn);
    assert!(update(&mut ally).hero_turn);
    send(&mut room, 2, Intent::CombatEndTurn).await;
    assert_eq!(ally.try_recv(), Ok(rejected(4, "not_your_turn")));
    send(&mut room, 2, Intent::CombatReady).await;
    let mut b = update(&mut host);
    let mut peer = update(&mut ally);
    for _ in 0..100 {
        assert_eq!(
            crate::tests::public_units(b.units.clone()),
            crate::tests::public_units(peer.units.clone())
        );
        if b.victory {
            break;
        }
        assert_ne!(b.hero_turn, peer.hero_turn);
        send(
            &mut room,
            if b.hero_turn { 1 } else { 2 },
            crate::tests::choose(if b.hero_turn { &b } else { &peer }),
        )
        .await;
        b = update(&mut host);
        peer = update(&mut ally);
    }
    for (owner, frame) in [(AccountId(1), b), (AccountId(2), peer)] {
        let receipt = frame.outcome.unwrap();
        let xp = if frame.challenge_status == 1 { 58 } else { 47 };
        assert_eq!((receipt.xp_gained, receipt.kamas_gained), (xp, 25));
        let saved = room.accounts.db.get_account(owner).await.unwrap();
        let h = &saved.characters[0];
        assert_eq!((h.xp, h.kamas, h.seals), (xp, 25, [1, 0, 0]));
    }
    send(&mut room, 2, Intent::CombatEndTurn).await;
    assert!(matches!(ally.try_recv(), Ok(Reply::Rejected { .. })));
    assert!(watcher.try_recv().is_err());
    room.tick(None);
    assert!(matches!(watcher.try_recv(), Ok(Reply::Snapshot { .. })));
    assert!(watcher.try_recv().is_err());
}

#[tokio::test]
async fn harvest_credits_each_region_once_and_rolls_back_a_failed_write()
-> Result<(), Box<dyn std::error::Error>> {
    let db = server_db::DbReactor::in_memory()?;
    let (owner, id) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    db.record_milestone(owner, id, quests::BOARD.into(), 1)
        .await?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let (out, mut reader) = crate::delivery::channel(16);
    room.connect(1, out, Some(owner));
    send(
        &mut room,
        1,
        Intent::Join {
            name: "Ignored".into(),
            class: ClassId::AEGISWARDEN,
            appearance: [0; 12],
            equipment: None,
            locale: Locale::En,
        },
    )
    .await;
    assert!(matches!(reader.try_recv()?, Reply::Welcome { .. }));
    for (index, item, total) in [
        (0, "mat_ley_herb", 1),
        (4, "mat_tide_pearl", 2),
        (8, "mat_amber_shard", 3),
    ] {
        let node = sim_core::HARVEST_NODES[index];
        room.world
            .query_filtered::<&mut WorldTransform, bevy_ecs::prelude::With<sim_core::HeroVisual>>()
            .single_mut(&mut room.world)?
            .pos = node.pos;
        let prior = room.world.resource::<HarvestLedger>().clone();
        assert!(
            room.harvest(Some(AccountId(999)), id, node.id)
                .await
                .is_err()
        );
        assert_eq!(room.world.resource::<HarvestLedger>(), &prior);
        send(&mut room, 1, Intent::HarvestNode(node.id)).await;
        send(&mut room, 1, Intent::HarvestNode(node.id)).await;
        assert_eq!(
            reader.try_recv()?,
            rejected(room.sessions[&1].last_seq, "harvest_cooldown")
        );
        let hero = db.character_sheet(owner, id).await?;
        assert_eq!(hero.inventory[item], 1);
        assert_eq!(hero.milestones["harvest_total"], total);
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn departing_ally_does_not_forfeit_the_host() {
    let _clock = hold_clock_for_writer();
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut host = guest(&mut room, 1, ClassId::AEGISWARDEN).await;
    let mut ally = guest(&mut room, 2, ClassId::HEARTHDRUID).await;
    for retreat in [true, false] {
        send(&mut room, 1, Intent::ChallengeMob(0)).await;
        update(&mut host);
        send(&mut room, 2, Intent::JoinBattle(0)).await;
        assert_eq!(
            crate::tests::public_units(update(&mut host).units.clone()),
            crate::tests::public_units(update(&mut ally).units.clone())
        );
        if retreat {
            send(&mut room, 2, Intent::CombatRetreat).await;
            assert_eq!(ally.try_recv(), Ok(Reply::BattleUpdate(None)));
        } else {
            room.leave(2);
            // Advance to one tick before the reconnect deadline.
            step_free_world(&mut room.world, 30_000 - TICK_MS);
            // A simultaneous satchel refresh delays only the snapshot.
            room.tick(room.sessions[&1].character);
            room.expire_turns().await;
        }
        assert_eq!(update(&mut host).units.len(), 4);
        if !retreat {
            assert_eq!(update(&mut host).phase, sim_core::BattlePhase::Active);
        }
        send(&mut room, 1, Intent::CombatRetreat).await;
        assert_eq!(host.try_recv(), Ok(Reply::BattleUpdate(None)));
        assert!(room.sessions[&1].battle_id.is_none());
        let extra = host.try_recv();
        assert!(extra.is_err(), "{retreat} {extra:?}");
    }
}

#[tokio::test]
async fn failed_party_commit_rolls_back_both_rewards_before_retry() {
    use sim_core::BattleAction::{CombatPlace, CombatReady};
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut ally = guest(&mut room, 2, ClassId::RIFTWEAVER).await;
    room.world.resource_mut::<FreeWorldClock>().tick = 1;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    update(&mut host);
    send(&mut room, 2, Intent::JoinBattle(0)).await;
    update(&mut host);
    update(&mut ally);
    let b = room
        .world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .unwrap()
        .clone();
    let mut b = b
        .after_for(CharId(2), CombatPlace(b.placement_slots()[3]))
        .unwrap()
        .after_for(CharId(2), CombatReady)
        .unwrap()
        .after(CombatReady)
        .unwrap();
    for _ in 0..100 {
        if b.phase() == proto::BattlePhase::Finished {
            break;
        }
        let cmd = crate::tests::choose(&BattleSnapshot::from(&b));
        b = b
            .after(super::combat::battle_action(&cmd).unwrap())
            .unwrap();
    }
    let sim_core::BattleStatus::Victory(loot) = b.status() else {
        panic!("expected victory")
    };
    assert_eq!(loot.kamas_gained, 25);
    assert!(matches!(loot.xp_gained, 47 | 58));
    // Fail the second edit after the first was staged.
    room.sessions.get_mut(&2).unwrap().owner = Some(AccountId(999));
    assert!(room.award_party(CharId(1), &b, loot).await.is_err());
    assert_eq!(
        room.accounts
            .db
            .get_account(AccountId(1))
            .await
            .unwrap()
            .characters[0]
            .xp,
        0
    );
    room.sessions.get_mut(&2).unwrap().owner = Some(AccountId(2));
    let receipts = room.award_party(CharId(1), &b, loot).await.unwrap();
    assert_eq!(receipts.len(), 2);
    assert_eq!(
        room.award_party(CharId(1), &b, loot).await.unwrap(),
        receipts
    );

    for (id, receipt) in receipts {
        let saved = room.accounts.db.get_account(AccountId(id.0)).await.unwrap();
        assert_eq!(saved.characters[0].seals, [1, 0, 0]);
        assert_eq!(
            receipt.progression,
            crate::auth_http::progression(&saved.characters[0])
        );
    }
}

#[tokio::test(start_paused = true)]
async fn room_consumes_harvest_among_other_events_and_drains_each_tick()
-> Result<(), Box<dyn std::error::Error>> {
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut viewer = guest(&mut room, 1, ClassId::BRIARHEX).await;
    send(&mut room, 1, Intent::TriggerEmote(sim_core::EmoteKind::Bow)).await;
    // Walk the guest fixture from its pack to the first herbs.
    let site = sim_core::HARVEST_NODES
        .iter()
        .find(|n| n.kind == sim_core::HarvestKind::LeyHerb)
        .ok_or("herbs")?;
    place(&mut room, CharId(1), site.pos);
    send(&mut room, 1, Intent::HarvestNode(site.id)).await;
    send(&mut room, 1, Intent::TravelDawnbreak { to_mainland: false }).await;
    room.tick(None);
    let Reply::Snapshot {
        players,
        emotes,
        satchel,
        ..
    } = viewer.try_recv()?
    else {
        return Err("missing snapshot".into());
    };
    assert_eq!(players[0].space, SpaceId::Dawnbreak);
    assert_eq!(emotes[0].emote, sim_core::EmoteKind::Bow);
    assert_eq!(satchel, [1, 0, 0]);
    assert_eq!(drain_world_events(&mut room.world), []);
    room.tick(None);
    assert_eq!(drain_world_events(&mut room.world), []);
    let saved = db.character_sheet(AccountId(1), CharId(1)).await?;
    assert_eq!(saved.inventory["mat_ley_herb"], 1);
    Ok(())
}
