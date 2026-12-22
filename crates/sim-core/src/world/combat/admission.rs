//! Validate public marker and signed battle admission.
use super::patrol::{CombatRoom, public};
use super::{ActiveBattle, HeroStats, ROAMING_MOBS};
use crate::{
    CombatLease,
    world::{human_entity, player_state},
    zone_registry::{Encounters, zone_descriptor},
};
use bevy_ecs::world::World;
use kernel::CharId;
/// Reserve a nearby group, clearing pending locomotion only on success.
pub fn challenge_mob(
    world: &mut World,
    id: CharId,
    mob: u8,
    stats: impl Into<HeroStats>,
) -> Result<(), &'static str> {
    let next = stage_battle(world, id, mob, stats.into(), false)?;
    commit_placement(world, id, next)
}

/// Take a free ally slot of a nearby encounter during placement.
pub fn join_battle(
    world: &mut World,
    id: CharId,
    mob: u8,
    stats: impl Into<HeroStats>,
) -> Result<(), &'static str> {
    let next = stage_battle(world, id, mob, stats.into(), true)?;
    commit_placement(world, id, next)
}

/// Stage a patrol admission without publishing a reservation, pose or lease.
/// The single room writer commits it only after the durable seat write succeeds.
pub fn stage_battle(
    world: &mut World,
    id: CharId,
    mob: u8,
    stats: HeroStats,
    joining: bool,
) -> Result<ActiveBattle, &'static str> {
    let room = world.resource::<CombatRoom>();
    if room.battle(id).is_some() {
        return Err("combat_unavailable");
    }
    let battle = if public(mob) {
        public_battle(world, id, mob, stats.level, joining)?
    } else {
        if joining {
            return Err("combat_unavailable");
        }
        let elapsed = room.sanctuary_ms;
        let hero = player_state(world, id).ok_or("world_join_first")?;
        if zone_descriptor(hero.space).encounters != Encounters::Sanctuary {
            return Err("combat_too_far");
        }
        ActiveBattle::sanctuary(&hero, mob, stats.level, elapsed)?
    };
    stage_seat(world, id, battle, stats, joining)
}

pub(super) fn stage_seat(
    world: &mut World,
    id: CharId,
    mut battle: ActiveBattle,
    stats: HeroStats,
    joining: bool,
) -> Result<ActiveBattle, &'static str> {
    let mob = battle.mob_id;
    let seat = battle.hero_index(id).ok_or("combat_unavailable")?;
    battle.units[seat].apply_stats(stats);
    if !joining {
        #[cfg(not(target_arch = "wasm32"))]
        battle
            .rules
            .clone_from(&world.resource::<CombatRoom>().rules);
        world.resource_mut::<CombatRoom>().reserve(&mut battle)?;
        #[cfg(not(target_arch = "wasm32"))]
        if public(mob) {
            battle.rearrange();
        }
        let tick = world.resource::<crate::FreeWorldClock>().tick;
        battle.challenge = super::challenge::Objective::new(
            battle
                .battle_id
                .0
                .wrapping_add(tick)
                .wrapping_add(u64::from(mob)),
        );
    }
    // No guaranteed opening kill on these separated boards.
    if battle.challenge() == super::Challenge::FirstBlood {
        battle.challenge = super::challenge::Objective::new(3);
    }
    Ok(battle)
}

/// Install a staged placement and stop the joining player at the same boundary.
pub fn commit_placement(
    world: &mut World,
    id: CharId,
    battle: ActiveBattle,
) -> Result<(), &'static str> {
    let entity = human_entity(world, id).ok_or("world_join_first")?;
    let (mut lease, mut gait) = world
        .query::<(&mut CombatLease, &mut crate::Locomotion)>()
        .get_mut(world, entity)
        .map_err(|_| "world_join_first")?;
    lease.battle_id = Some(battle.battle_id);
    gait.steer(0, 0);
    gait.moving = false;
    gait.dismount();
    super::commit_encounter(world, battle);
    Ok(())
}

fn public_battle(
    world: &mut World,
    id: CharId,
    mob: u8,
    level: u16,
    joining: bool,
) -> Result<ActiveBattle, &'static str> {
    let room = world.resource::<CombatRoom>();
    let index = usize::from(mob);
    let patrol = &room.patrols[index];
    let (pose, encounters) = if let Some(spec) = ROAMING_MOBS.get(index) {
        (
            patrol.snapshot(*spec, room.reservation(mob)),
            Encounters::Patrols,
        )
    } else {
        (
            patrol
                .island(mob, room.reservation(mob))
                .ok_or("combat_unavailable")?,
            Encounters::Sanctuary,
        )
    };
    if !pose.alive || pose.in_combat != joining || (joining && !pose.joinable) {
        return Err("combat_unavailable");
    }
    let existing = room.reservation(mob).cloned();
    let hero = player_state(world, id).ok_or("world_join_first")?;
    if zone_descriptor(hero.space).encounters != encounters
        || hero.aboard_skiff
        || !pose.in_reach(hero.pos)
    {
        return Err("combat_too_far");
    }
    if let Some(mut battle) = existing {
        battle.join(&hero, level)?;
        Ok(battle)
    } else {
        ActiveBattle::from_pack(&hero, level, mob, pose.pos, pose.pack)
    }
}
