//! Typed combat actions and their results.

use super::{Cell, Deserialize, RegionId, Serialize};

/// An encounter starts in placement and closes on defeat, retreat or victory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum BattlePhase {
    /// Nearby allies may join and choose their starting tiles.
    Placement = 0,
    /// Heroes and enemies take turns.
    Active = 1,
    /// The result is final.
    Finished = 2,
}

/// Actions are bound to the socket's character, never a client-supplied actor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BattleAction {
    /// Select a starting tile before round one.
    CombatPlace(Cell),
    /// The challenger starts the battle.
    CombatReady,
    /// Withdraw this seat’s consent while placement remains open.
    CombatUnready,
    /// Walk via the shortest accessible route.
    CombatMove(Cell),
    /// Cast a slot from the current Order.
    CombatCast {
        /// Zero-based index within the kit.
        spell_slot: u8,
        /// Local tactical tile.
        target: Cell,
    },
    /// Set the active hero’s orientation at zero AP cost.
    FaceDirection(super::Facing),
    /// Yield to the next surviving unit in turn order.
    CombatEndTurn,
    /// Abandon the fight without loot.
    CombatRetreat,
    /// Consume one bound tonic by recipe number.
    #[cfg(not(target_arch = "wasm32"))]
    UseTonic(u8),
}

/// Events since the last accepted action. Unit indices are stable through defeat.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CombatLogEvent {
    /// One cardinal step along the actual path.
    Moved {
        /// Moving unit.
        unit: u8,
        /// New tile.
        to: Cell,
    },
    /// Damage absorbed by shield and health.
    Damaged {
        /// Damaged unit.
        unit: u8,
        /// Actual points removed.
        amount: u32,
        /// Rear hit.
        backstab: bool,
        /// Side hit.
        flank: bool,
    },
    /// Guard gained.
    Shielded {
        /// Recipient.
        unit: u8,
        /// Shield added.
        amount: u32,
    },
    /// Health restored.
    Healed {
        /// Recipient.
        unit: u8,
        /// Actual recovery.
        amount: u32,
    },
    /// Blink without spending MP.
    Teleported {
        /// Caster.
        unit: u8,
        /// Landing tile.
        to: Cell,
    },
    /// Forced displacement, including collisions without movement.
    Pushed {
        /// Displaced enemy.
        unit: u8,
        /// Final tile.
        to: Cell,
    },
    /// Start-of-turn effect, after resistance and absorption limits.
    StatusTick {
        /// Affected slot.
        unit: u8,
        /// Discriminant of `StatusKind`.
        status: u8,
        /// Actual damage or movement points removed.
        amount: u32,
    },
    /// Resources paid once to leave adjacent enemies.
    Tackled {
        /// Moving unit.
        unit: u8,
        /// Lost action points.
        ap_lost: u8,
        /// Lost movement points, excluding the path.
        mp_lost: u8,
    },
    /// Unit reduced to zero HP.
    Defeated(u8),
    /// Committed spell id and center, independent of the private slot.
    CastStarted {
        /// Stable index of caster.
        unit: u8,
        /// Public Way id.
        spell_id: u8,
        /// Confirmed aim.
        to: Cell,
    },
}

/// Simulation award pending the account store's atomic commit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BattleLoot {
    /// Experience before level rollover.
    pub xp_gained: u32,
    /// Currency awarded.
    pub kamas_gained: u64,
    /// Region receiving one seal.
    pub region_seal: RegionId,
}

/// Terminal results distinguish a defeat from a voluntary exit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BattleStatus {
    /// Placing heroes or taking turns.
    Active,
    /// All enemies were defeated.
    Victory(BattleLoot),
    /// All heroes defeated.
    Defeat,
    /// Voluntary exit.
    Retreat,
}
