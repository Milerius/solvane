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
    /// Pre-consumption reaction style. Affinity is carried by tint.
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
    /// Visual tag, exactly representable in a float on both renderers.
    pub fn signature(&self) -> u16 {
        self.kind as u16
            | u16::from(self.tint) << 4
            | u16::from(self.heavy) << 7
            | u16::from(self.absorbed != 0) << 8
            | u16::from(self.element) << 9
    }

    /// Union simultaneous outcomes so a cross lands once and a combined
    /// heal and ward keeps both notes. Departure shares the cast cue.
    pub fn chord(&self) -> u32 {
        if self.kind == Impact::Departure {
            return 0;
        }
        (1 << self.kind as u8)
            | (1 << (14 + self.tint))
            | (u32::from(self.heavy) << 19)
            | (u32::from(self.absorbed != 0) << Impact::Shield as u8)
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_contact_tags_decode_to_the_original_fields_and_notes() {
        use Impact::*;
        let kinds = [
            Hit, Flank, Backstab, Shield, Heal, Blink, Push, Defeated, Departure, Area, Burn,
            Poison, Rooted, Tackled,
        ];
        for (number, kind) in (0_u16..).zip(kinds) {
            for tint in 0..=4 {
                for flags in 0_u8..32 {
                    let mut fx = Burst::new(0, Vec3::ZERO, kind);
                    fx.tint = tint;
                    fx.heavy = flags & 1 != 0;
                    fx.absorbed = if flags & 2 != 0 { u32::MAX } else { 0 };
                    fx.element = flags >> 2;
                    let tag = fx.signature();
                    assert_eq!(tag & 15, number);
                    assert_eq!(tag >> 4 & 7, u16::from(tint));
                    assert_eq!(tag >> 7, u16::from(flags));
                    let notes = fx.chord();
                    if kind == Departure {
                        assert_eq!(notes, 0);
                        continue;
                    }
                    for bit in 0..32 {
                        let sounds = bit == number
                            || bit == 14 + u16::from(tint)
                            || (bit == 3 && fx.absorbed > 0)
                            || (bit == 19 && fx.heavy);
                        assert_eq!((notes >> bit) & 1 != 0, sounds);
                    }
                }
            }
        }
    }
}
