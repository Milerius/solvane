//! One saddle rule for the room, the prediction and saved sessions.
use super::{
    CombatRoom, Locomotion, RUN_MM_S, SpaceMembership, WALK_MM_S, components::human_entity,
};
use bevy_ecs::prelude::World;
use kernel::{
    CharId, SpaceId,
    mount::{Mount, Ride},
};

pub(super) const fn gait_speed(sprint: bool, ride: Ride) -> u16 {
    ride.speed(if sprint { RUN_MM_S } else { WALK_MM_S })
}

impl Locomotion {
    fn set_ride(&mut self, mount: Option<Mount>, mounted: bool) {
        self.ride = Ride {
            mount,
            mounted: mounted && mount.is_some(),
        };
        self.set_run_mode(self.sprint);
    }

    /// Continue on foot, keeping the route and the gait.
    pub(super) fn dismount(&mut self) {
        if self.ride.mounted {
            self.set_ride(self.ride.mount, false);
        }
    }
}

// The saddle needs open mainland ground, a free hero and an equipped mount.
fn admission(world: &mut World, id: CharId) -> Result<(), &'static str> {
    if world.resource::<CombatRoom>().battle(id).is_some() {
        return Err("combat_busy");
    }
    let entity = human_entity(world, id).ok_or("world_join_first")?;
    let (zone, gait) = world
        .query::<(&SpaceMembership, &Locomotion)>()
        .get(world, entity)
        .map_err(|_| "world_join_first")?;
    if gait.ride.mount.is_none() {
        return Err("mount_unequipped");
    }
    if gait.aboard_skiff || zone.space != SpaceId::Exterior {
        return Err("mount_forbidden");
    }
    Ok(())
}

fn update(world: &mut World, id: CharId, edit: impl FnOnce(&mut Locomotion)) -> Option<Ride> {
    let entity = human_entity(world, id)?;
    let mut gait = world.get_mut::<Locomotion>(entity)?;
    edit(&mut gait);
    Some(gait.ride)
}

/// Mount or dismount without stopping. Returns the new saddle state.
pub fn toggle_mount(world: &mut World, id: CharId) -> Result<Ride, &'static str> {
    admission(world, id)?;
    update(world, id, |gait| {
        gait.set_ride(gait.ride.mount, !gait.ride.mounted);
    })
    .ok_or("world_join_first")
}

/// Mirror paperdoll slot 11. A swap keeps the rider up, an empty slot does not.
pub fn equip_mount(world: &mut World, id: CharId, mount: Option<Mount>) {
    update(world, id, |gait| gait.set_ride(mount, gait.ride.mounted));
}

/// Resume a saved ride only where a fresh request would be accepted.
pub fn restore_ride(world: &mut World, id: CharId, mount: Option<Mount>, mounted: bool) {
    equip_mount(world, id, mount);
    if mounted && admission(world, id).is_ok() {
        update(world, id, |gait| gait.set_ride(mount, true));
    }
}

#[cfg(test)]
#[path = "tests/mounts.rs"]
mod tests;
