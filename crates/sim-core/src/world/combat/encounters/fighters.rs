//! Queryable encounter and fighter components, installed as one command boundary.
//! Entity handles are process-local. Checkpoints use match and actor IDs only.

use super::ActiveBattle;
use crate::{BattlePhase, Book, Challenge, MobKind, UnitStatus};
use bevy_ecs::prelude::*;
use kernel::{BoardId, CellCoord, CharId, ClassId, Facing, MatchId, Team};

/// Stable match identity and the committed turn.
#[derive(Component, Debug, Clone, Copy)]
pub struct BattleMeta {
    /// Room reservation.
    pub id: MatchId,
    /// Tactical layout.
    pub board_id: BoardId,
    /// Current encounter phase.
    pub phase: BattlePhase,
    /// Zero during placement.
    pub turn: u16,
    /// Frozen challenge.
    pub challenge: Challenge,
}

/// Walkable columns, indexed by row.
#[derive(Component, Debug)]
pub struct BattleGrid(pub [u16; 13]);

/// Actor indices in initiative order.
#[derive(Component, Debug)]
pub struct BattleTimeline {
    /// Frozen after readiness.
    pub order: Vec<u8>,
    /// Current turn slot.
    pub active: u8,
}

/// Parent encounter entity.
#[derive(Component, Debug, Clone, Copy)]
#[relationship(relationship_target = EncounterRoster)]
pub struct InBattle(pub Entity);

/// Reverse of `InBattle`. Bevy retires these entities with their encounter.
#[derive(Component, Debug)]
#[relationship_target(relationship = InBattle, linked_spawn)]
pub struct EncounterRoster(Vec<Entity>);

/// A combatant keeps its actor ID even when a placement slot shifts.
#[derive(Component, Debug, Clone, Copy)]
pub struct CombatantIdentity {
    /// Stable within the encounter.
    pub actor_id: u8,
    /// Current wire slot.
    pub slot: u8,
    /// Controlling character, absent for AI.
    pub owner: Option<CharId>,
    /// Combat side.
    pub team: Team,
    /// Order for an ally.
    pub class: Option<ClassId>,
    /// Species for an enemy.
    pub kind: Option<MobKind>,
}

/// Current life, protection and available points.
#[derive(Component, Debug, Clone, Copy)]
pub struct CombatantVitals {
    /// Life left.
    pub hp: u32,
    /// Maximum life.
    pub max_hp: u32,
    /// Remaining shield.
    pub shield: u32,
    /// Action points.
    pub ap: u8,
    /// Movement points.
    pub mp: u8,
    /// Ley points.
    pub lp: u8,
}

/// Tactical tile in the parent battle.
#[derive(Component, Debug, Clone, Copy)]
pub struct CombatantCell(pub CellCoord);

/// Cardinal facing.
#[derive(Component, Debug, Clone, Copy)]
pub struct CombatantFacing(pub Facing);

/// Timed effects and flags.
#[derive(Component, Debug, Clone, Copy)]
pub struct CombatantStates(pub UnitStatus);

/// Frozen kit and activation counters.
#[derive(Component, Debug, Clone, Copy)]
pub struct CombatantDeck(pub Book);

pub(super) fn project(world: &mut World, parent: Entity, b: &ActiveBattle) {
    world.entity_mut(parent).insert((
        BattleMeta {
            id: b.battle_id(),
            board_id: b.board().0,
            phase: b.phase(),
            turn: b.turn(),
            challenge: b.challenge(),
        },
        BattleGrid(b.walkable_mask()),
        BattleTimeline {
            order: b.timeline(),
            active: b.active_unit(),
        },
    ));
    // At most eight fighters. Reuse entities by their stable actor ID, even
    // when a guest joining or leaving changes every subsequent slot.
    let mut spare = world
        .get::<EncounterRoster>(parent)
        .map_or_else(Vec::new, |roster| roster.0.clone());
    for u in b.units() {
        let actor = spare
            .iter()
            .position(|&e| {
                world
                    .get::<CombatantIdentity>(e)
                    .is_some_and(|i| i.actor_id == u.actor_id)
            })
            .map_or_else(
                || world.spawn(InBattle(parent)).id(),
                |i| spare.swap_remove(i),
            );
        world.entity_mut(actor).insert((
            CombatantIdentity {
                actor_id: u.actor_id,
                slot: u.id,
                owner: u.owner,
                team: u.team,
                class: u.class,
                kind: u.kind,
            },
            CombatantVitals {
                hp: u.hp,
                max_hp: u.max_hp,
                shield: u.shield,
                ap: u.ap,
                mp: u.mp,
                lp: u.lp,
            },
            CombatantCell(u.pos),
            CombatantFacing(u.facing),
            CombatantStates(u.status),
            CombatantDeck(u.book),
        ));
    }
    for actor in spare {
        world.despawn(actor);
    }
}
