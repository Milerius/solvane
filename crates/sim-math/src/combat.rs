//! Pure projections of spell power, payments and recast guards.

use crate::{apply_elemental_resist, scale_damage_permille};

/// Mastery for a single element, before any flat character bonuses.
/// Round after each stage, exactly as `spell_damage` and `forecast::deal` do.
pub fn elemental_strike(base: u32, mastery: u16, facing: u16, resistance: i16) -> u32 {
    let factor = 1000 + mastery.min(150) * 10;
    let power = scale_damage_permille(base, factor);
    apply_elemental_resist(scale_damage_permille(power, facing), resistance)
}

/// Atomic debit in AP, MP, LP order.
pub fn spend_resources(stock: [u8; 3], cost: [u8; 3]) -> Option<[u8; 3]> {
    Some([
        stock[0].checked_sub(cost[0])?,
        stock[1].checked_sub(cost[1])?,
        stock[2].checked_sub(cost[2])?,
    ])
}

/// Return the next cast count and cooldown. Positive delays include this turn.
pub fn register_cast(casts: u8, limit: u8, remaining: u8, delay: u8) -> Option<(u8, u8)> {
    if remaining != 0 || casts >= limit {
        return None;
    }
    Some((
        casts + 1,
        if delay == 0 {
            0
        } else {
            delay.saturating_add(1)
        },
    ))
}

/// Turn refill consumes at most one cooldown tick.
pub const fn tick_cooldown(remaining: u8) -> u8 {
    remaining.saturating_sub(1)
}
