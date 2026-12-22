//! Encounter bodies live on entities. Command handlers and HTTP projections can
//! borrow the same immutable snapshots through the room's synchronous index.

use super::{ActiveBattle, BattleAction, BattlePhase, CombatRoom};
use bevy_ecs::prelude::*;
use kernel::{CharId, MatchId};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[cfg(not(target_arch = "wasm32"))]
mod recovery;
#[cfg(not(target_arch = "wasm32"))]
pub use recovery::*;
mod fighters;
pub use fighters::*;

const RECONNECT_MS: u16 = 30_000;
/// An offline fighter passes after this wait.
const OFFLINE_TURN_MS: u16 = 20_000;
/// A shared fight passes any idle turn after this wait (ADR-0034).
const SHARED_TURN_MS: u16 = 45_000;

/// The committed state of a single encounter, never a speculative transition.
#[derive(Component, Debug)]
pub struct ActiveEncounter(Arc<ActiveBattle>);

impl ActiveEncounter {
    /// Borrow the exact state used by the simulation and room readers.
    pub fn battle(&self) -> &ActiveBattle {
        &self.0
    }
}

/// Stable battle identity and the mutable clocks for up to four human seats.
#[derive(Component, Debug, Default, Clone, Copy)]
#[expect(
    clippy::struct_field_names,
    reason = "Each countdown carries its time unit across simulation and checkpoint boundaries"
)]
pub struct EncounterBinding {
    reconnect_ms: [Option<u16>; 4],
    offline_turn_ms: u16,
    // Never saved. A recovered fight restarts the current turn's clock.
    turn_ms: u16,
    recovery_ms: u32,
}

impl EncounterBinding {
    /// Remaining grace for a disconnected seat. Connected seats have no deadline.
    pub fn remaining_ms(&self, seat: usize) -> Option<u16> {
        self.reconnect_ms.get(seat).copied().flatten()
    }

    fn rebind(&mut self, previous: &ActiveBattle, next: &ActiveBattle) {
        let mut timers = [None; 4];
        for (i, u) in next.units.iter().take(next.anchors.len()).enumerate() {
            if u.owner.is_some_and(|id| previous.hero_index(id).is_none()) {
                self.recovery_ms = 0;
            }
            if let Some(old) = u.owner.and_then(|id| previous.hero_index(id)) {
                timers[i] = self.reconnect_ms[old];
            }
        }
        self.reconnect_ms = timers;
        if previous.turn != next.turn || previous.active_unit != next.active_unit {
            self.offline_turn_ms = 0;
            self.turn_ms = 0;
        }
    }

    /// The active seat has used its whole turn.
    fn turn_over(&self) -> bool {
        self.offline_turn_ms >= OFFLINE_TURN_MS || self.turn_ms >= SHARED_TURN_MS
    }

    fn advance(&mut self, b: &ActiveBattle, dt: u16) -> bool {
        if b.walk.is_some() {
            return false;
        }
        let attended = b.dungeon.run == 0
            || b.participants().any(|id| {
                b.hero_index(id)
                    .is_some_and(|i| self.reconnect_ms[i].is_none())
            });
        let offline = attended && self.remaining_ms(usize::from(b.active_unit)).is_some();
        if attended && b.timed() {
            self.turn_ms = self.turn_ms.saturating_add(dt);
        }
        self.offline_turn_ms = if offline {
            self.offline_turn_ms.saturating_add(dt)
        } else {
            0
        };
        for timer in self.reconnect_ms.iter_mut().flatten() {
            *timer = timer.saturating_sub(dt);
        }
        b.dungeon.run == 0
            && (b
                .units
                .iter()
                .take(b.anchors.len())
                .enumerate()
                .all(|(i, u)| u.owner.is_none() || self.reconnect_ms[i] == Some(0))
                || (!b.independent && self.reconnect_ms.contains(&Some(0))))
    }
}

/// No mutable battle is stored here. The views share their allocation with
/// `ActiveEncounter`. Pending work is coalesced by stable match and character IDs.
#[derive(Debug, Default)]
pub(super) struct EncounterIndex {
    entities: BTreeMap<MatchId, Entity>,
    views: BTreeMap<MatchId, Arc<ActiveBattle>>,
    seats: BTreeMap<CharId, MatchId>,
    dirty: BTreeSet<MatchId>,
    connections: BTreeMap<(MatchId, CharId), bool>,
    due: BTreeMap<MatchId, (CharId, BattleAction)>,
}

impl EncounterIndex {
    pub(super) fn battle(&self, id: CharId) -> Option<&ActiveBattle> {
        self.view(*self.seats.get(&id)?)
    }
    pub(super) fn view(&self, key: MatchId) -> Option<&ActiveBattle> {
        self.views.get(&key).map(AsRef::as_ref)
    }
    pub(super) fn battles(&self) -> impl Iterator<Item = &ActiveBattle> {
        self.views.values().map(AsRef::as_ref)
    }
    pub(super) fn due(&self) -> Vec<(CharId, BattleAction)> {
        self.due.values().copied().collect()
    }

    pub(super) fn connection(&mut self, id: CharId, online: bool) {
        if let Some(&key) = self.seats.get(&id) {
            self.connections.insert((key, id), online);
            self.due.remove(&key);
        }
    }

    pub(super) fn publish(&mut self, next: ActiveBattle) {
        let key = next.battle_id;
        self.remove(key);
        for id in next.participants() {
            self.seats.insert(id, key);
        }
        self.views.insert(key, Arc::new(next));
    }

    pub(super) fn remove(&mut self, key: MatchId) {
        if let Some(previous) = self.views.remove(&key) {
            for id in previous.participants() {
                self.seats.remove(&id);
            }
        }
        self.due.remove(&key);
        self.dirty.insert(key);
    }

    fn flush(&mut self, world: &mut World) {
        for key in std::mem::take(&mut self.dirty) {
            let Some(view) = self.views.get(&key) else {
                if let Some(entity) = self.entities.remove(&key)
                    && world.get_entity(entity).is_ok()
                {
                    world.despawn(entity);
                }
                continue;
            };
            let entity = *self
                .entities
                .entry(key)
                .and_modify(|entity| {
                    if world.get_entity(*entity).is_err() {
                        *entity = world.spawn_empty().id();
                    }
                })
                .or_insert_with(|| world.spawn_empty().id());
            let mut binding = world
                .get::<EncounterBinding>(entity)
                .copied()
                .unwrap_or_default();
            if let Some(old) = world.get::<ActiveEncounter>(entity) {
                binding.rebind(old.battle(), view);
            }
            if let Some(action) = view.timeout(&binding.reconnect_ms, binding.turn_over()) {
                self.due.insert(key, action);
            }
            fighters::project(world, entity, view);
            world
                .entity_mut(entity)
                .insert((ActiveEncounter(view.clone()), binding));
        }
        for ((key, id), online) in std::mem::take(&mut self.connections) {
            if let Some(&entity) = self.entities.get(&key)
                && let Some(view) = self.view(key)
                && let Some(i) = view.hero_index(id)
                && let Some(mut binding) = world.get_mut::<EncounterBinding>(entity)
            {
                binding.reconnect_ms[i] = (!online).then_some(RECONNECT_MS);
                if online {
                    binding.recovery_ms = 0;
                }
                if online && i == usize::from(view.active_unit) {
                    binding.offline_turn_ms = 0;
                }
            }
        }
    }
}

/// Room ticks left in the current turn, or zero when the fight has no deadline.
pub fn turn_ticks(world: &World, b: &ActiveBattle) -> u16 {
    let index = &world.resource::<CombatRoom>().encounters;
    if !b.timed() {
        return 0;
    }
    let elapsed = index
        .entities
        .get(&b.battle_id)
        .and_then(|&entity| world.get::<EncounterBinding>(entity))
        .map_or(0, |clocks| clocks.turn_ms);
    SHARED_TURN_MS.saturating_sub(elapsed).div_ceil(100).max(1)
}

/// Install an accepted transition synchronously at an actor command boundary.
pub fn commit_encounter(world: &mut World, next: ActiveBattle) {
    world.resource_mut::<CombatRoom>().commit(next);
    sync_encounters(world);
}

pub(in crate::world) fn sync_encounters(world: &mut World) {
    if world.get_resource::<CombatRoom>().is_some_and(|room| {
        !room.encounters.dirty.is_empty() || !room.encounters.connections.is_empty()
    }) {
        world.resource_scope(|world, mut room: Mut<CombatRoom>| room.encounters.flush(world));
    }
}

impl CombatRoom {
    pub(in crate::world) fn step_encounters(
        &mut self,
        dt: u16,
        query: &mut Query<(&mut ActiveEncounter, &mut EncounterBinding)>,
    ) {
        let index = &mut self.encounters;
        let mut expired = Vec::new();
        index.due.clear();
        // Allocation order cannot affect event ordering, even after entity reuse.
        for (&key, &entity) in &index.entities {
            let Ok((mut encounter, mut binding)) = query.get_mut(entity) else {
                // Rebuild a removed projection at the next exclusive boundary.
                // Never advance a clock against an incomplete entity.
                index.dirty.insert(key);
                continue;
            };
            if binding.recovery_ms != 0 {
                binding.recovery_ms = binding.recovery_ms.saturating_sub(u32::from(dt));
                continue;
            }
            if encounter.battle().phase() == BattlePhase::Placement
                && encounter.battle().walk.is_none()
            {
                // Relinquish the read handle during the exclusive schedule step.
                index.views.remove(&key);
                let b = Arc::make_mut(&mut encounter.0);
                b.placement_ms = b.placement_ms.saturating_sub(dt);
                index.views.insert(key, encounter.0.clone());
            }
            let b = encounter.battle();
            if binding.advance(b, dt) {
                expired.push(encounter.0.clone());
            } else if let Some(action) = b.timeout(&binding.reconnect_ms, binding.turn_over()) {
                index.due.insert(key, action);
            }
        }
        for b in expired {
            self.finish(&b);
        }
    }
}
