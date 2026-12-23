//! Core branded domain primitives (zero Bevy, zero IO).

pub mod deck;
pub mod dungeon;
pub mod dye_catalog;
pub mod gear;
pub mod mount;
pub mod paperdoll;
pub mod regalia;
/// Stable workshop recipe code for an equipped item.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GearId(pub u8);

use serde::{Deserialize, Serialize};

/// Cardinal battle direction. Tactical rows increase towards south.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Facing {
    /// Negative Z.
    North = 0,
    /// Positive X.
    East = 1,
    /// Positive Z.
    South = 2,
    /// Negative X.
    West = 3,
}

impl Facing {
    /// South-first axis order used by movement, yaw and scalar damage math.
    pub const fn axis(self) -> u8 {
        (2_u8.wrapping_sub(self as u8)) & 3
    }
}

/// Branded player account identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AccountId(pub u64);

/// Branded character identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CharId(pub u64);

/// Branded tactical match / room identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MatchId(pub u64);

/// Branded combat unit identifier within a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct UnitId(pub u16);

/// Branded spell slot index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SpellId(pub u8);

/// Integer grid coordinate on the tactical diamond board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CellCoord {
    /// Column index (`0..width`).
    pub x: i16,
    /// Row index (`0..height`).
    pub y: i16,
}

impl CellCoord {
    /// Constructs a new grid coordinate.
    pub const fn new(x: i16, y: i16) -> Self {
        Self { x, y }
    }
}

/// Team affiliation in tactical combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    /// Player / allied side.
    Ally,
    /// Monster / opponent side.
    Enemy,
}

/// Branded minor-unit game currency (never floating point).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
pub struct Kamas(pub u64);

/// Last encounter wire ID. The mainland owns 0 through 5 and everything above
/// the island and dungeon block, 6 through 18.
pub const LAST_ENCOUNTER: u8 = 35;

/// Sanctuary identifiers shared by the simulation and region picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum RegionId {
    /// Sun Sanctuary of Living Runes.
    Valdoria = 0,
    /// Drowned Abbeys and Emerald Terraces.
    Solmere = 1,
    /// Canopy Citadels and Amber Glades.
    Aethelwood = 2,
}

impl RegionId {
    /// Attunement flag for this region.
    pub const fn bit(self) -> u8 {
        1 << (self as u8)
    }

    /// Decodes a map region, falling back to the starting region.
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Solmere,
            2 => Self::Aethelwood,
            _ => Self::Valdoria,
        }
    }
}

/// Coordinate space shared by mutually visible characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SpaceId {
    /// Continuous three-region continent.
    Exterior = 0,
    /// Valdoria Guild Shrine hall.
    ShrineInterior = 1,
    /// Floating starter sanctuary above Valdoria.
    Dawnbreak = 2,
    /// Navigators' Nave.
    Nave = 3,
    /// Pendulum Gallery.
    Gallery = 4,
    /// Spire Crown.
    Crown = 5,
    /// Silt Steps.
    Silt = 6,
    /// Counterweight Hall.
    Hall = 7,
    /// Slack Bell.
    Bell = 8,
}

/// Current leg or stop of the Suntide Skiff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SkiffPhase {
    /// Boarding at the ferry quay.
    DockedSolmere = 0,
    /// Outbound crossing to the cove.
    SailingToAethelwood = 1,
    /// Boarding at the cove pier.
    DockedAethelwood = 2,
    /// Return crossing to the quay.
    SailingToSolmere = 3,
}

/// Landmarks used for travel and positional audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum PoiKind {
    /// Starting arch.
    WaystoneValdoria,
    /// Coastal arch.
    WaystoneSolmere,
    /// Forest arch.
    WaystoneAethelwood,
    /// Exterior shrine door.
    ShrineEntrance,
    /// Interior shrine door.
    ShrineExit,
    /// Ferry quay.
    SolmerePier,
    /// Cove dock.
    AethelwoodPier,
    /// Sanctuary falls.
    ValdoriaWaterfall,
    /// Ocean waves.
    SolmereSurf,
    /// Crystal spring.
    AethelwoodSpring,
    /// Guild hall fireplace.
    ShrineHearth,
}

/// Hero class catalog index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ClassId(pub u8);

/// Authored board number, in ADR-0026 order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardId(pub u8);

impl ClassId {
    /// Base Lock and Dodge before point, charm and equipment bonuses.
    pub const fn tackle_stats(self) -> (u16, u16) {
        match self {
            Self::AEGISWARDEN | Self::GOLEMSMITH => (45, 10),
            Self::RIFTWEAVER | Self::GALEBLADE => (15, 45),
            Self::BRIARHEX => (30, 25),
            _ => (25, 30),
        }
    }

    /// Shield-bearing hero.
    pub const AEGISWARDEN: Self = Self(0);
    /// Rift magic hero.
    pub const RIFTWEAVER: Self = Self(1);
    /// Keeper of the hearth.
    pub const HEARTHDRUID: Self = Self(2);
    /// Smith accompanied by a cairn.
    pub const GOLEMSMITH: Self = Self(3);
    /// Briar caster.
    pub const BRIARHEX: Self = Self(4);
    /// Wind blade specialist.
    pub const GALEBLADE: Self = Self(6);

    /// Orders with a playable world rig.
    pub const PLAYABLE: [Self; 6] = [
        Self::AEGISWARDEN,
        Self::RIFTWEAVER,
        Self::HEARTHDRUID,
        Self::GOLEMSMITH,
        Self::BRIARHEX,
        Self::GALEBLADE,
    ];

    /// The catalog reserves two additional orders without world rigs.
    pub fn playable(self) -> bool {
        Self::PLAYABLE.contains(&self)
    }
}

/// Character preview pose index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PoseId(pub u8);

/// Catalog indices for the four customizable color channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DyePalette {
    /// Skin tone (0-31).
    pub skin: u8,
    /// Hair dye (0-63).
    pub hair: u8,
    /// Main outfit dye (0-63).
    pub primary: u8,
    /// Accent dye (0-63).
    pub accent: u8,
}

/// Four independent socket selections. Zero leaves a socket empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(try_from = "[u8; 4]", into = "[u8; 4]")]
pub struct EquipmentLoadout {
    /// Head socket.
    pub helm: u8,
    /// Right hand.
    pub weapon: u8,
    /// Left hand.
    pub offhand: u8,
    /// Back socket.
    pub cloak: u8,
}

impl EquipmentLoadout {
    /// Encodes the four slots in persistent wire order.
    pub const fn to_bytes(&self) -> [u8; 4] {
        [self.helm, self.weapon, self.offhand, self.cloak]
    }

    /// Rejects the entire loadout when any slot is outside the catalog.
    pub const fn from_bytes(bytes: [u8; 4]) -> Option<Self> {
        if !sim_math::is_valid_equipment_bytes(bytes) {
            return None;
        }
        let [helm, weapon, offhand, cloak] = bytes;
        Some(Self {
            helm,
            weapon,
            offhand,
            cloak,
        })
    }
}

impl From<EquipmentLoadout> for [u8; 4] {
    fn from(loadout: EquipmentLoadout) -> Self {
        loadout.to_bytes()
    }
}

impl TryFrom<[u8; 4]> for EquipmentLoadout {
    type Error = &'static str;

    fn try_from(bytes: [u8; 4]) -> Result<Self, Self::Error> {
        Self::from_bytes(bytes).ok_or("equipment index outside catalog")
    }
}

/// The twelve catalog selections in a saved hero appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "[u8; 12]", into = "[u8; 12]")]
pub struct CharacterAppearance {
    /// Class (0-7).
    pub class: ClassId,
    /// Body shape (0-1).
    pub body: u8,
    /// Face preset (0-5).
    pub face: u8,
    /// Hairstyle (0-7).
    pub hair: u8,
    /// Headgear style (0-3).
    pub headgear: u8,
    /// Four dye indices.
    pub dyes: DyePalette,
    /// Preview pose (0-2).
    pub pose: PoseId,
    /// Voice set (0-3).
    pub voice: u8,
    /// Greeting animation (0-3).
    pub greeting: u8,
}

impl CharacterAppearance {
    /// Encodes one byte per selection in catalog order.
    pub const fn to_bytes(&self) -> [u8; 12] {
        [
            self.class.0,
            self.body,
            self.face,
            self.hair,
            self.headgear,
            self.dyes.skin,
            self.dyes.hair,
            self.dyes.primary,
            self.dyes.accent,
            self.pose.0,
            self.voice,
            self.greeting,
        ]
    }

    /// Rejects the entire appearance if any selection is outside the catalog.
    pub fn from_bytes(bytes: [u8; 12]) -> Option<Self> {
        const MAX: [u8; 12] = [7, 1, 5, 7, 3, 31, 63, 63, 63, 2, 3, 3];
        if bytes.into_iter().zip(MAX).any(|(v, max)| v > max) {
            return None;
        }
        let [
            class,
            body,
            face,
            hair,
            headgear,
            skin,
            hair_dye,
            primary,
            accent,
            pose,
            voice,
            greeting,
        ] = bytes;
        Some(Self {
            class: ClassId(class),
            body,
            face,
            hair,
            headgear,
            dyes: DyePalette {
                skin,
                hair: hair_dye,
                primary,
                accent,
            },
            pose: PoseId(pose),
            voice,
            greeting,
        })
    }
}

impl From<CharacterAppearance> for [u8; 12] {
    fn from(value: CharacterAppearance) -> Self {
        value.to_bytes()
    }
}

impl TryFrom<[u8; 12]> for CharacterAppearance {
    type Error = &'static str;

    fn try_from(bytes: [u8; 12]) -> Result<Self, Self::Error> {
        Self::from_bytes(bytes).ok_or("appearance index outside catalog")
    }
}

/// Surface code in the Blender walk grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SurfaceKind {
    /// Solid obstacle or outside the map.
    Blocked = 0,
    /// Meadow floor.
    Grass = 1,
    /// Paving or steps.
    Stone = 2,
    /// Raised bridge deck.
    Bridge = 3,
    /// Pond or stream.
    Water = 4,
    /// Timber floor or pier.
    Wood = 5,
}

impl SurfaceKind {
    /// Returns whether the player can stand on this surface.
    pub const fn is_walkable(self) -> bool {
        matches!(self, Self::Grass | Self::Stone | Self::Bridge | Self::Wood)
    }

    /// Unknown surface codes are impassable.
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Grass,
            2 => Self::Stone,
            3 => Self::Bridge,
            4 => Self::Water,
            5 => Self::Wood,
            _ => Self::Blocked,
        }
    }
}

/// Position in glTF Y-up coordinates, in millimeters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldPos {
    /// Horizontal X.
    pub x_mm: i32,
    /// Elevation above the scene origin.
    pub y_mm: i32,
    /// Horizontal Z.
    pub z_mm: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_coord_equality_and_copy() {
        let a = CellCoord::new(2, 3);
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn appearance_round_trips_in_twelve_bytes() {
        assert_eq!(size_of::<CharacterAppearance>(), 12);
        for bytes in [
            [0; 12],
            [1, 0, 4, 6, 1, 16, 43, 25, 60, 2, 3, 1],
            [7, 1, 5, 7, 3, 31, 63, 63, 63, 2, 3, 3],
        ] {
            assert_eq!(
                CharacterAppearance::from_bytes(bytes).map(|a| a.to_bytes()),
                Some(bytes)
            );
        }
    }

    #[test]
    fn every_catalog_boundary_is_enforced() {
        let max = [7, 1, 5, 7, 3, 31, 63, 63, 63, 2, 3, 3];
        for index in 0..12 {
            let mut bytes = max;
            bytes[index] += 1;
            assert_eq!(
                CharacterAppearance::from_bytes(bytes),
                None,
                "index {index}"
            );
        }
    }
}
