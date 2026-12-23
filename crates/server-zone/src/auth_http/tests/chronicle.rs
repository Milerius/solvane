//! Quest integration over real HTTP and postcard WebSocket frames.
use super::{GUEST, SESSION, TestDir, TestResult, bound_socket, combat, request, world_message};
use axum::Router;
use futures_util::SinkExt;
use kernel::{ClassId, SpaceId};
use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use serde_json::{Value, json};
use sim_core::{FreeWorldMap as Map, dawnbreak_map as isle};

const COMPLETE: &str = "POST /api/quests/complete";
type Socket = tokio_tungstenite::WebSocketStream<tokio::io::DuplexStream>;

#[test]
fn decoded_samples_match_every_exported_surface_and_height() -> TestResult {
    let data: Value = serde_json::from_str(include_str!(
        "../../../../../assets/runtime/dawnbreak_v2_meta.json"
    ))?;
    assert_eq!(data["grid_width"], isle::GRID_WIDTH);
    assert_eq!(data["grid_depth"], isle::GRID_DEPTH);
    let mut count = 0;
    for r in 0..isle::GRID_DEPTH {
        for c in 0..isle::GRID_WIDTH {
            let index = usize::from(r) * usize::from(isle::GRID_WIDTH) + usize::from(c);
            let (surface, h) = isle::sample(c, r);
            assert_eq!(data["surfaces"][index], surface as u8, "{c},{r}");
            assert_eq!(data["heights_mm"][index], h, "{c},{r}");
            let (x, z) = Map::cell_center_mm(SpaceId::Dawnbreak, c, r);
            assert_eq!(Map::surface_at_mm(SpaceId::Dawnbreak, x, z), surface);
            if surface.is_walkable() {
                count += 1;
                assert_eq!(
                    Map::sample_height_mm(SpaceId::Dawnbreak, x, z),
                    i32::from(h)
                );
            }
        }
    }
    assert_eq!(count, 27_880);
    assert_eq!(data["walkable_cell_count"], count);
    assert_eq!(data["districts"][0]["id"], "A");
    assert_eq!(data["spawn_cell"], json!([32, 230]));
    for (i, node) in sim_core::DAWNBREAK_NODES.iter().enumerate() {
        let pos = node.pos;
        assert_eq!(usize::from(node.id), 12 + i);
        assert_eq!(
            json!(Map::world_to_cell(SpaceId::Dawnbreak, pos.x_mm, pos.z_mm)),
            data["harvest_sites"][i]["stand_cell"]
        );
    }
    let anchors = &data["interactions"];
    for (node, key) in
        sim_core::DAWNBREAK_NODES
            .into_iter()
            .zip(["ley_herb", "tide_pearl", "amber_shard"])
    {
        let pos = node.pos;
        assert_eq!(
            json!(Map::world_to_cell(SpaceId::Dawnbreak, pos.x_mm, pos.z_mm)),
            anchors[key]["target_cell"]
        );
    }
    Ok(())
}

#[tokio::test]
async fn public_chronicle_includes_the_whole_registry() -> TestResult {
    let body = request(&crate::routes(), "GET /api/quests", "", &Value::Null, 200)
        .await?
        .body;
    let quests = body["quests"].as_array().ok_or("no quests")?;
    let ids = [
        "Q0.1", "Q0.2", "Q0.3", "Q0.4", "Q0.5", "Q0.C", "Q0.S1", "Q0.S2", "Q0.S3", "Q0.S4",
        "Q0.S5", "Q0.S6", "Q1.1", "Q1.2", "Q1.3", "Q1.S1", "Q1.S2", "Q2.1", "Q2.2", "Q2.3", "Q2.4",
        "Q3.1",
    ];
    assert_eq!(quests.len(), ids.len());
    let mut captions = 0;
    for (q, id) in quests.iter().zip(ids) {
        assert_eq!(q["id"], id);
        assert_eq!(q["space_id"], if id.starts_with("Q0.") { 2 } else { 0 });
        for key in [
            "title",
            "summary",
            "npc_id",
            "npc_name",
            "region",
            "milestone_id",
        ] {
            assert_ne!(q[key].as_str().ok_or("missing text")?, "");
        }
        let beats = q["dialogue"].as_array().ok_or("no dialogue")?;
        assert_ne!(beats.first(), None);
        for beat in beats {
            assert_ne!(beat["speaker"].as_str().ok_or("no speaker")?, "");
            assert!(
                (1..=2).contains(
                    &beat["line"]
                        .as_str()
                        .ok_or("no line")?
                        .matches(['.', '!', '?'])
                        .count()
                )
            );
            captions += 1;
        }
    }
    assert_eq!(captions, 63);
    assert_eq!(quests[2]["xp_reward"], 45);
    assert_eq!(quests[2]["sunmarks_reward"], 25);
    assert_eq!(quests[21]["prereq"], "Q2.4");
    Ok(())
}

fn claim(id: &str) -> Value {
    json!({"char_id":1,"quest_id":id})
}

#[tokio::test]
async fn claims_require_ownership_and_server_evidence_and_survive_retries() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let owner = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let other = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let first = claim("Q0.1");
    request(&app, COMPLETE, "", &first, 401).await?;
    request(&app, COMPLETE, &other, &first, 404).await?;
    request(&app, COMPLETE, &owner, &claim("Q9.9"), 404).await?;
    for key in [
        "quest_done:Q0.1",
        "dawnbreak_sample_mask",
        "dawnbreak_board_skiff",
        "dawnbreak_win_ring",
        "dawnbreak_gathered_sites",
        "dawnbreak_lift_pin",
        "dawnbreak_crypt_won",
        "dawnbreak_crypt_clear",
        "span_map_talk",
        "belfry_reply",
    ] {
        let data = json!({"char_id":1,"milestone_id":key,"progress":1});
        request(&app, "POST /api/character/milestone", &owner, &data, 400).await?;
    }
    assert_eq!(
        request(&app, COMPLETE, &owner, &claim("Q0.2"), 409)
            .await?
            .body,
        "quest_prerequisite"
    );
    dir.fail_inserts("character_milestones")?;
    request(&app, COMPLETE, &owner, &first, 503).await?;
    dir.restore_writes()?;
    let hero = &request(&app, SESSION, &owner, &Value::Null, 200)
        .await?
        .body["characters"][0];
    assert_eq!(hero["xp"], 0);
    assert_eq!(hero["milestones"], json!({}));
    let (a, b) = tokio::try_join!(
        request(&app, COMPLETE, &owner, &first, 200),
        request(&app, COMPLETE, &owner, &first, 200)
    )?;
    assert_ne!(a.body["newly_completed"], b.body["newly_completed"]);
    assert_eq!(a.body["character"], b.body["character"]);
    let after = request(&dir.app()?, COMPLETE, &owner, &first, 200)
        .await?
        .body;
    assert_eq!(after["newly_completed"], false);
    assert_eq!(after["character"]["xp"], 10);
    assert_eq!(after["character"]["milestones"]["quest_done:Q0.1"], 1);
    assert_eq!(
        request(&app, COMPLETE, &owner, &claim("Q0.2"), 409)
            .await?
            .body,
        "quest_objective"
    );
    Ok(())
}

async fn enter(socket: &mut Socket, space: SpaceId) -> TestResult {
    let join = Intent::Join {
        name: "Guest".into(),
        class: ClassId::AEGISWARDEN,
        appearance: [0; 12],
        equipment: None,
        locale: i18n::Locale::En,
    };
    let Frame::Welcome {
        players,
        mobs,
        harvest_ready_mask,
        ..
    } = combat::action(socket, 1, join).await?
    else {
        return Err("no welcome".into());
    };
    assert_eq!(players[0].space, space);
    if space == SpaceId::Dawnbreak {
        assert_eq!(players[0].pos, isle::SPAWN_POS);
        assert_eq!(mobs.len(), 11);
        assert_eq!(mobs[0], sim_core::HOLLOW_ECHO);
        assert_eq!(harvest_ready_mask, (1_u64 << 44) - (1 << 12));
    } else {
        assert_eq!(players[0].pos, sim_core::SPAWN_POS);
        assert_eq!(mobs.len(), sim_core::ROAMING_MOBS.len());
        assert_eq!(harvest_ready_mask, crate::tests::mainland_sites());
    }
    Ok(())
}

async fn settled(app: &Router, owner: &str, id: &str, xp: u32, balance: u64) -> TestResult<Value> {
    let first = request(app, COMPLETE, owner, &claim(id), 200).await?.body;
    assert_eq!(first["newly_completed"], true);
    assert_eq!(first["quest_id"], id);
    let hero = &first["character"];
    assert_eq!(hero["milestones"][format!("quest_done:{id}")], 1);
    assert_eq!(
        hero["milestones"][crate::quests::find(id).ok_or("quest")?.grant.milestone_id],
        1
    );
    assert_eq!(hero["xp"], xp);
    assert_eq!(hero["kamas"], balance);
    let retry = request(app, COMPLETE, owner, &claim(id), 200).await?.body;
    assert_eq!(retry["newly_completed"], false);
    assert_eq!(retry["character"], *hero);
    Ok(hero.clone())
}

async fn arrive(socket: &mut Socket, seq: u64, intent: Intent) -> TestResult<Frame> {
    tokio::time::pause();
    socket.send(world_message(seq, intent)?).await?;
    for _ in 0..1200 {
        let reply = combat::read(socket).await?;
        match &reply {
            Frame::Snapshot {
                players, last_seq, ..
            } if *last_seq == seq && !players[0].moving => {
                tokio::time::resume();
                return Ok(reply);
            }
            Frame::Snapshot { .. } => (),
            _ => return Err(format!("unexpected response {reply:?}").into()),
        }
    }
    Err("did not arrive".into())
}

async fn walk(socket: &mut Socket, seq: u64, point: kernel::WorldPos) -> TestResult {
    let (x_mm, z_mm) = (point.x_mm, point.z_mm);
    let Frame::Snapshot { players, .. } =
        arrive(socket, seq, Intent::MoveTo { x_mm, z_mm }).await?
    else {
        return Err("no steps".into());
    };
    assert_eq!(players[0].space, SpaceId::Dawnbreak);
    assert_eq!((players[0].pos.x_mm, players[0].pos.z_mm), (x_mm, z_mm));
    Ok(())
}

async fn gather(socket: &mut Socket) -> TestResult {
    for (seq, site) in [3, 5, 7].into_iter().zip(sim_core::DAWNBREAK_NODES) {
        let node = site.id;
        walk(socket, seq, site.pos).await?;
        let Frame::Snapshot {
            satchel,
            harvest_ready_mask,
            ..
        } = arrive(socket, seq + 1, Intent::HarvestNode(node)).await?
        else {
            return Err("no satchel".into());
        };
        let count = usize::from(node - 11);
        assert_eq!(satchel[..count], [1; 3][..count]);
        assert_eq!(harvest_ready_mask & (1 << node), 0);
    }
    Ok(())
}

async fn practice(socket: &mut Socket, dir: &TestDir) -> TestResult {
    walk(socket, 9, sim_core::HOLLOW_ECHO.pos).await?;
    let hit = Intent::CombatCast {
        spell_slot: 0,
        gx: 9,
        gz: 6,
    };
    for (seq, action) in [
        (10, Intent::ChallengeMob(6)),
        (11, Intent::CombatReady),
        (12, Intent::CombatMove { gx: 5, gz: 6 }),
        (13, hit.clone()),
        (14, hit),
    ] {
        let Frame::BattleUpdate(Some(frame)) = combat::action(socket, seq, action).await? else {
            return Err("missing battle".into());
        };
        assert_eq!(frame.units.len(), 2);
        assert_eq!(frame.units[1].kind, Some(sim_core::MobKind::HollowEcho));
    }
    dir.fail_inserts("character_milestones")?;
    assert!(
        matches!(combat::action(socket,15,Intent::CombatEndTurn).await?,Frame::Rejected{reason,..} if reason=="accounts_unavailable")
    );
    dir.restore_writes()?;
    let Frame::BattleUpdate(Some(frame)) =
        combat::action(socket, 16, Intent::CombatEndTurn).await?
    else {
        return Err("missing victory".into());
    };
    assert_eq!(frame.phase, proto::BattlePhase::Finished);
    let reward = frame.outcome.ok_or("no receipt")?;
    assert_eq!(reward.progression.seals, [0; 3]);
    assert_eq!((reward.xp_gained, reward.kamas_gained), (0, 0));
    Ok(())
}

async fn descent(socket: &mut Socket, dir: &TestDir) -> TestResult {
    walk(socket, 18, isle::JETTY).await?;
    let board = Intent::TravelDawnbreak { to_mainland: true };
    dir.fail_inserts("character_milestones")?;
    assert!(
        matches!(combat::action(socket,19,board.clone()).await?,Frame::Rejected{reason,..} if reason=="accounts_unavailable")
    );
    dir.restore_writes()?;
    let Frame::Snapshot {
        players,
        satchel,
        mobs,
        ..
    } = arrive(socket, 20, board).await?
    else {
        return Err("no landing".into());
    };
    assert_eq!(players[0].space, SpaceId::Exterior);
    assert_eq!(players[0].pos, sim_core::SPAWN_POS);
    assert_eq!(satchel, [0; 3]);
    assert_eq!(mobs.len(), sim_core::ROAMING_MOBS.len());
    Ok(())
}

#[tokio::test]
async fn guided_journey_commits_each_step_once_then_allows_return() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let owner = guest.authorization()?;
    let (mut socket, listener) = bound_socket(app.clone(), &guest).await?;
    enter(&mut socket, SpaceId::Dawnbreak).await?;
    assert!(
        matches!(combat::action(&mut socket,2,Intent::TravelDawnbreak{to_mainland:true}).await?,Frame::Rejected{reason,..} if reason=="travel_too_far")
    );
    settled(&app, &owner, "Q0.1", 10, 0).await?;
    gather(&mut socket).await?;
    let gathered = settled(&app, &owner, "Q0.2", 30, 0).await?;
    assert_eq!(gathered["milestones"]["dawnbreak_sample_mask"], 7);
    request(&app, COMPLETE, &owner, &claim("Q0.3"), 409).await?;
    practice(&mut socket, &dir).await?;
    let victory = settled(&app, &owner, "Q0.3", 75, 25).await?;
    assert!(victory["milestones"]["dawnbreak_drop_choice"].is_number());
    walk(&mut socket, 17, isle::FIXTURES[0].pos).await?;
    dir.fail_inserts("character_charms")?;
    request(&app, COMPLETE, &owner, &claim("Q0.4"), 503).await?;
    dir.restore_writes()?;
    let unchanged = request(&app, SESSION, &owner, &Value::Null, 200).await?;
    assert_eq!(unchanged.body["characters"][0], victory);
    let forge = settled(&app, &owner, "Q0.4", 0, 5).await?;
    assert_eq!(forge["level"], 2);
    assert_eq!(forge["stats"]["unspent_points"], 5);
    assert_eq!(forge["unlocked_charms"], json!(["initiate_charm"]));
    for item in crate::quests::SAMPLES {
        assert!(forge["inventory"].get(item).is_none());
    }
    request(&app, COMPLETE, &owner, &claim("Q0.5"), 409).await?;
    descent(&mut socket, &dir).await?;
    let final_hero = settled(&app, &owner, "Q0.5", 0, 5).await?;
    socket.close(None).await?;
    listener.abort();
    drop(app);
    let restarted = dir.app()?;
    let loaded = request(&restarted, COMPLETE, &owner, &claim("Q0.3"), 200).await?;
    assert_eq!(loaded.body["newly_completed"], false);
    assert_eq!(loaded.body["character"], final_hero);
    let (mut socket, listener) = bound_socket(restarted, &guest).await?;
    enter(&mut socket, SpaceId::Exterior).await?;
    let travel = Intent::TravelDawnbreak { to_mainland: false };
    let Frame::Snapshot {
        players,
        mobs,
        harvest_ready_mask,
        ..
    } = arrive(&mut socket, 2, travel).await?
    else {
        return Err("no return".into());
    };
    assert_eq!(players[0].space, SpaceId::Dawnbreak);
    assert_eq!(players[0].pos, isle::JETTY);
    assert_eq!(mobs.len(), 11);
    assert_eq!(mobs[0], sim_core::HOLLOW_ECHO);
    assert_eq!(harvest_ready_mask, (1_u64 << 44) - (1 << 15));
    socket.close(None).await?;
    listener.abort();
    Ok(())
}

mod sanctuary;
mod workshop;

mod victory;
