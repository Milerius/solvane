//! Scalar equipment IDs, socket constraints and cumulative set values.
use crate::GearId;
use serde::Serialize;

/// Cumulative additions, applied after ordinary equipment and characteristics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SetBonus {
    /// Flat health.
    pub max_hp: u32,
    /// Percentage points in all four elements.
    pub mastery: u16,
    /// Extra AP each activation.
    pub ap: u8,
    /// Extra MP each activation.
    pub mp: u8,
    /// Additional tackle.
    pub lock: u16,
    /// Additional dodge.
    pub dodge: u16,
}

const ZERO: SetBonus = SetBonus {
    max_hp: 0,
    mastery: 0,
    ap: 0,
    mp: 0,
    lock: 0,
    dodge: 0,
};

/// Additional bonuses at two and three pieces, in set catalog order.
pub const THRESHOLDS: [[SetBonus; 2]; 4] = [
    [
        SetBonus {
            max_hp: 15,
            dodge: 4,
            ..ZERO
        },
        SetBonus {
            mp: 1,
            mastery: 5,
            ..ZERO
        },
    ],
    [
        SetBonus {
            mastery: 6,
            dodge: 6,
            ..ZERO
        },
        SetBonus {
            max_hp: 18,
            mp: 1,
            ..ZERO
        },
    ],
    [
        SetBonus {
            max_hp: 25,
            lock: 8,
            ..ZERO
        },
        SetBonus {
            ap: 1,
            mastery: 4,
            ..ZERO
        },
    ],
    [
        SetBonus {
            mastery: 8,
            lock: 6,
            ..ZERO
        },
        SetBonus {
            max_hp: 20,
            ap: 1,
            ..ZERO
        },
    ],
];

/// Invalid equipment cannot partially activate a set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GearError {
    /// Not an equipment recipe.
    Unknown,
    /// Another socket is required.
    WrongSocket,
    /// An ID is already in use.
    Duplicate,
}

/// Count each member once, regardless of inventory quantity.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SetView {
    /// In equipment catalog order.
    pub pieces: [u8; 4],
    /// Sum of earned thresholds.
    pub bonus: SetBonus,
}

/// Validate head, weapon, offhand and cloak, then apply both earned thresholds.
pub fn equipped_sets(slots: [Option<GearId>; 4]) -> Result<SetView, GearError> {
    let mut view = SetView::default();
    for (slot, id) in slots.into_iter().enumerate() {
        let Some(GearId(code)) = id else { continue };
        if slots[..slot].contains(&id) {
            return Err(GearError::Duplicate);
        }
        let socket = match code {
            3 | 7 | 10 => 0,
            4 | 8 | 9 => 1,
            5 | 14 | 15 => 2,
            2 | 12 | 13 => 3,
            _ => return Err(GearError::Unknown),
        };
        if socket != slot {
            return Err(GearError::WrongSocket);
        }
        let set = match code {
            10 | 9 | 2 => 0,
            7 | 15 | 12 => 1,
            3 | 8 | 14 => 2,
            _ => 3,
        };
        view.pieces[set] += 1;
        if view.pieces[set] >= 2 {
            let b = THRESHOLDS[set][usize::from(view.pieces[set] - 2)];
            // Four sockets reach at most two thresholds, each far below a byte.
            view.bonus.max_hp += b.max_hp;
            view.bonus.mastery += b.mastery;
            view.bonus.ap += b.ap;
            view.bonus.mp += b.mp;
            view.bonus.lock += b.lock;
            view.bonus.dodge += b.dodge;
        }
    }
    Ok(view)
}
