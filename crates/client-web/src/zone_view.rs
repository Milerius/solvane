//! Map sim-core's wire spaces to client presentation and scene assets.
use crate::world_state::position;
use bevy_math::Vec3;
use kernel::{RegionId, SpaceId, WorldPos};
use sim_core::{
    continent_map::REGION_CENTERS,
    zone_registry::{ZoneDescriptor, zone_descriptor},
};

pub const fn descriptor(space: SpaceId) -> &'static ZoneDescriptor {
    zone_descriptor(space)
}

#[cfg(test)]
pub const NAVE: SpaceId = SpaceId::Nave;
pub const MAINLAND: SpaceId = SpaceId::Exterior;
pub const ISLE: SpaceId = SpaceId::Dawnbreak;
pub const SHRINE: SpaceId = SpaceId::ShrineInterior;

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

const fn metres(p: WorldPos) -> Vec3 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "World coordinates stay below 1 km"
    )]
    const fn at(mm: i32) -> f32 {
        mm as f32 * 0.001
    }
    Vec3::new(at(p.x_mm), at(p.y_mm), at(p.z_mm))
}

const fn count(groups: &[&[WorldPos]]) -> usize {
    let (mut n, mut i) = (0, 0);
    while i < groups.len() {
        n += groups[i].len();
        i += 1;
    }
    n
}

const fn lit<const N: usize>(groups: &[&[WorldPos]]) -> [Vec3; N] {
    let mut lamps = [Vec3::ZERO; N];
    let (mut n, mut i) = (0, 0);
    while i < groups.len() {
        let mut j = 0;
        while j < groups[i].len() {
            lamps[n] = metres(groups[i][j]);
            n += 1;
            j += 1;
        }
        i += 1;
    }
    lamps
}

// The export lists Valdoria, Solmere and Aethelwood, then the Guild Hall.
const FIXTURES: (&[&[WorldPos]], &[&[WorldPos]]) = sim_core::LANTERN_POSITIONS.split_at(3);
const MAINLAND_LAMPS: [Vec3; count(FIXTURES.0)] = lit(FIXTURES.0);
const HALL_LAMPS: [Vec3; count(FIXTURES.1)] = lit(FIXTURES.1);
// The cascade lands south of its lip. The surf rises at its own anchor.
const MAINLAND_FALLS: [Vec3; 2] = {
    let [(_, lip), (_, surf), ..] = sim_core::AUDIO_ANCHORS;
    let lip = metres(lip);
    [Vec3::new(lip.x, lip.y - 1.31, lip.z + 1.08), metres(surf)]
};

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
            lamps: &MAINLAND_LAMPS,
            falls: &MAINLAND_FALLS,
            hearth: None,
        },
        _ => ZoneView {
            has_cloud_sea: false,
            audio_preset,
            lamps: &HALL_LAMPS,
            falls: &[],
            hearth: Some(position(sim_core::AUDIO_ANCHORS[3].1)),
        },
    }
}

/// The northern span has oak planks. On any exported map it lies past the first
/// quarter of the way from the home region to the canopy.
pub fn timber_bridge(space: SpaceId, z_mm: i32) -> bool {
    const HOME: i32 = REGION_CENTERS[0].1.z_mm;
    const SPAN: i32 = HOME + (REGION_CENTERS[2].1.z_mm - HOME) / 4;
    island(space) || (mainland(space) && z_mm < SPAN)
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
        MAINLAND => sim_core::mainland_mob(id).is_some(),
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

/// Scale any mainland into the chart's land area and center its short side.
/// `fitChart` in ui/cartography.js draws the same frame.
const fn fit(size: [f32; 2], corner: [f32; 2]) -> (f32, f32, f32) {
    let scale = (1440. / size[0]).min(1260. / size[1]);
    (
        840. - scale * (corner[0] + size[0] * 0.5),
        740. - scale * (corner[1] + size[1] * 0.5),
        scale,
    )
}

const CONTINENT: (f32, f32, f32) = {
    use sim_core::{CELL_SIZE_MM, GRID_DEPTH, GRID_WIDTH, ORIGIN_X_MM, ORIGIN_Z_MM};
    let size = metres(WorldPos {
        x_mm: GRID_WIDTH as i32 * CELL_SIZE_MM,
        y_mm: 0,
        z_mm: GRID_DEPTH as i32 * CELL_SIZE_MM,
    });
    let origin = metres(WorldPos {
        x_mm: ORIGIN_X_MM,
        y_mm: 0,
        z_mm: ORIGIN_Z_MM,
    });
    fit([size.x, size.z], [origin.x, origin.z])
};

// Radar and full-size SVGs share north-up coordinates and a single live marker.
pub fn projection(space: SpaceId) -> (f32, f32, f32) {
    match space {
        MAINLAND => CONTINENT,
        SHRINE => (1260., 300., 53.),
        _ => (840., 740., 10.),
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
    let weights = REGION_CENTERS.map(|(_, center)| {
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
        if let Some(level) = sim_core::FreeWorldMap::water_level_mm(space, x + dx, z + dz) {
            return Vec3::new(meters(x + dx), meters(level), meters(z + dz));
        }
    }
    p
}

#[test]
fn the_mainland_view_follows_whatever_map_was_exported() {
    use sim_core::{FreeWorldMap as Map, LANTERN_POSITIONS};
    for id in 0..=40 {
        assert_eq!(
            encounter(MAINLAND, id),
            sim_core::mainland_mob(id).is_some()
        );
    }
    let glow = |groups: &[&[kernel::WorldPos]]| -> Vec<Vec3> {
        groups.concat().into_iter().map(position).collect()
    };
    assert_eq!(view(MAINLAND).lamps, glow(&LANTERN_POSITIONS[..3]));
    assert_eq!(view(SHRINE).lamps, glow(&LANTERN_POSITIONS[3..]));
    for (region, center) in REGION_CENTERS {
        let canopy = region == RegionId::Aethelwood;
        assert_eq!(timber_bridge(MAINLAND, center.z_mm), canopy);
    }
    for (fall, (_, source)) in view(MAINLAND).falls.iter().zip(sim_core::AUDIO_ANCHORS) {
        assert!((*fall - position(source)).with_y(0.).length() < 2.);
    }
    // A splash lies on its own pool, never on a height kept for the old map.
    let mut pools = std::collections::BTreeSet::new();
    let columns = 0..sim_core::GRID_WIDTH;
    for cell in (0..sim_core::GRID_DEPTH).flat_map(|row| columns.clone().map(move |x| (x, row))) {
        let (x, z) = Map::cell_center_mm(MAINLAND, cell.0, cell.1);
        if let Some(level) = Map::water_level_mm(MAINLAND, x, z) {
            let pool = Vec3::from([x, level, z].map(crate::camera::meters));
            assert_eq!(ripple_anchor(MAINLAND, pool.with_y(9.)).y, pool.y);
            pools.insert(level);
        }
    }
    assert!(pools.len() > 2, "sea, pond and spring differ");
}

#[test]
fn the_chart_fits_any_mainland_grid() {
    let cell = crate::camera::meters(sim_core::CELL_SIZE_MM);
    let [width, depth] = [sim_core::GRID_WIDTH, sim_core::GRID_DEPTH].map(f32::from);
    let far = Vec3::new(width, 0., depth) * cell;
    let near = position(kernel::WorldPos {
        x_mm: sim_core::ORIGIN_X_MM,
        y_mm: 0,
        z_mm: sim_core::ORIGIN_Z_MM,
    });
    let (x, z, k) = projection(MAINLAND);
    for corner in [near, near + far] {
        let (x, z) = (x + corner.x * k, z + corner.z * k);
        assert!((119.9..1560.1).contains(&x) && (109.9..1370.1).contains(&z));
    }
    assert_eq!(fit([48., 42.], [-14., -31.]), (540., 1040., 30.));
    assert_eq!(fit([240., 210.], [-98., -134.]), (708., 914., 6.));
    assert_eq!(fit([100., 210.], [0., 0.]), (540., 110., 6.));
}

#[test]
fn sanctuary_encounters_and_all_districts_share_the_grid() {
    let mut b = crate::world_state::tests::encounter();
    for id in 0..=16 {
        b.mob_id = id;
        assert_eq!(encounter(ISLE, id), (6..=15).contains(&id));
        assert_eq!(arena_space(&b) == ISLE, encounter(ISLE, id));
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
