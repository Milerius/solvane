//! Loaded under world_room::tests in the isolated server-zone test build.
use super::*;
use crate::{auth_http::Auth, content_reload::ContentStore};
use sim_core::{ActiveEncounter, BattlePhase};
use std::{fs, path::PathBuf, sync::Arc};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn assert_pin(room: &mut FreeWorldActor, hero: CharId, version: u64) -> Result {
    let index = room.world.resource::<CombatRoom>();
    let battle = index.battle(hero).ok_or("missing placement")?.clone();
    assert_eq!(battle.content_version(), version);
    let entity = room
        .world
        .query::<&ActiveEncounter>()
        .iter(&room.world)
        .find(|e| e.battle().battle_id() == battle.battle_id())
        .ok_or("missing projection")?;
    assert_eq!(entity.battle().rules(), battle.rules());
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn pins_survive_activation_and_recovery() -> Result {
    let _clock = hold_clock_for_writer();
    let mut auth = Auth::in_memory();
    let db = auth.accounts.db.clone();
    let store = ContentStore::open(&db, false).await?;
    auth.accounts.content = store.clone();
    let mut room = FreeWorldActor::new(auth.accounts.clone());
    let app = crate::routes_with_auth(Arc::new(auth));
    let reload = |code| {
        crate::auth_http::tests::request(
            &app,
            "POST /api/dev/reload-content",
            "",
            &serde_json::Value::Null,
            code,
        )
    };
    let path = PathBuf::from(std::env::var("SOLVANE_CONTENT_DIR")?).join("spells.toml");
    let original = fs::read_to_string(&path)?;
    let mut first = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut second = guest(&mut room, 2, ClassId::RIFTWEAVER).await;
    let hero = CharId(1);
    // Pause after the real selection but before the placement is committed.
    let build = room.combat_sheet(1, hero).await?;
    let staged = sim_core::stage_battle(
        &mut room.world,
        hero,
        0,
        super::super::combat::stats(&build),
        false,
    )?;
    assert_eq!(staged.content_version(), 1);
    for version in 2..=4 {
        let old = store.current();
        fs::write(&path, "[invalid")?;
        reload(422).await?;
        assert!(Arc::ptr_eq(&old, &store.current()));
        let tuned = original.replacen("amount = 20", &format!("amount = {}", 20 + version), 1);
        fs::write(&path, tuned)?;
        assert_eq!(reload(200).await?.body["content_version"], version);
        assert_eq!(store.current().rules.version(), version);
        assert_ne!(old.rules.digest(), store.current().rules.digest());
        if version == 2 {
            room.show_placement(hero, staged.clone()).await?;
            update(&mut first);
            send(&mut room, 1, Intent::CombatReady).await;
            update(&mut first);
        }
        assert_pin(&mut room, hero, 1)?;
        assert_eq!(
            room.world
                .resource::<CombatRoom>()
                .battle(hero)
                .ok_or("first")?
                .phase(),
            BattlePhase::Active
        );
        if version == 3 {
            let position = room.world.resource::<CombatRoom>().mobs()[1].pos;
            room.world
                .query::<(&ActorIdentity, &mut WorldTransform)>()
                .iter_mut(&mut room.world)
                .find(|(a, _)| a.char_id == CharId(2))
                .ok_or("second hero")?
                .1
                .pos = position;
            send(&mut room, 2, Intent::ChallengeMob(1)).await;
            update(&mut second);
            send(&mut room, 2, Intent::CombatReady).await;
            update(&mut second);
        }
        if version >= 3 {
            assert_pin(&mut room, CharId(2), 3)?;
        }
    }
    let mut restored = FreeWorldActor::new(room.accounts.clone());
    restored.recover_battles().await?;
    assert_pin(&mut restored, hero, 1)?;
    assert_pin(&mut restored, CharId(2), 3)?;
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn stale_request_cannot_write_after_driver_fence() -> Result {
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let reader = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let owner = room.sessions[&1].owner.ok_or("missing guest owner")?;
    let hero = db.active_character(owner).await?;
    let frame = |seq, name: &str| {
        let request = WorldClientEnvelope {
            version: WORLD_PROTOCOL_VERSION,
            seq,
            intent: Intent::SetAppearance {
                appearance: hero.appearance.to_bytes(),
                equipment: hero.equipment_bytes,
                name: name.into(),
            },
        };
        Event::Request(1, request, tokio::time::Instant::now())
    };
    let tx = super::super::driver::spawn(room, false);
    let send_and_count = |event| async {
        let (reply, count) = oneshot::channel();
        tx.try_send(event)?;
        tx.try_send(Event::Bots(None, reply))?;
        Ok::<_, Box<dyn std::error::Error>>(count.await?.total_online)
    };
    assert_eq!(send_and_count(frame(2, "Valid")).await?, 1);
    assert_eq!(db.active_character(owner).await?.name, "Valid");
    let late = frame(3, "Revoked");
    assert_eq!(db.revoke_sessions(owner).await?, 1);
    assert_eq!(send_and_count(late).await?, 0);
    assert!(*reader.close.borrow());
    assert_eq!(db.active_character(owner).await?.name, "Valid");
    let (reply, done) = oneshot::channel();
    tx.try_send(Event::Drain(reply))?;
    done.await??;
    db.close().await?;
    Ok(())
}
