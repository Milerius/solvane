//! Private WebTransport extension to world.v8. The WebSocket envelopes are unchanged.
//! Quantization happens before retention so a lost frame can never become a base.
mod bindings;
#[cfg(test)]
mod tests;

use bindings::Bindings;
use kernel::WorldPos;
use proto::{MobSnapshot, WorldPeerState, WorldServerEnvelope as Reply};
use std::collections::VecDeque;

// The viewer and nearby heroes first, then every pack a map may export.
const SLOTS: usize = crate::aoi::REMOTE + 1 + sim_core::PACK_SLOTS;
const HISTORY: usize = 32;
pub(super) const MAX_BYTES: usize = 20 + SLOTS * 10;
const MOTION: u8 = 0xd1;
const BASELINE: u8 = 0xb0;
const PATCH: u8 = 0xb1;
const STATE: u8 = 0xb2;

type Sample = [Option<Pose>; SLOTS];
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Pose {
    xyz: [i32; 3],
    yaw: u8,
    gait: u8,
}

mod scalar;
pub(super) use scalar::newer;
use scalar::{offset, yaw};

impl Pose {
    fn new(pos: WorldPos, angle: i16, gait: u8) -> Self {
        Self {
            xyz: [pos.x_mm, pos.y_mm, pos.z_mm],
            yaw: yaw(angle),
            gait,
        }
    }

    fn hero(p: &WorldPeerState) -> Self {
        let gait = u8::from(p.moving) | (u8::from(p.aboard_skiff) << 1) | ((p.surface as u8) << 2);
        Self::new(p.pos, p.yaw_mrad, gait)
    }

    fn mob(p: &MobSnapshot) -> Self {
        Self::new(p.pos, p.yaw_mrad, u8::from(p.alive))
    }

    // Write only changed fields. A failed conversion discards the entire datagram.
    fn append(self, base: Self, slot: u8, out: &mut Vec<u8>) -> Option<()> {
        let at = out.len();
        out.extend([slot, 0]);
        for (i, (a, b)) in self.xyz.into_iter().zip(base.xyz).enumerate() {
            if a != b {
                out[at + 1] |= 1 << i;
                out.extend(offset(a, b)?.to_le_bytes());
            }
        }
        if self.yaw != base.yaw {
            out[at + 1] |= 8;
            out.push(self.yaw);
        }
        if self.gait != base.gait {
            out[at + 1] |= 16;
            out.push(self.gait);
        }
        Some(())
    }
}

struct Sent {
    tick: u32,
    poses: Sample,
}

impl Sent {
    fn changes(&self, base: &Self, view: u32, applied: u32) -> Option<Vec<u8>> {
        let mut bytes = Vec::with_capacity(MAX_BYTES);
        bytes.extend([MOTION, 0, 0, 0]);
        for n in [view, self.tick, base.tick, applied] {
            bytes.extend(n.to_le_bytes());
        }
        for (i, (&current, &old)) in self.poses.iter().zip(&base.poses).enumerate() {
            if current != old {
                current?.append(old?, u8::try_from(i).ok()?, &mut bytes)?;
                bytes[2] += 1;
            }
        }
        Some(bytes)
    }
}

#[derive(Default)]
pub(super) struct Batch {
    pub reliable: Vec<Vec<u8>>,
    pub datagram: Option<Vec<u8>>,
}

#[derive(Default)]
pub(super) struct Codec {
    view: u32,
    ack: Option<u32>,
    // Exactly the reconstructed dataset after each *sent* frame.
    sent: VecDeque<Sent>,
    bindings: Bindings,
    state: Vec<u8>,
    scratch: Vec<u8>,
    failed: u8,
    force: bool,
    content: (u64, [u8; 32]),
}

impl Codec {
    pub fn content(&mut self, version: u64, digest: [u8; 32]) {
        if self.content != (version, digest) {
            self.content = (version, digest);
            self.reset();
        }
    }

    pub fn reset(&mut self) {
        self.force = true;
    }

    pub fn acknowledge(&mut self, view: u32, tick: u32) -> bool {
        if view != self.view
            || self.force
            || self.ack.is_some_and(|a| !newer(tick, a))
            || !self.sent.iter().any(|f| f.tick == tick)
        {
            return false;
        }
        self.ack = Some(tick);
        self.failed = 0;
        true
    }

    pub fn installed(&self, view: u32) -> bool {
        !self.force && self.view == view && self.ack.is_some()
    }

    pub fn publish(&mut self, snapshot: &Reply, applied: u32) -> Result<Batch> {
        let Reply::Snapshot {
            tick,
            players,
            mobs,
            ..
        } = snapshot
        else {
            return Err("not a pose");
        };
        let [a, b, c, d, ..] = tick.to_le_bytes();
        let tick = u32::from_le_bytes([a, b, c, d]);
        let mut batch = Batch::default();
        let base = self.sent.iter().find(|f| Some(f.tick) == self.ack);
        let reference = base.or_else(|| self.sent.back());
        let stale = reference.is_some_and(|b| tick.wrapping_sub(b.tick) >= 5);
        if !self.force && !stale && base.is_none() && !self.sent.is_empty() {
            // One outstanding installation. Skip poses until this view is acknowledged.
            // Do not leak identities through an out-of-view emote or metadata
            // change. The latest owner state accompanies the next installed view.
            return Ok(batch);
        }
        if stale && self.ack.is_none() {
            self.failed += 1;
            if self.failed >= 2 {
                return Err("view installation timeout");
            }
        }
        let update = self.bindings.update(players, mobs)?;
        let frame = Sent {
            tick,
            poses: update.poses,
        };
        let mut full = self.force || stale || update.warp || base.is_none();
        if !full && let Some(base) = base {
            batch.datagram = frame.changes(&update.inherit(base), self.view, applied);
            full = batch.datagram.is_none();
        }
        if full || update.changed() {
            // A patch retains survivor poses from the acknowledged tick only. Include
            // their checked deltas in this reliable installation, never a second lane.
            self.view = self.view.checked_add(1).ok_or("view exhausted")?;
            let motion = batch.datagram.take().unwrap_or_default();
            let body = if full {
                self.bindings.baseline(self.content)?
            } else {
                update.patch(&motion)?
            };
            batch.reliable = chunks(
                if full { BASELINE } else { PATCH },
                self.view,
                tick,
                applied,
                &body,
            )?;
            self.sent.clear();
            self.ack = None;
            self.force = false;
            self.state.clear();
        }
        if self.sent.len() == HISTORY {
            self.sent.pop_front();
        }
        self.sent.push_back(frame);
        self.metadata(snapshot, &mut batch)?;
        Ok(batch)
    }

    fn metadata(&mut self, snapshot: &Reply, batch: &mut Batch) -> Result<()> {
        let Reply::Snapshot {
            last_seq,
            total_online,
            skiff,
            satchel,
            harvest_ready_mask,
            emotes,
            ..
        } = snapshot
        else {
            return Err("missing state");
        };
        self.scratch.clear();
        self.scratch = postcard::to_extend(
            &(
                self.view,
                last_seq,
                total_online,
                skiff,
                satchel,
                harvest_ready_mask,
                emotes,
            ),
            std::mem::take(&mut self.scratch),
        )
        .map_err(|_| "invalid bindings")?;
        if self.state != self.scratch {
            if self.scratch.len() >= 4096 {
                return Err("oversized state");
            }
            let mut packet = Vec::with_capacity(1 + self.scratch.len());
            packet.push(STATE);
            packet.extend_from_slice(&self.scratch);
            batch.reliable.push(packet);
            std::mem::swap(&mut self.state, &mut self.scratch);
        }
        Ok(())
    }
}

fn encode(value: &impl serde::Serialize) -> Result<Vec<u8>> {
    postcard::to_allocvec(value).map_err(|_| "invalid bindings")
}

fn chunks(tag: u8, view: u32, tick: u32, applied: u32, bytes: &[u8]) -> Result<Vec<Vec<u8>>> {
    const CHUNK: usize = 4080;
    if bytes.is_empty() || bytes.len() > 16 * 1024 {
        return Err("invalid baseline size");
    }
    let count = u8::try_from(bytes.len().div_ceil(CHUNK)).map_err(|_| "too many chunks")?;
    let mut frames = Vec::with_capacity(usize::from(count));
    for (index, data) in (0..count).zip(bytes.chunks(CHUNK)) {
        let mut out = Vec::with_capacity(16 + data.len());
        out.extend([tag, index, count, 0]);
        for n in [view, tick, applied] {
            out.extend(n.to_le_bytes());
        }
        out.extend(data);
        frames.push(out);
    }
    Ok(frames)
}
