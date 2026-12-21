use super::*;
use sim_core::ActiveEmote;
use std::sync::atomic::Ordering;

fn crowd(frame: &mut Reply, count: u16) -> Result<(), &'static str> {
    let (Reply::Welcome {
        players,
        emotes,
        total_online,
        ..
    }
    | Reply::Snapshot {
        players,
        emotes,
        total_online,
        ..
    }) = frame
    else {
        return Err("missing pose");
    };
    let base = players.first().ok_or("missing viewer")?.clone();
    *total_online = 128;
    players.clear();
    emotes.clear();
    for i in 0..count {
        let mut p = base.clone();
        if i != 0 {
            p.char_id = CharId((1_u64 << 60) + u64::from(i));
        }
        p.name = "𐐀".repeat(20);
        p.pos.x_mm += i32::from(i);
        emotes.push(ActiveEmote {
            char_id: p.char_id,
            emote: sim_core::EmoteKind::Wave,
            started_tick: 10,
        });
        players.push(p);
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn multibyte_crowds_fit_without_losing_private_state_or_leaking_trimmed_emotes()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::world_ws::{FRAME_BYTES, encode_reply};
    let _clock = hold_clock_for_writer();
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::BRIARHEX).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    update(&mut reader);
    let hero = sim_core::player_state(&mut room.world, CharId(1)).ok_or("hero")?;
    let progress = crate::auth_http::progression(&db.active_character(AccountId(1)).await?);
    let welcome = room.welcome(&hero, progress);
    assert!(matches!(
        welcome,
        Reply::Welcome {
            battle: Some(_),
            ..
        }
    ));
    room.tick(None);
    for mut frame in [welcome, reader.try_recv()?] {
        assert_eq!(encode_reply(&frame), Some(encode_world_server(&frame)?));
        crowd(&mut frame, 32)?;
        assert!(encode_world_server(&frame)?.len() > FRAME_BYTES);
        let wire = encode_reply(&frame).ok_or("missing frame")?;
        assert!(wire.len() <= FRAME_BYTES);
        let decoded = proto::decode_world_server(&wire)?;
        let n = match &decoded {
            Reply::Welcome { players, .. } | Reply::Snapshot { players, .. } => players.len(),
            _ => return Err("wrong wire frame".into()),
        };
        assert!((1..32).contains(&n));
        crowd(&mut frame, u16::try_from(n)?)?;
        assert_eq!(decoded, frame);
        crowd(&mut frame, u16::try_from(n + 1)?)?;
        assert!(encode_world_server(&frame)?.len() > FRAME_BYTES);
    }
    assert!(encode_reply(&rejected(1, &"x".repeat(FRAME_BYTES))).is_none());
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn hundred_unread_ticks_keep_only_the_latest_pose_and_every_reliable_frame() {
    let _clock = hold_clock_for_writer();
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut reader = guest(&mut room, 1, ClassId::BRIARHEX).await;

    for n in 0..100 {
        if n == 0 || n == 99 {
            send(&mut room, 1, Intent::Ping { client_ms: n }).await;
        } else if n == 50 {
            send(&mut room, 1, Intent::CombatEndTurn).await;
        }
        room.tick(None);
    }
    assert_eq!(reader.recv().await, Some(Reply::Pong { client_ms: 0 }));
    assert!(matches!(
        reader.recv().await,
        Some(Reply::Rejected { seq: 3, .. })
    ));
    assert_eq!(reader.recv().await, Some(Reply::Pong { client_ms: 99 }));
    let Some(Reply::Snapshot { tick, last_seq, .. }) = reader.recv().await else {
        panic!("no snapshot");
    };
    assert_eq!(tick, room.world.resource::<FreeWorldClock>().tick);
    assert_eq!(last_seq, 4);
    assert!(reader.try_recv().is_err());
    assert!(room.sessions.contains_key(&1));
}

fn emotes(reader: &mut Reader) -> Vec<ActiveEmote> {
    let Ok(Reply::Snapshot { emotes, .. }) = reader.try_recv() else {
        panic!("expected snapshot");
    };
    emotes
}

#[tokio::test(start_paused = true)]
async fn repeated_legal_emotes_become_sender_only_and_recover_after_cooldown() {
    let _clock = hold_clock_for_writer();
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut sender = guest(&mut room, 1, ClassId::BRIARHEX).await;
    let mut peer = guest(&mut room, 2, ClassId::RIFTWEAVER).await;
    for n in 0..5 {
        if n == 4 {
            time::advance(Duration::from_mins(15)).await;
        }
        send(&mut room, 1, Intent::TriggerEmote(sim_core::EmoteKind::Bow)).await;
        for _ in 0..sim_core::EMOTE_COOLDOWN_TICKS {
            room.tick(None);
        }
        let own = emotes(&mut sender);
        assert_eq!(own.len(), 1);
        let remote = emotes(&mut peer);
        if matches!(n, 2 | 3) {
            assert_eq!(remote, []);
            if n == 2 {
                let mut arrival = guest(&mut room, 3, ClassId::BRIARHEX).await;
                room.tick(None);
                assert_eq!(emotes(&mut arrival), []);
                room.leave(3);
            }
        } else {
            assert_eq!(remote, own);
        }
        time::advance(Duration::from_secs(2)).await;
    }
    assert_eq!(
        room.accounts
            .runtime
            .shadow_muted_total
            .load(Ordering::Relaxed),
        1
    );
}
