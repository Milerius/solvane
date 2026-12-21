//! Stable encounter and stack identifiers shared with the writer.

/// Menders' Crypt gate.
pub const SILENT_CRYPT: u8 = 14;
/// Valdoria hatch.
pub const BELFRY_DUNGEON: u8 = 16;

/// Recipe number, inventory key and healing cap.
pub const TONICS: [(u8, &str, u16); 2] = [(1, "tonic_sundew", 36), (16, "tonic_saltleaf", 60)];

/// Required bound key for a replay.
pub fn key(mob: u8) -> Option<&'static str> {
    match mob {
        SILENT_CRYPT => Some("key_silent_crypt"),
        BELFRY_DUNGEON => Some("key_bell_belfry"),
        _ => None,
    }
}

/// Exported device sockets in the centered nine-cell chamber window.
pub const BELL_SOCKETS: [crate::CellCoord; 4] = [
    crate::CellCoord::new(4, 6),
    crate::CellCoord::new(8, 6),
    crate::CellCoord::new(6, 1),
    crate::CellCoord::new(6, 11),
];

/// Gameplay targets for west, east, north and south in authored board space.
pub const BELL_PADS: [crate::CellCoord; 4] = [
    crate::CellCoord::new(3, 6),
    crate::CellCoord::new(9, 7),
    crate::CellCoord::new(6, 1),
    crate::CellCoord::new(6, 11),
];

/// Project a device socket onto its nonoccupying tactical pad.
pub fn bell_pad(socket: crate::CellCoord) -> crate::CellCoord {
    BELL_SOCKETS
        .iter()
        .position(|&s| s == socket)
        .map_or(socket, |i| BELL_PADS[i])
}
