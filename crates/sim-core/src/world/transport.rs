//! Deterministic transport and validated changes of coordinate space.

use bevy_ecs::prelude::{In, MessageWriter, Query, Resource, World};
use kernel::{CharId, RegionId, SkiffPhase, SpaceId, SurfaceKind, WorldPos};
use sim_math::lerp_i32_permille;

use super::{
    ActorIdentity, FreeWorldMap as Map, Locomotion, SpaceMembership, Travel, WorldEvent,
    WorldTransform, is_bot_id, motion::facing, player_mut,
};
use crate::continent_map::{
    SHRINE_ENTRANCE_POS, SHRINE_EXIT_POS, SKIFF_AETHELWOOD_DOCK, SKIFF_AETHELWOOD_WATER,
    SKIFF_AETHELWOOD_YAW, SKIFF_SOLMERE_DOCK, SKIFF_SOLMERE_WATER, SKIFF_SOLMERE_YAW,
    SKIFF_WAYPOINTS, WAYSTONES,
};

const DOCK_MS: u16 = 4000;
const SAIL_MS: u16 = 12000;
const LEG_MS: u16 = DOCK_MS + SAIL_MS;

/// Authoritative pose and clock for the room's Suntide Skiff.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkiffState {
    /// Hull pivot at water level.
    pub pos: WorldPos,
    /// Bow heading measured from +Z towards +X.
    pub yaw_mrad: i16,
    /// Current stop or direction of travel.
    pub phase: SkiffPhase,
    /// Time left to board or leave, zero at sea.
    pub dock_remaining_ms: u16,
    elapsed_ms: u16,
}

impl Default for SkiffState {
    fn default() -> Self {
        Self {
            pos: SKIFF_SOLMERE_WATER,
            yaw_mrad: SKIFF_SOLMERE_YAW,
            phase: SkiffPhase::DockedSolmere,
            dock_remaining_ms: DOCK_MS,
            elapsed_ms: 0,
        }
    }
}

impl SkiffState {
    pub(super) fn advance(&mut self, dt_ms: u16) -> Self {
        let cycle = 2 * LEG_MS;
        self.elapsed_ms = (self.elapsed_ms + dt_ms % cycle) % cycle;
        let returning = self.elapsed_ms >= LEG_MS;
        let time = self.elapsed_ms % LEG_MS;
        self.dock_remaining_ms = DOCK_MS.saturating_sub(time);
        (self.phase, self.pos, self.yaw_mrad) = if time >= DOCK_MS {
            let (pos, yaw) = sail(time - DOCK_MS, returning);
            let phase = if returning {
                SkiffPhase::SailingToSolmere
            } else {
                SkiffPhase::SailingToAethelwood
            };
            (phase, pos, yaw)
        } else if returning {
            (
                SkiffPhase::DockedAethelwood,
                SKIFF_AETHELWOOD_WATER,
                SKIFF_AETHELWOOD_YAW,
            )
        } else {
            (
                SkiffPhase::DockedSolmere,
                SKIFF_SOLMERE_WATER,
                SKIFF_SOLMERE_YAW,
            )
        };
        *self
    }

    fn dock(self) -> Option<WorldPos> {
        match self.phase {
            SkiffPhase::DockedSolmere => Some(SKIFF_SOLMERE_DOCK),
            SkiffPhase::DockedAethelwood => Some(SKIFF_AETHELWOOD_DOCK),
            _ => None,
        }
    }
}

// Uniform Catmull-Rom as in the Blender clearance check. Evaluate position
// and derivative together in doubled millimeters, extrapolating end tangents.
fn spline(a: Option<i32>, b: i32, c: i32, d: Option<i32>, permille: u16) -> (i32, i32) {
    let a = a.unwrap_or(2 * b - c);
    let d = d.unwrap_or(2 * c - b);
    let linear = c - a;
    let quad = 2 * a - 5 * b + 4 * c - d;
    let cubic = d - a + 3 * (b - c);
    let scale = |v| lerp_i32_permille(0, v, permille);
    let position = b + scale(linear + scale(quad + scale(cubic))) / 2;
    let tangent = linear + scale(2 * quad + scale(3 * cubic));
    (position, tangent)
}

fn sail(ms: u16, returning: bool) -> (WorldPos, i16) {
    let route = |i: usize| match i {
        0 => SKIFF_SOLMERE_WATER,
        7 => SKIFF_AETHELWOOD_WATER,
        _ => SKIFF_WAYPOINTS[i - 1],
    };
    let time = if returning { SAIL_MS - ms } else { ms };
    // Seven equal spans. The reverse departure uses the end of the last span.
    let progress = u16::try_from(u32::from(time) * 7000 / u32::from(SAIL_MS)).unwrap_or_default();
    let segment = (progress / 1000).min(6);
    let span = usize::from(segment);
    let t = progress - segment * 1000;
    let axis = |coord: fn(WorldPos) -> i32| {
        spline(
            span.checked_sub(1).map(|i| coord(route(i))),
            coord(route(span)),
            coord(route(span + 1)),
            (span < 6).then(|| coord(route(span + 2))),
            t,
        )
    };
    let (x_mm, dx) = axis(|p| p.x_mm);
    let (z_mm, dz) = axis(|p| p.z_mm);
    let yaw = if returning {
        facing(-dx, -dz)
    } else {
        facing(dx, dz)
    };
    (
        WorldPos {
            x_mm,
            y_mm: SKIFF_SOLMERE_WATER.y_mm,
            z_mm,
        },
        yaw,
    )
}

impl Travel<'_> {
    fn near(&self, point: WorldPos, radius: i64) -> bool {
        i64::from(self.pose.pos.x_mm - point.x_mm).pow(2)
            + i64::from(self.pose.pos.z_mm - point.z_mm).pow(2)
            <= radius.pow(2)
    }

    // Also called at intermediate centers when a long step spans multiple cells.
    pub(super) fn attune(&mut self) {
        if self.zone.space == SpaceId::Exterior {
            for (region, point) in WAYSTONES {
                if self.zone.attuned_mask & region.bit() == 0 && self.near(point, 3200) {
                    self.zone.attuned_mask |= region.bit();
                }
            }
        }
    }

    pub(super) fn update_region(&mut self) {
        self.zone.region = Map::region_in(self.zone.space, self.pose.pos.x_mm, self.pose.pos.z_mm);
        self.attune();
    }

    fn stop(&mut self) {
        self.gait.pending_steer = None;
        self.gait.waypoints.clear();
        self.gait.steer_x = 0;
        self.gait.steer_z = 0;
        self.gait.moving = false;
    }

    pub(super) fn arrive(&mut self, space: SpaceId, pos: WorldPos) {
        self.stop();
        self.gait.aboard_skiff = false;
        if space != SpaceId::Exterior {
            self.gait.dismount();
        }
        self.zone.space = space;
        self.pose.pos = pos;
        self.pose.surface = Map::surface_at_mm(space, pos.x_mm, pos.z_mm);
        self.update_region();
    }

    pub(super) fn ride(&mut self, skiff: SkiffState) {
        self.pose.pos = WorldPos {
            y_mm: skiff.pos.y_mm + 250,
            ..skiff.pos
        };
        self.pose.surface = SurfaceKind::Wood;
        self.pose.yaw_mrad = skiff.yaw_mrad;
    }
}

/// Travel to the walkable apron one meter in front of an attuned arch.
pub fn warp_waystone(world: &mut World, id: CharId, target: RegionId) -> Result<(), &'static str> {
    let mut player = player_mut(world, id).ok_or("world_join_first")?;
    if player.zone.space != SpaceId::Exterior
        || player.gait.aboard_skiff
        || player.zone.attuned_mask & target.bit() == 0
    {
        return Err("waystone_locked");
    }
    let arch = WAYSTONES[target as usize].1;
    let space = SpaceId::Exterior;
    let (x, z) = Map::nearest_walkable_cell(space, arch.x_mm, arch.z_mm + 1000)
        .ok_or("world_out_of_bounds")?;
    let (x_mm, z_mm) = Map::cell_center_mm(space, x, z);
    let y_mm = Map::sample_height_mm(space, x_mm, z_mm);
    player.arrive(space, WorldPos { x_mm, y_mm, z_mm });
    Ok(())
}

/// Cross the shrine threshold, preserving the exact exterior return position.
pub fn toggle_shrine_door(world: &mut World, id: CharId) -> Result<SpaceId, &'static str> {
    world
        .run_system_cached_with(crossing, (id, Crossing::Shrine))
        .map_err(|_| "world_join_first")?
}

enum Crossing {
    Shrine,
    DawnSkiff { to_mainland: bool },
}

fn crossing(
    In((char_id, route)): In<(CharId, Crossing)>,
    mut actors: Query<(
        &ActorIdentity,
        &mut SpaceMembership,
        &mut WorldTransform,
        &mut Locomotion,
    )>,
    mut writer: MessageWriter<WorldEvent>,
) -> Result<SpaceId, &'static str> {
    let (_, mut zone, mut pose, mut gait) = actors
        .iter_mut()
        .find(|(actor, ..)| actor.char_id == char_id && !is_bot_id(char_id))
        .ok_or("world_join_first")?;
    let from = zone.space;
    let mut player = Travel {
        zone: &mut zone,
        pose: &mut pose,
        gait: &mut gait,
    };
    match route {
        Crossing::Shrine => shrine(&mut player)?,
        Crossing::DawnSkiff { to_mainland } => {
            check_departure(&player, to_mainland)?;
            if to_mainland {
                let zone = crate::zone_descriptor(SpaceId::Exterior);
                player.arrive(zone.space, zone.default_spawn);
            } else {
                player.arrive(
                    crate::zone_registry::starting_zone(true).space,
                    crate::dawnbreak_map::JETTY,
                );
            }
        }
    }
    let to = player.zone.space;
    writer.write(WorldEvent::ZoneChanged { char_id, from, to });
    Ok(to)
}

fn shrine(player: &mut Travel<'_>) -> Result<(), &'static str> {
    match player.zone.space {
        SpaceId::Exterior
            if !player.gait.aboard_skiff && player.near(SHRINE_ENTRANCE_POS, 2600) =>
        {
            player.zone.return_exterior_pos = player.pose.pos;
            let shrine = crate::zone_descriptor(SpaceId::ShrineInterior);
            player.arrive(shrine.space, shrine.default_spawn);
        }
        SpaceId::ShrineInterior if player.near(SHRINE_EXIT_POS, 2600) => {
            let doorstep = player.zone.return_exterior_pos;
            player.arrive(SpaceId::Exterior, doorstep);
        }
        _ => return Err("travel_too_far"),
    }
    Ok(())
}

/// Board or disembark only at the current dock. Returns the new riding state.
pub fn toggle_skiff_boarding(world: &mut World, id: CharId) -> Result<bool, &'static str> {
    let skiff = *world.resource::<SkiffState>();
    let mut player = player_mut(world, id).ok_or("world_join_first")?;
    let dock = skiff.dock().ok_or("skiff_sailing")?;
    if player.gait.aboard_skiff {
        player.arrive(SpaceId::Exterior, dock);
    } else {
        if player.zone.space != SpaceId::Exterior || !player.near(dock, 3200) {
            return Err("travel_too_far");
        }
        player.stop();
        player.gait.dismount();
        player.gait.aboard_skiff = true;
        player.ride(skiff);
        player.update_region();
    }
    Ok(player.gait.aboard_skiff)
}

/// Stop at the departure point while the room commits a landing receipt.
pub fn prepare_dawn_skiff(
    world: &mut World,
    id: CharId,
    to_mainland: bool,
) -> Result<(), &'static str> {
    let mut hero = player_mut(world, id).ok_or("world_join_first")?;
    check_departure(&hero, to_mainland)?;
    hero.stop();
    Ok(())
}

fn check_departure(hero: &Travel<'_>, to_mainland: bool) -> Result<(), &'static str> {
    let departure = if to_mainland {
        hero.zone.space == crate::zone_registry::starting_zone(true).space
            && crate::dawnbreak_map::FIXTURES[2].contains(hero.pose.pos)
    } else {
        hero.zone.space == SpaceId::Exterior
    };
    if !departure || hero.gait.aboard_skiff {
        return Err("travel_too_far");
    }
    Ok(())
}

/// Cross between the jetty and Valdoria's bridge medallion. Return via the Atlas.
pub fn travel_dawnbreak(
    world: &mut World,
    id: CharId,
    to_mainland: bool,
) -> Result<(), &'static str> {
    world
        .run_system_cached_with(crossing, (id, Crossing::DawnSkiff { to_mainland }))
        .map_err(|_| "world_join_first")??;
    Ok(())
}

/// Restore a validated return pose. A live combat lease owns the anchor.
pub fn restore_position(
    world: &mut World,
    id: CharId,
    space: SpaceId,
    pos: WorldPos,
    yaw: i16,
    attuned: u8,
) -> Option<super::WorldPeerState> {
    let leased = world.resource::<super::CombatRoom>().battle(id).is_some();
    let mut actor = player_mut(world, id)?;
    if !leased {
        if Map::world_to_cell(space, pos.x_mm, pos.z_mm).is_none()
            || !Map::surface_at_mm(space, pos.x_mm, pos.z_mm).is_walkable()
        {
            return None;
        }
        actor.zone.attuned_mask = attuned;
        actor.arrive(space, pos);
    }
    actor.pose.yaw_mrad = yaw;
    super::player_state(world, id)
}
