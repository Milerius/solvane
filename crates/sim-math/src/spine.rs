//! Both dungeon skins use the same metre grid. Elevations are integer
//! millimetres at cell centres. Signed Z decreases towards the final door.

/// The five treads of each flight sit half a rise from their landings.
/// The last three risers support the dais. Clamp outside the authored rows.
pub const fn dungeon_height_mm(z: i16) -> i32 {
    match z {
        -6.. => 0,
        -11..=-7 => 100 + 200 * (-7 - z as i32),
        -26..=-12 => 1000,
        -31..=-27 => 1140 + 280 * (-27 - z as i32),
        -43..=-32 => 2400,
        -44 => 2600,
        -45 => 2800,
        _ => 3000,
    }
}

/// Minimum consecutive pack clears for this coordinate. The single sill on
/// the last row is locked independently of the rest of the boss dais.
pub const fn dungeon_clears(x: i16, z: i16) -> u8 {
    match (x, z) {
        (_, -6..) => 0,
        (_, -26..=-7) => 1,
        (0, -48) => 3,
        _ => 2,
    }
}
