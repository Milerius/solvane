//! Actor storage. Only the spawn bundle ever owns all six components together.

use super::{
    CharId, ClassId, FreeWorldMap, RUN_MM_S, RegionId, SpaceId, SurfaceKind, WorldPeerState,
    WorldPos, equipment_for_join, is_bot_id,
};
use bevy_ecs::prelude::{Bundle, Component, Entity, World};
use kernel::{MatchId, mount::Ride, regalia::Regalia};

/// Stable character identity, independent of the ECS allocation order.
#[derive(Component, Debug)]
pub struct ActorIdentity {
    /// Room character key.
    pub char_id: CharId,
    /// Validated display name.
    pub name: String,
    /// Current Order.
    pub class_id: ClassId,
}

/// Coordinate space and persistent travel progress.
#[derive(Component, Debug, Clone, Copy)]
pub struct SpaceMembership {
    /// Current coordinate system.
    pub space: SpaceId,
    /// Current biome.
    pub region: RegionId,
    /// Visited waystones indexed by region.
    pub attuned_mask: u8,
    /// Exact saved doorstep for the return from an interior.
    pub return_exterior_pos: WorldPos,
}

/// Grounded pose, in the same coordinates as the exported terrain.
#[derive(Component, Debug, Clone, Copy)]
pub struct WorldTransform {
    /// Millimeters in glTF coordinates.
    pub pos: WorldPos,
    /// Facing in milliradians from +Z toward +X.
    pub yaw_mrad: i16,
    /// Footstep material.
    pub surface: SurfaceKind,
}

/// Movement input and progress for one actor.
#[derive(Component, Debug)]
pub struct Locomotion {
    /// Whether movement follows the skiff deck.
    pub aboard_skiff: bool,
    /// Horizontal speed in millimeters per second.
    pub speed_mm_s: u16,
    /// Equipped mount and saddle state.
    pub ride: Ride,
    /// Whether the player is in motion.
    pub moving: bool,
    /// Run when true and walk when false.
    pub sprint: bool,
    /// Pending cell centers in travel order.
    pub waypoints: Vec<(u16, u16)>,
    /// Signed X steering input.
    pub steer_x: i8,
    /// Signed Z steering input.
    pub steer_z: i8,
    pub(super) pending_steer: Option<(i8, i8)>,
}

/// Validated cosmetic catalog selections.
#[derive(Component, Debug)]
pub struct HeroVisual {
    /// Includes the Order in byte zero.
    pub appearance: [u8; 12],
    /// Head, weapon, offhand and cloak.
    pub equipment: [u8; 4],
    /// Earned ornament and title.
    pub regalia: Regalia,
}

/// Current encounter reservation, shared with the other party members.
#[derive(Component, Default, Debug)]
pub struct CombatLease {
    /// Empty when free to move.
    pub battle_id: Option<MatchId>,
}

#[derive(Bundle)]
pub(super) struct Actor {
    pub identity: ActorIdentity,
    pub zone: SpaceMembership,
    pub pose: WorldTransform,
    pub gait: Locomotion,
    pub visual: HeroVisual,
    pub lease: CombatLease,
}

impl Actor {
    pub fn at_spawn(
        char_id: CharId,
        name: String,
        appearance: [u8; 12],
        equipment: Option<[u8; 4]>,
    ) -> Self {
        let class_id = ClassId(appearance[0]);
        let zone = crate::zone_registry::starting_zone(false);
        let pos = zone.default_spawn;
        Self {
            identity: ActorIdentity {
                char_id,
                name,
                class_id,
            },
            zone: SpaceMembership {
                space: zone.space,
                region: RegionId::Valdoria,
                attuned_mask: RegionId::Valdoria.bit(),
                return_exterior_pos: pos,
            },
            pose: WorldTransform {
                pos,
                yaw_mrad: 0,
                surface: FreeWorldMap::surface_at_mm(zone.space, pos.x_mm, pos.z_mm),
            },
            gait: Locomotion {
                aboard_skiff: false,
                sprint: true,
                speed_mm_s: RUN_MM_S,
                ride: Ride::default(),
                moving: false,
                waypoints: vec![],
                steer_x: 0,
                steer_z: 0,
                pending_steer: None,
            },
            visual: HeroVisual {
                appearance,
                equipment: equipment_for_join(class_id, equipment),
                regalia: Regalia::default(),
            },
            lease: CombatLease::default(),
        }
    }

    pub fn travel(&mut self) -> Travel<'_> {
        Travel {
            zone: &mut self.zone,
            pose: &mut self.pose,
            gait: &mut self.gait,
        }
    }

    pub fn peer(&self) -> WorldPeerState {
        (
            &self.identity,
            &self.zone,
            &self.pose,
            &self.gait,
            &self.visual,
        )
            .into()
    }
}

pub(super) type PeerQuery<'a> = (
    &'a ActorIdentity,
    &'a SpaceMembership,
    &'a WorldTransform,
    &'a Locomotion,
    &'a HeroVisual,
);

impl From<PeerQuery<'_>> for WorldPeerState {
    fn from(row: PeerQuery<'_>) -> Self {
        Self::from_row(row, String::new())
    }
}

impl WorldPeerState {
    pub(super) fn from_row(
        (actor, zone, pose, gait, visual): PeerQuery<'_>,
        mut name: String,
    ) -> Self {
        name.clone_from(&actor.name);
        Self {
            char_id: actor.char_id,
            name,
            class: actor.class_id,
            appearance: visual.appearance,
            equipment: visual.equipment,
            pos: pose.pos,
            space: zone.space,
            region: zone.region,
            attuned_mask: zone.attuned_mask,
            aboard_skiff: gait.aboard_skiff,
            yaw_mrad: pose.yaw_mrad,
            surface: pose.surface,
            moving: gait.moving,
            ride: gait.ride,
            regalia: visual.regalia,
        }
    }
}

/// Short borrow of just the state shared by travel and on-foot prediction.
pub(super) struct Travel<'a> {
    pub zone: &'a mut SpaceMembership,
    pub pose: &'a mut WorldTransform,
    pub gait: &'a mut Locomotion,
}

pub(super) fn player_mut(world: &mut World, id: CharId) -> Option<Travel<'_>> {
    let entity = human_entity(world, id)?;
    let (zone, pose, gait) = world
        .query::<(&mut SpaceMembership, &mut WorldTransform, &mut Locomotion)>()
        .get_mut(world, entity)
        .ok()?;
    Some(Travel {
        zone: zone.into_inner(),
        pose: pose.into_inner(),
        gait: gait.into_inner(),
    })
}

pub(super) fn human_entity(world: &mut World, id: CharId) -> Option<Entity> {
    if is_bot_id(id) {
        return None;
    }
    world
        .query_filtered::<(Entity, &ActorIdentity), bevy_ecs::prelude::With<CombatLease>>()
        .iter(world)
        .find_map(|(entity, actor)| (actor.char_id == id).then_some(entity))
}

/// Read the live actor at the authoritative action boundary.
pub fn player_state(world: &mut World, id: CharId) -> Option<WorldPeerState> {
    let entity = human_entity(world, id)?;
    world
        .query::<PeerQuery>()
        .get(world, entity)
        .ok()
        .map(Into::into)
}

pub(super) fn change_class(actor: &mut ActorIdentity, visual: &mut HeroVisual, class: ClassId) {
    if class.playable() && actor.class_id != class {
        actor.class_id = class;
        visual.appearance[0] = class.0;
        visual.equipment = kernel::dye_catalog::default_equipment(class).to_bytes();
    }
}
