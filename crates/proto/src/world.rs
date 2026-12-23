//! Binary messages for the continent WebSocket endpoint.

use super::{WireError, decode};
use i18n::Locale;
use kernel::{CellCoord, CharId, ClassId, RegionId, SkiffPhase, WorldPos};
use serde::{Deserialize, Serialize};
pub use sim_core::{
    ActiveEmote, BattlePhase, BattleUnitSnapshot as CombatantSnapshot, BattleUnitSnapshot,
    Challenge, ChallengeStatus, CombatLogEvent, Element, EmoteKind, Facing, MobSnapshot, StateFlag,
    StatusKind, UnitStatus, WorldPeerState,
};

/// Free-World schema negotiated independently of the combat protocol.
pub const WORLD_PROTOCOL_VERSION: u16 = 16;

/// Browser upgrade token. Envelope schema is negotiated separately in Join.
pub const WORLD_SUBPROTOCOL: &str = "world.v8";

/// A single sequenced Free-World request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldClientEnvelope {
    /// Must equal [`WORLD_PROTOCOL_VERSION`].
    pub version: u16,
    /// Strictly increasing per socket, starting at one.
    pub seq: u64,
    /// Input for this socket's own character.
    pub intent: WorldClientIntent,
}

/// Inputs accepted by the authoritative Free-World room.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldClientIntent {
    /// Enter Valdoria.
    Join {
        /// Requested display name.
        name: String,
        /// Initial hero class.
        class: ClassId,
        /// Catalog selections matching the requested class.
        appearance: [u8; 12],
        /// Initial guest loadout. Signed joins always use the saved roster.
        equipment: Option<[u8; 4]>,
        /// Preferred interface language.
        locale: Locale,
    },
    /// Request a path to a point on the horizontal plane.
    MoveTo {
        /// Target X in millimeters.
        x_mm: i32,
        /// Target Z in millimeters.
        z_mm: i32,
    },
    /// Steer in world space until the next input. Zero stops movement.
    Steer {
        /// Signed horizontal X component.
        dir_x: i8,
        /// Signed horizontal Z component.
        dir_z: i8,
    },
    /// Request a different hero without leaving the room.
    SwitchClass(ClassId),
    /// Sample round-trip latency.
    Ping {
        /// Opaque timestamp to echo.
        client_ms: u64,
    },
    /// Travel to an unlocked arch.
    WarpWaystone(RegionId),
    /// Use the nearest shrine threshold.
    ToggleShrineDoor,
    /// Board or disembark at the active pier.
    ToggleSkiff,
    /// Run when true and walk when false.
    SetRunMode(bool),
    /// Save a new character look and name.
    SetAppearance {
        /// Twelve catalog bytes, beginning with the class.
        appearance: [u8; 12],
        /// Head, right hand, left hand and back selections.
        equipment: [u8; 4],
        /// Display name.
        name: String,
    },
    /// Gather at a site in the current space.
    HarvestNode(u8),
    /// Display a predefined phrase to nearby peers.
    TriggerEmote(EmoteKind),
    /// Challenge a nearby patrol by its stable group ID.
    ChallengeMob(u8),
    /// Join a nearby group while it is still placing heroes.
    JoinBattle(u8),
    /// Change this hero's starting tile before combat begins.
    CombatPlace {
        /// Local column.
        gx: i8,
        /// Local row.
        gz: i8,
    },
    /// Start round one with the current deployment.
    CombatReady,
    /// Walk to a tile on the current grid.
    CombatMove {
        /// Local column.
        gx: i8,
        /// Local row.
        gz: i8,
    },
    /// Cast a spell from this character's Order.
    CombatCast {
        /// Index in the ten-slot deck.
        spell_slot: u8,
        /// Target column.
        gx: i8,
        /// Target row.
        gz: i8,
    },
    /// Yield to the next ally or resolve enemy turns.
    CombatEndTurn,
    /// Leave without rewards.
    CombatRetreat,
    /// Descend from the timber jetty or use the mainland Atlas to return.
    TravelDawnbreak {
        /// True for Valdoria, false for the jetty.
        to_mainland: bool,
    },
    /// Work at an exported station in the current space.
    UseWorkshop(u8),
    /// Change orientation without spending points.
    FaceDirection(Facing),
    /// Open a dungeon lobby, tier zero for story.
    Descend {
        /// Silent Crypt 14 or Belfry 16.
        mob: u8,
        /// Story or Resonance difficulty.
        tier: u8,
    },
    /// Join a nearby Belfry host before Ready.
    JoinDungeon(CharId),
    /// Drink recipe 1 or 16 on the active turn.
    UseTonic(u8),
    /// Perform an indexed mainland interaction at its registered landmark.
    StoryStep(u8),
    /// Reopen own deployment while other seats are still placing.
    CombatUnready,
    /// Reposition on a free Blue pad.
    PlaceHero(CellCoord),
    /// Generation and revision checked tactical commands.
    Tactics(TacticalIntent),
    /// Confirm the idle encounter at the observed checkpoint.
    EngagePack {
        /// Private run key.
        run: u64,
        /// Committed checkpoint.
        revision: u64,
    },
    /// Reveal an already-settled personal grant.
    OpenBossChest {
        /// Private run key.
        run: u64,
        /// Committed checkpoint.
        revision: u64,
    },
    /// Climb onto or leave the mount in paperdoll slot 11.
    ToggleMount,
}

/// Saved progression visible to the owning socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressionSnapshot {
    /// Current level.
    pub level: u16,
    /// Unspent experience towards the next level.
    pub xp: u32,
    /// Currency balance.
    pub kamas: u64,
    /// Vault Seals indexed by region.
    pub seals: [u16; 3],
}

impl Default for ProgressionSnapshot {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0,
            kamas: 0,
            seals: [0; 3],
        }
    }
}

/// Victory receipt, sent only after saving the entire award.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleReward {
    /// Experience earned before rollover.
    pub xp_gained: u32,
    /// Currency gained.
    pub kamas_gained: u64,
    /// Region receiving one Vault Seal.
    pub region_seal: RegionId,
    /// Saved totals after the award.
    pub progression: ProgressionSnapshot,
}

mod tactics;
#[cfg(not(target_arch = "wasm32"))]
mod validation;
pub use tactics::*;

/// Public pose and boarding window of the Suntide Skiff.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkiffSnapshot {
    /// Hull pivot in exterior coordinates.
    pub pos: WorldPos,
    /// Bow heading measured from +Z towards +X.
    pub yaw_mrad: i16,
    /// Current stop or direction of travel.
    pub phase: SkiffPhase,
    /// Remaining time at this pier, zero at sea.
    pub dock_remaining_ms: u16,
}

impl From<&sim_core::SkiffState> for SkiffSnapshot {
    fn from(state: &sim_core::SkiffState) -> Self {
        Self {
            pos: state.pos,
            yaw_mrad: state.yaw_mrad,
            phase: state.phase,
            dock_remaining_ms: state.dock_remaining_ms,
        }
    }
}

/// Authoritative Free-World replies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldServerEnvelope {
    /// Initial synchronization after a successful join.
    Welcome {
        /// Negotiated Free-World schema.
        version: u16,
        /// The recipient's own character.
        char_id: CharId,
        /// The recipient's authoritative loadout.
        equipment: [u8; 4],
        /// Region hosting the session.
        region: RegionId,
        /// Authoritative tick at join.
        tick: u64,
        /// All joined players and bots before spatial filtering.
        total_online: u16,
        /// Authoritative skiff at this tick.
        skiff: SkiffSnapshot,
        /// Visible peers including the recipient.
        players: Vec<WorldPeerState>,
        /// Personal herb, pearl and shard counts.
        satchel: [u16; 3],
        /// Bit i is set when site i is ready for this recipient.
        harvest_ready_mask: u64,
        /// Unexpired phrases from visible speakers.
        emotes: Vec<ActiveEmote>,
        /// Patrols in the viewer's space.
        mobs: Vec<MobSnapshot>,
        /// Recovered private encounter if still reserved.
        battle: Option<BattleSnapshot>,
        /// Saved roster totals.
        progression: ProgressionSnapshot,
    },
    /// Movement, membership, hero change or keepalive update.
    Snapshot {
        /// Highest sequence processed for the recipient.
        last_seq: u64,
        /// Simulation tick for these positions.
        tick: u64,
        /// Authoritative tick time in microseconds, saturated at 65535.
        server_tick_us: u16,
        /// All joined players and bots before spatial filtering.
        total_online: u16,
        /// Authoritative skiff at this tick.
        skiff: SkiffSnapshot,
        /// Visible peers including the recipient.
        players: Vec<WorldPeerState>,
        /// Personal herb, pearl and shard counts.
        satchel: [u16; 3],
        /// Bit i is set when site i is ready for this recipient.
        harvest_ready_mask: u64,
        /// Unexpired phrases from visible speakers.
        emotes: Vec<ActiveEmote>,
        /// Patrols in the viewer's space.
        mobs: Vec<MobSnapshot>,
    },
    /// Private response to a tactical intent. Retreat clears the encounter.
    BattleUpdate(Option<BattleSnapshot>),
    /// A delayed public round, without private or actionable state.
    WatchUpdate(Option<PublicRound>),
    /// Walk state replaces the tactical overlay. None means exterior return.
    Dungeon(Option<sim_core::RoomView>),
    /// Personal chest items from the committed receipt.
    BossLoot {
        /// First reveal for this owner.
        first: bool,
        /// Original item deltas.
        items: Vec<(String, u32)>,
        /// Experience granted.
        xp: u32,
        /// Sunmarks granted.
        sunmarks: u64,
    },
    /// Rejected request.
    Rejected {
        /// Sequence number, or zero for malformed input.
        seq: u64,
        /// Localization key for the rejection.
        reason: String,
    },
    /// Echo of a latency sample.
    Pong {
        /// Client timestamp, unchanged.
        client_ms: u64,
    },
}

impl WorldServerEnvelope {
    /// Residents are replicated by zone and authoritative tick, with no per-frame pose payload.
    pub fn npc_poses(&self) -> Vec<sim_core::NpcPose> {
        match self {
            Self::Welcome { players, tick, .. } | Self::Snapshot { players, tick, .. } => {
                players.first().map_or_else(Vec::new, |viewer| {
                    sim_core::npc_routine_poses(viewer.space, *tick).collect()
                })
            }
            _ => vec![],
        }
    }
}

fn check_version(version: u16) -> Result<(), WireError> {
    if version == WORLD_PROTOCOL_VERSION {
        Ok(())
    } else {
        Err(WireError::Version(version))
    }
}

fn check_welcome(frame: &WorldServerEnvelope) -> Result<(), WireError> {
    #[cfg(not(target_arch = "wasm32"))]
    validation::check(frame)?;
    if let WorldServerEnvelope::Welcome { version, .. } = frame {
        check_version(*version)?;
    }
    Ok(())
}

/// Serializes a compatible client request.
pub fn encode_world_client(frame: &WorldClientEnvelope) -> Result<Vec<u8>, WireError> {
    check_version(frame.version)?;
    crate::encode(frame, 32)
}

/// Requires exactly one compatible request.
pub fn decode_world_client(bytes: &[u8]) -> Result<WorldClientEnvelope, WireError> {
    if bytes.len() > 4096 {
        return Err(WireError::InvalidBattle);
    }
    let frame: WorldClientEnvelope = decode(bytes)?;
    check_version(frame.version)?;
    Ok(frame)
}

/// Serializes a reply, checking the schema on welcome.
pub fn encode_world_server(frame: &WorldServerEnvelope) -> Result<Vec<u8>, WireError> {
    check_welcome(frame)?;
    let capacity = match frame {
        WorldServerEnvelope::Snapshot { players, mobs, .. }
        | WorldServerEnvelope::Welcome { players, mobs, .. } => {
            128 + players.len().min(49) * 64 + mobs.len().min(sim_core::PACK_SLOTS) * 56
        }
        WorldServerEnvelope::BattleUpdate(Some(_)) => 512,
        WorldServerEnvelope::Dungeon(Some(_)) => 192,
        _ => 32,
    };
    let bytes = crate::encode(frame, capacity)?;
    if matches!(
        frame,
        WorldServerEnvelope::BattleUpdate(_) | WorldServerEnvelope::Dungeon(_)
    ) && bytes.len() > 4096
    {
        return Err(WireError::InvalidBattle);
    }
    Ok(bytes)
}

/// Requires exactly one reply and validates the handshake.
pub fn decode_world_server(bytes: &[u8]) -> Result<WorldServerEnvelope, WireError> {
    let frame = decode(bytes)?;
    check_welcome(&frame)?;
    Ok(frame)
}

#[cfg(test)]
mod tests;
