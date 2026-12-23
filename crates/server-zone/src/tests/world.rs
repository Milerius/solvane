use super::*;

#[tokio::test(start_paused = true)]
async fn battle_updates_are_private_and_retreat_releases_the_patrol() -> TestResult {
    let app = routes();
    let mut hero = WorldSocket::open(app.clone()).await?;
    let mut bystander = WorldSocket::open(app).await?;
    hero.join("Mira").await?;
    bystander.join("Nova").await?;
    for socket in [&mut hero, &mut bystander] {
        socket.move_to(2, first_pack()).await?;
    }
    let mut moving = true;
    while moving {
        moving = hero.snapshot(2).await?.1[0].moving | bystander.snapshot(2).await?.1[0].moving;
    }
    hero.send(3, Intent::ChallengeMob(0)).await?;
    let Reply::BattleUpdate(Some(battle)) = hero.next().await? else {
        return Err("challenge failed".into());
    };
    assert_eq!(
        battle.units[1].mob_name_key(0),
        Some("mob_bell_hound_alpha")
    );
    assert_eq!(battle.units[2].mob_name_key(0), Some("mob_bell_hound_pup"));
    bystander
        .rejected(3, Intent::ChallengeMob(0), "combat_unavailable")
        .await?;
    bystander
        .rejected(4, Intent::CombatEndTurn, "not_your_turn")
        .await?;
    hero.rejected(4, Intent::ToggleShrineDoor, "combat_busy")
        .await?;
    let Reply::Snapshot { mobs, .. } = bystander.next().await? else {
        return Err("bystander received private state".into());
    };
    assert!(mobs[0].in_combat);
    hero.snapshot(4).await?;
    hero.send(5, Intent::CombatRetreat).await?;
    assert_eq!(hero.next().await?, Reply::BattleUpdate(None));
    bystander.send(5, Intent::ChallengeMob(0)).await?;
    assert!(matches!(
        bystander.next().await?,
        Reply::BattleUpdate(Some(_))
    ));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn world_move_across_bridge_then_idle_keepalive() -> TestResult {
    let mut socket = WorldSocket::open(routes()).await?;
    let (_, initial) = socket.join("  Mira  ").await?;
    assert_eq!(initial.len(), 1);
    // The far end of the northern span lies behind a bridge on every map.
    let (x_mm, z_mm) = sim_core::continent_map::story::SPAN_NORTH;
    let far = kernel::WorldPos {
        x_mm,
        y_mm: 0,
        z_mm,
    };
    socket.move_to(2, far).await?;
    let mut crossed = false;
    let mut tick = 0;
    let end = loop {
        tick += 1;
        let (actual, players) = socket.snapshot(2).await?;
        assert_eq!(actual, tick);
        let p = &players[0];
        assert!(p.surface.is_walkable());
        crossed |= p.surface == SurfaceKind::Bridge;
        if !p.moving {
            break p.pos;
        }
    };
    assert!(crossed);
    assert_eq!((end.x_mm, end.z_mm), (x_mm, z_mm));
    let (first, _) = socket.snapshot(2).await?;
    let (second, _) = socket.snapshot(2).await?;
    assert_eq!((first, second), (tick + 1, tick + 2));
    socket.0.close(None).await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn world_tabs_steer_switch_reject_retries_and_leave_independently() -> TestResult {
    let app = routes();
    let mut a = WorldSocket::open(app.clone()).await?;
    let mut b = WorldSocket::open(app).await?;
    let (mira, _) = a.join("Mira").await?;
    let (lune, welcome) = b.join("Lune").await?;
    assert_ne!(mira, lune);
    assert_eq!(welcome.len(), 2);
    let by_id = |mut peers: Vec<WorldPeerState>| {
        peers.sort_by_key(|peer| peer.char_id);
        peers
    };
    assert_eq!(by_id(a.snapshot(1).await?.1), by_id(welcome.clone()));
    assert_eq!(b.snapshot(1).await?.1, welcome);

    a.send(2, Intent::Steer { dir_x: 1, dir_z: 0 }).await?;
    b.send(
        5,
        Intent::Steer {
            dir_x: 0,
            dir_z: -1,
        },
    )
    .await?;
    let (tick, players) = a.snapshot(2).await?;
    let (b_tick, other) = b.snapshot(5).await?;
    assert_eq!(b_tick, tick);
    assert_eq!(by_id(other), by_id(players.clone()));
    let first = players
        .iter()
        .find(|p| p.char_id == mira)
        .ok_or("missing Mira")?;
    let second = players
        .iter()
        .find(|p| p.char_id == lune)
        .ok_or("missing Lune")?;
    assert_eq!(first.pos.x_mm, SPAWN_POS.x_mm + 440);
    assert_eq!(second.pos.z_mm, SPAWN_POS.z_mm - 440);
    assert!(first.moving && second.moving);

    b.send(5, Intent::SwitchClass(ClassId::RIFTWEAVER)).await?;
    assert_eq!(
        b.next().await?,
        Reply::Rejected {
            seq: 5,
            reason: "duplicate_seq".into()
        }
    );
    a.send(3, Intent::SwitchClass(ClassId::RIFTWEAVER)).await?;
    b.send(6, Intent::Steer { dir_x: 0, dir_z: 0 }).await?;
    let (next, changed) = b.snapshot(6).await?;
    assert_eq!(next, tick + 1);
    assert_eq!(by_id(a.snapshot(3).await?.1), by_id(changed.clone()));
    assert!(
        changed
            .iter()
            .any(|p| p.char_id == mira && p.class == ClassId::RIFTWEAVER && p.moving)
    );
    assert!(
        changed
            .iter()
            .any(|p| p.char_id == lune && p.class == ClassId::AEGISWARDEN && !p.moving)
    );
    a.0.close(None).await?;
    let (left, remaining) = b.snapshot(6).await?;
    assert_eq!(left, next + 1);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].char_id, lune);
    b.0.close(None).await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn world_rejects_invalid_inputs_without_creating_or_mutating_players() -> TestResult {
    let mut socket = WorldSocket::open(routes()).await?;
    socket.0.send(Message::Binary(vec![0xff].into())).await?;
    assert!(matches!(
        socket.next().await?,
        Reply::Rejected { seq: 0, .. }
    ));
    for (seq, intent, key) in [
        (1, Intent::Steer { dir_x: 1, dir_z: 0 }, "world_join_first"),
        (2, join_intent("  "), "invalid_name"),
        (1, join_intent("Mira"), "duplicate_seq"),
        (
            3,
            Intent::Join {
                name: "Mira".into(),
                class: ClassId(255),
                appearance: [0; 12],
                equipment: None,
                locale: Locale::En,
            },
            "invalid_class",
        ),
    ] {
        socket.send(seq, intent).await?;
        assert_eq!(
            socket.next().await?,
            Reply::Rejected {
                seq,
                reason: key.into()
            }
        );
    }
    socket.send(4, join_intent("Mira")).await?;
    let Reply::Welcome { players, .. } = socket.next().await? else {
        panic!("expected welcome")
    };
    assert_eq!(players.len(), 1);
    for (seq, intent, key) in [
        (5, join_intent("Other"), "world_already_joined"),
        (6, Intent::SwitchClass(ClassId(8)), "invalid_class"),
        (
            7,
            Intent::MoveTo {
                x_mm: i32::MAX,
                z_mm: 0,
            },
            "world_out_of_bounds",
        ),
    ] {
        socket.send(seq, intent).await?;
        assert_eq!(
            socket.next().await?,
            Reply::Rejected {
                seq,
                reason: key.into()
            }
        );
    }
    socket.send(8, Intent::Ping { client_ms: 43 }).await?;
    assert_eq!(socket.next().await?, Reply::Pong { client_ms: 43 });
    assert_eq!(socket.snapshot(8).await?.1, players);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn all_six_looks_replicate_and_rejected_edits_are_atomic() -> TestResult {
    let app = routes();
    let mut hero = WorldSocket::open(app.clone()).await?;
    let mut viewer = WorldSocket::open(app).await?;
    let (id, _) = hero.join("Mira").await?;
    viewer.join("Lune").await?;
    for (seq, class) in (2..).zip(ClassId::PLAYABLE) {
        let mut appearance = kernel::dye_catalog::default_appearance(class).to_bytes();
        appearance[6] = 45;
        let name = format!("Mira {seq}");
        let equipment = [1, class.0 % 2, 0, 0];
        hero.send(
            seq,
            Intent::SetAppearance {
                appearance,
                equipment,
                name: name.clone(),
            },
        )
        .await?;
        let (_, peers) = viewer.snapshot(1).await?;
        let seen = peers
            .iter()
            .find(|p| p.char_id == id)
            .ok_or("missing hero")?;
        assert_eq!(
            (seen.class, seen.appearance, &seen.name),
            (class, appearance, &name)
        );
        assert_eq!(seen.equipment, equipment);
        assert_eq!(&hero.snapshot(seq).await?.1[0], seen);
    }
    let edit = |appearance| Intent::SetAppearance {
        appearance,
        equipment: [0; 4],
        name: "Forged".into(),
    };
    let mut invalid = [0; 12];
    invalid[5] = 32;
    hero.rejected(8, edit(invalid), "invalid_appearance")
        .await?;
    hero.rejected(8, edit([0; 12]), "duplicate_seq").await?;
    invalid = [0; 12];
    invalid[0] = 5;
    hero.rejected(9, edit(invalid), "invalid_class").await?;
    hero.rejected(
        10,
        Intent::SetAppearance {
            appearance: [0; 12],
            equipment: [0; 4],
            name: " ".into(),
        },
        "invalid_name",
    )
    .await?;
    hero.rejected(
        11,
        Intent::SetAppearance {
            name: "Forged".into(),
            appearance: [0; 12],
            equipment: [0, 1, 2, 4],
        },
        "invalid_appearance",
    )
    .await?;
    let (_, peers) = hero.snapshot(11).await?;
    assert_eq!(peers[0].equipment, [1, 0, 0, 0]);
    assert_eq!(peers[0].name, "Mira 7");
    assert_eq!(peers[0].class, ClassId::GALEBLADE);
    assert_eq!(peers[0].appearance[6], 45);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn node_respawn_is_personal_and_bubbles_are_shared_until_expiry() -> TestResult {
    use sim_core::{EmoteKind, HARVEST_NODES, SPAWN_POS};
    // Close to the arrival point, so the newcomer below sees the first hero.
    let site = HARVEST_NODES
        .iter()
        .min_by_key(|n| n.pos.x_mm.abs_diff(SPAWN_POS.x_mm) + n.pos.z_mm.abs_diff(SPAWN_POS.z_mm))
        .ok_or("site")?;
    let gather = Intent::HarvestNode(site.id);
    let mut gathered = [0; 3];
    gathered[site.kind as usize] = 1;
    let app = routes();
    let mut a = WorldSocket::open(app.clone()).await?;
    let (id, _) = a.join("Mira").await?;
    a.rejected(2, gather.clone(), "harvest_too_far").await?;
    a.arrive(3, site.pos).await?;
    let ready = mainland_sites();
    let wave = Intent::TriggerEmote(EmoteKind::Wave);
    a.send(4, gather.clone()).await?;
    a.send(5, wave.clone()).await?;
    a.rejected(5, gather.clone(), "duplicate_seq").await?;
    a.rejected(6, gather.clone(), "harvest_cooldown").await?;
    a.rejected(7, wave, "emote_cooldown").await?;
    let mut b = WorldSocket::open(app).await?;
    b.send(1, join_intent("Lune")).await?;
    let Reply::Welcome {
        satchel,
        harvest_ready_mask,
        emotes,
        ..
    } = b.next().await?
    else {
        return Err("missing welcome".into());
    };
    assert_eq!((satchel, harvest_ready_mask), ([0; 3], ready));
    assert_eq!(emotes.len(), 1);
    assert_eq!(emotes[0].char_id, id);
    assert_eq!(emotes[0].emote, EmoteKind::Wave);
    for elapsed in 1..=300 {
        let Reply::Snapshot {
            last_seq,
            satchel,
            harvest_ready_mask,
            emotes: active,
            ..
        } = a.next().await?
        else {
            return Err("missing snapshot".into());
        };
        assert_eq!((last_seq, satchel), (7, gathered));
        assert_eq!(
            harvest_ready_mask,
            if elapsed < 300 {
                ready ^ (1 << site.id)
            } else {
                ready
            }
        );
        assert_eq!(active.len(), usize::from(elapsed < 50));
        let Reply::Snapshot {
            satchel,
            harvest_ready_mask,
            emotes: other,
            ..
        } = b.next().await?
        else {
            return Err("missing viewer snapshot".into());
        };
        assert_eq!((satchel, harvest_ready_mask), ([0; 3], ready));
        assert_eq!(active, other);
    }
    Ok(())
}
