//! One visible consequence of an accepted action.
use bevy_math::Vec3;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Impact {
    Hit,
    Flank,
    Backstab,
    Shield,
    Heal,
    Blink,
    Push,
    Defeated,
    Departure,
    Area,
    Burn,
    Poison,
    Rooted,
    Tackled,
}

#[derive(Clone, Copy)]
pub struct Burst {
    pub pos: Vec3,
    pub age: f32,
    pub direction: Vec3,
    pub kind: Impact,
    pub element: u8,
    pub amount: u32,
    pub unit: u8,
    /// Element of the blow plus one. Zero has none.
    pub tint: u8,
    /// Part of the amount taken by the guard.
    pub absorbed: u32,
    /// Backstab, defeat or a quarter of the maximum health in one blow.
    pub heavy: bool,
}

impl Burst {
    pub(super) const fn new(unit: u8, pos: Vec3, kind: Impact) -> Self {
        Self {
            pos,
            age: 0.,
            direction: Vec3::ZERO,
            kind,
            element: 0,
            amount: 0,
            unit,
            tint: 0,
            absorbed: 0,
            heavy: false,
        }
    }
}
