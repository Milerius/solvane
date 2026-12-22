//! One strike, one shove and one gift of aid. The room resolves a cast with
//! these functions and the hover runs the same calls, so a preview cannot lie.

use crate::{apply_damage, apply_elemental_resist, scale_damage_permille};

/// Points lost when terrain or a fighter stops a shove.
pub const COLLISION: u32 = 8;
/// Points lost at the lip of a pit.
pub const PIT_COLLISION: u32 = 12;

/// Exact result of one blow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strike {
    /// Health and guard removed together, without overkill.
    pub amount: u32,
    /// Remaining health.
    pub hp_after: u32,
    /// Remaining guard.
    pub shield_after: u32,
    /// No health remains.
    pub lethal: bool,
}

/// Facing scales the power, resistance scales the result, then guard absorbs
/// before health. Each stage rounds down once. Zero resistance is neutral.
pub const fn preview_strike(
    hp: u32,
    shield: u32,
    power: u32,
    facing_permille: u16,
    resist_pct: i16,
) -> Strike {
    let faced = scale_damage_permille(power, facing_permille);
    let hit = apply_damage(hp, shield, apply_elemental_resist(faced, resist_pct));
    Strike {
        amount: hit.hp_lost + (shield - hit.shield_after),
        hp_after: hit.hp_after,
        shield_after: hit.shield_after,
        lethal: hit.hp_after == 0,
    }
}

/// Exact result of one push or pull.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shove {
    /// Tiles travelled before the stop.
    pub tiles: u8,
    /// Collision damage before guard, zero for a free slide.
    pub damage: u32,
}

/// Slide along a straight lane. Bit `n` describes the tile `n + 1` steps ahead,
/// closed by terrain or a fighter, and whether that closed tile is a pit.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a 16-bit mask has at most 16 trailing zeros"
)]
pub const fn preview_push(steps: u8, closed: u16, pits: u16) -> Shove {
    let open = closed.trailing_zeros() as u8;
    if closed == 0 || open >= steps {
        return Shove {
            tiles: steps,
            damage: 0,
        };
    }
    Shove {
        tiles: open,
        damage: if pits >> open & 1 == 1 {
            PIT_COLLISION
        } else {
            COLLISION
        },
    }
}

/// Health or guard actually granted below its cap.
pub const fn preview_aid(amount: u32, current: u32, cap: u32) -> u32 {
    let room = cap.saturating_sub(current);
    if amount < room { amount } else { room }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Independent wide reference with one floor per stage.
    fn staged(hp: u32, shield: u32, power: u32, facing: u16, resist: i16) -> Strike {
        let faced = u64::from(power) * u64::from(facing) / 1000;
        let kept = 100 - i64::from(resist.clamp(-50, 75));
        let raw = u32::try_from(faced * kept.unsigned_abs() / 100).unwrap_or(u32::MAX);
        let absorbed = raw.min(shield);
        let wound = (raw - absorbed).min(hp);
        Strike {
            amount: absorbed + wound,
            hp_after: hp - wound,
            shield_after: shield - absorbed,
            lethal: wound == hp,
        }
    }

    #[test]
    fn every_reachable_power_facing_and_resistance_matches_the_staged_rule() {
        for power in 0..=4095 {
            for facing in [1000, 1100, 1250] {
                for resist in -50..=75 {
                    let raw = staged(u32::MAX, 0, power, facing, resist).amount;
                    // Both sides of a broken guard and of a lethal blow, and a
                    // guard that holds with points to spare.
                    for (hp, shield) in [
                        (raw + 1, 0),
                        (raw, 0),
                        (1, raw),
                        (2, raw.saturating_sub(1)),
                        (1, raw / 2),
                        (3, raw + 2),
                    ] {
                        assert_eq!(
                            preview_strike(hp, shield, power, facing, resist),
                            staged(hp, shield, power, facing, resist),
                            "{power} {facing} {resist} {hp} {shield}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn resistance_is_capped_and_an_extreme_blow_saturates() {
        for (resist, capped) in [(i16::MIN, -50), (-51, -50), (76, 75), (i16::MAX, 75)] {
            assert_eq!(
                preview_strike(900, 10, 200, 1100, resist),
                preview_strike(900, 10, 200, 1100, capped)
            );
        }
        let hit = preview_strike(u32::MAX, 0, u32::MAX, 1250, -50);
        assert_eq!((hit.hp_after, hit.amount, hit.lethal), (0, u32::MAX, true));
        assert_eq!(preview_strike(0, 0, 0, 1000, 0).amount, 0);
    }

    #[test]
    fn every_lane_matches_a_walk_that_stops_at_the_first_closed_tile() {
        for closed in 0..=u16::MAX {
            for pits in [0, closed, 0xaaaa] {
                for steps in [0, 1, 2, 3, 6, 12, 15, 16, 17, u8::MAX] {
                    let stop = (0..steps.min(16)).find(|&n| closed & (1 << n) != 0);
                    let expected = Shove {
                        tiles: stop.unwrap_or(steps),
                        damage: stop.map_or(0, |n| if pits & (1 << n) == 0 { 8 } else { 12 }),
                    };
                    assert_eq!(preview_push(steps, closed, pits), expected);
                }
            }
        }
    }

    #[test]
    fn aid_stops_at_the_cap() {
        for (amount, current, cap, gained) in [
            (20, 90, 100, 10),
            (10, 90, 100, 10),
            (9, 90, 100, 9),
            (5, 100, 100, 0),
            (5, 101, 100, 0),
            (u32::MAX, 0, u32::MAX, u32::MAX),
        ] {
            assert_eq!(preview_aid(amount, current, cap), gained);
        }
    }
}
