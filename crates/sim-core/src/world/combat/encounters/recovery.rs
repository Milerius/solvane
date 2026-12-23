//! Portable checkpoints contain stable IDs only, never process-local entity handles.
use super::{ActiveBattle, CombatRoom, EncounterBinding, RECONNECT_MS, World, commit_encounter};
use crate::world::combat::{
    Arena, BELFRY_DUNGEON, Layout, SILENT_CRYPT, Team,
    patrol::{CIRCUIT_MS, public},
    walking::SavedCells,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const INVALID: &str = "combat_unavailable";
const RECOVERY_MS: u32 = 120_000;

/// Motion and timers can change between durable commands. This supplement
/// cannot change an owner, a combat result, a chest, or the paid run revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DescentProgress {
    run: u64,
    revision: u64,
    placement_ms: u16,
    offline_turn_ms: u16,
    cells: Option<SavedCells>,
}

impl DescentProgress {
    /// Capture the last accepted step of every floor occupant, even across a
    /// split doorway. Future route inputs stay with their originating socket.
    pub fn capture(world: &World, b: &ActiveBattle) -> Result<Self, &'static str> {
        let index = &world.resource::<CombatRoom>().encounters;
        let entity = index.entities.get(&b.battle_id).ok_or(INVALID)?;
        let clocks = world.get::<EncounterBinding>(*entity).ok_or(INVALID)?;
        if b.dungeon.run == 0 || !b.dungeon.managed || index.view(b.battle_id) != Some(b) {
            return Err(INVALID);
        }
        Ok(Self {
            run: b.dungeon.run,
            revision: b.dungeon.revision,
            placement_ms: b.placement_ms,
            offline_turn_ms: clocks.offline_turn_ms,
            cells: b.walk.map(|w| SavedCells::World(w.cells())),
        })
    }

    fn apply(self, b: &mut ActiveBattle) -> Result<(), &'static str> {
        if (self.run, self.revision) != (b.dungeon.run, b.dungeon.revision)
            || self.placement_ms > b.placement_ms
            || self.cells.is_some() != b.walk.is_some()
        {
            return Err(INVALID);
        }
        if let Some(cells) = self.cells {
            let cells = cells.resolve(b)?;
            b.walk.as_mut().ok_or(INVALID)?.restore_cells(cells);
        }
        b.placement_ms = self.placement_ms;
        Ok(())
    }

    /// Rebind checked progress to the matching immutable command checkpoint.
    pub fn restore(self, world: &mut World, mut b: ActiveBattle) -> Result<(), &'static str> {
        b.validate_checkpoint()?;
        self.apply(&mut b)?;
        let seat = b.participants().next().ok_or(INVALID)?;
        crate::world::combat::restore_descent(world, b)?;
        let index = &world.resource::<CombatRoom>().encounters;
        let key = index.seats.get(&seat).ok_or(INVALID)?;
        let entity = *index.entities.get(key).ok_or(INVALID)?;
        let mut clocks = world.get_mut::<EncounterBinding>(entity).ok_or(INVALID)?;
        clocks.offline_turn_ms = self.offline_turn_ms;
        clocks.recovery_ms = RECOVERY_MS;
        Ok(())
    }
}

impl ActiveBattle {
    /// Validate opaque saves before using slots, board coordinates or visit bits.
    /// A finished battle can be restored only as a paid chest visit.
    pub fn validate_checkpoint(&self) -> Result<(), &'static str> {
        self.validate_with_layout(self.expected_layout().ok_or(INVALID)?)
    }

    pub(in crate::world::combat) fn validate_with_layout(
        &self,
        layout: Layout,
    ) -> Result<(), &'static str> {
        let n = self.units.len();
        let allies = self.anchors.len();
        let paid = self.dungeon.run != 0;
        if !self.rules.valid()
            || !self.valid_invitations()
            || self.mob_id > kernel::LAST_ENCOUNTER
            || self.retreated
            || self.placement_ms > RECONNECT_MS
            || !(1..=4).contains(&allies)
            || !(1..=4).contains(&self.pack.count)
            || n != allies + usize::from(self.pack.count)
            || usize::from(self.active_unit) >= n
            || self.events.len() > 256
            || self.dungeon.tier > 3
            || self.dungeon.room > 3
            || self.pack.stars > 3
            || self.pack.access > 3
            || (paid
                && (!self.dungeon.managed
                    || !matches!(self.mob_id, SILENT_CRYPT | BELFRY_DUNGEON)
                    || self.dungeon.room == 0))
            || (!paid && self.walk.is_some())
            || self
                .walk
                .is_some_and(|w| !w.valid(self.dungeon.room, allies, self.mob_id == BELFRY_DUNGEON))
            || (self.walk.is_none()
                && !(self.has_living(Team::Ally) && self.has_living(Team::Enemy)))
            || (self.turn == 0 && !self.timeline.is_empty())
            || (self.turn != 0 && self.timeline.len() != n)
            || self.dungeon.warning.iter().any(|&row| row > 8191)
        {
            return Err(INVALID);
        }
        let mut arena = Arena::instance(self.arena.origin, self.arena.space, layout);
        arena.genesis = self.arena.genesis;
        if self.arena != arena
            || self.pack.board_id != self.arena.board_id
            || self.placement_slots != layout.blue
            || self.red_slots != layout.red
        {
            return Err(INVALID);
        }
        self.validate_units(allies)
    }

    fn validate_units(&self, allies: usize) -> Result<(), &'static str> {
        let mut actors = BTreeSet::new();
        let mut owners = BTreeSet::new();
        for (i, u) in self.units.iter().enumerate() {
            if usize::from(u.id) != i
                || u.actor_id >= 8
                || (u.actor_id < 4) != (i < allies)
                || (u.team == Team::Ally) != (i < allies)
                || !actors.insert(u.actor_id)
                || u.level == 0
                || u.max_hp == 0
                || u.hp > u.max_hp
                || u.lp > u.max_lp
                || !self.arena.walkable(u.pos)
                || (self.turn != 0 && !self.timeline.contains(&u.id))
                || (self.walk.is_none()
                    && u.hp > 0
                    && self.units[..i].iter().any(|v| v.hp > 0 && u.pos == v.pos))
            {
                return Err(INVALID);
            }
            if i < allies {
                if u.kind.is_some()
                    || u.class
                        .is_none_or(|class| !kernel::ClassId::PLAYABLE.contains(&class))
                    || u.owner
                        .is_some_and(|id| id.0 == 0 || crate::is_bot_id(id) || !owners.insert(id))
                {
                    return Err(INVALID);
                }
            } else {
                let member = self.pack.members[i - allies];
                if u.class.is_some()
                    || u.owner.is_some()
                    || member.level == 0
                    || u.kind.map(|kind| kind as u8) != Some(member.kind)
                {
                    return Err(INVALID);
                }
            }
        }
        // The count freezes at lock for loot scaling. A departed player can
        // leave a vacant slot, but no save can purchase extra party credit.
        let humans = usize::from(self.human_count);
        if owners.is_empty()
            || !(owners.len()..=allies).contains(&humans)
            || self.abandon & !((1 << allies) - 1) != 0
        {
            return Err(INVALID);
        }
        Ok(())
    }
}

/// Ordinary encounter state at a writer boundary, including the reserved patrol.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EncounterCheckpoint {
    battle: ActiveBattle,
    phase_ms: u16,
    idle_ms: u32,
    reconnect_ms: [Option<u16>; 4],
    offline_turn_ms: u16,
}

impl EncounterCheckpoint {
    /// Snapshot a staged transition without mutating the current entity.
    pub fn capture(world: &World, battle: &ActiveBattle) -> Self {
        let room = world.resource::<CombatRoom>();
        let index = &room.encounters;
        let key = battle.battle_id;
        let (phase_ms, idle_ms) = room
            .patrols
            .get(usize::from(battle.mob_id))
            .filter(|_| public(battle.mob_id))
            .map_or((0, 0), |p| (p.phase_ms, p.idle_ms));
        let mut clocks = EncounterBinding::default();
        if let Some(before) = index.view(key)
            && let Some(entity) = index.entities.get(&key)
            && let Some(binding) = world.get::<EncounterBinding>(*entity)
        {
            clocks.reconnect_ms = binding.reconnect_ms;
            clocks.offline_turn_ms = binding.offline_turn_ms;
            clocks.rebind(before, battle);
        }
        for id in battle.participants() {
            if let Some(&online) = index.connections.get(&(key, id))
                && let Some(slot) = battle.hero_index(id)
            {
                clocks.reconnect_ms[slot] = (!online).then_some(RECONNECT_MS);
            }
        }
        Self {
            battle: battle.clone(),
            phase_ms,
            idle_ms,
            reconnect_ms: clocks.reconnect_ms,
            offline_turn_ms: clocks.offline_turn_ms,
        }
    }

    /// Check the persisted roster against the signed-in characters before recovery.
    pub fn battle(&self) -> &ActiveBattle {
        &self.battle
    }

    fn validate(&self, room: &CombatRoom) -> Result<(), &'static str> {
        let b = &self.battle;
        b.validate_checkpoint()?;
        if b.battle_id.0 == 0
            || b.battle_id.0 >= i64::MAX.cast_unsigned()
            || b.dungeon.run != 0
            || self.phase_ms >= CIRCUIT_MS
            || self
                .reconnect_ms
                .iter()
                .flatten()
                .any(|&v| v > RECONNECT_MS)
            || room.encounters.view(b.battle_id).is_some()
            || usize::from(b.mob_id) >= room.patrols.len()
            || (public(b.mob_id) && room.reservation(b.mob_id).is_some())
            || b.participants().any(|id| room.battle(id).is_some())
        {
            return Err(INVALID);
        }
        Ok(())
    }

    /// Restore the same reservation and match ID. Freeze the clocks until a hero
    /// resumes, bounded so an abandoned save cannot block a patrol indefinitely.
    pub fn restore(self, world: &mut World) -> Result<(), &'static str> {
        let b = self.battle();
        let mut room = world.resource_mut::<CombatRoom>();
        self.validate(&room)?;
        let key = b.battle_id;
        room.next_id = room.next_id.max(key.0);
        if public(b.mob_id) {
            let p = &mut room.patrols[usize::from(b.mob_id)];
            p.phase_ms = self.phase_ms;
            p.idle_ms = self.idle_ms;
            p.generation = b.pack.generation;
        }
        let mut timers = self.reconnect_ms;
        for id in b.participants() {
            let seat = b.hero_index(id).ok_or(INVALID)?;
            timers[seat].get_or_insert(RECONNECT_MS);
        }
        commit_encounter(world, self.battle);
        let entity = world.resource::<CombatRoom>().encounters.entities[&key];
        let mut binding = world.get_mut::<EncounterBinding>(entity).ok_or(INVALID)?;
        binding.reconnect_ms = timers;
        binding.offline_turn_ms = self.offline_turn_ms;
        binding.recovery_ms = RECOVERY_MS;
        world
            .resource_mut::<CombatRoom>()
            .encounters
            .due
            .remove(&key);
        Ok(())
    }
}
