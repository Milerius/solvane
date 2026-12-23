use super::*;
use crate::{FreeWorldMap as Map, SPAWN_POS};
use SpaceId::{Exterior, ShrineInterior};

const A: CharId = CharId(1);
const B: CharId = CharId(2);
const SITE: HarvestNodeSpec = HARVEST_NODES[0];

/// Sites per material. The first twelve are shared evenly, an annex adds more.
fn yields() -> [u16; 3] {
    let mut counts = [0; 3];
    for site in HARVEST_NODES {
        counts[site.kind as usize] += 1;
    }
    counts
}

#[test]
fn sites_are_grounded_walkable_and_reachable() -> Result<(), &'static str> {
    let start = Map::world_to_cell(Exterior, SPAWN_POS.x_mm, SPAWN_POS.z_mm).ok_or("spawn")?;
    for (index, site) in HARVEST_NODES.iter().enumerate() {
        let id = if index < 12 { index } else { index + 32 };
        assert_eq!(usize::from(site.id), id);
        assert!(
            !HARVEST_NODES[..index]
                .iter()
                .any(|other| other.pos == site.pos)
        );
        let WorldPos { x_mm, y_mm, z_mm } = site.pos;
        assert_eq!(Map::region_at_mm(x_mm, z_mm), site.region);
        assert!(Map::surface_at_mm(Exterior, x_mm, z_mm).is_walkable());
        assert_eq!(Map::sample_height_mm(Exterior, x_mm, z_mm), y_mm);
        let goal = Map::nearest_walkable_cell(Exterior, x_mm, z_mm).ok_or("site")?;
        let (x, z) = Map::cell_center_mm(Exterior, goal.0, goal.1);
        let offset = i64::from(x - x_mm).pow(2) + i64::from(z - z_mm).pow(2);
        assert!(offset <= 1500_i64.pow(2));
        assert_eq!(Map::find_path(Exterior, start, goal).last(), Some(&goal));
    }
    assert!(yields().iter().all(|&count| count >= 4));
    Ok(())
}

#[test]
fn exterior_reach_is_inclusive_and_rejections_are_atomic() -> Result<(), &'static str> {
    let mut ledger = HarvestLedger::default();
    let pos = SITE.pos;
    let edge = WorldPos {
        x_mm: pos.x_mm + 2400,
        ..pos
    };
    for far in [
        WorldPos {
            x_mm: edge.x_mm + 1,
            ..pos
        },
        WorldPos {
            z_mm: pos.z_mm + 1,
            ..edge
        },
        WorldPos {
            x_mm: i32::MAX,
            ..pos
        },
    ] {
        assert_eq!(
            ledger.try_harvest(A, far, Exterior, SITE.id, 0),
            Err("harvest_too_far")
        );
    }
    assert_eq!(
        ledger.try_harvest(A, pos, ShrineInterior, SITE.id, 0),
        Err("harvest_exterior_only")
    );
    assert_eq!(
        ledger.try_harvest(A, pos, Exterior, 255, 0),
        Err("harvest_unknown_node")
    );
    assert_eq!(ledger, HarvestLedger::default());
    let award = ledger.try_harvest(A, edge, Exterior, SITE.id, 0)?;
    assert_eq!(award.kind, HarvestKind::LeyHerb);
    assert_eq!(award.satchel, [1, 0, 0]);
    Ok(())
}

#[test]
fn respawns_are_personal_and_node_specific() -> Result<(), &'static str> {
    let mut ledger = HarvestLedger::default();
    ledger.try_harvest(A, SITE.pos, Exterior, SITE.id, 7)?;
    assert_eq!(ledger.cooldown_remaining_ticks(A, SITE.id, 7), 300);
    ledger.try_harvest(B, SITE.pos, Exterior, SITE.id, 8)?;
    for node in &HARVEST_NODES[1..] {
        ledger.try_harvest(A, node.pos, Exterior, node.id, 8)?;
    }
    assert_eq!(ledger.cooldown_remaining_ticks(A, SITE.id, 306), 1);
    assert_eq!(
        ledger.try_harvest(A, SITE.pos, Exterior, SITE.id, 306),
        Err("harvest_cooldown")
    );
    assert_eq!(ledger.cooldown_remaining_ticks(A, SITE.id, 307), 0);
    ledger.try_harvest(A, SITE.pos, Exterior, SITE.id, 307)?;
    let mut satchel = yields();
    satchel[SITE.kind as usize] += 1;
    assert_eq!(ledger.satchel(A), satchel);
    assert_eq!(ledger.satchel(B), [1, 0, 0]);
    Ok(())
}

#[test]
fn island_samples_are_personal_space_bound_and_permanent() -> Result<(), &'static str> {
    let mut ledger = HarvestLedger::default();
    let isle = SpaceId::Dawnbreak;
    assert_eq!(ledger.ready_mask_in(A, 0, ShrineInterior), 0);
    assert!(ledger.try_harvest(A, SITE.pos, isle, SITE.id, 0).is_err());
    for site in &DAWNBREAK_NODES[..3] {
        for other in [Exterior, ShrineInterior] {
            assert!(ledger.try_harvest(A, site.pos, other, site.id, 0).is_err());
        }
        let edge = WorldPos {
            x_mm: site.pos.x_mm + 1500,
            ..site.pos
        };
        let far = WorldPos {
            x_mm: edge.x_mm + 1,
            ..edge
        };
        assert_eq!(
            ledger.try_harvest(A, far, isle, site.id, 1),
            Err("harvest_too_far")
        );
        ledger.try_harvest(A, edge, isle, site.id, 1)?;
        assert_eq!(
            ledger.try_harvest(A, site.pos, isle, site.id, 1 + HARVEST_COOLDOWN_TICKS),
            Err("harvest_cooldown")
        );
        ledger.try_harvest(B, site.pos, isle, site.id, 1)?;
    }
    assert_eq!(ledger.satchel(A), [1; 3]);
    assert_eq!(ledger.satchel(B), [1; 3]);
    assert_eq!(
        ledger.ready_mask_in(A, u64::MAX, isle),
        (1_u64 << 44) - (1 << 15)
    );
    let mainland = HARVEST_NODES.iter().fold(0, |mask, n| mask | 1 << n.id);
    assert_eq!(ledger.ready_mask_in(A, u64::MAX, Exterior), mainland);
    Ok(())
}

#[test]
fn full_counter_never_wraps_or_consumes_a_respawn() {
    let mut ledger = HarvestLedger::default();
    ledger.satchels.insert(A, [u16::MAX, 0, 0]);
    assert_eq!(
        ledger.try_harvest(A, SITE.pos, Exterior, SITE.id, 3),
        Err("satchel_full")
    );
    assert_eq!(ledger.satchel(A), [u16::MAX, 0, 0]);
    assert_eq!(ledger.cooldown_remaining_ticks(A, SITE.id, 3), 0);
}

#[test]
fn shared_phrase_limit_replacement_and_expiry() -> Result<(), &'static str> {
    let mut ledger = EmoteLedger::default();
    let b = ledger.trigger_emote(B, EmoteKind::ClassGreeting, 1)?;
    let a = ledger.trigger_emote(A, EmoteKind::Wave, 1)?;
    assert_eq!(
        ledger.trigger_emote(A, EmoteKind::Bow, 20),
        Err("emote_cooldown")
    );
    assert_eq!(ledger.active_emotes(20), [a, b]);
    let next = ledger.trigger_emote(A, EmoteKind::OverHere, 21)?;
    assert_eq!(ledger.active_emotes(50), [next, b]);
    assert_eq!(ledger.active_emotes(51), [next]);
    assert_eq!(ledger.active_emotes(70), [next]);
    assert_eq!(ledger.active_emotes(71), []);
    Ok(())
}

#[test]
fn identical_inputs_replay_identically() -> Result<(), &'static str> {
    fn replay() -> Result<(HarvestLedger, EmoteLedger), &'static str> {
        let mut harvests = HarvestLedger::default();
        let mut phrases = EmoteLedger::default();
        for tick in [0, 300, 600, u64::MAX] {
            for player in [B, A] {
                harvests.try_harvest(player, SITE.pos, Exterior, SITE.id, tick)?;
                phrases.trigger_emote(player, EmoteKind::Bow, tick)?;
                assert!(
                    harvests
                        .try_harvest(player, SITE.pos, Exterior, SITE.id, tick)
                        .is_err()
                );
                assert!(
                    phrases
                        .trigger_emote(player, EmoteKind::Wave, tick)
                        .is_err()
                );
            }
        }
        Ok((harvests, phrases))
    }
    assert_eq!(replay()?, replay()?);
    Ok(())
}

#[test]
fn shared_plots_resolve_contention_and_recover_on_the_exact_tick() -> Result<(), &'static str> {
    let mut ledger = HarvestLedger::default();
    let space = crate::zone_registry::starting_zone(true).space;
    for (i, delay) in [(3, 1800), (5, 1800), (10, 1800), (16, 1200), (31, 1200)] {
        let site = DAWNBREAK_NODES[i];
        ledger.try_harvest(A, site.pos, space, site.id, 7)?;
        let prior = ledger.clone();
        assert_eq!(
            ledger.try_harvest(B, site.pos, space, site.id, 7),
            Err("harvest_cooldown")
        );
        assert_eq!(ledger, prior);
        assert_eq!(
            ledger.ready_mask_in(B, 6 + delay, space) & (1 << site.id),
            0
        );
        assert_ne!(
            ledger.ready_mask_in(B, 7 + delay, space) & (1 << site.id),
            0
        );
        ledger.try_harvest(B, site.pos, space, site.id, 7 + delay)?;
    }
    assert_eq!(ledger.ready_mask_in(B, 7, space) & 0x7000, 0x7000);
    let mainland = HARVEST_NODES.iter().fold(0, |mask, n| mask | 1 << n.id);
    assert_eq!(ledger.ready_mask(B, 7), mainland);
    Ok(())
}
