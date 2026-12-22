//! Every quest prop on the exported grid. A stand that nobody can reach or
//! a prerequisite that nothing names must fail here before a player finds it.
use super::*;
use crate::quests::steps::STEPS;
use sim_core::{FreeWorldMap as Map, dawnbreak_map as isle};

type Cell = (u16, u16);
// Where a walking hero enters each space, and the front of the Map Table
// that navigation.js walks to.
const TABLE_FRONT: (i32, i32) = (250, 1750);

fn entrance(space: SpaceId) -> WorldPos {
    match space {
        SpaceId::Exterior => sim_core::SPAWN_POS,
        SpaceId::ShrineInterior => sim_core::SHRINE_SPAWN_POS,
        _ => sim_core::zone_descriptor(space).default_spawn,
    }
}

fn center(space: SpaceId, (x, z): Cell) -> WorldPos {
    let (x_mm, z_mm) = Map::cell_center_mm(space, x, z);
    let y_mm = Map::sample_height_mm(space, x_mm, z_mm);
    WorldPos { x_mm, y_mm, z_mm }
}

fn cell(space: SpaceId, x: i32, z: i32) -> Result<Cell> {
    Map::world_to_cell(space, x, z).ok_or_else(|| "outside the grid".into())
}

/// Walkable ground around a stand, joined to the entrance by the real A*.
fn ground(space: SpaceId, (x, z): (i32, i32), ok: impl Fn(WorldPos) -> bool) -> Result<Vec<Cell>> {
    let spawn = entrance(space);
    let from = cell(space, spawn.x_mm, spawn.z_mm)?;
    let mut found = Vec::new();
    for dz in -8..=8 {
        for dx in -8..=8 {
            let Some(c) = Map::world_to_cell(space, x + dx * 500, z + dz * 500) else {
                continue;
            };
            let p = center(space, c);
            if Map::surface_at_mm(space, p.x_mm, p.z_mm).is_walkable()
                && ok(p)
                && (c == from || Map::find_path(space, from, c).last() == Some(&c))
            {
                found.push(c);
            }
        }
    }
    Ok(found)
}

fn spot(code: u8) -> Result<(SpaceId, (i32, i32))> {
    let row = &crate::quests::steps::catalog()[usize::from(code - 1)];
    let space = if row["space_id"] == 1 {
        SpaceId::ShrineInterior
    } else {
        SpaceId::Exterior
    };
    let at = |key: &str| serde_json::from_value(row[key].clone());
    Ok((space, (at("x_mm")?, at("z_mm")?)))
}

#[test]
fn every_story_step_has_reachable_ground_on_all_sides_the_grid_leaves_open() -> Result {
    for (code, step) in (1_u8..).zip(STEPS) {
        let (space, stand) = spot(code)?;
        // Without any grace, at moments when the guides stand elsewhere.
        let cells = ground(space, stand, |p| {
            [0, 97, 211, 400]
                .iter()
                .all(|&tick| step.within(space, p, tick, 0))
        })?;
        assert!(cells.len() >= 12, "{}: {} tiles", step.key, cells.len());
        // Walk There stops on ground that acts. A blocked center resolves
        // to an arbitrary side of its collider.
        let (x, z) = if space == SpaceId::ShrineInterior {
            TABLE_FRONT
        } else {
            stand
        };
        assert!(cells.contains(&cell(space, x, z)?), "{} target", step.key);
        if space == SpaceId::ShrineInterior {
            let sides: Vec<_> = cells.iter().map(|&c| center(space, c)).collect();
            assert!(sides.iter().any(|p| p.x_mm > 1900));
            assert!(sides.iter().any(|p| p.x_mm < -1900));
            assert!(sides.iter().any(|p| p.z_mm > 1200));
            assert!(sides.iter().any(|p| p.z_mm < -1200));
        }
    }
    Ok(())
}

#[test]
fn the_map_table_answers_from_every_tile_beside_its_collider() -> Result {
    let space = SpaceId::ShrineInterior;
    let table = &STEPS[1];
    let blocked = |c: Cell| {
        let p = center(space, c);
        !Map::surface_at_mm(space, p.x_mm, p.z_mm).is_walkable()
    };
    let beside = ground(space, (0, 0), |p| {
        let Some((x, z)) = Map::world_to_cell(space, p.x_mm, p.z_mm) else {
            return false;
        };
        p.x_mm.abs() < 3000
            && p.z_mm.abs() < 3000
            && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| {
                let next = (x.saturating_add_signed(dx), z.saturating_add_signed(dz));
                let q = center(space, next);
                blocked(next) && q.x_mm.abs() < 2300 && q.z_mm.abs() < 1700
            })
    })?;
    assert!(beside.len() >= 16, "{beside:?}");
    for c in beside {
        let p = center(space, c);
        assert!(table.within(space, p, 0, 0), "{p:?}");
    }
    Ok(())
}

#[test]
fn island_lessons_workshops_and_mainland_fieldwork_are_all_reachable() -> Result {
    let isle = SpaceId::Dawnbreak;
    for stand in isle::NPCS
        .iter()
        .chain(&isle::WORKSHOPS)
        .chain(&isle::FIXTURES)
        .chain(&isle::MONSTER_PATROL_ANCHORS)
        .chain(&isle::HARVEST_SITES)
    {
        let cells = ground(isle, (stand.pos.x_mm, stand.pos.z_mm), |p| {
            stand.contains(p)
        })?;
        assert!(!cells.is_empty(), "{}", stand.key);
    }
    let outside = SpaceId::Exterior;
    for node in &sim_core::HARVEST_NODES[..4] {
        let at = (node.pos.x_mm, node.pos.z_mm);
        let cells = ground(outside, at, |p| node.distance_in_reach(p).is_some())?;
        assert!(!cells.is_empty(), "herb {}", node.id);
    }
    // The patrols, the cove and the shrine door that later steps depend on.
    for (x, z) in [1, 3, 4]
        .map(|id: usize| sim_core::ROAMING_MOBS[id].start)
        .into_iter()
        .chain(
            [
                sim_core::SKIFF_AETHELWOOD_DOCK,
                sim_core::SHRINE_ENTRANCE_POS,
                sim_core::SPAWN_POS,
            ]
            .map(|p| (p.x_mm, p.z_mm)),
        )
    {
        let near = |p: WorldPos| (p.x_mm - x).pow(2) + (p.z_mm - z).pow(2) <= 1_500 * 1_500;
        assert!(!ground(outside, (x, z), near)?.is_empty(), "{x} {z}");
    }
    Ok(())
}

impl Journey {
    /// Act from the outermost tile a player can stand on.
    async fn edge(&mut self, code: u8) -> Result {
        let (space, stand) = spot(code)?;
        let step = &STEPS[usize::from(code - 1)];
        let cells = ground(space, stand, |p| step.within(space, p, 0, 0))?;
        let far = cells
            .into_iter()
            .map(|c| center(space, c))
            .max_by_key(|p| (p.x_mm - stand.0).pow(2) + (p.z_mm - stand.1).pow(2))
            .ok_or("no ground")?;
        self.place(far, space);
        send(&mut self.room, 1, Intent::StoryStep(code)).await;
        assert!(self.reader.try_recv().is_err(), "rejected {}", step.key);
        Ok(())
    }

    async fn herb(&mut self, node: usize) {
        self.place(sim_core::HARVEST_NODES[node].pos, SpaceId::Exterior);
        let id = sim_core::HARVEST_NODES[node].id;
        send(&mut self.room, 1, Intent::HarvestNode(id)).await;
        assert!(self.reader.try_recv().is_err(), "herb {node}");
    }

    async fn denied(&mut self, code: u8, reason: &str) -> Result {
        send(&mut self.room, 1, Intent::StoryStep(code)).await;
        assert!(
            matches!(self.reader.try_recv()?, Reply::Rejected { reason: why, .. } if why == reason),
            "step {code} should fail with {reason}"
        );
        Ok(())
    }
}

#[tokio::test(start_paused = true)]
async fn all_mainland_quests_settle_from_the_edge_of_reach_in_the_least_obvious_order() -> Result {
    let _clock = hold_clock_for_writer();
    let mut j = Journey::start().await?;
    // The table first, then its Keeper.
    j.edge(2).await?;
    j.claim("Q1.1", 409).await?;
    j.edge(1).await?;
    j.claim("Q1.1", 200).await?;

    j.claim("Q1.S1", 409).await?;
    j.edge(17).await?;
    for node in [3, 1, 2] {
        j.herb(node).await;
    }
    j.edge(19).await?;
    j.claim("Q1.S1", 200).await?;

    j.win(1).await?;
    j.edge(3).await?;
    j.claim("Q1.2", 200).await?;
    j.edge(20).await?;
    for bowl in [23, 21, 22] {
        j.edge(bowl).await?;
    }
    j.claim("Q1.S2", 200).await?;
    for code in [4, 5] {
        j.edge(code).await?;
    }
    j.claim("Q1.3", 200).await?;

    j.voyage().await;
    j.edge(6).await?;
    j.claim("Q2.1", 200).await?;
    j.edge(7).await?;
    j.win(3).await?;
    for code in 8..=10 {
        j.edge(code).await?;
    }
    j.claim("Q2.2", 200).await?;

    // Meeting the Archivist halfway neither needs nor cancels the crossing.
    j.edge(11).await?;
    j.edge(13).await?;
    j.edge(12).await?;
    j.edge(14).await?;
    j.claim("Q2.3", 200).await?;
    j.edge(15).await?;
    j.win(4).await?;
    j.edge(16).await?;
    j.claim("Q2.4", 200).await?;
    let hero = j.room.accounts.db.character_sheet(OWNER, HERO).await?;
    for step in STEPS.iter().filter(|s| s.key != "span_patch_round") {
        assert_eq!(hero.milestones.get(step.key), Some(&1), "{}", step.key);
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn an_interrupted_crossing_restarts_at_the_south_end() -> Result {
    let _clock = hold_clock_for_writer();
    let mut j = Journey::start().await?;
    let db = j.room.accounts.db.clone();
    db.story_action(OWNER, HERO, |h| {
        h.milestones.insert("quest_done:Q2.2".into(), 1);
        Ok(())
    })
    .await?;
    j.edge(11).await?;
    // A reconnect drops the session. Its durable half cannot finish alone.
    j.room.drain().await?;
    j.room = FreeWorldActor::new(Accounts::new(db));
    j.reader = connect(&mut j.room).await;
    let north = Map::sample_height_mm(SpaceId::Exterior, -1750, -14250);
    j.place(
        WorldPos {
            x_mm: -1750,
            y_mm: north,
            z_mm: -14250,
        },
        SpaceId::Exterior,
    );
    j.denied(12, "quest_objective").await?;
    j.edge(11).await?;
    j.edge(12).await
}

#[tokio::test(start_paused = true)]
async fn a_round_trip_on_the_skiff_counts_as_the_cove_voyage() -> Result {
    use kernel::SkiffPhase::{DockedAethelwood, DockedSolmere};
    let _clock = hold_clock_for_writer();
    let mut j = Journey::start().await?;
    let db = j.room.accounts.db.clone();
    db.story_action(OWNER, HERO, |h| {
        h.milestones.insert("quest_done:Q1.3".into(), 1);
        Ok(())
    })
    .await?;
    j.place(sim_core::SKIFF_SOLMERE_DOCK, SpaceId::Exterior);
    for cove in [false, true] {
        j.room.world.resource_mut::<SkiffState>().phase = DockedSolmere;
        send(&mut j.room, 1, Intent::ToggleSkiff).await;
        if cove {
            j.room.world.resource_mut::<SkiffState>().phase = DockedAethelwood;
            sim_core::step_free_world(&mut j.room.world, 0);
            j.room.world.resource_mut::<SkiffState>().phase = DockedAethelwood;
            j.room.note_voyages();
        }
        j.room.world.resource_mut::<SkiffState>().phase = DockedSolmere;
        send(&mut j.room, 1, Intent::ToggleSkiff).await;
        assert!(j.reader.try_recv().is_err());
        let hero = db.character_sheet(OWNER, HERO).await?;
        assert_eq!(hero.milestones.contains_key("tide_quay_arrived"), cove);
    }
    Ok(())
}

/// The Node audit walks this file. Regenerate it after a content change with
/// `WRITE_QUEST_CATALOG=1 cargo test -p server-zone the_node_audit`.
#[test]
fn the_node_audit_reads_the_catalog_that_the_server_sends() -> Result {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../client-web/test/quest_catalog.json"
    );
    let live = crate::quests::catalog();
    if std::env::var_os("WRITE_QUEST_CATALOG").is_some() {
        std::fs::write(path, serde_json::to_string(&live)? + "\n")?;
    }
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    assert_eq!(saved, live, "regenerate quest_catalog.json");
    Ok(())
}
