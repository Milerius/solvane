//! One authenticated world.v8 connection from the meadow to Valdoria.
use super::*;
use kernel::{AccountId, CharId, WorldPos};
use proto::{BattlePhase, Deployment, TacticalIntent};

async fn win(
    socket: &mut Socket,
    seq: &mut u64,
    mob: u8,
    pos: WorldPos,
) -> TestResult<proto::BattleReward> {
    *seq += 1;
    let Frame::Snapshot { mobs, .. } = arrive(
        socket,
        *seq,
        Intent::MoveTo {
            x_mm: pos.x_mm,
            z_mm: pos.z_mm,
        },
    )
    .await?
    else {
        return Err("missing patrol snapshot".into());
    };
    let pack = mobs
        .iter()
        .find(|m| m.id == mob)
        .ok_or("missing patrol")?
        .pack;
    if mob == 10 {
        assert_eq!(pack.members[0].kind, sim_core::MobKind::BellPup as u8);
    }
    let mut command = Intent::Tactics(TacticalIntent::Engage {
        mob,
        generation: pack.generation,
        reservation: 0,
        revision: pack.revision,
    });
    for _ in 0..96 {
        *seq += 1;
        let reply = combat::action(socket, *seq, command).await?;
        let Frame::BattleUpdate(Some(b)) = reply else {
            return Err(format!("expected battle update, got {reply:?}").into());
        };
        assert_eq!(b.mob_id, mob);
        command = match b.phase {
            BattlePhase::Placement => Intent::Tactics(TacticalIntent::Deploy(
                b.battle_id,
                b.revision,
                Deployment::Ready,
            )),
            BattlePhase::Active => crate::tests::choose(&b),
            BattlePhase::Finished => {
                let reward = b.outcome.ok_or("no victory receipt")?;
                assert!(b.victory && reward.xp_gained > 0);
                let frame = Frame::BattleUpdate(Some(b.clone()));
                let bytes = proto::encode_world_server(&frame)?;
                assert!(bytes.len() <= 4096);
                assert_eq!(proto::decode_world_server(&bytes)?, frame);
                let mut max = b;
                max.outcome = None;
                let base =
                    proto::encode_world_server(&Frame::BattleUpdate(Some(max.clone())))?.len();
                max.outcome = Some(proto::BattleReward {
                    xp_gained: u32::MAX,
                    kamas_gained: u64::MAX,
                    region_seal: kernel::RegionId::Aethelwood,
                    progression: proto::ProgressionSnapshot {
                        level: u16::MAX,
                        xp: u32::MAX,
                        kamas: u64::MAX,
                        seals: [u16::MAX; 3],
                    },
                });
                let ceiling = proto::encode_world_server(&Frame::BattleUpdate(Some(max)))?.len();
                assert!(ceiling - base <= 64);
                eprintln!(
                    "Pack {mob}: {} bytes, maximal receipt {} bytes (+{})",
                    bytes.len(),
                    ceiling,
                    ceiling - base
                );
                return Ok(reward);
            }
        };
    }
    Err("battle did not finish".into())
}

async fn after_victory(socket: &mut Socket, seq: &mut u64, target: WorldPos) -> TestResult {
    tokio::time::pause();
    *seq += 1;
    let stamp = *seq;
    socket
        .send(world_message(*seq, Intent::Ping { client_ms: stamp })?)
        .await?;
    *seq += 1;
    socket
        .send(world_message(
            *seq,
            Intent::MoveTo {
                x_mm: target.x_mm,
                z_mm: target.z_mm,
            },
        )?)
        .await?;
    let (mut pong, mut moved, mut ticks) = (false, false, 0);
    let mut last = None;
    for _ in 0..1200 {
        match combat::read(socket).await? {
            Frame::Pong { client_ms } => {
                assert_eq!(client_ms, stamp);
                pong = true;
            }
            Frame::Snapshot {
                players,
                last_seq,
                tick,
                ..
            } if last_seq == *seq => {
                assert!(last.is_none_or(|t| tick > t));
                last = Some(tick);
                ticks += 1;
                let p = &players[0];
                moved |= p.moving;
                if pong && moved && ticks >= 5 && !p.moving {
                    assert_eq!((p.pos.x_mm, p.pos.z_mm), (target.x_mm, target.z_mm));
                    tokio::time::resume();
                    return Ok(());
                }
            }
            Frame::Snapshot { .. } => (),
            other => return Err(format!("unexpected post-fight reply {other:?}").into()),
        }
    }
    Err("missing pong, ticks or movement".into())
}

async fn journey(registered: bool) -> TestResult {
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let app = super::super::app_with_db(db.clone());
    let mut account = request(&app, GUEST, "", &Value::Null, 200).await?;
    if registered {
        let signup = json!({"username":"Mira_7","password":"sun spots"});
        account = request(
            &app,
            "POST /api/auth/register",
            &account.authorization()?,
            &signup,
            200,
        )
        .await?;
    }
    assert_eq!(account.body["is_guest"], !registered);
    db.story_action(AccountId(1), CharId(1), |hero| {
        hero.level = 4;
        hero.milestones.insert("quest_done:Q0.4".into(), 1);
        Ok(())
    })
    .await?;
    let (mut socket, listener) = bound_socket(app.clone(), &account).await?;
    enter(&mut socket, SpaceId::Dawnbreak).await?;
    let mut seq = 1;
    let mainland = WorldPos {
        x_mm: 2750,
        z_mm: 750,
        ..sim_core::SPAWN_POS
    };
    for (mob, pos, target) in [
        (10, isle::MONSTER_PATROL_ANCHORS[4].pos, isle::JETTY),
        (0, mainland, sim_core::SPAWN_POS),
    ] {
        let receipt = win(&mut socket, &mut seq, mob, pos).await?;
        after_victory(&mut socket, &mut seq, target).await?;
        let session = request(&app, SESSION, &account.authorization()?, &Value::Null, 200).await?;
        let sheet = &session.body["characters"][0];
        assert_eq!(sheet["level"], receipt.progression.level);
        assert_eq!(sheet["xp"], receipt.progression.xp);
        assert_eq!(sheet["kamas"], receipt.progression.kamas);
        if mob == 10 {
            seq += 1;
            arrive(
                &mut socket,
                seq,
                Intent::TravelDawnbreak { to_mainland: true },
            )
            .await?;
        }
    }
    socket.close(None).await?;
    listener.abort();
    Ok(())
}

#[tokio::test]
async fn guest_stays_connected_after_bell_pup_and_mainland_victories() -> TestResult {
    journey(false).await
}

#[tokio::test]
async fn registered_stays_connected_after_bell_pup_and_mainland_victories() -> TestResult {
    journey(true).await
}
