//! Slots are independent of distance ordering. Survivors never change slots.
use super::{
    MobSnapshot as Mob, Pose, Result, SLOTS, Sample, Sent, WorldPeerState as Peer, encode,
};
use crate::aoi::REMOTE;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Bindings {
    heroes: BTreeMap<u8, Peer>,
    mobs: BTreeMap<u8, Mob>,
}

pub(super) struct Update {
    pub poses: Sample,
    pub warp: bool,
    remove: Vec<u8>,
    heroes: Vec<(u8, Peer)>,
    mobs: Vec<(u8, Mob)>,
}

impl Update {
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
        && p.region == previous.region
        && p.attuned_mask == previous.attuned_mask
}

impl Bindings {
    pub fn baseline(&self, content: (u64, [u8; 32])) -> Result<Vec<u8>> {
        encode(&(content, &self.heroes, &self.mobs))
    }

    pub fn update(&mut self, players: &[Peer], mobs: &[Mob]) -> Result<Update> {
        if players.is_empty() || players.len() > REMOTE + 1 || mobs.len() > 16 {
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
        let ids: BTreeSet<_> = players.iter().map(|p| p.char_id).collect();
        if ids.len() != players.len() {
            return Err("duplicate hero");
        }
        if update.warp {
            self.heroes.clear();
            self.mobs.clear();
        }
        self.heroes.retain(|slot, p| {
            if ids.contains(&p.char_id) {
                true
            } else {
                update.remove.push(*slot);
                false
            }
        });
        let slots: BTreeMap<_, _> = self
            .heroes
            .iter()
            .map(|(&slot, p)| (p.char_id, slot))
            .collect();
        for (i, p) in players.iter().enumerate() {
            let slot = if i == 0 {
                0
            } else if let Some(&known) = slots.get(&p.char_id) {
                known
            } else {
                (1..=48)
                    .find(|s| !self.heroes.contains_key(s))
                    .ok_or("hero slots exhausted")?
            };
            if self.heroes.get(&slot).is_none_or(|old| !identity(p, old)) {
                update.heroes.push((slot, p.clone()));
            }
            update.poses[usize::from(slot)] = Some(Pose::hero(p));
            self.heroes.insert(slot, p.clone());
        }
        self.dynamics(mobs, &mut update)?;
        Ok(update)
    }

    fn dynamics(&mut self, mobs: &[Mob], update: &mut Update) -> Result<()> {
        let ids: BTreeSet<_> = mobs.iter().map(|m| m.id).collect();
        if ids.len() != mobs.len() {
            return Err("duplicate mob");
        }
        self.mobs.retain(|slot, m| {
            if ids.contains(&m.id) {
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
                .or_else(|| (49..=64).find(|s| !self.mobs.contains_key(s)))
                .ok_or("mob slots exhausted")?;
            if self.mobs.get(&slot).is_none_or(|old| {
                old.kind != m.kind
                    || old.pack != m.pack
                    || old.joinable != m.joinable
                    || old.in_combat != m.in_combat
            }) {
                update.mobs.push((slot, *m));
            }
            update.poses[usize::from(slot)] = Some(Pose::mob(m));
            self.mobs.insert(slot, *m);
        }
        Ok(())
    }
}
