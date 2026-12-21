//! Keep the wire types as the only serializer. A legacy socket owns scratch
//! rows only when its 32-player projection is smaller than the server view.

use super::{FRAME_BYTES, Reply, encode_world_server};
use proto::{ActiveEmote, MobSnapshot, WorldPeerState};

const LEGACY_PLAYERS: usize = 32;

#[derive(Default)]
pub(super) struct Projection {
    players: Vec<WorldPeerState>,
    emotes: Vec<ActiveEmote>,
    mobs: Vec<MobSnapshot>,
}

impl Projection {
    pub(super) fn legacy(&mut self, reply: &Reply) -> Option<Vec<u8>> {
        match reply {
            Reply::Snapshot { players, .. } if players.len() > LEGACY_PLAYERS => {
                let frame = self.snapshot(reply)?;
                let bytes = encode_bounded(&frame, FRAME_BYTES);
                if let Reply::Snapshot {
                    players,
                    emotes,
                    mobs,
                    ..
                } = frame
                {
                    *self = Self {
                        players,
                        emotes,
                        mobs,
                    };
                }
                bytes
            }
            Reply::Welcome { players, .. } if players.len() > LEGACY_PLAYERS => {
                let mut frame = reply.clone();
                if let Reply::Welcome {
                    players, emotes, ..
                } = &mut frame
                {
                    players.truncate(LEGACY_PLAYERS);
                    emotes.retain(|e| visible(players, e));
                }
                encode_bounded(&frame, FRAME_BYTES)
            }
            _ => encode_bounded(reply, FRAME_BYTES),
        }
    }

    fn snapshot(&mut self, reply: &Reply) -> Option<Reply> {
        let Reply::Snapshot {
            last_seq,
            tick,
            server_tick_us,
            total_online,
            skiff,
            players,
            satchel,
            harvest_ready_mask,
            emotes,
            mobs,
        } = reply
        else {
            return None;
        };
        players[..LEGACY_PLAYERS].clone_into(&mut self.players);
        self.mobs.clone_from(mobs);
        self.emotes.clear();
        self.emotes
            .extend(emotes.iter().filter(|e| visible(&self.players, e)));
        Some(Reply::Snapshot {
            last_seq: *last_seq,
            tick: *tick,
            server_tick_us: *server_tick_us,
            total_online: *total_online,
            skiff: *skiff,
            satchel: *satchel,
            harvest_ready_mask: *harvest_ready_mask,
            players: std::mem::take(&mut self.players),
            emotes: std::mem::take(&mut self.emotes),
            mobs: std::mem::take(&mut self.mobs),
        })
    }
}

fn visible(players: &[WorldPeerState], emote: &ActiveEmote) -> bool {
    players.iter().any(|p| p.char_id == emote.char_id)
}

pub(crate) fn encode_bounded(reply: &Reply, limit: usize) -> Option<Vec<u8>> {
    let bytes = encode_world_server(reply).ok()?;
    if bytes.len() <= limit {
        return Some(bytes);
    }
    let (mut over, original) = match reply {
        Reply::Welcome {
            players, emotes, ..
        }
        | Reply::Snapshot {
            players, emotes, ..
        } => (players.len(), emotes),
        _ => return None,
    };
    // Only oversize frames pay for a working copy. Move rows into a stack
    // while bisecting so even long multibyte names are copied just once.
    let mut candidate = reply.clone();
    let mut tail = Vec::with_capacity(over);
    let mut fit = 0;
    let mut best = None;
    while over > fit + 1 {
        let count = usize::midpoint(fit, over);
        if let Reply::Welcome {
            players, emotes, ..
        }
        | Reply::Snapshot {
            players, emotes, ..
        } = &mut candidate
        {
            while players.len() > count {
                tail.push(players.pop()?);
            }
            while players.len() < count {
                players.push(tail.pop()?);
            }
            emotes.clear();
            emotes.extend(original.iter().filter(|e| visible(players, e)));
        }
        let trial = encode_world_server(&candidate).ok()?;
        if trial.len() <= limit {
            best = Some(trial);
            fit = count;
        } else {
            over = count;
        }
    }
    best
}
