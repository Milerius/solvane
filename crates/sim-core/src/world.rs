//! Deterministic continent player simulation shared by the zone and the client.

mod bots;
mod components;
mod prediction;
mod routines;
mod schedule;
pub use components::player_state;
use components::{Actor, PeerQuery, Travel, change_class, human_entity, player_mut};
pub use components::{
    ActorIdentity, CombatLease, HeroVisual, Locomotion, SpaceMembership, WorldTransform,
};
pub use prediction::FreePlayer;
pub use routines::{NpcPose, NpcRoutine, npc_routine_poses};
pub use schedule::{
    SimSet, WorldEvent, build_world_schedule, commit_harvest, drain_world_events, stage_harvest,
    step_free_world, tick_peers, trigger_emote,
};
#[path = "world/combat/mod.rs"]
pub mod combat;
pub mod gameplay;
mod interest;
mod motion;
mod mounts;
mod navigation;
mod npcs;
mod transport;

use bevy_ecs::prelude::*;
use kernel::{
    CharId, ClassId, RegionId, SpaceId, SurfaceKind, WorldPos, mount::Ride, regalia::Regalia,
};
use mounts::gait_speed;
use serde::{Deserialize, Serialize};

pub use bots::{BOT_ID_START, BotSwarm, FreeWorld, MAX_BOTS, is_bot_id};
pub use combat::*;
pub use gameplay::*;
pub use interest::{SpatialIndex, snapshot_for_viewer};
pub use mounts::{equip_mount, restore_ride, toggle_mount};
pub use navigation::FreeWorldMap;
use navigation::PathScratch;
pub use npcs::{NPC_COUNT, STORY_GRACE_MM, npc_pose, story_in_reach};
pub use transport::{
    SkiffState, prepare_dawn_skiff, restore_position, toggle_shrine_door, toggle_skiff_boarding,
    travel_dawnbreak, warp_waystone,
};

const RUN_MM_S: u16 = 4400;
const WALK_MM_S: u16 = 2600;

/// Simulation time advances only through explicit steps.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FreeWorldClock {
    /// Number of simulated ticks.
    pub tick: u64,
}

/// Public portion of a character for peer snapshots.
#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldPeerState {
    /// Session's character identifier.
    pub char_id: CharId,
    /// Display name.
    pub name: String,
    /// Active hero.
    pub class: ClassId,
    /// Validated catalog selections, including the class in byte zero.
    pub appearance: [u8; 12],
    /// Head, weapon, offhand and cloak, including empty slots.
    pub equipment: [u8; 4],
    /// Authoritative position.
    pub pos: WorldPos,
    /// Active coordinate space.
    pub space: SpaceId,
    /// Exterior biome or the shrine's home region.
    pub region: RegionId,
    /// Visited waystones, indexed by region.
    pub attuned_mask: u8,
    /// Whether movement follows the skiff deck.
    pub aboard_skiff: bool,
    /// Facing in milliradians from +Z toward +X.
    pub yaw_mrad: i16,
    /// Ground material for footsteps.
    pub surface: SurfaceKind,
    /// Whether to play a locomotion animation.
    pub moving: bool,
    /// Equipped mount and saddle state.
    pub ride: Ride,
    /// Earned ornament and title, shown to everybody nearby.
    pub regalia: Regalia,
}

// Keep the destination string's allocation when refreshing a recycled wire row.
impl Clone for WorldPeerState {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            ..*self
        }
    }

    fn clone_from(&mut self, source: &Self) {
        let mut name = std::mem::take(&mut self.name);
        name.clone_from(&source.name);
        *self = Self { name, ..*source };
    }
}

/// Creates an empty, headless continent room at tick zero.
pub fn spawn_valdoria_world() -> World {
    let mut world = spawn_prediction_world();
    world.insert_resource(HarvestLedger::default());
    world.insert_resource(EmoteLedger::default());
    world.insert_resource(CombatRoom::default());
    world.insert_resource(BotSwarm::default());
    routines::spawn(&mut world);
    world
}

/// Motion-only simulation for local prediction. Awards and phrases arrive via snapshots.
pub fn spawn_prediction_world() -> World {
    let mut world = World::new();
    world.insert_resource(FreeWorldClock { tick: 0 });
    world.insert_resource(SkiffState::default());
    schedule::install(&mut world);
    world
}

/// Spawns at the exported location. Adding the same ID twice returns its current state.
///
/// # Panics
/// The caller must supply a human ID outside the reserved bot range.
pub fn add_free_player(
    world: &mut World,
    char_id: CharId,
    name: String,
    class: ClassId,
) -> WorldPeerState {
    assert!(!is_bot_id(char_id), "reserved bot character ID");
    let class = if class.playable() {
        class
    } else {
        ClassId::AEGISWARDEN
    };
    spawn_player(
        world,
        char_id,
        name,
        kernel::dye_catalog::default_appearance(class).to_bytes(),
        None,
        false,
    )
}

/// Spawn a roster character only after validating the whole record.
pub fn add_free_player_with_appearance(
    world: &mut World,
    char_id: CharId,
    name: String,
    appearance: [u8; 12],
    equipment: Option<[u8; 4]>,
) -> Result<WorldPeerState, &'static str> {
    add_roster_player(world, char_id, name, appearance, equipment, false)
}

/// Spawn on the Dais for a new hero. A resumable encounter takes precedence.
pub fn add_roster_player(
    world: &mut World,
    char_id: CharId,
    name: String,
    appearance: [u8; 12],
    equipment: Option<[u8; 4]>,
    on_isle: bool,
) -> Result<WorldPeerState, &'static str> {
    if is_bot_id(char_id) {
        return Err("invalid_char_id");
    }
    validate_player_appearance(appearance, Some(&name))?;
    Ok(spawn_player(
        world, char_id, name, appearance, equipment, on_isle,
    ))
}

fn spawn_player(
    world: &mut World,
    char_id: CharId,
    name: String,
    appearance: [u8; 12],
    equipment: Option<[u8; 4]>,
    on_isle: bool,
) -> WorldPeerState {
    if let Some(player) = player_state(world, char_id) {
        return player;
    }
    let mut player = Actor::at_spawn(char_id, name, appearance, equipment);
    if on_isle {
        let zone = crate::zone_registry::starting_zone(true);
        player.travel().arrive(zone.space, zone.default_spawn);
        player.pose.yaw_mrad = 3142;
    }
    if let Some(mut room) = world.get_resource_mut::<CombatRoom>() {
        room.resume(&mut player);
    }
    let state = player.peer();
    world.spawn(player);
    state
}

/// Missing or corrupt initial gear falls back to the Order preset. Zero is a valid slot.
pub fn equipment_for_join(class: ClassId, equipment: Option<[u8; 4]>) -> [u8; 4] {
    equipment
        .filter(|&bytes| sim_math::is_valid_equipment_bytes(bytes))
        .unwrap_or_else(|| kernel::dye_catalog::default_equipment(class).to_bytes())
}

/// Removes the character and its pending input on disconnect.
pub fn remove_free_player(world: &mut World, id: CharId) {
    if let Some(entity) = human_entity(world, id) {
        if let Some(mut room) = world.get_resource_mut::<CombatRoom>() {
            room.disconnect(id);
        }
        world.despawn(entity);
    }
}

/// Replaces steering with a route to the nearest accessible cell. Returns XZ waypoints.
pub fn set_player_destination(
    world: &mut World,
    id: CharId,
    x_mm: i32,
    z_mm: i32,
) -> Vec<(i32, i32)> {
    try_set_player_destination(world, id, x_mm, z_mm).unwrap_or_default()
}

/// As above, distinguishing invalid requests from an already reached goal.
pub fn try_set_player_destination(
    world: &mut World,
    id: CharId,
    x_mm: i32,
    z_mm: i32,
) -> Result<Vec<(i32, i32)>, &'static str> {
    route(world, id, (x_mm, z_mm), true)
}

/// Set a committed route without allocating a second copy in millimeters.
pub fn queue_player_destination(
    world: &mut World,
    id: CharId,
    x_mm: i32,
    z_mm: i32,
) -> Result<(), &'static str> {
    route(world, id, (x_mm, z_mm), false).map(drop)
}

fn route(
    world: &mut World,
    id: CharId,
    dest: (i32, i32),
    project: bool,
) -> Result<Vec<(i32, i32)>, &'static str> {
    if is_bot_id(id) {
        return Err("world_join_first");
    }
    world
        .run_system_cached_with(plan_route, (id, dest, project))
        .map_err(|_| "world_join_first")?
}

fn plan_route(
    In((id, dest, project)): In<(CharId, (i32, i32), bool)>,
    mut actors: Query<
        (
            &ActorIdentity,
            &SpaceMembership,
            &WorldTransform,
            &mut Locomotion,
        ),
        With<CombatLease>,
    >,
    mut paths: Local<PathScratch>,
) -> Result<Vec<(i32, i32)>, &'static str> {
    let (_, zone, pose, mut gait) = actors
        .iter_mut()
        .find(|(actor, ..)| actor.char_id == id)
        .ok_or("world_join_first")?;
    gait.route(zone.space, pose.pos, dest, &mut paths, project)
}

/// Queue the latest steering vector for the next input phase. Zero cancels movement.
pub fn set_player_steering(world: &mut World, id: CharId, dir_x: i8, dir_z: i8) {
    if let Some(entity) = human_entity(world, id)
        && let Some(mut gait) = world.get_mut::<Locomotion>(entity)
    {
        gait.queue_steering(dir_x, dir_z);
    }
}

/// Sets the gait without interrupting the current route.
pub fn set_player_run_mode(world: &mut World, id: CharId, sprint: bool) {
    if let Some(entity) = human_entity(world, id)
        && let Some(mut gait) = world.get_mut::<Locomotion>(entity)
    {
        gait.set_run_mode(sprint);
    }
}

/// Validate an artisan action against the actual character, zone and exported stand.
pub fn workshop_in_reach(
    world: &mut World,
    id: CharId,
    station: u8,
) -> Result<&'static str, &'static str> {
    if world.resource::<CombatRoom>().battle(id).is_some() {
        return Err("combat_busy");
    }
    let player = player_mut(world, id).ok_or("world_join_first")?;
    let mainland = player.zone.space == SpaceId::Exterior;
    let station = if mainland {
        station.checked_sub(7).ok_or("harvest_unknown_node")?
    } else {
        station
    };
    let stand = crate::zone_descriptor(player.zone.space)
        .workshops
        .get(usize::from(station))
        .ok_or("harvest_unknown_node")?;
    let in_reach = if mainland {
        let p = player.pose.pos;
        crate::zone_registry::within_reach(p, stand.pos)
            && FreeWorldMap::surface_at_mm(player.zone.space, p.x_mm, p.z_mm).is_walkable()
    } else {
        stand.contains(player.pose.pos)
    };
    if player.gait.aboard_skiff || !in_reach {
        return Err("harvest_too_far");
    }
    Ok(stand.key)
}

/// Changes the displayed hero without resetting travel.
pub fn set_player_class(world: &mut World, id: CharId, class: ClassId) {
    if let Some(entity) = human_entity(world, id)
        && let Ok((mut actor, mut visual)) = world
            .query::<(&mut ActorIdentity, &mut HeroVisual)>()
            .get_mut(world, entity)
    {
        change_class(&mut actor, &mut visual, class);
    }
}

impl Travel<'_> {
    fn step_on_foot(&mut self, dt_ms: u16) {
        self.advance(dt_ms);
        self.update_region();
    }
}

impl Locomotion {
    /// Stage an input for the next ingest phase. Passengers stay on the skiff.
    pub fn queue_steering(&mut self, dir_x: i8, dir_z: i8) {
        if !self.aboard_skiff {
            self.pending_steer = Some((dir_x, dir_z));
        }
    }

    fn route(
        &mut self,
        space: SpaceId,
        pos: WorldPos,
        (x_mm, z_mm): (i32, i32),
        paths: &mut PathScratch,
        project: bool,
    ) -> Result<Vec<(i32, i32)>, &'static str> {
        if self.aboard_skiff {
            return Err("skiff_aboard");
        }
        let from =
            FreeWorldMap::world_to_cell(space, pos.x_mm, pos.z_mm).ok_or("world_out_of_bounds")?;
        let goal =
            FreeWorldMap::nearest_walkable_cell(space, x_mm, z_mm).ok_or("world_out_of_bounds")?;
        self.steer(0, 0);
        paths.find(space, from, goal, &mut self.waypoints);
        if !project {
            return Ok(Vec::new());
        }
        Ok(self
            .waypoints
            .iter()
            .map(|&(x, z)| FreeWorldMap::cell_center_mm(space, x, z))
            .collect())
    }

    /// Direct steering cancels the current route on foot.
    pub fn steer(&mut self, dir_x: i8, dir_z: i8) {
        self.pending_steer = None;
        if !self.aboard_skiff {
            self.waypoints.clear();
            self.steer_x = dir_x;
            self.steer_z = dir_z;
        }
    }

    /// Change speed while retaining the current route.
    pub fn set_run_mode(&mut self, sprint: bool) {
        self.sprint = sprint;
        self.speed_mm_s = gait_speed(sprint, self.ride);
    }
}

/// Validate before committing a durable edit or changing the room.
pub fn validate_player_appearance(bytes: [u8; 12], name: Option<&str>) -> Result<(), &'static str> {
    if !ClassId(bytes[0]).playable() {
        return Err("invalid_class");
    }
    if !sim_math::is_valid_appearance_bytes(bytes) {
        return Err("invalid_appearance");
    }
    if name.is_some_and(|s| {
        s.trim().is_empty() || s.chars().take(21).count() > 20 || s.contains(char::is_control)
    }) {
        return Err("invalid_name");
    }
    Ok(())
}

/// Apply a validated look and optional rename atomically without interrupting movement.
pub fn set_player_appearance(
    world: &mut World,
    id: CharId,
    appearance: [u8; 12],
    equipment: [u8; 4],
    name: Option<String>,
) -> Result<(), &'static str> {
    validate_player_appearance(appearance, name.as_deref())?;
    if !sim_math::is_valid_equipment_bytes(equipment) {
        return Err("invalid_appearance");
    }
    let entity = human_entity(world, id).ok_or("world_join_first")?;
    let (mut player, mut visual) = world
        .query::<(&mut ActorIdentity, &mut HeroVisual)>()
        .get_mut(world, entity)
        .map_err(|_| "world_join_first")?;
    player.class_id = ClassId(appearance[0]);
    visual.appearance = appearance;
    visual.equipment = equipment;
    if let Some(name) = name {
        player.name = name;
    }
    Ok(())
}

/// Dress a live hero in what the wardrobe has already checked. False when absent.
pub fn set_regalia(world: &mut World, id: CharId, regalia: Regalia) -> bool {
    human_entity(world, id)
        .and_then(|hero| world.get_mut::<HeroVisual>(hero))
        .map(|mut visual| visual.regalia = regalia)
        .is_some()
}

/// Resolve gathering against authoritative coordinates and the current room tick.
pub fn harvest_node(
    world: &mut World,
    id: CharId,
    node: u8,
) -> Result<HarvestOutcome, &'static str> {
    let staged = stage_harvest(world, id, node)?;
    commit_harvest(world, &staged);
    Ok(staged.outcome)
}

/// Returns peers in stable character order independent of ECS storage order.
pub fn snapshot_free_world(world: &mut World) -> Vec<WorldPeerState> {
    let mut peers: Vec<_> = world
        .query::<PeerQuery>()
        .iter(world)
        .map(WorldPeerState::from)
        .collect();
    peers.sort_unstable_by_key(|peer| peer.char_id);
    peers
}

#[cfg(test)]
mod tests;
