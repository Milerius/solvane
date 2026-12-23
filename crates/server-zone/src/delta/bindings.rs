//! Slots are independent of distance ordering. Survivors never change slots.
use super::{
    MobSnapshot as Mob, Pose, Result, SLOTS, Sample, Sent, WorldPeerState as Peer, encode,
};
use crate::aoi::REMOTE;
use kernel::CharId;
use sim_core::PACK_SLOTS;
use std::collections::BTreeMap;

/// First slot of a pack, and the one behind the last.
#[expect(clippy::cast_possible_truncation, reason = "72 slots")]
const MOBS: (u8, u8) = (REMOTE as u8 + 1, SLOTS as u8);

#[derive(Default)]
pub(super) struct Bindings {
    heroes: BTreeMap<u8, Peer>,
    mobs: BTreeMap<u8, Mob>,
}

pub(super) struct Update<'a> {
    pub poses: Sample,
    pub warp: bool,
    remove: Vec<u8>,
    heroes: Vec<(u8, &'a Peer)>,
    mobs: Vec<(u8, Mob)>,
}

impl Update<'_> {
    pub fn changed(&self) -> bool {
        !self.remove.is_empty() || !self.heroes.is_empty() || !self.mobs.is_empty()
    }

    pub fn inherit(&self, base: &Sent) -> Sent {
        let mut poses = base.poses;
        for &slot in &self.remove {
            poses[usize::from(slot)] = None;
        }
        for slot in self
            .heroes
            .iter()
            .map(|p| p.0)
            .chain(self.mobs.iter().map(|m| m.0))
        {
            poses[usize::from(slot)] = self.poses[usize::from(slot)];
        }
        Sent {
            tick: base.tick,
            poses,
        }
    }

    pub fn patch(&self, motion: &[u8]) -> Result<Vec<u8>> {
        encode(&(&self.remove, &self.heroes, &self.mobs, motion))
    }
}

fn identity(p: &Peer, previous: &Peer) -> bool {
    p.name == previous.name
        && p.class == previous.class
        && p.equipment == previous.equipment
        && p.appearance == previous.appearance
        && p.space == previous.space
        && p.ride == previous.ride
        && p.regalia == previous.regalia
        && p.region == previous.region
        && p.attuned_mask == previous.attuned_mask
}

impl Bindings {
    pub fn baseline(&self, content: (u64, [u8; 32])) -> Result<Vec<u8>> {
        encode(&(content, &self.heroes, &self.mobs))
    }

    pub fn update<'a>(&mut self, players: &'a [Peer], mobs: &[Mob]) -> Result<Update<'a>> {
        if players.is_empty() || players.len() > REMOTE + 1 || mobs.len() > PACK_SLOTS {
            return Err("invalid count");
        }
        let mut update = Update {
            poses: [None; SLOTS],
            warp: self.heroes.get(&0).is_none_or(|old| {
                let p = &players[0];
                p.char_id != old.char_id
                    || p.space != old.space
                    || p.region != old.region
                    || p.pos.x_mm.abs_diff(old.pos.x_mm) > 5000
                    || p.pos.z_mm.abs_diff(old.pos.z_mm) > 5000
            }),
            remove: Vec::new(),
            heroes: Vec::new(),
            mobs: Vec::new(),
        };
        let mut slots = [(CharId(0), None); REMOTE + 1];
        let slots = &mut slots[..players.len()];
        for (slot, p) in slots.iter_mut().zip(players) {
            slot.0 = p.char_id;
        }
        slots.sort_unstable_by_key(|row| row.0);
        if slots.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err("duplicate hero");
        }
        if update.warp {
            self.heroes.clear();
            self.mobs.clear();
        }
        // Slot zero belongs to the viewer. Populate survivor slots in the
        // same sorted stack table used for de-duplication and removal.
        let mut free = ((1_u64 << (REMOTE + 1)) - 1) & !1;
        self.heroes.retain(|slot, p| {
            if let Ok(i) = slots.binary_search_by_key(&p.char_id, |row| row.0) {
                slots[i].1 = Some(*slot);
                free &= !(1 << *slot);
                true
            } else {
                update.remove.push(*slot);
                false
            }
        });
        for (i, p) in players.iter().enumerate() {
            let slot = if i == 0 {
                0
            } else {
                let index = slots
                    .binary_search_by_key(&p.char_id, |row| row.0)
                    .map_err(|_| "missing hero")?;
                if let Some(known) = slots[index].1 {
                    known
                } else {
                    let next =
                        u8::try_from(free.trailing_zeros()).map_err(|_| "hero slots exhausted")?;
                    free = free.checked_sub(1).ok_or("hero slots exhausted")? & free;
                    next
                }
            };
            self.refresh(slot, p, &mut update);
        }
        self.dynamics(mobs, &mut update)?;
        Ok(update)
    }

    fn refresh<'a>(&mut self, slot: u8, peer: &'a Peer, update: &mut Update<'a>) {
        update.poses[usize::from(slot)] = Some(Pose::hero(peer));
        if let Some(old) = self.heroes.get_mut(&slot) {
            if !identity(peer, old) {
                update.heroes.push((slot, peer));
            }
            old.clone_from(peer);
        } else {
            if !update.warp {
                update.heroes.push((slot, peer));
            }
            self.heroes.insert(slot, peer.clone());
        }
    }

    fn dynamics(&mut self, mobs: &[Mob], update: &mut Update<'_>) -> Result<()> {
        let mut ids = [false; 256];
        for m in mobs {
            if std::mem::replace(&mut ids[usize::from(m.id)], true) {
                return Err("duplicate mob");
            }
        }
        self.mobs.retain(|slot, m| {
            if ids[usize::from(m.id)] {
                true
            } else {
                update.remove.push(*slot);
                false
            }
        });
        for m in mobs {
            let slot = self
                .mobs
                .iter()
                .find_map(|(&s, old)| (old.id == m.id).then_some(s))
                .or_else(|| (MOBS.0..MOBS.1).find(|s| !self.mobs.contains_key(s)))
                .ok_or("mob slots exhausted")?;
            if !update.warp
                && self.mobs.get(&slot).is_none_or(|old| {
                    old.kind != m.kind
                        || old.pack != m.pack
                        || old.joinable != m.joinable
                        || old.in_combat != m.in_combat
                })
            {
                update.mobs.push((slot, *m));
            }
            update.poses[usize::from(slot)] = Some(Pose::mob(m));
            self.mobs.insert(slot, *m);
        }
        Ok(())
    }
}
