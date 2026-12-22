//! Snapshot-backed transport and proximity actions in the active coordinate space.
use super::{State, StateMut, position, radians};
use bevy_math::Vec3;
use kernel::{RegionId, SkiffPhase, WorldPos};
use proto::SkiffSnapshot;
use sim_core::continent_map as map;
use std::f32::consts::{PI, TAU};

pub struct Skiff {
    pub snapshot: SkiffSnapshot,
    pub pos: Vec3,
    pub yaw: f32,
    from: Vec3,
}

impl Skiff {
    pub fn new(snapshot: SkiffSnapshot) -> Self {
        let pos = position(snapshot.pos);
        Self {
            snapshot,
            pos,
            yaw: radians(snapshot.yaw_mrad),
            from: pos,
        }
    }

    pub fn update(&mut self, snapshot: SkiffSnapshot) {
        self.from = self.pos;
        self.snapshot = snapshot;
    }

    pub fn advance(&mut self, fraction: f32, dt: f32) {
        self.pos = self.from.lerp(position(self.snapshot.pos), fraction);
        let turn = (radians(self.snapshot.yaw_mrad) - self.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += turn * (1. - (-12. * dt).exp());
    }

    pub fn deck(&self) -> Vec3 {
        self.pos + Vec3::Y * 0.25
    }

    // Separate passengers visually while keeping the local hero over the
    // authoritative pivot. Leave room for the centerline mast and aft cargo.
    pub fn passenger(&self, seat: usize) -> Vec3 {
        const SPOTS: [(f32, f32); 6] = [
            (0., 0.),
            (0.48, 0.12),
            (-0.48, 0.12),
            (0.37, -0.52),
            (-0.28, -0.52),
            (0.49, 0.65),
        ];
        let (x, z) = SPOTS[seat % SPOTS.len()];
        let (sin, cos) = self.yaw.sin_cos();
        self.deck() + Vec3::new(x * cos + z * sin, 0., z * cos - x * sin)
    }

    fn dock(&self) -> Option<WorldPos> {
        match self.snapshot.phase {
            SkiffPhase::DockedSolmere => Some(map::SKIFF_SOLMERE_DOCK),
            SkiffPhase::DockedAethelwood => Some(map::SKIFF_AETHELWOOD_DOCK),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Poi {
    WaystoneArch,
    ShrineDoor,
    Skiff,
    Site(u8),
    Workshop(u8),
    Challenge(u8),
    Join(u8),
    Harvest(u8),
    AncientOak,
    Waterfall,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Deny,
    Waystone,
    Door,
    Bell,
    Harvest,
    Emote,
}

impl State<'_> {
    // The first three rigid roots patrol. Only the Tally Altar stays put.
    pub fn sites(&self) -> impl Iterator<Item = (u8, Vec3, f32, bool)> {
        let altar = super::ground(crate::zone_view::MAINLAND, super::TALLY_ALTAR);
        (0..)
            .zip(&self.peers.guides)
            .map(|(id, g)| (id, g.pos, g.yaw, g.walking))
            .chain(std::iter::once((3, altar, 0.4, false)))
    }

    // All four sites share approach space with older interactions. Compare
    // against the same targets for the F key, button text and pointer action.
    pub fn near_stand(&self, x: i32, z: i32) -> bool {
        !self.hero.local.aboard
            && sim_core::zone_registry::within_reach(
                self.net.authoritative,
                WorldPos {
                    x_mm: x,
                    y_mm: 0,
                    z_mm: z,
                },
            )
    }

    /// Story props are wider than work surfaces, and three of them walk.
    pub fn near_story(&self, x: i32, z: i32) -> bool {
        !self.hero.local.aboard
            && sim_core::story_in_reach(
                self.zone.space,
                (x, z),
                self.net.authoritative,
                self.net.tick,
                0,
            )
    }

    pub fn interaction(&self) -> Option<Poi> {
        if self.combat.room.is_some() {
            return None;
        }
        if !self.net.online
            || self.combat.battle.is_some()
            || self.hero.preview.is_some()
            || self.net.pending_travel.is_some()
            || self.combat.tactics.pending.is_some()
        {
            return None;
        }
        if crate::zone_view::island(self.zone.space) {
            return self.island_interaction();
        }
        if self.hero.local.aboard || !crate::zone_view::mainland(self.zone.space) {
            return self.zone.poi;
        }
        let hatch = map::WAYSTONES[0].1;
        if self.near_stand(hatch.x_mm, hatch.z_mm)
            && (self.hero.local.pos - position(hatch))
                .with_y(0.)
                .length_squared()
                <= 2.25
        {
            return Some(Poi::Site(19));
        }
        let mut closest = f32::INFINITY;
        let mut action = None;
        let mut consider = |p: Vec3, target: Poi| {
            let d = self.hero.local.pos.distance_squared(p);
            if d < closest {
                closest = d;
                action = Some(target);
            }
        };
        match self.zone.poi {
            Some(Poi::Skiff) => consider(position(self.zone.skiff.dock()?), Poi::Skiff),
            Some(Poi::ShrineDoor) => consider(position(map::SHRINE_ENTRANCE_POS), Poi::ShrineDoor),
            Some(Poi::WaystoneArch) => {
                for (_, p) in map::WAYSTONES {
                    consider(position(p), Poi::WaystoneArch);
                }
            }
            _ => {}
        }
        if let Some(id) = self.harvest_target() {
            consider(
                position(sim_core::HARVEST_NODES[usize::from(id)].pos),
                Poi::Harvest(id),
            );
        }
        if let Some(id) = self.challenge()
            && let Some(m) = self.combat.mobs.iter().find(|m| m.id == id)
        {
            consider(
                position(m.pos),
                if m.in_combat {
                    Poi::Join(id)
                } else {
                    Poi::Challenge(id)
                },
            );
        }
        let bridge = position(sim_core::SPAWN_POS);
        if self.hero.local.pos.distance_squared(bridge) <= 2.25 {
            consider(bridge, Poi::Site(8));
        }
        for (id, p, _, _) in self.sites() {
            if p.distance_squared(self.hero.local.pos) <= 9. {
                consider(p, Poi::Site(id));
            }
        }
        action
    }

    pub fn can_warp(&self, region: RegionId) -> bool {
        self.net.online
            && crate::zone_view::mainland(self.zone.space)
            && !self.hero.local.aboard
            && self.net.pending_travel.is_none()
            && self.zone.mask & region.bit() != 0
            && self.zone.region != region
    }

    // Keep travel available independently of sites overlapping a pier or arch.
    pub fn harvest_target(&self) -> Option<u8> {
        use crate::camera::millimeters;
        if !self.net.online || self.hero.local.aboard {
            return None;
        }
        let p = self.hero.local.pos;
        let pos = WorldPos {
            x_mm: millimeters(p.x),
            y_mm: millimeters(p.y),
            z_mm: millimeters(p.z),
        };
        sim_core::harvest_sites(self.zone.space)
            .iter()
            .filter(|n| self.zone.harvest_ready_mask & (1 << n.id) != 0)
            .filter_map(|n| Some((n.distance_in_reach(pos)?, n.id)))
            .min()
            .map(|(_, id)| id)
    }

    pub fn nearby(&self) -> Option<Poi> {
        let near = |p, r: f32| {
            (self.hero.local.pos - position(p))
                .with_y(0.)
                .length_squared()
                <= r * r
        };
        if crate::zone_view::interior(self.zone.space) {
            return near(map::SHRINE_EXIT_POS, 2.6).then_some(Poi::ShrineDoor);
        }
        if crate::zone_view::island(self.zone.space) {
            return self.island_nearby().map(|(poi, _)| poi);
        }
        let dock = self.zone.skiff.dock();
        if self.hero.local.aboard {
            return dock.map(|_| Poi::Skiff);
        }
        if dock.is_some_and(|p| near(p, 3.2)) {
            return Some(Poi::Skiff);
        }
        if near(map::SHRINE_ENTRANCE_POS, 2.6) {
            return Some(Poi::ShrineDoor);
        }
        if map::WAYSTONES.iter().any(|&(_, p)| near(p, 3.2)) {
            return Some(Poi::WaystoneArch);
        }
        if near(sim_core::CANOPY_PIVOT_MM, 2.4) {
            return Some(Poi::AncientOak);
        }
        near(sim_core::WATERFALL_POS, 2.9).then_some(Poi::Waterfall)
    }
}
impl StateMut<'_> {
    // Normalized regional weights for the sky, light, drifting motes and audio.
    pub fn atmosphere(&mut self, dt: f32) {
        let target = crate::zone_view::biome(self.zone.space, self.hero.local.pos);
        let k = 1. - (-5. * dt).exp();
        for (weight, goal) in self.zone.biome.iter_mut().zip(target) {
            *weight += (goal - *weight) * k;
        }
    }
}
