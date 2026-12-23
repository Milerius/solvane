//! Zero-dependency pure scalar combat, economy and continent math.
//!
//! Isolated with zero external dependencies so `cargo-kani` and Google Anneal
//! (`cargo anneal verify`, Rust MIR -> Lean 4) can verify every invariant directly.

/// Outcome of applying incoming damage against shield and health.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamageOutcome {
    /// Remaining health after damage (`<= hp`).
    pub hp_after: u32,
    /// Remaining shield after absorption (`<= shield`).
    pub shield_after: u32,
    /// Actual health lost (`hp - hp_after`).
    pub hp_lost: u32,
}

/// Applies `raw_damage` to `shield` first, then `hp`, clamping cleanly at zero.
pub const fn apply_damage(hp: u32, shield: u32, raw_damage: u32) -> DamageOutcome {
    let shield_after = shield.saturating_sub(raw_damage);
    let remaining = raw_damage.saturating_sub(shield);
    let hp_after = hp.saturating_sub(remaining);
    let hp_lost = hp - hp_after;
    DamageOutcome {
        hp_after,
        shield_after,
        hp_lost,
    }
}

/// Attempts to spend `cost` resource points (AP or MP), returning `None` if insufficient.
pub const fn spend_points(current: u16, cost: u16) -> Option<u16> {
    current.checked_sub(cost)
}

/// Banks unspent AP into an AP reserve pool capped at `max_reserve`.
pub const fn bank_ap_reserve(reserve: u16, unspent_ap: u16, max_reserve: u16) -> u16 {
    // Account for remaining capacity so the sum cannot overflow at u16::MAX.
    let room = max_reserve.saturating_sub(reserve);
    max_reserve - room.saturating_sub(unspent_ap)
}

/// Manhattan distance on an integer tactical grid without overflow.
pub const fn manhattan_distance(x0: i16, y0: i16, x1: i16, y1: i16) -> u32 {
    let dx = (x0 as i32 - x1 as i32).unsigned_abs();
    let dy = (y0 as i32 - y1 as i32).unsigned_abs();
    dx + dy
}

/// Facing runs south, east, north, west. The low two bits encode the direction.
pub const fn facing_multiplier_permille(
    attacker_x: i16,
    attacker_y: i16,
    target_x: i16,
    target_y: i16,
    target_facing: u8,
) -> u16 {
    let dx = attacker_x as i32 - target_x as i32;
    let dy = attacker_y as i32 - target_y as i32;
    let dot = match target_facing & 3 {
        0 => dy,
        1 => dx,
        2 => -dy,
        _ => -dx,
    };
    if dot < 0 {
        1250
    } else if dot == 0 && (dx != 0 || dy != 0) {
        1100
    } else {
        1000
    }
}

/// Scale with truncation, saturating even for multipliers above the facing bonuses.
#[expect(
    clippy::cast_possible_truncation,
    reason = "discounts fit and bonuses are bounded before narrowing"
)]
pub const fn scale_damage_permille(base: u32, multiplier_permille: u16) -> u32 {
    // Split off one whole base for bonuses. The fractional hit is rounded
    // just once and the result cannot fall below the base, even at saturation.
    let Some(extra) = multiplier_permille.checked_sub(1000) else {
        return (base as u64 * multiplier_permille as u64 / 1000) as u32;
    };
    let bonus = base as u64 * extra as u64 / 1000;
    base.saturating_add(capped_damage(bonus))
}

/// Escape cost in (AP, MP). Cap before narrowing even at maximum lock.
#[expect(
    clippy::cast_possible_truncation,
    reason = "both quotients are capped before narrowing"
)]
pub const fn lock_dodge_loss(dodge: u16, lock: u16) -> (u8, u8) {
    if dodge >= lock {
        return (0, 0);
    }
    let diff = lock - dodge;
    let ap = match diff / 35 {
        n @ 0..=4 => n as u8,
        _ => 4,
    };
    let mp = match diff / 25 {
        n @ 0..=2 => n as u8 + 1,
        _ => 3,
    };
    (ap, mp)
}

const fn elemental_factor(resist_pct: i16) -> u16 {
    let clamped = match resist_pct {
        ..=-51 => -50,
        76.. => 75,
        n => n,
    };
    (100 - clamped).unsigned_abs()
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the quotient fits after saturation"
)]
const fn capped_damage(scaled: u64) -> u32 {
    const LIMIT: u64 = u32::MAX as u64;
    match scaled {
        0..=LIMIT => scaled as u32,
        _ => u32::MAX,
    }
}

/// Clamp resistance to -50..=75 percent and round down once. Weakness can
/// amplify a full-width hit beyond u32, so saturate only the final result.
pub const fn apply_elemental_resist(damage: u32, resist_pct: i16) -> u32 {
    let scaled = damage as u64 * elemental_factor(resist_pct) as u64 / 100;
    capped_damage(scaled)
}

/// Experience needed to advance from the current level.
pub const fn xp_for_next_level(level: u16) -> u32 {
    if level == 0 { 100 } else { 100 * level as u32 }
}

/// Conservation-preserving currency transfer between two balances.
/// Returns `None` if `from < amount` or if `to + amount` would overflow `u64`.
pub const fn transfer_kamas(from: u64, to: u64, amount: u64) -> Option<(u64, u64)> {
    let Some(new_from) = from.checked_sub(amount) else {
        return None;
    };
    let Some(new_to) = to.checked_add(amount) else {
        return None;
    };
    Some((new_from, new_to))
}

/// Floors a world coordinate to its bucket index. Invalid widths map to zero.
pub const fn spatial_bucket(coord_mm: i32, bucket_mm: i32) -> i32 {
    if bucket_mm <= 0 {
        0
    } else {
        coord_mm.div_euclid(bucket_mm)
    }
}

/// Tests an inclusive Chebyshev neighborhood, widening before subtraction.
pub const fn buckets_within_range(bx0: i32, bz0: i32, bx1: i32, bz1: i32, radius: u32) -> bool {
    let dx = (bx0 as i64 - bx1 as i64).abs();
    let dz = (bz0 as i64 - bz1 as i64).abs();
    dx <= radius as i64 && dz <= radius as i64
}

/// Each socket accepts zero (empty) or one of its three items.
pub const fn is_valid_equipment_bytes(bytes: [u8; 4]) -> bool {
    let [helm, weapon, offhand, cloak] = bytes;
    helm <= 3 && weapon <= 3 && offhand <= 3 && cloak <= 3
}

/// Checks the twelve appearance fields in wire order against their catalog ceilings.
pub const fn is_valid_appearance_bytes(bytes: [u8; 12]) -> bool {
    let [
        class,
        body,
        face,
        hair,
        headgear,
        skin,
        hair_dye,
        primary,
        accent,
        pose,
        voice,
        greeting,
    ] = bytes;
    class <= 7
        && body <= 1
        && face <= 5
        && hair <= 7
        && headgear <= 3
        && skin <= 31
        && hair_dye <= 63
        && primary <= 63
        && accent <= 63
        && pose <= 2
        && voice <= 3
        && greeting <= 3
}

/// Moves from `a` towards `b`, truncating fractional displacement and stopping at `b`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the displacement stays between the i32 endpoints"
)]
pub const fn lerp_i32_permille(a: i32, b: i32, t_permille: u16) -> i32 {
    if t_permille >= 1000 {
        return b;
    }
    let delta = b as i64 - a as i64;
    // The truncated displacement is bounded by delta in either direction.
    (a as i64 + delta * t_permille as i64 / 1000) as i32
}

mod arena;
mod battlefield;
mod combat;
mod lens;
mod loadout;
mod preview;
mod spine;
pub mod terrain;
pub use arena::*;
pub use battlefield::*;
pub use combat::*;
pub use lens::*;
pub use loadout::*;
pub use preview::*;
pub use spine::{dungeon_clears, dungeon_height_mm};

#[cfg(test)]
mod lens_tests;
#[cfg(test)]
mod tests;

// These harnesses run only under Kani. Keep them out of the host unit-test
// mutation set, where changes to proof assertions cannot be observed.
#[cfg(kani)]
mod kani_proofs {
    include!("invariants.rs");
}
#[cfg(kani)]
mod battlefield_proofs {
    include!("battlefield_proofs.rs");
}
#[cfg(kani)]
mod lens_proofs {
    include!("lens_proofs.rs");
}
#[cfg(kani)]
mod preview_proofs;
