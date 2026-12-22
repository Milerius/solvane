//! Live actor, postcard frames, real HTTP claims and one SQLite writer.
//! Place the avatar at each landmark to avoid coupling the test to path timing.
use super::*;
mod audit;
mod retry;
mod walk;
use crate::auth_http::tests::{app_with_db, request};
use kernel::WorldPos;
use serde_json::{Value, json};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const COMPLETE: &str = "POST /api/quests/complete";
const HERO: CharId = CharId(1);
const OWNER: AccountId = AccountId(1);

struct Journey {
    room: FreeWorldActor,
    reader: Reader,
    app: axum::Router,
    headers: String,
    steps: Value,
}

impl Journey {
    async fn start() -> Result<Self> {
        let db = server_db::DbReactor::in_memory()?;
        let app = app_with_db(db.clone());
        let headers = request(&app, "POST /api/auth/guest", "", &Value::Null, 200)
            .await?
            .authorization()?;
        db.story_action(OWNER, HERO, |h| {
            h.milestones.insert("quest_done:Q0.5".into(), 1);
            h.milestones.insert(quests::BOARD.into(), 1);
            h.appearance.class = ClassId::RIFTWEAVER;
            h.award_quest_reward(100, 5)
        })
        .await?;
        let steps = request(&app, "GET /api/quests", "", &Value::Null, 200)
            .await?
            .body["story_steps"]
            .clone();
        let mut room = FreeWorldActor::new(Accounts::new(db));
        let reader = connect(&mut room).await;
        Ok(Self {
            room,
            reader,
            app,
            headers,
            steps,
        })
    }

    fn place(&mut self, pos: WorldPos, space: SpaceId) {
        let world = &mut self.room.world;
        let (_, mut pose, mut zone) = world
            .query::<(
                &ActorIdentity,
                &mut WorldTransform,
                &mut sim_core::SpaceMembership,
            )>()
            .iter_mut(world)
            .find(|(player, _, _)| player.char_id == HERO)
            .unwrap();
        pose.pos = pos;
        zone.space = space;
    }

    async fn step(&mut self, code: u8) -> Result {
        let step = &self.steps[usize::from(code - 1)];
        let space = if step["space_id"] == 0 {
            SpaceId::Exterior
        } else {
            SpaceId::ShrineInterior
        };
        let x_mm = serde_json::from_value(step["x_mm"].clone())?;
        let z_mm = serde_json::from_value(step["z_mm"].clone())?;
        self.place(
            WorldPos {
                x_mm,
                z_mm,
                y_mm: sim_core::FreeWorldMap::sample_height_mm(space, x_mm, z_mm),
            },
            space,
        );
        send(&mut self.room, 1, Intent::StoryStep(code)).await;
        assert!(self.reader.try_recv().is_err(), "rejected step {code}");
        Ok(())
    }

    async fn claim(&self, quest: &str, expected: u16) -> Result<Value> {
        let body = json!({"quest_id":quest,"char_id":1,"answer":"lift"});
        Ok(request(&self.app, COMPLETE, &self.headers, &body, expected)
            .await?
            .body)
    }

    async fn win(&mut self, mob: u8) -> Result {
        self.clear(mob, 0).await
    }

    async fn clear(&mut self, mob: u8, tier: u8) -> Result {
        let intent = if mob == sim_core::BELFRY_DUNGEON {
            self.place(sim_core::WAYSTONES[0].1, SpaceId::Exterior);
            Intent::Descend { mob, tier }
        } else if mob == sim_core::SILENT_CRYPT {
            self.place(sim_core::dawnbreak_map::CRYPT_GATE, SpaceId::Dawnbreak);
            Intent::Descend { mob, tier }
        } else {
            let pos = self.room.world.resource::<CombatRoom>().mobs()[usize::from(mob)].pos;
            self.place(pos, SpaceId::Exterior);
            Intent::ChallengeMob(mob)
        };
        send(&mut self.room, 1, intent).await;
        let mut rooms = Vec::new();
        let mut phases = Vec::new();
        for _ in 0..320 {
            let frame = match self.reader.try_recv()? {
                Reply::BattleUpdate(Some(frame)) => frame,
                Reply::Dungeon(Some(view)) => {
                    if view.chest.is_some() {
                        assert_eq!(rooms, [1, 2, 3]);
                        if mob == sim_core::BELFRY_DUNGEON {
                            assert_eq!(phases, [0, 1, 2, 3]);
                        }
                        return self.ceremony(view).await;
                    }
                    if view.flags & 4 != 0 {
                        self.walk(&view, view.door.cell).await?;
                    } else {
                        self.engage(view).await?;
                    }
                    continue;
                }
                other => panic!("unexpected {other:?}"),
            };
            assert_eq!(frame.resonance_tier, tier);
            if phases.last() != Some(&frame.boss_phase) {
                phases.push(frame.boss_phase);
            }
            let next = match frame.phase {
                proto::BattlePhase::Placement => {
                    if rooms.last() != Some(&frame.dungeon_room) {
                        rooms.push(frame.dungeon_room);
                    }
                    Intent::CombatReady
                }
                proto::BattlePhase::Active => walk::turn(&frame)?,
                proto::BattlePhase::Finished => {
                    assert!(
                        frame.victory,
                        "mob {mob} room {} turn {}",
                        frame.dungeon_room, frame.turn
                    );
                    if matches!(mob, sim_core::BELFRY_DUNGEON | sim_core::SILENT_CRYPT) {
                        assert_eq!(rooms, [1, 2, 3]);
                        assert!(frame.outcome.is_none());
                    }
                    if mob == sim_core::BELFRY_DUNGEON {
                        assert_eq!(phases, [0, 1, 2, 3]);
                    }
                    return Ok(());
                }
            };
            send(&mut self.room, 1, next).await;
        }
        Err("fight did not finish".into())
    }

    async fn voyage(&mut self) {
        self.place(sim_core::SKIFF_AETHELWOOD_DOCK, SpaceId::Exterior);
        self.room.world.resource_mut::<SkiffState>().phase = kernel::SkiffPhase::DockedAethelwood;
        send(&mut self.room, 1, Intent::ToggleSkiff).await;
        self.room.world.resource_mut::<SkiffState>().phase = kernel::SkiffPhase::DockedSolmere;
        send(&mut self.room, 1, Intent::ToggleSkiff).await;
        assert!(self.reader.try_recv().is_err());
    }
}

async fn connect(room: &mut FreeWorldActor) -> Reader {
    let (out, mut reader) = crate::delivery::channel(64);
    room.connect(1, out, Some(OWNER));
    send(
        room,
        1,
        Intent::Join {
            name: "Mage".into(),
            class: ClassId::RIFTWEAVER,
            appearance: kernel::dye_catalog::default_appearance(ClassId::RIFTWEAVER).to_bytes(),
            equipment: None,
            locale: Locale::En,
        },
    )
    .await;
    assert!(matches!(reader.try_recv(), Ok(Reply::Welcome { .. })));
    reader
}

#[tokio::test(start_paused = true)]
async fn mainland_to_third_knock_and_personal_replay_unlock() -> Result {
    let mut j = Journey::start().await?;
    j.claim("Q1.1", 409).await?;
    for code in 1..=2 {
        j.step(code).await?;
    }
    j.claim("Q1.1", 200).await?;
    j.win(1).await?;
    j.step(3).await?;
    j.claim("Q1.2", 200).await?;
    for code in 4..=5 {
        j.step(code).await?;
    }
    j.claim("Q1.3", 200).await?;
    j.voyage().await;
    j.step(6).await?;
    j.claim("Q2.1", 200).await?;
    j.step(7).await?;
    j.win(3).await?;
    for code in 8..=10 {
        j.step(code).await?;
    }
    j.claim("Q2.2", 200).await?;
    for code in 11..=14 {
        j.step(code).await?;
    }
    j.claim("Q2.3", 200).await?;
    j.step(15).await?;
    j.win(4).await?;
    j.step(16).await?;
    j.claim("Q2.4", 200).await?;
    j.claim("Q3.1", 409).await?;
    j.win(sim_core::BELFRY_DUNGEON).await?;
    let before = j.room.accounts.db.character_sheet(OWNER, HERO).await?;
    assert_eq!(before.milestones["belfry_cleared"], 1);
    assert_eq!(before.milestones["battle_wins"], 3);
    assert_eq!(before.seals, [1, 1, 1]);
    let first = j.claim("Q3.1", 200).await?;
    let hero = &first["character"];
    assert_eq!(hero["level"], 10);
    assert_eq!(hero["kamas"], before.kamas + 40);
    assert_eq!(hero["title"], "Hand Under the Bell");
    assert_eq!(hero["inventory"]["token_boss_relic"], 1);
    assert_eq!(hero["milestones"]["belfry_reply"], 2);
    assert_eq!(j.claim("Q3.1", 200).await?["character"], *hero);
    let status = request(
        &j.app,
        "GET /api/dungeons?character_id=1",
        &j.headers,
        &Value::Null,
        200,
    )
    .await?
    .body;
    assert_eq!(
        status["tiers"],
        json!([
            {"tier":1,"name":"Resonant","enemy_percent":120,"reward_percent":100},
            {"tier":2,"name":"Harmonic","enemy_percent":145,"reward_percent":125},
            {"tier":3,"name":"Ascendant","enemy_percent":175,"reward_percent":150}
        ])
    );
    assert_eq!(status["dungeons"][1]["max_tier"], 1);
    assert_eq!(status["dungeons"][1]["keys"], 0);
    assert_eq!(
        status["last_chest"]["items"].as_array().map(Vec::len),
        Some(1)
    );
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn paid_run_persists_the_exact_turn_and_rejects_empty_or_repeated_drinks() -> Result {
    let mut j = Journey::start().await?;
    let db = j.room.accounts.db.clone();
    db.story_action(OWNER, HERO, |h| {
        for key in [
            "quest_done:Q1.3",
            "quest_done:Q2.2",
            "quest_done:Q2.4",
            "belfry_cleared",
            "quest_done:Q3.1",
        ] {
            h.milestones.insert(key.into(), 1);
        }
        h.inventory.insert("key_bell_belfry".into(), 2);
        h.inventory.insert("tonic_sundew".into(), 2);
        h.level = 9;
        Ok(())
    })
    .await?;
    let descent = Intent::Descend {
        mob: sim_core::BELFRY_DUNGEON,
        tier: 1,
    };
    send(&mut j.room, 1, descent.clone()).await;
    assert!(matches!(j.reader.try_recv()?, Reply::Rejected { .. }));
    j.place(sim_core::WAYSTONES[0].1, SpaceId::Exterior);
    send(&mut j.room, 1, descent).await;
    assert_eq!(update(&mut j.reader).resonance_tier, 1);
    assert_eq!(
        db.character_sheet(OWNER, HERO).await?.inventory["key_bell_belfry"],
        2
    );
    send(&mut j.room, 1, Intent::CombatReady).await;
    let Reply::Dungeon(Some(v)) = j.reader.try_recv()? else {
        return Err("no walk".into());
    };
    j.engage(v).await?;
    assert_eq!(update(&mut j.reader).units[1].hp, 86);
    send(&mut j.room, 1, Intent::CombatReady).await;
    assert_eq!(update(&mut j.reader).units[1].hp, 86);
    send(&mut j.room, 1, Intent::UseTonic(1)).await;
    assert!(matches!(j.reader.try_recv()?, Reply::Rejected { .. }));
    send(&mut j.room, 1, Intent::CombatEndTurn).await;
    let before = update(&mut j.reader);
    let board = db.active_dungeon(OWNER, HERO).await?;
    send(&mut j.room, 1, Intent::UseTonic(16)).await;
    assert!(matches!(j.reader.try_recv()?,Reply::Rejected{reason,..} if reason=="item_not_owned"));
    assert_eq!(board, db.active_dungeon(OWNER, HERO).await?);
    send(&mut j.room, 1, Intent::UseTonic(1)).await;
    let used = update(&mut j.reader);
    assert_eq!(used.tonic_mask, 1);
    assert_eq!(
        used.units[0].hp,
        (before.units[0].hp + 36).min(before.units[0].max_hp)
    );
    assert_eq!(used.units[0].ap + 2, before.units[0].ap);
    j.room = FreeWorldActor::new(Accounts::new(db.clone()));
    j.reader = connect(&mut j.room).await;
    let battle = j
        .room
        .world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("lost seat")?;
    assert_eq!(BattleSnapshot::for_viewer(battle, HERO), used);
    send(&mut j.room, 1, Intent::UseTonic(1)).await;
    assert!(matches!(j.reader.try_recv()?, Reply::Rejected { .. }));
    send(&mut j.room, 1, Intent::CombatRetreat).await;
    assert_eq!(j.reader.try_recv()?, Reply::BattleUpdate(None));
    let after = db.character_sheet(OWNER, HERO).await?;
    assert_eq!(after.inventory["key_bell_belfry"], 1);
    assert_eq!(after.inventory["tonic_sundew"], 1);
    assert!(db.active_dungeon(OWNER, HERO).await?.is_none());
    assert!(db.last_chest(OWNER, HERO).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn metadata_and_station_bindings_match_exported_geometry() -> Result {
    use sim_core::{FreeWorldMap as Map, workshop_in_reach};
    let mut j = Journey::start().await?;
    let data = request(&j.app, "GET /api/zone-meta/belfry", "", &Value::Null, 200)
        .await?
        .body;
    let chambers = &data["chambers"];
    assert_eq!(chambers[0]["los_cells"], json!([[2, 3], [6, 3]]));
    assert_eq!(chambers[1]["los_cells"], json!([[4, 4]]));
    assert_eq!(chambers[2]["los_cells"], json!([[2, 4], [6, 4]]));
    assert_eq!(
        chambers[2]["bell_pillars"],
        json!([[2, 4], [6, 4], [4, -1], [4, 9]])
    );
    let ext = SpaceId::Exterior;
    let start = Map::world_to_cell(ext, sim_core::SPAWN_POS.x_mm, sim_core::SPAWN_POS.z_mm)
        .ok_or("spawn")?;
    for (id, s) in (7..=9).zip(sim_core::zone_registry::MAINLAND_STATIONS) {
        let goal = Map::world_to_cell(ext, s.pos.x_mm, s.pos.z_mm).ok_or("station")?;
        assert_eq!(Map::find_path(ext, start, goal).last(), Some(&goal));
        j.place(s.pos, ext);
        assert_eq!(workshop_in_reach(&mut j.room.world, HERO, id)?, s.key);
        assert!(workshop_in_reach(&mut j.room.world, HERO, id - 7).is_err());
        j.place(
            WorldPos {
                x_mm: s.pos.x_mm + 1501,
                ..s.pos
            },
            ext,
        );
        assert!(workshop_in_reach(&mut j.room.world, HERO, id).is_err());
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn real_crypt_first_clear_and_resonant_chest_at_the_gate() -> Result {
    let mut j = Journey::start().await?;
    let db = j.room.accounts.db.clone();
    db.story_action(OWNER, HERO, |h| {
        h.level = 10;
        h.inventory.insert("key_silent_crypt".into(), 1);
        Ok(())
    })
    .await?;
    j.win(sim_core::SILENT_CRYPT).await?;
    let first = db.character_sheet(OWNER, HERO).await?;
    assert_eq!(first.inventory["key_silent_crypt"], 1);
    assert_eq!(first.milestones["dawnbreak_crypt_clear"], 1);
    j.clear(sim_core::SILENT_CRYPT, 1).await?;
    let paid = db.character_sheet(OWNER, HERO).await?;
    let chest = db.last_chest(OWNER, HERO).await?.ok_or("no chest")?;
    assert!(matches!(chest.xp, 120 | 150));
    assert_eq!(chest.sunmarks, 0);
    assert_eq!(chest.items[0], ("mat_ley_herb".into(), 2));
    assert!(server_db::rare_pool(true).contains(&chest.items[2].0.as_str()));
    assert!(!paid.inventory.contains_key("key_silent_crypt"));
    assert_eq!(paid.inventory["token_boss_relic"], 1);
    assert_eq!(paid.milestones["dawnbreak_crypt_tier"], 1);
    Ok(())
}
