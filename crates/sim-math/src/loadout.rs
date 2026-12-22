//! ADR-0027 budgets indexed by live `kernel::paperdoll::Slot` discriminants.

/// Whole-percent power factor, Common through Relic.
pub fn rarity_factor(grade: u8) -> Option<u32> {
    [100, 110, 120, 130, 140, 155, 170]
        .get(usize::from(grade))
        .copied()
}

/// Before signature reserve. Mounts carry fixed stats outside the budget.
pub fn slot_budget(slot: u8, grade: u8, level: u8, two_handed: bool) -> Option<u32> {
    if !(1..=45).contains(&level) {
        return None;
    }
    let weight = match (slot, two_handed) {
        (2, true) => 180,
        (0 | 2, false) => 100,
        (1 | 7, false) => 90,
        (3 | 4 | 6, false) => 80,
        (5, false) => 120,
        (8 | 9, false) => 60,
        (10, false) => 70,
        (11, false) => 0,
        _ => return None,
    };
    let base = 7 + (u32::from(level) - 1) / 3;
    Some(base * rarity_factor(grade)? * weight / 10_000)
}

/// Check final equipped masks, after automatic offhand removal. Zero ring ID
/// means empty. The caller derives rarity masks and IDs from the catalog.
pub const fn legal_paperdoll(
    occupied: u16,
    relics: u16,
    epics: u16,
    two_handed: bool,
    rings: [u8; 2],
) -> bool {
    occupied < (1 << 12)
        && relics & !occupied == 0
        && epics & !occupied == 0
        && relics & epics == 0
        && relics.count_ones() <= 1
        && epics.count_ones() <= 1
        && (!two_handed || occupied & 0b1100 == 0b0100)
        && (rings[0] != 0) == (occupied & 256 != 0)
        && (rings[1] != 0) == (occupied & 512 != 0)
        && (rings[0] == 0 || rings[0] != rings[1])
}

/// Whole-number ground speed with a bonus in thousandths, saturated at the
/// storage limit. A bonus never slows the rider.
#[expect(
    clippy::cast_possible_truncation,
    reason = "only values in the inclusive u16 range are narrowed"
)]
pub const fn ride_speed(base_mm_s: u16, bonus_permille: u16) -> u16 {
    const LIMIT: u32 = u16::MAX as u32;
    let speed = (base_mm_s as u32).saturating_mul(1000 + bonus_permille as u32) / 1000;
    match speed {
        0..=LIMIT => speed as u16,
        _ => u16::MAX,
    }
}
