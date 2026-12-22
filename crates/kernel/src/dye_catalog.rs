//! Four sRGB midtone tables from `docs/design/MYSTIC_8_CLASSES_CATALOG.md`.
//! Indices are persistent wire values, independent of which meshes are visible.

use crate::{CharacterAppearance, ClassId, DyePalette, EquipmentLoadout, PoseId};

/// Skin swatches for appearance byte 5.
pub const SKIN_SWATCHES: [[u8; 3]; 32] = [
    [0xFF, 0xE5, 0xD9], // 0 Pearl
    [0xFA, 0xDB, 0xCF], // 1 Shell
    [0xFF, 0xDA, 0xBD], // 2 Dawn
    [0xF3, 0xD1, 0xBA], // 3 Linen
    [0xF2, 0xC5, 0xB5], // 4 Rose sand
    [0xF5, 0xC6, 0x93], // 5 Wheat
    [0xF2, 0xB6, 0x92], // 6 Apricot
    [0xEA, 0xB6, 0x89], // 7 Honey sand
    [0xE6, 0xB0, 0x97], // 8 Almond
    [0xEB, 0xA5, 0x7F], // 9 Warm clay
    [0xD9, 0x9C, 0x89], // 10 Sienna rose
    [0xE8, 0xAD, 0x71], // 11 Golden oat
    [0xCF, 0x92, 0x7E], // 12 Desert rose
    [0xEC, 0x9B, 0x62], // 13 Sun clay
    [0xCA, 0x94, 0x67], // 14 Hazel
    [0xBD, 0x83, 0x5D], // 15 Amber earth
    [0xBA, 0x79, 0x5B], // 16 Fired clay
    [0xAC, 0x73, 0x59], // 17 Chestnut
    [0xAE, 0x77, 0x48], // 18 Bronze
    [0xA1, 0x6D, 0x54], // 19 Juniper bark
    [0x98, 0x5D, 0x42], // 20 Copper earth
    [0x8D, 0x59, 0x46], // 21 Walnut
    [0x8C, 0x50, 0x3C], // 22 Russet
    [0x85, 0x59, 0x36], // 23 Burnished oak
    [0x75, 0x45, 0x36], // 24 Mahogany
    [0x70, 0x47, 0x34], // 25 Dark umber
    [0x68, 0x3F, 0x38], // 26 Rosewood
    [0x60, 0x37, 0x28], // 27 Dark cedar
    [0x58, 0x38, 0x32], // 28 Loam
    [0x50, 0x2E, 0x25], // 29 Deep sienna
    [0x44, 0x2B, 0x27], // 30 Night bark
    [0x37, 0x22, 0x1F], // 31 Ebony
];

/// Hair swatches for appearance byte 6.
pub const HAIR_SWATCHES: [[u8; 3]; 64] = [
    [0x17, 0x15, 0x24], // 0 Ink
    [0x23, 0x20, 0x39], // 1 Raven
    [0x30, 0x2B, 0x30], // 2 Soot
    [0x40, 0x2C, 0x29], // 3 Chestnut bark
    [0x51, 0x29, 0x1F], // 4 Walnut
    [0x63, 0x3F, 0x34], // 5 Umber
    [0x82, 0x4B, 0x34], // 6 Chestnut
    [0xA7, 0x5C, 0x28], // 7 Bronze
    [0x79, 0x2D, 0x25], // 8 Auburn
    [0xBF, 0x57, 0x2E], // 9 Copper
    [0xD6, 0x6A, 0x31], // 10 Fox
    [0xE7, 0x8C, 0x44], // 11 Ginger
    [0xCA, 0x90, 0x54], // 12 Caramel
    [0xE1, 0xAD, 0x5D], // 13 Honey
    [0xEF, 0xCA, 0x81], // 14 Straw
    [0xF8, 0xE1, 0xAF], // 15 Champagne
    [0x65, 0x53, 0x48], // 16 Cedar ash
    [0x88, 0x73, 0x63], // 17 Driftwood
    [0xA6, 0x8F, 0x78], // 18 Ash blond
    [0xB7, 0x9F, 0x83], // 19 Sand
    [0xD0, 0xB9, 0x9A], // 20 Flax
    [0x9D, 0xA0, 0xAA], // 21 Pewter
    [0xCB, 0xD7, 0xDE], // 22 Frost
    [0xF4, 0xF2, 0xE9], // 23 Snow
    [0x19, 0x3D, 0x39], // 24 Spruce tip
    [0x28, 0x58, 0x49], // 25 Ivy
    [0x43, 0x67, 0x3B], // 26 Moss curl
    [0x78, 0x93, 0x4C], // 27 Willow
    [0x9D, 0xB8, 0x70], // 28 Reed green
    [0x8F, 0xDE, 0xC1], // 29 Mint
    [0x3A, 0xB0, 0x9B], // 30 Beryl
    [0x11, 0x7B, 0x72], // 31 Viridian
    [0x20, 0x25, 0x41], // 32 Midnight
    [0x29, 0x37, 0x62], // 33 Blue ink
    [0x36, 0x4D, 0x91], // 34 Cobalt
    [0x62, 0x7C, 0xCD], // 35 Cornflower
    [0x44, 0x7A, 0xA7], // 36 Lake
    [0x80, 0xBD, 0xE1], // 37 Sky blue
    [0xB3, 0xE3, 0xF8], // 38 Mist blue
    [0x53, 0x5B, 0x78], // 39 Storm
    [0x46, 0x20, 0x46], // 40 Mulberry
    [0x64, 0x35, 0x70], // 41 Damson
    [0x75, 0x52, 0xA4], // 42 Iris
    [0x99, 0x75, 0xBB], // 43 Heather
    [0xC1, 0xA5, 0xE6], // 44 Lilac
    [0xE7, 0xCD, 0xF5], // 45 Wisteria
    [0x56, 0x2C, 0x5E], // 46 Velvet
    [0x85, 0x44, 0x8A], // 47 Grape
    [0x4D, 0x23, 0x31], // 48 Black cherry
    [0x83, 0x2D, 0x45], // 49 Ruby
    [0xB4, 0x44, 0x56], // 50 Wild rose
    [0xD8, 0x56, 0x50], // 51 Poppy
    [0xF3, 0x7E, 0x69], // 52 Coral
    [0xFF, 0xB1, 0x8A], // 53 Peach
    [0xF9, 0xB8, 0xC6], // 54 Blush
    [0xFC, 0xE1, 0xE3], // 55 Petal pink
    [0x44, 0x43, 0x4A], // 56 Ash
    [0x65, 0x64, 0x6C], // 57 Granite
    [0xAE, 0xB4, 0xC1], // 58 Silver
    [0xDB, 0xE2, 0xEF], // 59 Moonstone
    [0xFF, 0xF8, 0xEE], // 60 Pearl
    [0xF9, 0xD6, 0x80], // 61 Butter blond
    [0xFF, 0xE6, 0xA5], // 62 Pale gold
    [0xFF, 0xF5, 0xCB], // 63 Sunlit white
];

/// Primary cloth swatches for appearance byte 7.
pub const PRIMARY_SWATCHES: [[u8; 3]; 64] = [
    [0x19, 0x1D, 0x26], // 0 Coal
    [0x35, 0x33, 0x46], // 1 Iron
    [0x46, 0x53, 0x64], // 2 Slate
    [0x50, 0x72, 0x8B], // 3 Steel
    [0x83, 0x91, 0x97], // 4 Dove
    [0xB2, 0xB7, 0xAA], // 5 Pumice
    [0xDE, 0xD1, 0xAD], // 6 Flax
    [0xFF, 0xF0, 0xBD], // 7 Cream
    [0x63, 0x2B, 0x29], // 8 Oxide
    [0x96, 0x39, 0x34], // 9 Madder
    [0xC4, 0x4D, 0x3F], // 10 Rowan
    [0xC7, 0x85, 0x23], // 11 Saffron
    [0xA6, 0x61, 0x26], // 12 Ochre
    [0xE2, 0xB6, 0x39], // 13 Pollen
    [0xF1, 0xAC, 0x6A], // 14 Apricot silk
    [0xFF, 0xE1, 0xA8], // 15 Candlewick
    [0x14, 0x3F, 0x37], // 16 Pine
    [0x20, 0x60, 0x4C], // 17 Spruce
    [0x39, 0x76, 0x40], // 18 Fern
    [0x52, 0x85, 0x2B], // 19 Moss
    [0x70, 0x98, 0x2F], // 20 Bay
    [0x90, 0xAA, 0x70], // 21 Sage
    [0xBC, 0xC6, 0x7E], // 22 Reed
    [0xDD, 0xE1, 0xA1], // 23 Bud
    [0x12, 0x3C, 0x50], // 24 Fjord
    [0x12, 0x5D, 0x69], // 25 Peacock
    [0x04, 0x85, 0x8A], // 26 Sanctuary teal
    [0x15, 0x9F, 0x9C], // 27 Lagoon
    [0x52, 0xBD, 0xB5], // 28 Koi pool
    [0x9D, 0xDC, 0xD2], // 29 Sea mist
    [0x26, 0x4E, 0x5D], // 30 Blue spruce
    [0x20, 0x7C, 0xA2], // 31 Kingfisher
    [0x16, 0x1B, 0x3D], // 32 Abyss
    [0x23, 0x2E, 0x54], // 33 Navy
    [0x27, 0x22, 0x57], // 34 Star chart
    [0x36, 0x4D, 0x88], // 35 Woad
    [0x4B, 0x67, 0xBA], // 36 Larkspur
    [0x7A, 0x8B, 0xD8], // 37 Periwinkle
    [0xB1, 0xC6, 0xEC], // 38 Cloud
    [0xDE, 0xEB, 0xFF], // 39 Ice linen
    [0x45, 0x29, 0x4E], // 40 Plum
    [0x64, 0x3D, 0x8E], // 41 Amethyst
    [0x87, 0x55, 0xAC], // 42 Violet
    [0xAD, 0x80, 0xC0], // 43 Heather
    [0xD4, 0xB5, 0xDB], // 44 Lavender
    [0x57, 0x24, 0x47], // 45 Elderberry
    [0x73, 0x37, 0x64], // 46 Blackberry
    [0xB3, 0x5B, 0xA3], // 47 Orchid
    [0x53, 0x1D, 0x31], // 48 Claret
    [0x72, 0x27, 0x45], // 49 Burgundy
    [0x97, 0x32, 0x4D], // 50 Garnet
    [0xB8, 0x43, 0x64], // 51 Raspberry
    [0xD5, 0x65, 0x78], // 52 Rose
    [0xEE, 0x9D, 0xA5], // 53 Petal
    [0xFA, 0xD1, 0xCB], // 54 Rosewater
    [0xB5, 0x35, 0x39], // 55 Alizarin
    [0x48, 0x33, 0x29], // 56 Bark
    [0x68, 0x43, 0x32], // 57 Leather brown
    [0x87, 0x51, 0x37], // 58 Chestnut
    [0xB1, 0x6E, 0x47], // 59 Clay
    [0xC4, 0x8C, 0x58], // 60 Fawn
    [0xD1, 0xAF, 0x7F], // 61 Sand
    [0xE6, 0xCE, 0x9F], // 62 Oat
    [0xF6, 0xE8, 0xC8], // 63 Parchment
];

/// Trim and rune energy swatches for appearance byte 8.
pub const ACCENT_SWATCHES: [[u8; 3]; 64] = [
    [0xF3, 0xFA, 0xFF], // 0 Moonbeam
    [0xFF, 0xF4, 0xDC], // 1 Pearl light
    [0xCF, 0xE7, 0xFF], // 2 Mist
    [0xBA, 0xD5, 0xDB], // 3 Silver
    [0x94, 0xCF, 0xFF], // 4 Glacier
    [0xC7, 0xC4, 0xFF], // 5 Starlight
    [0xF3, 0xCD, 0xFF], // 6 Opal
    [0xFF, 0xFE, 0xF0], // 7 Chalk
    [0xFF, 0x55, 0x38], // 8 Ember
    [0xFF, 0x79, 0x3F], // 9 Hearth
    [0xFF, 0x96, 0x62], // 10 Cinder
    [0xFF, 0xB1, 0x3E], // 11 Amber
    [0xFF, 0xCA, 0x65], // 12 Sun gold
    [0xFF, 0xE5, 0x4D], // 13 Marigold
    [0xFF, 0xEB, 0x91], // 14 Buttercup
    [0xFF, 0xF5, 0xAE], // 15 Candle
    [0x25, 0xCE, 0xAE], // 16 Deep current
    [0x55, 0xED, 0xC0], // 17 Sea glass
    [0x58, 0xFF, 0x93], // 18 Spring
    [0x87, 0xFF, 0xD1], // 19 Dew
    [0x5B, 0xEE, 0xFF], // 20 Glasswing
    [0x79, 0xFF, 0xFA], // 21 Ley ice
    [0xAC, 0xFF, 0xEE], // 22 Foam
    [0xDA, 0xFF, 0xFF], // 23 Frost bloom
    [0xB3, 0xFF, 0x43], // 24 Firefly
    [0xCE, 0xFF, 0x66], // 25 Chartreuse
    [0xE7, 0xFF, 0x74], // 26 Lime
    [0x9A, 0xE9, 0x4A], // 27 Sap
    [0x6A, 0xDF, 0x68], // 28 Fern tip
    [0x57, 0xFF, 0xAD], // 29 Mint flame
    [0xD5, 0xFF, 0xA0], // 30 New leaf
    [0xF3, 0xFF, 0xD2], // 31 Seed light
    [0x27, 0x9A, 0xFF], // 32 Reef
    [0x48, 0xBF, 0xFF], // 33 Sky
    [0x6F, 0xD5, 0xFF], // 34 Rain
    [0x87, 0xAD, 0xFF], // 35 Horizon
    [0x7C, 0x82, 0xFF], // 36 Bluebell
    [0x9C, 0x88, 0xFF], // 37 Iris
    [0xB9, 0x99, 0xFF], // 38 Wisteria
    [0xDA, 0xB0, 0xFF], // 39 Lilac flame
    [0xDB, 0x70, 0xFF], // 40 Orchid
    [0xF0, 0x79, 0xFF], // 41 Crocus
    [0xFF, 0x81, 0xCC], // 42 Foxglove
    [0xFF, 0x68, 0xA4], // 43 Wild rose
    [0xFF, 0x47, 0x7A], // 44 Raspberry
    [0xFF, 0x42, 0x61], // 45 Cherry
    [0xFF, 0xB0, 0xC7], // 46 Blush
    [0xFF, 0xD8, 0xE7], // 47 Rose mist
    [0xFF, 0x86, 0x4F], // 48 Copper flame
    [0xFF, 0xA0, 0x64], // 49 Sunrise
    [0xFF, 0xBE, 0x71], // 50 Nectar
    [0xFF, 0xCF, 0x9B], // 51 Peach
    [0xFF, 0xDA, 0x56], // 52 Topaz
    [0xFF, 0xE8, 0xA4], // 53 Straw light
    [0xFF, 0xED, 0xC4], // 54 Honey glow
    [0xFF, 0xF6, 0xE5], // 55 Alabaster
    [0x38, 0xE3, 0x97], // 56 Jade
    [0x58, 0xF4, 0x75], // 57 Grove
    [0x8A, 0xF2, 0x7B], // 58 Phosphor
    [0xB5, 0xF8, 0x97], // 59 Willow spark
    [0x40, 0xDD, 0xE8], // 60 Aquamarine
    [0x7F, 0xEA, 0xFF], // 61 Waterfall
    [0xE6, 0xD8, 0xFF], // 62 Dawn star
    [0xFF, 0xFF, 0xFF], // 63 White fire
];

/// Starter equipment for a Mystic Order in head, right hand, left hand and back order.
pub const fn default_equipment(class: ClassId) -> EquipmentLoadout {
    let [helm, weapon, offhand, cloak] = match class {
        ClassId::AEGISWARDEN => [0, 1, 1, 2],
        ClassId::RIFTWEAVER => [2, 2, 2, 1],
        ClassId::HEARTHDRUID => [0, 2, 3, 1],
        ClassId::GOLEMSMITH => [1, 1, 0, 3],
        ClassId::BRIARHEX => [3, 2, 0, 2],
        ClassId::GALEBLADE => [3, 3, 0, 1],
        _ => [0, 1, 0, 1],
    };
    EquipmentLoadout {
        helm,
        weapon,
        offhand,
        cloak,
    }
}

/// Starter look for a Mystic Order. Unknown classes preview as Aegiswarden.
///
/// The catalog specifies four dyes for every Order. Use the complete Riftweaver
/// fixture and the linked proposal's Calico (Briarhex) fixture. Unspecified
/// mesh, pose, voice and greeting selections start at index zero.
pub const fn default_appearance(class: ClassId) -> CharacterAppearance {
    let class = if class.0 <= 7 {
        class
    } else {
        ClassId::AEGISWARDEN
    };
    let [skin, hair, primary, accent] = match class.0 {
        1 => [15, 63, 34, 21],
        2 => [24, 9, 18, 12],
        3 => [20, 58, 3, 24],
        4 => [6, 12, 25, 42],
        5 => [29, 22, 35, 52],
        6 => [10, 31, 16, 19],
        7 => [27, 60, 49, 11],
        _ => [13, 1, 26, 21],
    };
    let mut look = CharacterAppearance {
        class,
        body: 0,
        face: 0,
        hair: 0,
        headgear: 0,
        dyes: DyePalette {
            skin,
            hair,
            primary,
            accent,
        },
        pose: PoseId(0),
        voice: 0,
        greeting: 0,
    };
    match class.0 {
        1 => {
            look.face = 2;
            look.hair = 7;
            look.headgear = 3;
            look.pose = PoseId(1);
            look.voice = 3;
            look.greeting = 2;
        }
        4 => {
            look.body = 1;
            look.face = 2;
            look.hair = 3;
            look.pose = PoseId(1);
            look.greeting = 2;
        }
        _ => {}
    }
    look
}

const fn swatch<const N: usize>(table: &[[u8; 3]; N], index: u8) -> [u8; 3] {
    let i = index as usize;
    table[if i < N { i } else { N - 1 }]
}

/// Resolves skin, hair, primary and accent in wire order, saturating each
/// preview index independently. Saved records still require kernel validation.
pub const fn resolve_dye_rgb(dyes: DyePalette) -> [[u8; 3]; 4] {
    [
        swatch(&SKIN_SWATCHES, dyes.skin),
        swatch(&HAIR_SWATCHES, dyes.hair),
        swatch(&PRIMARY_SWATCHES, dyes.primary),
        swatch(&ACCENT_SWATCHES, dyes.accent),
    ]
}

fn linear_channel(byte: u8) -> f32 {
    let c = f32::from(byte) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        // x^2.4 is x^2 times the fifth root of x^2. Newton steps settle to f32
        // precision over this range, and spare the page a linked `powf`.
        let square = ((c + 0.055) / 1.055) * ((c + 0.055) / 1.055);
        let root = (0..16).fold(1., |y: f32, _| 0.8 * y + 0.2 * square / (y * y * y * y));
        square * root
    }
}

/// Decodes sRGB midtones into linear RGB uniforms in skin, hair, primary, accent order.
pub fn resolve_dye_linear(dyes: DyePalette) -> [[f32; 3]; 4] {
    resolve_dye_rgb(dyes).map(|rgb| rgb.map(linear_channel))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_channel_matches_the_srgb_transfer_curve() {
        for byte in 11..=255_u8 {
            let exact = ((f64::from(byte) / 255. + 0.055) / 1.055).powf(2.4);
            let found = f64::from(linear_channel(byte));
            assert!((found / exact - 1.).abs() < 1e-6, "{byte}");
        }
    }

    #[test]
    fn equipment_presets_round_trip_for_every_order() {
        assert_eq!(size_of::<EquipmentLoadout>(), 4);
        for class in ClassId::PLAYABLE {
            let gear = default_equipment(class);
            assert_eq!(EquipmentLoadout::from_bytes(gear.to_bytes()), Some(gear));
        }
        assert_eq!(
            ClassId::PLAYABLE.map(|c| default_equipment(c).to_bytes()),
            [
                [0, 1, 1, 2],
                [2, 2, 2, 1],
                [0, 2, 3, 1],
                [1, 1, 0, 3],
                [3, 2, 0, 2],
                [3, 3, 0, 1]
            ]
        );
        assert_eq!(default_equipment(ClassId(5)).to_bytes(), [0, 1, 0, 1]);
    }
}
