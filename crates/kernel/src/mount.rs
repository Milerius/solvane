//! Rideable companions. Only these three may occupy paperdoll slot 11.
use serde::{Deserialize, Serialize};

/// Stable public mount numbers. Zero is reserved for an empty saddle.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Mount {
    /// Sun-antlered strider of the lowland roads.
    SunStrider = 1,
    /// Gliding ray of the emerald terraces.
    ReefSkimmer = 2,
    /// Winged drake of the crossroads.
    SkyDrake = 3,
}

impl Mount {
    /// Stables order.
    pub const ALL: [Self; 3] = [Self::SunStrider, Self::ReefSkimmer, Self::SkyDrake];

    /// Inventory key, shared with the runtime asset metadata.
    pub const fn key(self) -> &'static str {
        match self {
            Self::SunStrider => "sun_strider",
            Self::ReefSkimmer => "reef_skimmer",
            Self::SkyDrake => "sky_drake",
        }
    }

    /// Resolve an equipped inventory key.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.key() == key)
    }

    /// Ground speed bonus in thousandths.
    pub const fn bonus_permille(self) -> u16 {
        match self {
            Self::SunStrider => 400,
            Self::ReefSkimmer => 450,
            Self::SkyDrake => 550,
        }
    }
}

/// Equipped mount and whether its owner is in the saddle.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Ride {
    /// Paperdoll slot 11.
    pub mount: Option<Mount>,
    /// Never true without an equipped mount.
    pub mounted: bool,
}

impl Ride {
    /// The mount currently under the hero.
    pub const fn active(self) -> Option<Mount> {
        if self.mounted { self.mount } else { None }
    }

    /// Ground speed for a walking or running base.
    pub const fn speed(self, base_mm_s: u16) -> u16 {
        match self.active() {
            Some(mount) => sim_math::ride_speed(base_mm_s, mount.bonus_permille()),
            None => base_mm_s,
        }
    }
}

#[test]
fn only_an_occupied_saddle_changes_speed() {
    for (mount, run, walk) in [
        (Mount::SunStrider, 6160, 3640),
        (Mount::ReefSkimmer, 6380, 3770),
        (Mount::SkyDrake, 6820, 4030),
    ] {
        assert_eq!(Mount::from_key(mount.key()), Some(mount));
        let mut ride = Ride {
            mount: Some(mount),
            mounted: false,
        };
        assert_eq!((ride.active(), ride.speed(4400)), (None, 4400));
        ride.mounted = true;
        assert_eq!(ride.active(), Some(mount));
        assert_eq!((ride.speed(4400), ride.speed(2600)), (run, walk));
    }
    let forged = Ride {
        mount: None,
        mounted: true,
    };
    assert_eq!((forged.active(), forged.speed(4400)), (None, 4400));
    assert_eq!(Mount::from_key("weapon_reed_rod"), None);
}
