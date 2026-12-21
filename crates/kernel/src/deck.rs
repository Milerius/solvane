//! Saved spell identities, independent of presentation and bar positions.
use crate::ClassId;
use serde::{Deserialize, Serialize};

/// Active spell progression within every Order.
pub const LEVELS: [u16; 12] = [1, 1, 1, 2, 3, 5, 7, 9, 11, 13, 15, 18];
/// Unassigned bar position.
pub const EMPTY: u8 = 255;

/// Version one of the ten-slot book. Both earned passives are always active.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Deck {
    /// Public spell ids, in bar order.
    pub slots: [u8; 10],
    /// Preferred badge or zero for automatic.
    pub passive_id: u8,
}

impl ClassId {
    /// Dense row, skipping the reserved class.
    pub fn order(self) -> Option<u8> {
        Self::PLAYABLE
            .iter()
            .position(|&id| id == self)
            .and_then(|i| u8::try_from(i).ok())
    }
    /// Native initiative before investments.
    pub fn initiative(self) -> u16 {
        self.order()
            .map_or(0, |i| [42, 54, 46, 40, 48, 58][usize::from(i)])
    }
}
impl Deck {
    /// Empty before the first unlock.
    pub const BLANK: Self = Self {
        slots: [EMPTY; 10],
        passive_id: 0,
    };

    /// Stable auto-fill only uses vacancies.
    #[must_use]
    pub fn fill(mut self, class: ClassId, level: u16) -> Self {
        if let Some(row) = class.order() {
            for (id, lv) in (32 + row * 12..).zip(LEVELS) {
                if lv <= level
                    && !self.slots.contains(&id)
                    && let Some(s) = self.slots.iter_mut().find(|s| **s == EMPTY)
                {
                    *s = id;
                }
            }
        }
        self
    }

    /// The starter requirement also guarantees a legal bell strike for every Order.
    pub fn valid(self, class: ClassId, level: u16) -> bool {
        let Some(row) = class.order() else {
            return false;
        };
        let base = 32 + row * 12;
        let n = LEVELS.iter().filter(|&&lv| lv <= level).count();
        let mut count = 0;
        for (i, &id) in self.slots.iter().enumerate() {
            if id == EMPTY {
                continue;
            }
            if id < base || usize::from(id - base) >= n || self.slots[..i].contains(&id) {
                return false;
            }
            count += 1;
        }
        let badge = 128 + row * 2;
        let reach = match row {
            1 | 4 => [0, 1, 2],
            3 => [1, 2, 2],
            5 | 2 => [0, 2, 2],
            _ => [0, 0, 0],
        };
        count == n.min(10)
            && reach
                .iter()
                .any(|offset| self.slots.contains(&(base + offset)))
            && (self.passive_id == 0
                || (self.passive_id == badge && level >= 4)
                || (self.passive_id == badge + 1 && level >= 12))
    }
}
