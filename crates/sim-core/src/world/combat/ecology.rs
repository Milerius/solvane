//! What a pack does between two walks. Nothing here changes the simulation.
//! Every client derives the same errand from data the snapshot already has.
use super::MobKind;
use crate::{CELL_SIZE_MM, FreeWorldMap as Map};
use MobKind::{BellPup, Briarback, ChalkBeetle, HollowEcho, Latchback, ThornSprout, WildBellHound};
use kernel::{SpaceId, SurfaceKind, WorldPos};

/// One stop of a pack that is out of combat.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Errand {
    /// Breathe and settle.
    #[default]
    Rest,
    /// Turn the head slowly from side to side.
    Look,
    /// Eat from the grass or a shrub.
    Graze,
    /// Drink at the edge of the water.
    Drink,
    /// Nose to the ground while the followers circle.
    Sniff,
}

/// Time to cover one side of a patrol square, by weight and temper.
pub(super) fn stroll_ms(leader: MobKind) -> u16 {
    use MobKind::{BellHound, CloisterSentinel, TideSentinel};
    match leader {
        BellHound | BellPup | WildBellHound => 1000,
        TideSentinel | CloisterSentinel | ChalkBeetle => 2000,
        _ => 1500,
    }
}

// Food within a step of the muzzle, water first.
fn forage(space: SpaceId, at: WorldPos) -> Errand {
    let mut found = Errand::Sniff;
    for x in -2..=2 {
        for z in -2..=2 {
            let (x, z) = (at.x_mm + x * CELL_SIZE_MM, at.z_mm + z * CELL_SIZE_MM);
            match Map::surface_at_mm(space, x, z) {
                SurfaceKind::Water => return Errand::Drink,
                SurfaceKind::Grass => found = Errand::Graze,
                _ => {}
            }
        }
    }
    found
}

/// The errand of a pack standing at `at`. Corners of one square differ, and
/// the same corner offers something else on the next round.
pub fn errand(id: u8, leader: MobKind, space: SpaceId, at: WorldPos, tick: u64) -> Errand {
    if matches!(leader, HollowEcho | Latchback) {
        return Errand::Look;
    }
    let corner = (at.x_mm.div_euclid(1000) & 1) + 2 * (at.z_mm.div_euclid(1000) & 1);
    let round = tick / u64::from(super::patrol::CIRCUIT_MS / 100);
    let turn = round
        .wrapping_add(u64::from(id))
        .wrapping_add(u64::from(corner.unsigned_abs()));
    // Grazers eat at two stops in four, the others at one.
    let hungry = matches!(leader, BellPup | ThornSprout | Briarback | WildBellHound);
    match turn % 4 {
        0 => forage(space, at),
        1 => Errand::Look,
        2 if hungry => forage(space, at),
        2 => Errand::Rest,
        _ => Errand::Sniff,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{CombatRoom, ROAMING_MOBS};
    use super::*;
    use kernel::CharId;
    use std::collections::BTreeSet;

    #[test]
    fn packs_walk_in_short_strolls_and_stop_for_most_of_the_time() {
        let mut room = CombatRoom::default();
        for space in [SpaceId::Exterior, SpaceId::Dawnbreak] {
            let mut before = room.mobs_for(CharId(1), space);
            let mut walking = vec![0; before.len()];
            for _ in 0..240 {
                room.advance(100);
                let now = room.mobs_for(CharId(1), space);
                for ((a, b), ticks) in before.iter().zip(&now).zip(&mut walking) {
                    let step = a.pos.x_mm.abs_diff(b.pos.x_mm) + a.pos.z_mm.abs_diff(b.pos.z_mm);
                    // Nobody slides faster than a trot.
                    assert!(step <= 100, "pack {} moved {step}", b.id);
                    if step > 0 {
                        *ticks += 1;
                        let (sin, cos) = (f64::from(b.yaw_mrad) / 1000.).sin_cos();
                        let along = f64::from(b.pos.x_mm - a.pos.x_mm) * sin
                            + f64::from(b.pos.z_mm - a.pos.z_mm) * cos;
                        assert!(
                            along > 0.9 * f64::from(step),
                            "pack {} walks backwards",
                            b.id
                        );
                    }
                }
                before = now;
            }
            for (mob, ticks) in before.iter().zip(walking) {
                let still = matches!(mob.id, 6 | 14);
                assert_eq!(ticks == 0, still, "pack {}", mob.id);
                assert!(ticks <= 80, "pack {} never stops", mob.id);
            }
        }
    }

    #[test]
    fn every_mainland_pack_eats_drinks_or_sniffs_on_its_round() {
        for spec in ROAMING_MOBS {
            let mut seen = BTreeSet::new();
            for round in 0..4 {
                for (x, z) in [(1000, 0), (1000, 1000), (0, 1000), (0, 0)] {
                    let at = WorldPos {
                        x_mm: spec.start.0 + x,
                        y_mm: 0,
                        z_mm: spec.start.1 + z,
                    };
                    let what = errand(spec.id, spec.enemies[0], SpaceId::Exterior, at, 240 * round);
                    seen.insert(what as u8);
                }
            }
            assert!(seen.contains(&(Errand::Look as u8)), "pack {}", spec.id);
            assert!(seen.contains(&(Errand::Sniff as u8)), "pack {}", spec.id);
            let eats =
                seen.contains(&(Errand::Graze as u8)) || seen.contains(&(Errand::Drink as u8));
            println!("pack {} forages: {eats}", spec.id);
        }
        let at = ROAMING_MOBS[0].start;
        let at = WorldPos {
            x_mm: at.0,
            y_mm: 0,
            z_mm: at.1,
        };
        assert_eq!(
            errand(6, HollowEcho, SpaceId::Exterior, at, 7),
            Errand::Look
        );
    }
}
