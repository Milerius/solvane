//! Deterministic adventurers. Only the controller differs from a human on foot.

use super::{
    Actor, EmoteKind, EmoteLedger, FreeWorldClock, FreeWorldMap as Map, Locomotion, WorldTransform,
};
use bevy_ecs::prelude::*;
use kernel::{CharId, ClassId, DyePalette, SpaceId::Exterior, WorldPos, dye_catalog};

/// First reserved live character ID.
pub const BOT_ID_START: u64 = 900_001;
/// Maximum number of adventurers in one continent.
pub const MAX_BOTS: usize = 60;

/// Reserved even while the swarm is empty.
pub fn is_bot_id(id: CharId) -> bool {
    (BOT_ID_START..BOT_ID_START + MAX_BOTS as u64).contains(&id.0)
}

const NAMES: [&str; MAX_BOTS] = [
    "Soren", "Nara", "Kael", "Vesper", "Milo", "Orin", "Tessa", "Caelum", "Elara", "Bram", "Fiora",
    "Dorian", "Sybil", "Rowan", "Lira", "Corvus", "Asha", "Fen", "Kestrel", "Lys", "Maren",
    "Talon", "Eira", "Galen", "Iona", "Rune", "Aster", "Lucan", "Zara", "Oriel", "Neris", "Cato",
    "Eden", "Ansel", "Tarin", "Selene", "Idris", "Nyra", "Caspian", "Lyra", "Orenna", "Sable",
    "Tor", "Calla", "Riven", "Tova", "Leif", "Amara", "Jorin", "Alba", "Isolde", "Perrin", "Briar",
    "Ivo", "Sorrel", "Zev", "Rhea", "Flint", "Thalia", "Arden",
];

// Hair, cloth and luminous trim. Pair each set with a range of skin tones.
const DYES: [[u8; 3]; 13] = [
    [1, 26, 52],
    [63, 34, 39],
    [9, 17, 30],
    [44, 48, 46],
    [6, 11, 54],
    [58, 24, 61],
    [31, 7, 56],
    [23, 41, 5],
    [40, 51, 53],
    [14, 33, 32],
    [24, 21, 29],
    [48, 9, 50],
    [11, 30, 48],
];
const GEAR: [[u8; 4]; 11] = [
    [0, 1, 1, 2],
    [2, 2, 2, 1],
    [1, 2, 3, 0],
    [1, 1, 0, 3],
    [3, 2, 0, 2],
    [3, 3, 0, 1],
    [0, 3, 1, 3],
    [2, 0, 2, 0],
    [0, 2, 0, 3],
    [1, 3, 3, 1],
    [0, 0, 0, 2],
];

type Cell = (u16, u16);

// Each location is a distinct cell center. The first 8/4/4 form the startup crowd.
#[rustfmt::skip]
const VALDORIA: [Cell; 30] = [
    // Sunburst, brook overlook, shrine, west and east bridgeheads.
    (18, 62), (25, 55), (38, 62), (29, 63), (20, 65), (35, 65), (22, 61), (19, 58),
    (40, 64), (17, 65), (24, 52), (33, 62), (18, 68), (21, 57), (27, 61), (16, 56),
    (36, 67), (20, 60), (43, 65), (23, 48), (15, 64), (31, 64), (23, 56), (37, 64),
    (48, 64), (24, 63), (25, 43), (19, 55), (36, 61), (50, 66),
];
#[rustfmt::skip]
const SOLMERE: [Cell; 15] = [
    // Abbey arches, ferry quay, waystone, eastern terrace and stone causeway.
    (71, 65), (68, 52), (81, 64), (62, 60), (67, 57), (60, 65), (86, 62), (65, 63),
    (76, 66), (66, 50), (63, 71), (58, 64), (69, 61), (84, 68), (54, 65),
];
#[rustfmt::skip]
const AETHELWOOD: [Cell; 15] = [
    // Watchtower terrace, spring, amber circle, glade, docks and living roots.
    (21, 12), (31, 20), (16, 24), (28, 11), (24, 30), (33, 14), (11, 19), (27, 21),
    (34, 25), (19, 27), (18, 16), (24, 35), (30, 9), (24, 24), (25, 38),
];

fn home(index: usize) -> (&'static [Cell], usize) {
    match index % 4 {
        1 => (&SOLMERE, index / 4),
        3 => (&AETHELWOOD, index / 4),
        _ => (&VALDORIA, index / 2),
    }
}

fn adventurer(index: usize) -> Actor {
    let class = ClassId::PLAYABLE[index % ClassId::PLAYABLE.len()];
    let mut look = dye_catalog::default_appearance(class);
    let [hair, primary, accent] = DYES[index % DYES.len()];
    let n = u8::try_from(index).unwrap_or_default();
    look.dyes = DyePalette {
        skin: (n * 3 + 5) % 32,
        hair,
        primary,
        accent,
    };
    look.body = (n / 3) % 2;
    look.hair = n % 8;
    look.face = (n / 6) % 6;
    let mut player = Actor::at_spawn(
        CharId(BOT_ID_START + u64::from(n)),
        NAMES[index].into(),
        look.to_bytes(),
        Some(GEAR[index % GEAR.len()]),
    );
    let (sites, slot) = home(index);
    let (x_mm, z_mm) = center(sites[slot]);
    player.pose.pos = WorldPos {
        x_mm,
        z_mm,
        y_mm: Map::sample_height_mm(Exterior, x_mm, z_mm),
    };
    player.zone.return_exterior_pos = player.pose.pos;
    player.pose.surface = Map::surface_at_mm(Exterior, x_mm, z_mm);
    player.travel().update_region();
    player.zone.attuned_mask = player.zone.region.bit();
    player
}

/// Slots remain stable when changing the size of the swarm.
#[derive(Resource, Default)]
pub struct BotSwarm {
    entities: Vec<Entity>,
}

/// Live crowd controls for the authoritative Bevy world.
pub trait FreeWorld {
    /// Add or retire adventurers without disturbing the remaining travelers.
    fn set_bot_count(&mut self, count: usize);
    /// Number of active simulated adventurers.
    fn bot_count(&self) -> usize;
}

impl FreeWorld for World {
    fn bot_count(&self) -> usize {
        self.resource::<BotSwarm>().entities.len()
    }

    fn set_bot_count(&mut self, count: usize) {
        let count = count.min(MAX_BOTS);
        let previous = self.bot_count();
        if count < previous {
            let removed = self.resource_mut::<BotSwarm>().entities.split_off(count);
            for entity in removed {
                self.despawn(entity);
            }
            // Do not resurrect a retired adventurer's phrase on a rapid rejoin.
            let now = self.resource::<FreeWorldClock>().tick;
            let mut ledger = self.resource_mut::<EmoteLedger>();
            let active = ledger.active_emotes(now);
            *ledger = EmoteLedger::default();
            for e in active {
                if !is_bot_id(e.char_id) || e.char_id.0 < BOT_ID_START + count as u64 {
                    let _ = ledger.trigger_emote(e.char_id, e.emote, e.started_tick);
                }
            }
        }
        for index in previous..count {
            let entity = self.spawn((adventurer(index), BotBrain::new(index))).id();
            self.resource_mut::<BotSwarm>().entities.push(entity);
        }
    }
}

#[derive(Component)]
pub(super) struct BotBrain {
    index: usize,
    leg: usize,
    // None while traveling. Some(0) departs on the next step.
    rest_ms: Option<u16>,
}

impl BotBrain {
    fn new(index: usize) -> Self {
        let delay = u16::try_from(index * 7 % 23).unwrap_or_default() * 100;
        Self {
            index,
            leg: 0,
            rest_ms: Some(delay),
        }
    }

    fn target(&self) -> Cell {
        let (sites, slot) = home(self.index);
        // Every seventh stop is an excursion across a regional bridge.
        if (self.leg + self.index).is_multiple_of(7) {
            let away: &[Cell] = if self.index % 2 == 1 {
                &VALDORIA[..8]
            } else if (self.leg + self.index).is_multiple_of(2) {
                &SOLMERE[..4]
            } else {
                &AETHELWOOD[..4]
            };
            return away[(self.leg + slot) % away.len()];
        }
        // Both strides are coprime to the number of sites in every region.
        let stride = if slot.is_multiple_of(2) { 7 } else { 11 };
        sites[(slot + self.leg * stride) % sites.len()]
    }

    // Already there, or cut off. Take the next home stop that has a route.
    // With none at all the traveler rests and tries again on a later leg.
    fn detour(
        &self,
        from: Cell,
        paths: &mut super::navigation::PathScratch,
        route: &mut Vec<Cell>,
    ) {
        let (sites, slot) = home(self.index);
        for step in 1..=4 {
            paths.find(
                Exterior,
                from,
                sites[(slot + self.leg + step) % sites.len()],
                route,
            );
            if !route.is_empty() {
                return;
            }
        }
    }

    pub(super) fn plan(
        &mut self,
        pose: &mut WorldTransform,
        gait: &mut Locomotion,
        paths: &mut super::navigation::PathScratch,
        dt_ms: u16,
    ) -> Option<EmoteKind> {
        if !gait.waypoints.is_empty() {
            return None;
        }
        let phase = self.leg + self.index;
        match self.rest_ms {
            None => {
                let seconds = 2 + u16::try_from(phase % 5).unwrap_or_default();
                self.rest_ms = Some((seconds * 1000).saturating_sub(dt_ms));
                return match (self.leg * 5 + self.index) % 19 {
                    0 => Some(EmoteKind::Wave),
                    7 => Some(EmoteKind::ClassGreeting),
                    _ => None,
                };
            }
            Some(0) => {
                let from = Map::world_to_cell(Exterior, pose.pos.x_mm, pose.pos.z_mm)?;
                // Repeat after whole cycles of 30 home stops, 7 trips and 4 away stops.
                self.leg = self.leg % 420 + 1;
                gait.set_run_mode(phase.is_multiple_of(3));
                paths.find(Exterior, from, self.target(), &mut gait.waypoints);
                if gait.waypoints.is_empty() {
                    self.detour(from, paths, &mut gait.waypoints);
                }
                self.rest_ms = None;
            }
            Some(ms) => {
                if ms > 1000 && ms.saturating_sub(dt_ms) <= 1000 {
                    let turn = if phase.is_multiple_of(2) { 780 } else { -780 };
                    pose.yaw_mrad = (pose.yaw_mrad + turn + 3142).rem_euclid(6284) - 3142;
                }
                self.rest_ms = Some(ms.saturating_sub(dt_ms));
            }
        }
        None
    }
}

fn center((x, z): Cell) -> (i32, i32) {
    Map::cell_center_mm(Exterior, x, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CombatRoom, add_free_player, challenge_mob, snapshot_free_world, spawn_valdoria_world,
        step_free_world,
    };
    use kernel::{RegionId, SurfaceKind};
    use std::collections::BTreeSet;

    #[test]
    fn resize_preserves_humans_and_existing_adventurers() {
        let mut world = spawn_valdoria_world();
        let human = add_free_player(&mut world, CharId(1), "Guest".into(), ClassId::BRIARHEX);
        assert_eq!(world.bot_count(), 0);
        world.set_bot_count(16);
        let first = snapshot_free_world(&mut world);
        assert_eq!(first.len(), 17);
        let counts = [RegionId::Valdoria, RegionId::Solmere, RegionId::Aethelwood]
            .map(|r| first[1..].iter().filter(|p| p.region == r).count());
        assert_eq!(counts, [8, 4, 4]);
        world.set_bot_count(60);
        let full = snapshot_free_world(&mut world);
        assert_eq!(&full[..17], first);
        assert_eq!(full.len(), 61);
        let mut names = BTreeSet::new();
        let mut locations = BTreeSet::new();
        let mut looks = BTreeSet::new();
        for (index, peer) in full[1..].iter().enumerate() {
            assert_eq!(peer.char_id, CharId(900_001 + index as u64));
            assert_eq!(peer.class, ClassId::PLAYABLE[index % 6]);
            assert!(names.insert(&peer.name));
            assert!(locations.insert((peer.pos.x_mm, peer.pos.z_mm)));
            assert!(looks.insert(peer.appearance));
            assert!(sim_math::is_valid_appearance_bytes(peer.appearance));
            assert!(sim_math::is_valid_equipment_bytes(peer.equipment));
            assert!(peer.surface.is_walkable(), "{index} {peer:?}");
        }
        world.set_bot_count(usize::MAX);
        assert_eq!(snapshot_free_world(&mut world), full);
        world.set_bot_count(0);
        assert_eq!(snapshot_free_world(&mut world), [human]);
        assert_eq!(world.bot_count(), 0);
    }

    #[test]
    fn every_stop_is_connected_to_the_plaza_in_both_directions() {
        let spawn = VALDORIA[0];
        for site in VALDORIA
            .into_iter()
            .skip(1)
            .chain(SOLMERE)
            .chain(AETHELWOOD)
        {
            for (a, b) in [(spawn, site), (site, spawn)] {
                let path = Map::find_path(Exterior, a, b);
                assert_eq!(path.last(), Some(&b), "{a:?} -> {b:?}");
                let mut prev = a;
                for next in path {
                    assert_eq!(prev.0.abs_diff(next.0).max(prev.1.abs_diff(next.1)), 1);
                    assert!(Map::can_slide(Exterior, center(prev), center(next)));
                    prev = next;
                }
            }
        }
    }

    #[test]
    fn a_bot_already_at_its_goal_takes_another_stop() {
        let mut paths = super::super::navigation::PathScratch::default();
        for index in 0..MAX_BOTS {
            for leg in 0..42 {
                let mut brain = BotBrain::new(index);
                brain.leg = leg + 1;
                let goal = brain.target();
                brain.leg = leg;
                brain.rest_ms = Some(0);
                let mut bot = adventurer(index);
                (bot.pose.pos.x_mm, bot.pose.pos.z_mm) = center(goal);
                brain.plan(&mut bot.pose, &mut bot.gait, &mut paths, 100);
                assert!(!bot.gait.waypoints.is_empty(), "{index} leg {leg}");
            }
        }
    }

    #[test]
    fn reducing_the_swarm_only_clears_departing_speakers() -> Result<(), &'static str> {
        let mut world = spawn_valdoria_world();
        world.set_bot_count(16);
        let human = add_free_player(&mut world, CharId(1), "Guest".into(), ClassId::BRIARHEX);
        let mut ledger = world.resource_mut::<EmoteLedger>();
        let guest = ledger.trigger_emote(human.char_id, EmoteKind::Bow, 0)?;
        let staying = ledger.trigger_emote(CharId(900_001), EmoteKind::Wave, 0)?;
        ledger.trigger_emote(CharId(900_016), EmoteKind::ClassGreeting, 0)?;
        world.set_bot_count(1);
        world.set_bot_count(16);
        let mut ledger = world.resource_mut::<EmoteLedger>();
        assert_eq!(ledger.active_emotes(1), [guest, staying]);
        assert_eq!(
            ledger.trigger_emote(human.char_id, EmoteKind::Wave, 1),
            Err("emote_cooldown")
        );
        Ok(())
    }

    #[test]
    fn full_crowd_pauses_for_two_to_six_seconds_and_looks_around() {
        let mut world = spawn_valdoria_world();
        world.set_bot_count(MAX_BOTS);
        let mut arrivals = [None; MAX_BOTS];
        let mut departures = [0; MAX_BOTS];
        for tick in 1..=600 {
            step_free_world(&mut world, 100);
            for (p, gait, bot) in world
                .query::<(&WorldTransform, &Locomotion, &BotBrain)>()
                .iter(&world)
            {
                let i = bot.index;
                assert!(p.surface.is_walkable());
                if bot.leg == 0 {
                    continue;
                }
                if gait.waypoints.is_empty() {
                    let (_, pos, yaw, turned) =
                        arrivals[i].get_or_insert((tick, p.pos, p.yaw_mrad, false));
                    assert_eq!(*pos, p.pos);
                    *turned |= p.yaw_mrad != *yaw;
                } else if let Some((start, _, _, turned)) = arrivals[i].take() {
                    // The departure step spends its budget moving again.
                    assert!((20..=60).contains(&(tick - start - 1)));
                    assert!(turned);
                    departures[i] += 1;
                }
            }
        }
        assert!(departures.iter().all(|&count| count >= 2));
    }

    #[test]
    fn replay_crosses_both_bridges_changes_gait_and_greets_without_combat() {
        let mut a = spawn_valdoria_world();
        let mut b = spawn_valdoria_world();
        a.set_bot_count(16);
        b.set_bot_count(16);
        let mut crossings = [false; 2];
        let mut gaits = [false; 2];
        let mut phrases = [false; 2];
        for tick in 1..=600 {
            step_free_world(&mut a, 100);
            step_free_world(&mut b, 100);
            assert_eq!(snapshot_free_world(&mut a), snapshot_free_world(&mut b));
            let ledger = a.resource::<EmoteLedger>();
            assert_eq!(ledger, b.resource::<EmoteLedger>());
            for e in ledger.active_emotes(tick) {
                match e.emote {
                    EmoteKind::Wave => phrases[0] = true,
                    EmoteKind::ClassGreeting => phrases[1] = true,
                    _ => panic!("unexpected emote"),
                }
            }
            for (actor, p, gait, zone) in a
                .query::<(
                    &crate::ActorIdentity,
                    &WorldTransform,
                    &Locomotion,
                    &crate::SpaceMembership,
                )>()
                .iter(&a)
            {
                assert!(p.surface.is_walkable());
                if gait.moving {
                    gaits[usize::from(gait.sprint)] = true;
                }
                // Only count travelers who started in Valdoria and made it
                // across the regional seam on the deck itself.
                if p.surface == SurfaceKind::Bridge
                    && (actor.char_id.0 - BOT_ID_START).is_multiple_of(2)
                {
                    crossings[0] |= zone.region == RegionId::Solmere && p.pos.x_mm < 15_000;
                    crossings[1] |= zone.region == RegionId::Aethelwood;
                }
            }
        }
        assert_eq!(crossings, [true; 2]);
        assert_eq!(gaits, [true; 2]);
        assert_eq!(phrases, [true; 2]);
        let pos = a.resource::<CombatRoom>().mobs()[0].pos;
        let (actor, mut bot) = a
            .query::<(&crate::ActorIdentity, &mut WorldTransform)>()
            .iter_mut(&mut a)
            .next()
            .unwrap();
        bot.pos = pos;
        let id = actor.char_id;
        assert!(challenge_mob(&mut a, id, 0, 1).is_err());
        assert!(
            a.resource::<CombatRoom>()
                .mobs()
                .iter()
                .all(|m| !m.in_combat)
        );
        a.set_bot_count(0);
        assert_eq!(a.resource::<EmoteLedger>().active_emotes(600), []);
    }
}
