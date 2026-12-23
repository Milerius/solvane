//! Cosmetics worn above the head, as every nearby player sees them.

use serde::{Deserialize, Serialize};

/// Catalog positions, one-based. Zero is an empty socket.
///
/// The words and the drawings stay with the client. Two bytes per peer keep a
/// full view inside one wire frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Regalia {
    /// Five-piece frame around the name.
    pub ornament: u8,
    /// Earned words under the name.
    pub title: u8,
}

impl Regalia {
    /// Whether anything is worn at all.
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}
