//! Generation-bound admission, host policy and tactical snapshots.
use super::{
    BattlePhase, BattleReward, BattleUnitSnapshot, CellCoord, CharId, ClassId, CombatLogEvent,
    Deserialize, Serialize, WorldPos,
};

/// The client's most recent marker or placement snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TacticalIntent {
    /// Challenge with reservation zero, join with the displayed reservation.
    Engage {
        /// Marker ID.
        mob: u8,
        /// Patrol generation.
        generation: u32,
        /// Zero while roaming.
        reservation: u64,
        /// Roster revision.
        revision: u32,
    },
    /// Modify one's own deployment if the roster still matches.
    Deploy(kernel::MatchId, u32, Deployment),
    /// Set future admissions and public viewing. Only the current host may do this.
    Policy(kernel::MatchId, Access, bool),
    /// Admit this saved character until the battle locks.
    Invite(kernel::MatchId, CharId),
    /// Subscribe to public rounds. None cancels the subscription.
    Watch(Option<(u8, kernel::MatchId)>),
    /// Add a class, or remove the server companion with None.
    Companion(kernel::MatchId, Option<ClassId>),
    /// True for material bonus, false for XP bonus. Host only before debit.
    LootTrack(kernel::MatchId, bool),
    /// Match, active device 0..3, direct damage spell slot.
    StrikeBell(kernel::MatchId, u8, u8),
}

/// Admission modes. Friends requires an invitation in the absence of a social graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Access {
    /// Any eligible player.
    Open,
    /// Verified friends or explicit invitations.
    Friends,
    /// Explicit invitations only.
    Invite,
    /// No new players.
    Closed,
}

/// Placement commands apply to the authenticated seat only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deployment {
    /// Ready.
    Ready,
    /// Unready.
    Unready,
    /// Snap to a free blue pad.
    Place(CellCoord),
}

/// Only the visual identity, position and remaining HP are public.
pub type PublicActor = (u8, Option<ClassId>, Option<u8>, CellCoord, u32);

/// One complete round behind live play.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicRound {
    /// Reservation.
    pub battle_id: kernel::MatchId,
    /// Round number.
    pub turn: u16,
    /// Stable actor, class or species, location and remaining HP.
    pub actors: Vec<PublicActor>,
}

/// Private tactical state. Managed dungeon receipts are read from /api/dungeons.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleSnapshot {
    /// Reservation identifier.
    pub battle_id: kernel::MatchId,
    /// Board and clockwise quarter turns.
    pub board_id: kernel::BoardId,
    /// Board transform.
    pub rotation: u8,
    /// Opaque terrain.
    pub pillar_mask: [u16; 13],
    /// Transparent hazards.
    pub pit_mask: [u16; 13],
    /// Enemy deployment.
    pub red_slots: [CellCoord; 6],
    /// Frozen room order, indices in units.
    pub timeline: Vec<u8>,
    /// Remaining placement time in server ticks.
    pub placement_ticks: u16,
    /// Reserved pack generation.
    pub generation: u32,
    /// Roster revision required by Deploy.
    pub revision: u32,
    /// Current admission policy code.
    pub access: u8,
    /// Public viewing enabled.
    pub watchable: bool,
    /// Reward track, zero for XP and one for materials.
    pub reward_track: u8,
    /// Win independent of reward eligibility.
    pub victory: bool,
    /// Seeded objective, in Challenge order.
    pub challenge_id: u8,
    /// Active, completed or failed, in `ChallengeStatus` order.
    pub challenge_status: u8,
    /// Challenged patrol.
    pub mob_id: u8,
    /// Center of tile (0, 0), with 1000 mm pitch in +X and +Z.
    pub origin: WorldPos,
    /// Terrain bit x of row z, excluding dynamic occupants.
    pub walkable_mask: [u16; 13],
    /// Deployment, live combat or final result.
    pub phase: BattlePhase,
    /// Six walkable deployment options on the challenger's side.
    pub placement_slots: [CellCoord; 6],
    /// Slot taking the current turn.
    pub active_unit: u8,
    /// One-based round, zero during placement.
    pub turn: u16,
    /// True while the player can act.
    pub hero_turn: bool,
    /// Allied heroes first, then leader and companion.
    pub units: Vec<BattleUnitSnapshot>,
    /// Events for the latest accepted intent.
    pub events: Vec<CombatLogEvent>,
    /// Saved victory receipt.
    pub outcome: Option<BattleReward>,
    /// One-based chamber, zero elsewhere.
    pub dungeon_room: u8,
    /// Archon phase, zero outside the Crown.
    pub boss_phase: u8,
    /// Signed bell coordinates in the chamber export.
    pub active_pillar: Option<CellCoord>,
    /// Story zero or Resonance one to three.
    pub resonance_tier: u8,
    /// Frozen telegraph, column bits per row.
    pub warning: [u16; 13],
    /// Pending pulse power.
    pub pulse: u8,
    /// Exposure rounds remaining.
    pub exposed: u8,
    /// Ready bits in initiative order.
    pub ready_mask: u8,
    /// Spent tonic bits in initiative order.
    pub tonic_mask: u8,
    /// Room ticks left in a shared turn, zero without a deadline.
    pub turn_ticks: u16,
}

impl BattleSnapshot {
    /// Current Crypt room and the lanes that resolve on end turn.
    pub fn crypt_hazards(&self) -> Option<(u8, [u16; 13])> {
        let room = sim_core::crypt_room(self.mob_id, &self.units)?;
        Some((room, sim_core::crypt_stripes(room, self.turn.max(1))))
    }

    /// Set the legacy control flag for the active hero's own socket only.
    pub fn for_viewer(battle: &sim_core::ActiveBattle, viewer: CharId) -> Self {
        let mut frame = Self::from(battle);
        for u in &mut frame.units {
            if u.owner != Some(viewer) {
                u.book.slots = [0; 10];
                u.book.casts = [0; 10];
                u.book.cooldown = [0; 10];
            }
        }
        if frame.phase == BattlePhase::Placement {
            frame.hero_turn = frame
                .units
                .iter()
                .any(|u| u.owner == Some(viewer) && frame.ready_mask & (1 << u.id) == 0);
            return frame;
        }
        frame.hero_turn &= frame
            .units
            .get(usize::from(frame.active_unit))
            .is_some_and(|u| u.owner == Some(viewer));
        frame
    }
}

impl sim_core::BattleView for BattleSnapshot {
    fn device(&self) -> Option<CellCoord> {
        self.active_pillar.map(kernel::dungeon::bell_pad)
    }
    fn obstacles(&self) -> ([u16; 13], [u16; 13]) {
        (self.pillar_mask, self.pit_mask)
    }
    fn archon_state(&self) -> (bool, u8) {
        (self.active_pillar.is_some(), self.exposed)
    }

    fn acting_unit(&self) -> Option<u8> {
        (self.phase == BattlePhase::Active).then_some(self.active_unit)
    }

    fn battlefield(&self) -> (WorldPos, [u16; 13], &[BattleUnitSnapshot]) {
        (self.origin, self.walkable_mask, &self.units)
    }
}

impl From<&sim_core::ActiveBattle> for BattleSnapshot {
    fn from(battle: &sim_core::ActiveBattle) -> Self {
        Self {
            battle_id: battle.battle_id(),
            board_id: battle.board().0,
            rotation: battle.board().1,
            pillar_mask: sim_core::BattleView::obstacles(battle).0,
            pit_mask: sim_core::BattleView::obstacles(battle).1,
            red_slots: battle.red_slots(),
            timeline: battle.timeline(),
            placement_ticks: battle.placement_ms().div_ceil(100),
            generation: battle.pack().generation,
            revision: battle.pack().revision,
            access: battle.pack().access,
            watchable: battle.pack().watchable,
            reward_track: u8::from(battle.loot_track()),
            victory: matches!(battle.status(), sim_core::BattleStatus::Victory(_)),
            challenge_id: battle.challenge() as u8,
            challenge_status: battle.challenge_status() as u8,
            mob_id: battle.mob_id(),
            origin: battle.origin(),
            walkable_mask: battle.walkable_mask(),
            phase: battle.phase(),
            placement_slots: battle.placement_slots(),
            active_unit: battle.active_unit(),
            turn: battle.turn(),
            hero_turn: battle.phase() != BattlePhase::Finished,
            units: battle.units().to_vec(),
            events: battle.events().to_vec(),
            outcome: None,
            dungeon_room: battle.dungeon().room,
            boss_phase: battle.dungeon().phase,
            active_pillar: battle.dungeon().pillar,
            resonance_tier: battle.dungeon().tier,
            warning: battle.dungeon().warning,
            pulse: battle.dungeon().power,
            exposed: battle.dungeon().exposed,
            ready_mask: battle.dungeon().ready,
            tonic_mask: battle.dungeon().drank,
            turn_ticks: 0,
        }
    }
}
