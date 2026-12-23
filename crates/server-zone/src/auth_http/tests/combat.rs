//! Exercise the real world upgrade, actor, binary frames and persistent writer together.
use super::{
    GUEST, SESSION, TestDir, TestResult, bound_socket, request, verify_saved_join, world_message,
};
use futures_util::SinkExt;
use kernel::{AccountId, CharId, ClassId, RegionId};
use proto::{BattleSnapshot, WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use serde_json::{Value, json};

type Socket = tokio_tungstenite::WebSocketStream<tokio::io::DuplexStream>;

pub(super) async fn read(socket: &mut Socket) -> TestResult<Frame> {
    crate::tests::world_reply(socket, 3).await
}

pub(super) async fn action(socket: &mut Socket, seq: u64, intent: Intent) -> TestResult<Frame> {
    socket.send(world_message(seq, intent)?).await?;
    for _ in 0..32 {
        let reply = read(socket).await?;
        if !matches!(reply, Frame::Snapshot { .. }) {
            return Ok(reply);
        }
    }
    Err("missing combat reply".into())
}

fn update(frame: Frame) -> TestResult<BattleSnapshot> {
    match frame {
        Frame::BattleUpdate(Some(snapshot)) => Ok(snapshot),
        other => Err(format!("expected battle update, got {other:?}").into()),
    }
}

async fn approach(socket: &mut Socket) -> TestResult<BattleSnapshot> {
    assert!(matches!(action(socket,2,Intent::ChallengeMob(0)).await?,
        Frame::Rejected { reason,.. } if reason == "combat_too_far"));
    walk_to_patrol(socket, 3).await?;
    let battle = update(action(socket, 4, Intent::ChallengeMob(0)).await?)?;
    assert_eq!(battle.phase, proto::BattlePhase::Placement);
    assert_eq!(battle.units.len(), 4);
    let active = update(action(socket, 5, Intent::CombatReady).await?)?;
    assert_eq!(active.phase, proto::BattlePhase::Active);
    assert!(active.hero_turn);
    assert!(
        matches!(action(socket,6,Intent::SwitchClass(ClassId::BRIARHEX)).await?,
        Frame::Rejected {reason,..} if reason == "combat_busy")
    );
    assert!(
        matches!(action(socket,7,Intent::CombatMove {gx:-1,gz:4}).await?,
        Frame::Rejected {reason,..} if reason == "invalid_cell")
    );
    let walked = update(action(socket, 8, crate::tests::choose(&active)).await?)?;
    assert!(walked.units[0].mp < 3 || walked.units[0].ap < 6);
    // The board follows the patrol's position. Play on until the first cast.
    let (mut b, mut seq) = (walked, 9);
    while !b.hero_turn || b.units[0].ap > 4 {
        b = update(action(socket, seq, crate::tests::choose(&b)).await?)?;
        seq += 1;
    }
    let mut next = update(action(socket, seq, Intent::FaceDirection(proto::Facing::North)).await?)?;
    assert_eq!(next.units[0].max_hp, 179);
    next.events.clear();
    Ok(next)
}

async fn resume(socket: &mut Socket, expected: BattleSnapshot) -> TestResult<(u64, Intent)> {
    let join = Intent::Join {
        name: "Ignored".into(),
        class: ClassId::AEGISWARDEN,
        appearance: [0; 12],
        equipment: None,
        locale: i18n::Locale::En,
    };
    let Frame::Welcome {
        battle,
        mobs,
        progression,
        ..
    } = action(socket, 1, join).await?
    else {
        return Err("missing welcome".into());
    };
    assert!(mobs[0].in_combat);
    assert_eq!(progression.xp, 60);
    assert_eq!(progression.seals, [0, 1, 0]);
    assert_eq!(battle, Some(expected.clone()));
    let mut b = expected;
    assert_eq!(b.units[0].mastery[0], 4);
    for seq in 2..80 {
        let intent = crate::tests::choose(&b);
        if let Intent::CombatCast { gx, gz, spell_slot } = intent {
            let spell = b.units[0].equipped_spell(spell_slot).ok_or("kit")?;
            let hit =
                sim_core::preview_hit(&b, spell, kernel::CellCoord::new(gx.into(), gz.into()));
            if b.units
                .iter()
                .filter(|u| u.kind.is_some() && u.hp > 0)
                .count()
                == 1
                && hit[0].hp_after == 0
            {
                return Ok((seq, intent));
            }
        }
        b = update(action(socket, seq, intent).await?)?;
    }
    Err("no finishing blow".into())
}

#[tokio::test]
async fn reconnect_and_retry_a_failed_victory_commit_exactly_once() -> TestResult {
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let app = crate::routes_with_auth(std::sync::Arc::new(super::Auth::new(
        db.clone(),
        b"test",
        None,
    )));
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    db.award_party(vec![(CharId(1), AccountId(1))], 60, 0, RegionId::Solmere)
        .await?;
    let funded = request(&app, SESSION, &guest.authorization()?, &Value::Null, 200).await?;
    let (mut client, listener) = bound_socket(app.clone(), &guest).await?;
    verify_saved_join(&mut client, "Guest", [1, 1, 0, 0]).await?;
    tokio::time::pause();
    let battle = approach(&mut client).await?;
    client.close(None).await?;
    listener.abort();
    let (mut client, listener) = bound_socket(app.clone(), &guest).await?;
    let (seq, hit) = resume(&mut client, battle).await?;
    tokio::time::resume();

    dir.fail_inserts("character_inventory")?;
    assert!(matches!(action(&mut client,seq,hit.clone()).await?,
        Frame::Rejected {reason,..} if reason == "accounts_unavailable"));
    let before = request(&app, SESSION, &guest.authorization()?, &Value::Null, 200).await?;
    assert_eq!(before.body, funded.body);
    dir.restore_writes()?;

    let result = update(action(&mut client, seq + 1, hit.clone()).await?)?;
    assert!(!result.hero_turn);
    let receipt = result.outcome.ok_or("no reward")?;
    let payout = match result.challenge_status {
        1 => (56, 25),
        2 => (45, 25),
        _ => return Err("unsettled challenge".into()),
    };
    assert_eq!((receipt.xp_gained, receipt.kamas_gained), payout);
    assert_eq!(receipt.progression.seals, [1, 1, 0]);
    assert_eq!(
        (receipt.progression.level, receipt.progression.xp),
        (2, payout.0 - 40)
    );
    for seq in [seq + 1, seq + 2] {
        assert!(matches!(
            action(&mut client, seq, hit.clone()).await?,
            Frame::Rejected { .. }
        ));
    }
    let Frame::Snapshot { mobs, .. } = read(&mut client).await? else {
        return Err("missing public patrol snapshot".into());
    };
    assert!(!mobs[0].alive && !mobs[0].in_combat);
    client.close(None).await?;
    listener.abort();
    verify_loot(&dir, &guest, receipt.progression).await
}

async fn verify_loot(
    dir: &TestDir,
    guest: &super::Reply,
    saved_totals: proto::ProgressionSnapshot,
) -> TestResult {
    let app = dir.app()?;
    let header = guest.authorization()?;
    let saved = request(&app, SESSION, &header, &Value::Null, 200).await?;
    let hero = &saved.body["characters"][0];
    assert_eq!(hero["level"], 2);
    assert_eq!(hero["xp"], saved_totals.xp);
    assert_eq!(hero["kamas"], saved_totals.kamas);
    assert_eq!(hero["seals"], json!([1, 1, 0]));
    assert_eq!(hero["allocated_stats"]["unspent_points"], 5);
    assert_eq!(hero["last_drop_item"], "offhand_aegis_tower");
    assert_eq!(hero["inventory"]["offhand_aegis_tower"], 1);
    assert_eq!(hero["milestones"], json!({"battle_wins":2}));
    let equip = json!({"char_id":1, "slot":"offhand", "item_id":hero["last_drop_item"]});
    request(&app, "POST /api/character/equip", &header, &equip, 400).await?;
    dir.db()?
        .story_action(AccountId(1), CharId(1), |h| {
            h.level = 21;
            Ok(())
        })
        .await?;
    let swap = json!({"character_id":1,"slot":2,"item_id":"weapon_reed_rod"});
    request(&app, "POST /api/character/equip", &header, &swap, 200).await?;
    let worn = request(&app, "POST /api/character/equip", &header, &equip, 200).await?;
    assert_eq!(
        worn.body["character"]["equipment_items"][3],
        "offhand_aegis_tower"
    );
    assert_eq!(worn.body["character"]["equipment_bytes"][2], 1);
    Ok(())
}

pub(super) async fn walk_to_patrol(socket: &mut Socket, seq: u64) -> TestResult {
    let kernel::WorldPos { x_mm, z_mm, .. } = crate::tests::first_pack();
    let walk = Intent::MoveTo { x_mm, z_mm };
    socket.send(world_message(seq, walk)?).await?;
    for _ in 0..3000 {
        if let Frame::Snapshot {
            players,
            mobs,
            last_seq,
            ..
        } = read(socket).await?
            && last_seq == seq
            && !players[0].moving
        {
            assert_eq!(mobs.len(), sim_core::ROAMING_MOBS.len());
            return Ok(());
        }
    }
    Err("still walking".into())
}

async fn broadcast(socket: &mut Socket) -> TestResult<BattleSnapshot> {
    loop {
        let reply = read(socket).await?;
        if !matches!(reply, Frame::Snapshot { .. }) {
            return update(reply);
        }
    }
}

async fn equip_party(
    app: &axum::Router,
    auth: &super::Auth,
    a: &super::Reply,
    b: &super::Reply,
) -> TestResult {
    for (id, region) in [
        (1, RegionId::Valdoria),
        (2, RegionId::Solmere),
        (2, RegionId::Aethelwood),
    ] {
        auth.accounts
            .db
            .award_party(vec![(CharId(id), AccountId(id))], 100, 25, region)
            .await?;
    }
    for (guest, id, recipe) in [
        (a, 1, "sun_charm"),
        (b, 2, "tide_charm"),
        (b, 2, "amber_charm"),
    ] {
        let order = json!({"char_id":id, "recipe_id":recipe, "tx_id":recipe});
        let crafted = request(
            app,
            "POST /api/character/craft",
            &guest.authorization()?,
            &order,
            200,
        )
        .await?;
        assert_eq!(crafted.body["stats"]["level"], 2);
    }
    let helm = json!({"char_id":1, "slot":"head", "item_id":"helm_thistledown"});
    request(
        app,
        "POST /api/character/equip",
        &a.authorization()?,
        &helm,
        200,
    )
    .await?;
    let vitality = json!({"char_id":1, "stat":"vitality", "points":3});
    request(
        app,
        "POST /api/character/stats",
        &a.authorization()?,
        &vitality,
        200,
    )
    .await?;
    let dodge = json!({"char_id":2, "stat":"dodge", "points":4});
    request(
        app,
        "POST /api/character/stats",
        &b.authorization()?,
        &dodge,
        200,
    )
    .await?;
    Ok(())
}

#[tokio::test]
async fn crafting_on_connected_sockets_empowers_both_seats_and_shared_forecast() -> TestResult {
    let auth = std::sync::Arc::new(super::Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let a = request(&app, GUEST, "", &Value::Null, 200).await?;
    let b = request(&app, GUEST, "", &Value::Null, 200).await?;
    // This test exercises the mainland patrol after both players have descended.
    for id in [1, 2] {
        auth.accounts
            .db
            .record_milestone(AccountId(id), CharId(id), crate::quests::BOARD.into(), 1)
            .await?;
    }
    let (mut host, first) = bound_socket(app.clone(), &a).await?;
    let (mut peer, second) = bound_socket(app.clone(), &b).await?;
    verify_saved_join(&mut host, "Guest", [1, 1, 0, 0]).await?;
    let join = Intent::Join {
        name: "Guest".into(),
        class: ClassId::AEGISWARDEN,
        appearance: [0; 12],
        equipment: None,
        locale: i18n::Locale::En,
    };
    assert!(matches!(
        action(&mut peer, 1, join).await?,
        Frame::Welcome {
            char_id: CharId(2),
            version: proto::WORLD_PROTOCOL_VERSION,
            ..
        }
    ));
    equip_party(&app, &auth, &a, &b).await?;
    tokio::time::pause();
    tokio::try_join!(walk_to_patrol(&mut host, 2), walk_to_patrol(&mut peer, 2))?;
    update(action(&mut host, 3, Intent::ChallengeMob(0)).await?)?;
    let party = update(action(&mut peer, 3, Intent::JoinBattle(0)).await?)?;
    assert_eq!(
        crate::tests::public_units(broadcast(&mut host).await?.units.clone()),
        crate::tests::public_units(party.units.clone())
    );
    let [a, b, ..] = &party.units[..] else {
        return Err("missing party".into());
    };
    assert_eq!((a.max_hp, a.hp, a.damage_pct), (226, 226, 5));
    assert_eq!((b.hp, b.lock, b.dodge), (211, 60, 33));
    let p = party.placement_slots[3];
    let place = Intent::CombatPlace {
        gx: p.x.try_into()?,
        gz: p.y.try_into()?,
    };
    assert_eq!(update(action(&mut peer, 4, place).await?)?.units[1].pos, p);
    broadcast(&mut host).await?;
    let ready = update(action(&mut host, 4, Intent::CombatReady).await?)?;
    assert_eq!(ready.ready_mask, 1);
    assert!(broadcast(&mut peer).await?.hero_turn);
    update(action(&mut peer, 5, Intent::CombatReady).await?)?;
    let start = broadcast(&mut host).await?;
    // Close in until the leader stands in range, however far the board opens.
    let (mut round, mut turn) = (start, 5);
    let hit = loop {
        let next = crate::tests::choose(&round);
        if matches!(next, Intent::CombatCast { .. }) {
            break next;
        }
        round = update(action(&mut host, turn, next.clone()).await?)?;
        broadcast(&mut peer).await?;
        turn += 1;
        if next == Intent::CombatEndTurn {
            update(action(&mut peer, turn, Intent::CombatEndTurn).await?)?;
            round = broadcast(&mut host).await?;
        }
    };
    let spell = sim_core::way_spell(32).ok_or("kit")?;
    let predicted = sim_core::preview_hit(&round, spell, round.units[2].pos);
    let damage = update(action(&mut host, turn, hit).await?)?;
    assert_eq!(round.units[0].mastery[0], 4);
    assert_eq!(predicted[0].damage, 17);
    assert_eq!(round.units[2].hp - damage.units[2].hp, predicted[0].damage);
    assert_eq!(
        crate::tests::public_units(broadcast(&mut peer).await?.units.clone()),
        crate::tests::public_units(damage.units.clone())
    );
    first.abort();
    second.abort();
    Ok(())
}

#[tokio::test]
async fn vanguard_set_reaches_the_room_and_refreshes_every_round() -> TestResult {
    let auth = std::sync::Arc::new(super::Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let (a, c) = (AccountId(1), CharId(1));
    let db = &auth.accounts.db;
    db.record_milestone(a, c, crate::quests::BOARD.into(), 1)
        .await?;
    for item in ["mat_ley_herb", "mat_tide_pearl", "mat_amber_shard"] {
        db.record_harvest(a, c, item.into(), 5).await?;
    }
    db.story_action(a, c, |h| {
        h.level = 22;
        h.inventory.insert("belt_vanguard".into(), 1);
        h.inventory.insert("weapon_bell_hammer".into(), 1);
        Ok(())
    })
    .await?;
    db.equip(a, c, 2, Some("weapon_bell_hammer".into()), None)
        .await?;
    for (item, station, slot) in [
        ("helm_ranger_hood", 1, "head"),
        ("belt_vanguard", 6, "belt"),
    ] {
        if station == 1 {
            db.craft(a, c, item.into(), station).await?;
        }
        let body = json!({"char_id":1,"item_id":item,"slot":slot});
        let reply = request(&app, "POST /api/character/equip", &header, &body, 200).await?;
        let hero = &reply.body["character"];
        let pieces = if station == 1 { 2 } else { 3 };
        assert_eq!(
            hero["equipment_sets"]
                .as_array()
                .ok_or("sets")?
                .iter()
                .find(|s| s["id"] == "valdoria_vanguard")
                .ok_or("vanguard")?["count"],
            pieces
        );
        assert_eq!(hero["stats"]["ap"], if station == 1 { 6 } else { 7 });
    }
    let (mut socket, listener) = bound_socket(app.clone(), &guest).await?;
    verify_saved_join(&mut socket, "Guest", [3, 1, 0, 0]).await?;
    tokio::time::pause();
    walk_to_patrol(&mut socket, 2).await?;
    let b = update(action(&mut socket, 3, Intent::ChallengeMob(0)).await?)?;
    assert_eq!(
        (b.units[0].max_hp, b.units[0].lock, b.units[0].mastery[3]),
        (417, 73, 48)
    );
    let ready = update(action(&mut socket, 4, Intent::CombatReady).await?)?;
    assert_eq!(ready.units[0].ap, 7);
    let next = update(action(&mut socket, 5, Intent::CombatEndTurn).await?)?;
    assert_eq!(next.units[0].ap, 7);
    listener.abort();
    Ok(())
}
