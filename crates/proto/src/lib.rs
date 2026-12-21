//! One postcard envelope per binary WebSocket message. Welcome negotiates the server version.

pub mod delta;
mod world;
pub use delta::*;
pub use world::*;

use i18n::Locale;
use kernel::UnitId;
use serde::{Deserialize, Serialize};
use sim_core::{CombatCommand, MatchSnapshot};

/// Schema version shared by the client and the zone.
pub const PROTOCOL_VERSION: u16 = 1;

/// A sequenced request. Sequence numbers start at one on each new socket.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientEnvelope {
    /// Must equal [`PROTOCOL_VERSION`].
    pub version: u16,
    /// Increasing request number, including pings and resets.
    pub seq: u64,
    /// The requested action, never client-supplied state.
    pub intent: ClientIntent,
}

/// Inputs accepted by a zone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientIntent {
    /// Enter the starter encounter.
    Join {
        /// Requested name for the party's hero.
        hero_name: String,
        /// UI language selected at join time.
        locale: Locale,
    },
    /// Ask the simulation to validate and perform a tactical action.
    Command(CombatCommand),
    /// Restart the encounter without resetting the session sequence.
    Reset,
    /// Request a latency sample.
    Ping {
        /// Client timestamp to echo unchanged.
        client_ms: u64,
    },
}

/// Authoritative replies and room broadcasts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerEnvelope {
    /// Initial synchronization on successful join.
    Welcome {
        /// Negotiated protocol version.
        version: u16,
        /// Unit the recipient can control.
        unit_id: UnitId,
        /// Current state, including any actions taken before joining.
        snapshot: MatchSnapshot,
    },
    /// Complete state after an accepted action and any ensuing AI turns.
    StateUpdate {
        /// Highest request number processed for this recipient.
        last_seq: u64,
        /// New authoritative state.
        snapshot: MatchSnapshot,
        /// Localization key for the action that just resolved.
        note: String,
    },
    /// A request failed validation.
    Rejected {
        /// Offending sequence, or zero for an unreadable frame.
        seq: u64,
        /// Localization key describing the failure.
        reason: String,
    },
    /// Echo of a latency sample.
    Pong {
        /// Original client timestamp.
        client_ms: u64,
    },
}

/// Failure to encode or validate one complete wire message.
#[derive(Debug, PartialEq, Eq)]
pub enum WireError {
    /// A tactical payload violates a structural or size limit.
    InvalidBattle,
    /// A different wire schema was requested.
    Version(u16),
    /// Malformed or incomplete postcard data.
    Codec(postcard::Error),
    /// More than one envelope in a single message.
    TrailingBytes,
}

impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidBattle => f.write_str("invalid tactical frame"),
            Self::Version(v) => write!(f, "unsupported protocol version {v}"),
            Self::Codec(error) => error.fmt(f),
            Self::TrailingBytes => f.write_str("trailing bytes after envelope"),
        }
    }
}

impl std::error::Error for WireError {}

fn check_version(version: u16) -> Result<(), WireError> {
    if version == PROTOCOL_VERSION {
        Ok(())
    } else {
        Err(WireError::Version(version))
    }
}

fn check_server(frame: &ServerEnvelope) -> Result<(), WireError> {
    if let ServerEnvelope::Welcome { version, .. } = frame {
        check_version(*version)?;
    }
    Ok(())
}

fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, WireError> {
    let (frame, rest) = postcard::take_from_bytes(bytes).map_err(WireError::Codec)?;
    if !rest.is_empty() {
        return Err(WireError::TrailingBytes);
    }
    Ok(frame)
}

// Start with a typical envelope. Larger valid names and snapshots still grow
// normally, without imposing a new wire limit.
fn encode(frame: &impl Serialize, capacity: usize) -> Result<Vec<u8>, WireError> {
    postcard::to_extend(frame, Vec::with_capacity(capacity)).map_err(WireError::Codec)
}

/// Validate and serialize a client request.
pub fn encode_client(frame: &ClientEnvelope) -> Result<Vec<u8>, WireError> {
    check_version(frame.version)?;
    encode(frame, 24)
}

/// Deserialize exactly one compatible client request.
pub fn decode_client(bytes: &[u8]) -> Result<ClientEnvelope, WireError> {
    let frame: ClientEnvelope = decode(bytes)?;
    check_version(frame.version)?;
    Ok(frame)
}

/// Serialize a server reply, checking the version on Welcome.
pub fn encode_server(frame: &ServerEnvelope) -> Result<Vec<u8>, WireError> {
    check_server(frame)?;
    let capacity = match frame {
        ServerEnvelope::Pong { .. } => 12,
        ServerEnvelope::Rejected { .. } => 32,
        ServerEnvelope::Welcome { .. } | ServerEnvelope::StateUpdate { .. } => 128,
    };
    encode(frame, capacity)
}

/// Deserialize exactly one server reply and validate the handshake.
pub fn decode_server(bytes: &[u8]) -> Result<ServerEnvelope, WireError> {
    let frame = decode(bytes)?;
    check_server(&frame)?;
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::{snapshot_world, spawn_starter_world};

    #[test]
    fn every_intent_round_trips() -> Result<(), WireError> {
        for intent in [
            ClientIntent::Join {
                hero_name: "星".into(),
                locale: Locale::Ja,
            },
            ClientIntent::Command(CombatCommand::EndTurn { actor: UnitId(1) }),
            ClientIntent::Reset,
            ClientIntent::Ping {
                client_ms: u64::MAX,
            },
        ] {
            let request = ClientEnvelope {
                version: PROTOCOL_VERSION,
                seq: 900,
                intent,
            };
            let bytes = encode_client(&request)?;
            assert_eq!(
                bytes,
                postcard::to_allocvec(&request).map_err(WireError::Codec)?
            );
            assert_eq!(decode_client(&bytes)?, request);
        }
        Ok(())
    }

    #[test]
    fn every_reply_round_trips() -> Result<(), WireError> {
        let snapshot = snapshot_world(&mut spawn_starter_world());
        for reply in [
            ServerEnvelope::Welcome {
                version: PROTOCOL_VERSION,
                unit_id: UnitId(1),
                snapshot: snapshot.clone(),
            },
            ServerEnvelope::StateUpdate {
                last_seq: 3,
                snapshot,
                note: "moved".into(),
            },
            ServerEnvelope::Rejected {
                seq: 4,
                reason: "blocked".into(),
            },
            ServerEnvelope::Pong { client_ms: 123 },
        ] {
            let bytes = encode_server(&reply)?;
            assert_eq!(
                bytes,
                postcard::to_allocvec(&reply).map_err(WireError::Codec)?
            );
            assert_eq!(decode_server(&bytes)?, reply);
        }
        Ok(())
    }

    #[test]
    fn incompatible_versions_fail_in_both_directions() -> postcard::Result<()> {
        let version = PROTOCOL_VERSION + 1;
        let request = ClientEnvelope {
            version,
            seq: 1,
            intent: ClientIntent::Reset,
        };
        let reply = ServerEnvelope::Welcome {
            version,
            unit_id: UnitId(1),
            snapshot: snapshot_world(&mut spawn_starter_world()),
        };
        assert_eq!(encode_client(&request), Err(WireError::Version(version)));
        assert_eq!(encode_server(&reply), Err(WireError::Version(version)));
        assert_eq!(
            decode_client(&postcard::to_allocvec(&request)?),
            Err(WireError::Version(version))
        );
        assert_eq!(
            decode_server(&postcard::to_allocvec(&reply)?),
            Err(WireError::Version(version))
        );
        Ok(())
    }

    #[test]
    fn each_frame_must_contain_one_complete_envelope() -> Result<(), WireError> {
        let mut bytes = encode_server(&ServerEnvelope::Pong { client_ms: 5 })?;
        assert!(decode_server(&bytes[..1]).is_err());
        bytes.push(0);
        assert_eq!(decode_server(&bytes), Err(WireError::TrailingBytes));
        assert!(decode_client(&[]).is_err());
        Ok(())
    }
}
