//! Single owner of the encounter and its connection-scoped sequence numbers.

use std::collections::HashMap;

use kernel::UnitId;
use proto::{ClientEnvelope, ClientIntent, PROTOCOL_VERSION, ServerEnvelope};
use sim_core::{CombatCommand, CommandError, StarterMatch};
use tokio::sync::mpsc;

const HERO: UnitId = UnitId(1);

pub(super) type Mailbox = mpsc::Sender<Event>;

pub(super) enum Event {
    Connect(u64, mpsc::Sender<ServerEnvelope>),
    Request(u64, ClientEnvelope),
    Leave(u64),
}

struct Session {
    out: mpsc::Sender<ServerEnvelope>,
    last_seq: u64,
    joined: bool,
}

struct Room {
    arena: StarterMatch,
    sessions: HashMap<u64, Session>,
}

pub(super) fn spawn() -> Mailbox {
    let (tx, mut rx) = mpsc::channel(128);
    tokio::spawn(async move {
        let mut room = Room {
            arena: StarterMatch::default(),
            sessions: HashMap::new(),
        };
        while let Some(event) = rx.recv().await {
            match event {
                Event::Connect(id, out) => {
                    room.sessions.insert(
                        id,
                        Session {
                            out,
                            last_seq: 0,
                            joined: false,
                        },
                    );
                }
                Event::Request(id, frame) => room.request(id, frame),
                Event::Leave(id) => {
                    room.sessions.remove(&id);
                }
            }
        }
    });
    tx
}

impl Room {
    fn request(&mut self, id: u64, frame: ClientEnvelope) {
        let Some(session) = self.sessions.get_mut(&id) else {
            return;
        };
        let seq = frame.seq;
        if seq <= session.last_seq {
            return;
        }
        // Consume even rejected attempts so a late retry cannot become valid on a new turn.
        session.last_seq = seq;
        let joined = session.joined;
        let reply = match frame.intent {
            ClientIntent::Ping { client_ms } => ServerEnvelope::Pong { client_ms },
            ClientIntent::Join { hero_name, .. } if !joined => {
                let name = hero_name.trim();
                if name.is_empty() || name.chars().count() > 20 || name.contains(char::is_control) {
                    ServerEnvelope::Rejected {
                        seq,
                        reason: "invalid_name".into(),
                    }
                } else {
                    self.join(id, name)
                }
            }
            ClientIntent::Join { .. } => ServerEnvelope::Rejected {
                seq,
                reason: "already_joined".into(),
            },
            _ if !joined => ServerEnvelope::Rejected {
                seq,
                reason: "join_first".into(),
            },
            ClientIntent::Reset => {
                self.arena.reset();
                return self.broadcast("arena_reset");
            }
            ClientIntent::Command(command) => match self.apply(command) {
                Ok(note) => return self.broadcast(note),
                Err(error) => ServerEnvelope::Rejected {
                    seq,
                    reason: reason(error).into(),
                },
            },
        };
        if let Some(session) = self.sessions.get(&id)
            && session.out.try_send(reply).is_err()
        {
            self.sessions.remove(&id);
        }
    }

    fn join(&mut self, id: u64, name: &str) -> ServerEnvelope {
        // The starter arena has one allied unit. Later arrivals share its live state.
        if !self.sessions.values().any(|s| s.joined) {
            self.arena.set_name(HERO, name);
        }
        if let Some(session) = self.sessions.get_mut(&id) {
            session.joined = true;
        }
        ServerEnvelope::Welcome {
            version: PROTOCOL_VERSION,
            unit_id: HERO,
            snapshot: self.arena.snapshot(),
        }
    }

    fn apply(&mut self, command: CombatCommand) -> Result<&'static str, CommandError> {
        if command.actor() != HERO {
            return Err(CommandError::NotYourTurn);
        }
        self.arena.apply(command)?;
        Ok(match command {
            CombatCommand::Move { .. } => "moved",
            CombatCommand::Cast { .. } => "cast",
            CombatCommand::EndTurn { .. } => {
                self.arena.run_enemy_turns();
                "combat_your_turn"
            }
        })
    }

    fn broadcast(&mut self, note: &str) {
        let mut snapshot = Some(self.arena.snapshot());
        let mut remaining = self.sessions.values().filter(|s| s.joined).count();
        // A full outbox disconnects the slow reader instead of blocking the simulation.
        self.sessions.retain(|_, session| {
            if !session.joined {
                return true;
            }
            remaining -= 1;
            let frame = if remaining == 0 {
                snapshot.take()
            } else {
                snapshot.clone()
            };
            frame.is_some_and(|snapshot| {
                session
                    .out
                    .try_send(ServerEnvelope::StateUpdate {
                        last_seq: session.last_seq,
                        snapshot,
                        note: note.into(),
                    })
                    .is_ok()
            })
        });
    }
}

fn reason(error: CommandError) -> &'static str {
    match error {
        CommandError::MatchFinished => "finished",
        CommandError::NotYourTurn => "not_your_turn",
        CommandError::InvalidCell => "invalid_cell",
        CommandError::InsufficientResources => "no_points",
        CommandError::OutOfRange => "out_of_range",
        CommandError::BlockedLineOfSight => "blocked",
        CommandError::UnknownSpell => "unknown_spell",
    }
}

#[cfg(test)]
mod tests;
