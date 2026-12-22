use super::*;

#[tokio::test]
async fn metadata_and_station_contract_matches_export() -> TestResult {
    let app = crate::routes();
    let data = request(&app, "GET /api/zone-meta/dawnbreak", "", &Value::Null, 200)
        .await?
        .body;
    assert_eq!(data["districts"].as_array().map(Vec::len), Some(7));
    assert_eq!(data["walkable_cell_count"], 27_880);
    let book = request(&app, "GET /api/quests", "", &Value::Null, 200)
        .await?
        .body;
    assert_eq!(book["workshops"].as_array().map(Vec::len), Some(7));
    assert_eq!(book["npcs"].as_array().map(Vec::len), Some(10));
    for (i, stand) in isle::NPCS.iter().enumerate() {
        assert_eq!(book["npcs"][i]["key"], stand.key);
        assert_ne!(book["npcs"][i]["name"], stand.key);
    }
    for (i, stand) in isle::WORKSHOPS.iter().enumerate() {
        assert_eq!(book["workshops"][i]["key"], stand.key);
        assert_eq!(data["workshops"][i]["key"], stand.key);
    }
    Ok(())
}

async fn fieldwork(socket: &mut Socket, seq: &mut u64) -> TestResult {
    *seq += 1;
    assert!(
        matches!(combat::action(socket,*seq,Intent::UseWorkshop(0)).await?,
        Frame::Rejected{reason,..} if reason=="harvest_too_far")
    );
    let mut counts = [0_u16; 3];
    for site in &sim_core::DAWNBREAK_NODES[3..] {
        *seq += 1;
        walk(socket, *seq, site.pos).await?;
        *seq += 1;
        let reply = arrive(socket, *seq, Intent::HarvestNode(site.id)).await?;
        assert_eq!(reply.npc_poses().len(), 10);
        let Frame::Snapshot {
            harvest_ready_mask,
            satchel,
            ..
        } = reply
        else {
            return Err("missing gather".into());
        };
        counts[site.kind as usize] += 1;
        assert_eq!(satchel, counts);
        assert_eq!(harvest_ready_mask & ((1 << site.id) | 0x7fff), 0);
    }
    for (station, stand) in (0_u8..).zip(isle::WORKSHOPS) {
        *seq += 1;
        walk(socket, *seq, stand.pos).await?;
        *seq += 1;
        arrive(socket, *seq, Intent::UseWorkshop(station)).await?;
    }
    Ok(())
}

async fn step(
    socket: &mut Socket,
    seq: &mut u64,
    intent: Intent,
) -> TestResult<proto::BattleSnapshot> {
    *seq += 1;
    let reply = combat::action(socket, *seq, intent).await?;
    match reply {
        Frame::BattleUpdate(Some(frame)) => Ok(frame),
        other => Err(format!("expected battle update, got {other:?}").into()),
    }
}

async fn win(socket: &mut Socket, seq: &mut u64, mob: u8) -> TestResult<proto::BattleReward> {
    let mut battle = step(socket, seq, Intent::ChallengeMob(mob)).await?;
    for _ in 0..64 {
        let action = match battle.phase {
            proto::BattlePhase::Placement => Intent::CombatReady,
            proto::BattlePhase::Active => crate::tests::choose(&battle),
            proto::BattlePhase::Finished => {
                let reward = battle.outcome.ok_or("lost fight")?;
                let expected = sim_core::sanctuary_loot(mob).ok_or("sanctuary")?;
                assert!(matches!(battle.challenge_status, 1 | 2));
                assert_eq!(
                    (reward.xp_gained, reward.kamas_gained),
                    (expected.xp_gained, expected.kamas_gained)
                );
                return Ok(reward);
            }
        };
        assert_eq!(battle.outcome, None);
        battle = step(socket, seq, action).await?;
    }
    Err("battle did not end".into())
}

async fn next_frame(socket: &mut Socket) -> TestResult<Frame> {
    loop {
        let reply = combat::read(socket).await?;
        if !matches!(reply, Frame::Snapshot { .. }) {
            return Ok(reply);
        }
    }
}

async fn walk_floor(
    socket: &mut Socket,
    seq: &mut u64,
    v: &sim_core::RoomView,
) -> TestResult<Frame> {
    let cell = if v.flags & 4 == 0 {
        v.pack[0].1
    } else if v.flags & 32 == 0 {
        v.chest.unwrap_or(v.door.cell)
    } else {
        v.door.cell
    };
    if v.players[0].1 == cell {
        *seq += 1;
        let (run, revision) = (v.run, v.revision);
        let action = if v.chest.is_some() {
            Intent::OpenBossChest { run, revision }
        } else {
            Intent::EngagePack { run, revision }
        };
        return combat::action(socket, *seq, action).await;
    }
    let p = sim_core::spine::point(cell);
    let path = v.path(v.players[0].0, p.x_mm, p.z_mm)?;
    *seq += 1;
    socket
        .send(world_message(
            *seq,
            Intent::MoveTo {
                x_mm: p.x_mm,
                z_mm: p.z_mm,
            },
        )?)
        .await?;
    for _ in 1..path.len() {
        assert!(matches!(next_frame(socket).await?, Frame::Dungeon(Some(_))));
    }
    next_frame(socket).await
}

async fn crypt(socket: &mut Socket, seq: &mut u64, dir: &TestDir) -> TestResult {
    let mut retried = false;
    let mut rooms = vec![];
    *seq += 1;
    let mut frame =
        combat::action(socket, *seq, Intent::ChallengeMob(sim_core::SILENT_CRYPT)).await?;
    let mut paid = false;
    for _ in 0..160 {
        frame = match frame {
            Frame::Dungeon(Some(v)) => walk_floor(socket, seq, &v).await?,
            Frame::Dungeon(None) => {
                assert_eq!(rooms, [1, 2, 3]);
                assert!(retried && paid);
                return Ok(());
            }
            Frame::BossLoot {
                first,
                xp,
                sunmarks,
                ..
            } => {
                assert!(first && !paid);
                assert!(matches!((xp, sunmarks), (125, 40) | (156, 50)));
                paid = true;
                next_frame(socket).await?
            }
            Frame::BattleUpdate(Some(b)) => {
                let (room, lanes) = b.crypt_hazards().ok_or("crypt")?;
                let action = if b.phase == proto::BattlePhase::Placement {
                    assert_eq!(lanes, sim_core::crypt_stripes(room, 1));
                    if rooms.last() != Some(&room) {
                        rooms.push(room);
                    }
                    assert_eq!(b.units[0].hp, b.units[0].max_hp);
                    if room == 2 {
                        assert_eq!(b.units.len(), 3);
                        assert_eq!(b.walkable_mask[4] & (1 << 9), 0);
                    }
                    Intent::CombatReady
                } else {
                    crate::tests::choose(&b)
                };
                let inject = room == 3 && !retried;
                if inject {
                    dir.fail_inserts("character_milestones")?;
                }
                *seq += 1;
                let reply = combat::action(socket, *seq, action.clone()).await?;
                if inject {
                    dir.restore_writes()?;
                }
                if inject
                    && matches!(&reply, Frame::Rejected{reason,..} if reason=="accounts_unavailable")
                {
                    retried = true;
                    *seq += 1;
                    combat::action(socket, *seq, action).await?
                } else {
                    reply
                }
            }
            other => return Err(format!("crypt response {other:?}").into()),
        }
    }
    Err("crypt timeout".into())
}

async fn errands(app: &Router, owner: &str, socket: &mut Socket, seq: &mut u64) -> TestResult {
    request(app, COMPLETE, owner, &claim("Q0.S1"), 409).await?;
    fieldwork(socket, seq).await?;
    let saved = request(app, SESSION, owner, &Value::Null, 200).await?;
    let milestones = &saved.body["characters"][0]["milestones"];
    assert_eq!(milestones["dawnbreak_sample_mask"], 7);
    assert_eq!(milestones["dawnbreak_gathered_sites"], u32::MAX - 7);
    assert_eq!(milestones["harvest_total"], 29);
    request(app, COMPLETE, owner, &claim("Q0.S5"), 409).await?;
    *seq += 1;
    arrive(socket, *seq, Intent::SwitchClass(ClassId::RIFTWEAVER)).await?;
    for (id, stand) in (7_u8..).zip(&isle::MONSTER_PATROL_ANCHORS[1..8]) {
        *seq += 1;
        walk(socket, *seq, stand.pos).await?;
        let reward = win(socket, seq, id).await?;
        assert!(reward.xp_gained > 0 && reward.kamas_gained > 0);
        assert_eq!(reward.progression.seals, [0; 3]);
    }
    for id in ["Q0.S1", "Q0.S2", "Q0.S3", "Q0.S4", "Q0.S5", "Q0.S6"] {
        let first = request(app, COMPLETE, owner, &claim(id), 200).await?.body;
        assert_eq!(first["newly_completed"], true);
        let second = request(app, COMPLETE, owner, &claim(id), 200).await?.body;
        assert_eq!(second["newly_completed"], false);
        assert_eq!(first["character"], second["character"]);
    }
    Ok(())
}

#[tokio::test]
async fn all_twelve_claims_and_three_crypt_rooms_survive_restart_without_double_credit()
-> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let owner = guest.authorization()?;
    let (mut socket, listener) = bound_socket(app.clone(), &guest).await?;
    enter(&mut socket, SpaceId::Dawnbreak).await?;
    settled(&app, &owner, "Q0.1", 10, 0).await?;
    gather(&mut socket).await?;
    settled(&app, &owner, "Q0.2", 30, 0).await?;
    practice(&mut socket, &dir).await?;
    settled(&app, &owner, "Q0.3", 75, 25).await?;
    walk(&mut socket, 17, isle::FIXTURES[0].pos).await?;
    settled(&app, &owner, "Q0.4", 0, 5).await?;
    descent(&mut socket, &dir).await?;
    settled(&app, &owner, "Q0.5", 0, 5).await?;
    arrive(
        &mut socket,
        21,
        Intent::TravelDawnbreak { to_mainland: false },
    )
    .await?;
    let mut seq = 21;
    errands(&app, &owner, &mut socket, &mut seq).await?;
    request(&app, COMPLETE, &owner, &claim("Q0.C"), 409).await?;
    seq += 1;
    walk(&mut socket, seq, isle::CRYPT_GATE).await?;
    crypt(&mut socket, &mut seq, &dir).await?;
    let current = request(&app, SESSION, &owner, &Value::Null, 200).await?;
    let clear = &current.body["characters"][0];
    assert_eq!(clear["level"], 4);
    let hero = settled(
        &app,
        &owner,
        "Q0.C",
        clear["xp"].as_u64().ok_or("xp")?.try_into()?,
        clear["kamas"].as_u64().ok_or("kamas")?,
    )
    .await?;
    assert_eq!(hero["milestones"]["dawnbreak_crypt_clear"], 1);
    assert_eq!(hero["inventory"]["cloak_rune_pack"], 1);
    socket.close(None).await?;
    listener.abort();
    drop(app);
    let reopened = dir.app()?;
    let catalog = request(&reopened, "GET /api/quests", "", &Value::Null, 200)
        .await?
        .body;
    let mut count = 0;
    for quest in catalog["quests"]
        .as_array()
        .ok_or("quests")?
        .iter()
        .filter(|q| q["chapter"] == 0)
    {
        let id = quest["id"].as_str().ok_or("id")?;
        let reply = request(&reopened, COMPLETE, &owner, &claim(id), 200)
            .await?
            .body;
        assert_eq!(reply["newly_completed"], false);
        assert_eq!(reply["character"], hero);
        count += 1;
    }
    assert_eq!(count, 12);
    Ok(())
}

#[tokio::test]
async fn rehearsal_awards_only_the_knot_and_leaves_the_skiff_open() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let owner = guest.authorization()?;
    let (mut socket, listener) = bound_socket(app.clone(), &guest).await?;
    enter(&mut socket, SpaceId::Dawnbreak).await?;
    assert!(
        matches!(combat::action(&mut socket,2,Intent::ChallengeMob(sim_core::CRYPT_REHEARSAL)).await?,
        Frame::Rejected{reason,..} if reason=="combat_unavailable")
    );
    settled(&app, &owner, "Q0.1", 10, 0).await?;
    gather(&mut socket).await?;
    settled(&app, &owner, "Q0.2", 30, 0).await?;
    practice(&mut socket, &dir).await?;
    settled(&app, &owner, "Q0.3", 75, 25).await?;
    walk(&mut socket, 17, isle::FIXTURES[0].pos).await?;
    let before = settled(&app, &owner, "Q0.4", 0, 5).await?;
    walk(&mut socket, 18, isle::CRYPT_GATE).await?;
    assert!(
        matches!(combat::action(&mut socket,19,Intent::ChallengeMob(sim_core::SILENT_CRYPT)).await?,
        Frame::Rejected{reason,..} if reason=="combat_unavailable")
    );
    arrive(&mut socket, 20, Intent::SwitchClass(ClassId::RIFTWEAVER)).await?;
    let mut seq = 20;
    let reward = win(&mut socket, &mut seq, sim_core::CRYPT_REHEARSAL).await?;
    assert_eq!((reward.xp_gained, reward.kamas_gained), (0, 0));
    let after = settled(&app, &owner, "Q0.C", 0, 5).await?;
    assert_eq!(before["inventory"], after["inventory"]);
    assert_eq!(after["milestones"]["dawnbreak_crypt_knot"], 1);
    assert!(after["milestones"]["dawnbreak_crypt_clear"].is_null());
    walk(&mut socket, seq + 1, isle::JETTY).await?;
    arrive(
        &mut socket,
        seq + 2,
        Intent::TravelDawnbreak { to_mainland: true },
    )
    .await?;
    settled(&app, &owner, "Q0.5", 0, 5).await?;
    socket.close(None).await?;
    listener.abort();
    Ok(())
}
