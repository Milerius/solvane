//! Map sim-core's wire spaces to client presentation and scene assets.
use crate::world_state::position;
use bevy_math::Vec3;
use kernel::{RegionId, SpaceId};
use sim_core::zone_registry::{ZoneDescriptor, zone_descriptor};

pub const fn descriptor(space: SpaceId) -> &'static ZoneDescriptor {
    zone_descriptor(space)
}

#[cfg(test)]
pub const NAVE: SpaceId = SpaceId::Nave;
pub const MAINLAND: SpaceId = SpaceId::Exterior;
pub const ISLE: SpaceId = SpaceId::Dawnbreak;
pub const SHRINE: SpaceId = SpaceId::ShrineInterior;

pub fn tower(space: SpaceId) -> bool {
    matches!(space, SpaceId::Nave | SpaceId::Gallery | SpaceId::Crown)
}

pub fn island(space: SpaceId) -> bool {
    space == ISLE
}

pub fn mainland(space: SpaceId) -> bool {
    space == MAINLAND
}

pub fn interior(space: SpaceId) -> bool {
    space == SHRINE
}

// Coordinates are in the same Y-up metres as the rendered packs.
pub struct ZoneView {
    pub has_cloud_sea: bool,
    pub audio_preset: &'static str,
    pub falls: &'static [Vec3],
    pub lamps: &'static [Vec3],
    pub hearth: Option<Vec3>,
}

const SKY_LAMPS: &[Vec3] = &[
    Vec3::new(53.0, 2.85, 60.37),
    Vec3::new(67.0, 2.85, 60.37),
    Vec3::new(55.8, 4.42, -4.09),
    Vec3::new(62.2, 4.42, -4.09),
    Vec3::new(48.58, 2.82, 39.74),
    Vec3::new(53.42, 2.82, 39.74),
    Vec3::new(50.789, 1.454, 62.12),
    Vec3::new(41.45, 2.77, 44.0),
    Vec3::new(41.45, 2.77, 51.26),
    Vec3::new(72.58, 2.77, 44.0),
    Vec3::new(72.58, 2.77, 51.26),
    Vec3::new(44.563, 5.04, 44.0),
    Vec3::new(47.676, 4.596, 44.0),
    Vec3::new(50.789, 4.596, 44.0),
    Vec3::new(53.902, 5.04, 44.0),
    Vec3::new(57.015, 5.93, 44.0),
    Vec3::new(60.128, 5.04, 44.0),
    Vec3::new(63.241, 4.596, 44.0),
    Vec3::new(66.354, 4.596, 44.0),
    Vec3::new(69.467, 5.04, 44.0),
    Vec3::new(72.58, 5.93, 44.0),
    Vec3::new(-35.351, 9.185, 49.966),
    Vec3::new(-55.897, 7.136, -14.703),
    Vec3::new(51.498, 4.074, -9.999),
    Vec3::new(19.97, 3.443, -12.574),
    Vec3::new(-74.372, 7.304, -16.763),
    Vec3::new(22.808, 3.474, -10.462),
    Vec3::new(34.211, 2.544, 23.961),
    Vec3::new(-66.036, 7.76, -27.328),
    Vec3::new(-51.258, 10.066, 37.355),
    Vec3::new(53.466, 4.02, -6.343),
    Vec3::new(15.184, 3.103, -13.91),
    Vec3::new(-23.54, 6.954, -40.236),
    Vec3::new(66.932, 5.989, -51.649),
    Vec3::new(-46.501, 7.96, 22.5),
    Vec3::new(68.023, 4.02, 4.008),
    Vec3::new(64.883, 6.06, -34.722),
    Vec3::new(-12.462, 3.611, -17.302),
    Vec3::new(63.091, 4.02, -5.814),
    Vec3::new(39.686, 5.042, -26.803),
    Vec3::new(51.468, 4.281, -14.139),
    Vec3::new(-63.069, 10.02, 53.35),
    Vec3::new(-11.003, 3.156, -3.002),
    Vec3::new(-74.103, 10.02, 46.204),
    Vec3::new(42.019, 3.756, -13.551),
    Vec3::new(-21.962, 7.436, -44.198),
    Vec3::new(-62.034, 7.841, 22.584),
    Vec3::new(64.442, 6.162, -32.016),
    Vec3::new(31.877, 3.866, -2.77),
    Vec3::new(-15.022, 6.048, -34.557),
    Vec3::new(63.837, 2.053, 27.077),
    Vec3::new(-72.612, 7.826, -40.528),
    Vec3::new(53.485, 2.12, 27.054),
    Vec3::new(66.606, 6.073, -44.292),
    Vec3::new(-70.469, 8.21, -56.867),
    Vec3::new(34.267, 5.293, -28.847),
    Vec3::new(15.038, 3.084, -2.408),
    Vec3::new(24.168, 3.399, 45.785),
    Vec3::new(22.016, 3.505, 34.958),
    Vec3::new(-43.724, 9.671, 35.66),
    Vec3::new(67.526, 3.464, 19.101),
    Vec3::new(30.509, 2.663, 31.475),
    Vec3::new(31.405, 2.403, 41.808),
    // Warm glass panes on the windmill, millhouse and inn facades.
    // Place the pool just outside the wall to light the threshold.
    Vec3::new(-64., 8.99, -13.27),
    Vec3::new(-63.3, 6.96, 10.37),
    Vec3::new(-58.7, 6.96, 10.37),
    Vec3::new(46.4, 1.96, 38.10),
    Vec3::new(55.6, 1.96, 38.10),
];

pub fn view(space: SpaceId) -> ZoneView {
    let audio_preset = descriptor(space).id;
    match space {
        ISLE => ZoneView {
            has_cloud_sea: true,
            audio_preset,
            lamps: SKY_LAMPS,
            falls: const { &[Vec3::new(-78.32, 4.61, -4.), Vec3::new(-34.54, 4.61, 20.42)] },
            hearth: Some(Vec3::new(47., 5.3, -44.)),
        },
        MAINLAND => ZoneView {
            has_cloud_sea: false,
            audio_preset,
            lamps: &[],
            falls: const { &[Vec3::new(1.48, -0.19, -2.24), Vec3::new(24., -0.35, 6.73)] },
            hearth: None,
        },
        _ => ZoneView {
            has_cloud_sea: false,
            audio_preset,
            lamps: &[],
            falls: &[],
            hearth: Some(position(sim_core::AUDIO_ANCHORS[3].1)),
        },
    }
}

pub fn timber_bridge(space: SpaceId, z_mm: i32) -> bool {
    island(space) || (mainland(space) && z_mm < -6000)
}

pub fn yaw(space: SpaceId) -> f32 {
    f32::from(descriptor(space).default_camera_yaw_deg).to_radians()
}

pub fn scene_space(isle_pack: bool, root: &str) -> SpaceId {
    if isle_pack {
        ISLE
    } else if root == "Interior_Shrine" {
        SHRINE
    } else {
        MAINLAND
    }
}

// Battle frames carry the encounter ID even before the peer is reconciled.
pub fn arena_space(b: &proto::BattleSnapshot) -> SpaceId {
    if encounter(ISLE, b.mob_id) {
        ISLE
    } else {
        MAINLAND
    }
}

pub fn encounter(space: SpaceId, id: u8) -> bool {
    match space {
        ISLE => {
            matches!(id, 17 | 18)
                || (sim_core::HOLLOW_ECHO.id..=sim_core::CRYPT_REHEARSAL).contains(&id)
        }
        MAINLAND => usize::from(id) < sim_core::ROAMING_MOBS.len(),
        _ => false,
    }
}

pub fn location(space: SpaceId, region: RegionId, locale: i18n::Locale) -> &'static str {
    let key = match space {
        MAINLAND => ["region_valdoria", "region_solmere", "region_aethelwood"][region as usize],
        ISLE => return descriptor(space).display_name,
        _ => "shrine_interior_title",
    };
    crate::locales::translate(locale, key)
}

// Radar and full-size SVGs share north-up coordinates and a single live marker.
pub fn projection(space: SpaceId) -> (f32, f32, f32) {
    match space {
        MAINLAND => (540., 1040., 30.),
        SHRINE => (1260., 300., 53.),
        _ => (840., 740., 10.),
    }
}

pub fn has_lamps(space: SpaceId, group: usize) -> bool {
    match space {
        ISLE => false,
        SHRINE => group == 3,
        _ => group < 3,
    }
}

// Regional weights drive sky, ambient light, drifting motes and spatial audio.
pub fn biome(space: SpaceId, pos: Vec3) -> [f32; 4] {
    let preset = descriptor(space).sky_preset;
    if preset == descriptor(ISLE).sky_preset {
        return [0.55, 0.45, 0., 0.];
    }
    if preset == descriptor(SHRINE).sky_preset {
        return [0., 0., 0., 1.];
    }
    let weights = sim_core::continent_map::REGION_CENTERS.map(|(_, center)| {
        let d = (pos - position(center)).with_y(0.).length_squared();
        1. / (25. + d).powi(2)
    });
    let total = weights.iter().sum::<f32>();
    [
        weights[0] / total,
        weights[1] / total,
        weights[2] / total,
        0.,
    ]
}

#[test]
fn cloud_sea_and_audio_follow_the_same_zone_as_the_emitters() {
    for (space, preset, sky) in [
        (ISLE, "dawnbreak", true),
        (MAINLAND, "exterior", false),
        (SHRINE, "shrine_interior", false),
    ] {
        let v = view(space);
        assert_eq!(v.has_cloud_sea, sky);
        assert_eq!(v.audio_preset, preset);
        assert_eq!(v.falls.is_empty(), interior(space));
        assert_eq!(v.hearth.is_some(), !mainland(space));
    }
}

pub fn enemy_level(mob: u8, kind: Option<sim_core::MobKind>) -> u32 {
    use sim_core::MobKind::{
        BellPup, Briarback, ChalkBeetle, CloisterSentinel, EchoWisp, HollowEcho, Latchback,
        ThornSprout, WildBellHound,
    };
    match kind {
        Some(HollowEcho | BellPup) => 1,
        Some(EchoWisp | ThornSprout) => 2,
        Some(Briarback | WildBellHound | ChalkBeetle) => 3,
        Some(CloisterSentinel) => 4,
        Some(Latchback) if mob == sim_core::CRYPT_REHEARSAL => 2,
        Some(Latchback) => 5,
        _ => u32::from(mob / 2 + 1),
    }
}

pub fn species(kind: u8) -> Option<&'static str> {
    [
        "Hollow Echo",
        "Echo Wisp",
        "Thorn Sprout",
        "Briarback",
        "Bell Pup",
        "Wild Bell Hound",
        "Chalk Beetle",
        "Cloister Sentinel",
        "Latchback",
        "Bell-Archon",
        "Bronze Sentinel",
        "Tide Lurker",
        "Thorn Stalker",
        "Belfry Echo",
    ]
    .get(usize::from(
        kind.checked_sub(sim_core::MobKind::HollowEcho as u8)?,
    ))
    .copied()
}

pub fn ripple_anchor(space: SpaceId, p: Vec3) -> Vec3 {
    use crate::camera::{meters, millimeters};
    let (x, z) = (millimeters(p.x), millimeters(p.z));
    for (dx, dz) in [(0, 0), (360, 0), (-360, 0), (0, 360), (0, -360)] {
        if sim_core::FreeWorldMap::surface_at_mm(space, x + dx, z + dz)
            == kernel::SurfaceKind::Water
        {
            let h = if island(space) {
                4.61
            } else if p.z < -15. && p.x.abs() < 3. {
                0.1
            } else if (p.z - 3.).abs() < 6. && p.x.abs() < 3. {
                -0.19
            } else {
                -0.35
            };
            return Vec3::new(meters(x + dx), h, meters(z + dz));
        }
    }
    p
}

#[test]
fn sanctuary_encounters_and_all_districts_share_the_grid() {
    let mut b = crate::world_state::tests::encounter();
    for id in 0..=16 {
        b.mob_id = id;
        assert_eq!(encounter(ISLE, id), (6..=15).contains(&id));
        assert_eq!(arena_space(&b) == ISLE, encounter(ISLE, id));
        assert_eq!(encounter(MAINLAND, id), id < 6);
        assert!(!encounter(SHRINE, id));
    }
    let (x, z, k) = projection(ISLE);
    for (px, pz, c, r) in [
        (-64., 42., 32., 218.),
        (-48., -4., 64., 126.),
        (-49., -48., 62., 38.),
        (47., -45., 254., 44.),
        (1., -13., 162., 108.),
        (58., 2., 276., 138.),
        (61., 48., 282., 230.),
    ] {
        assert_eq!((x + px * k, z + pz * k), (40. + 5. * c, 70. + 5. * r));
    }
}
