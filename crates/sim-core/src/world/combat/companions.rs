//! Ordinary fights can have one server-owned ally. No synthetic owner ID
//! enters the participant list or the SQLite receipt vector.
use super::{
    ActiveBattle, BattlePhase, BattlePreview, Cell, ClassId, Team, TileMark, WorldPeerState, arena,
    distance, patrol::public,
};
use std::cmp::Reverse;

type Rank = (Reverse<(bool, bool, u32)>, usize, u8, u8, i16, i16);
struct Choice {
    rank: Rank,
    destination: Option<Cell>,
    slot: u8,
    target: Cell,
}

impl ActiveBattle {
    /// Update the host policy. The mailbox verifies host identity.
    pub fn policy(&mut self, access: u8, watchable: bool) -> Result<(), &'static str> {
        if !public(self.mob_id) || access > 3 {
            return Err("combat_unavailable");
        }
        self.pack.access = access;
        self.pack.watchable = watchable;
        self.events.clear();
        Ok(())
    }

    /// Enrol or dismiss a companion before human consent is collected.
    pub fn companion(
        &mut self,
        host: &WorldPeerState,
        class: Option<ClassId>,
    ) -> Result<(), &'static str> {
        if !public(self.mob_id)
            || self.phase() != BattlePhase::Placement
            || self.participants().next() != Some(host.char_id)
            || self.placement_ms == 0
        {
            return Err("combat_unavailable");
        }
        let existing = self
            .units
            .iter()
            .position(|u| u.team == Team::Ally && u.owner.is_none());
        match (existing, class) {
            (None, Some(class)) if ClassId::PLAYABLE.contains(&class) => {
                let mut peer = host.clone();
                peer.class = class;
                let level =
                    self.units[self.hero_index(host.char_id).ok_or("combat_unavailable")?].level;
                let i = self.anchors.len();
                self.join(&peer, level)?;
                self.units[i].owner = None;
                self.units[i].book.slots = kernel::deck::Deck::BLANK.fill(class, 1).slots;
                self.human_count -= 1;
            }
            (Some(i), None) => {
                self.units.remove(i);
                self.anchors.remove(i);
                for (n, u) in self.units.iter_mut().enumerate() {
                    u.id = u8::try_from(n).unwrap_or_default();
                }
                self.pack.revision = self.pack.revision.wrapping_add(1);
            }
            _ => return Err("combat_unavailable"),
        }
        self.reset_consent();
        self.face_teams();
        self.events.clear();
        Ok(())
    }

    pub(super) fn automatic_turn(&mut self, i: usize) {
        if self.units[i].team == Team::Enemy {
            self.attack_hero(i);
            return;
        }
        for action in 0..6 {
            if !self.has_living(Team::Enemy) || self.units[i].hp == 0 {
                break;
            }
            let preview = BattlePreview::movement(&self.arena, &self.units, self.units[i]);
            let Some(plan) = self.choose(i, &preview) else {
                if action == 0 {
                    self.approach_foe(i, &preview);
                }
                break;
            };
            if let Some(p) = plan.destination {
                if self.move_hero(i, p).is_err() {
                    break;
                }
            } else if self.cast(i, plan.slot, plan.target).is_err() {
                break;
            }
        }
    }

    // Only movement and casting run on trials. Restore their writes in place.
    // Debug builds check the whole battle to catch any new mutable field.
    fn reset_trial(&mut self, original: &Self) {
        self.units.clone_from(&original.units);
        self.events.clone_from(&original.events);
        self.dungeon = original.dungeon;
        self.challenge = original.challenge;
        self.backstabs = original.backstabs;
        debug_assert_eq!(self, original);
    }

    fn choose(&self, i: usize, preview: &BattlePreview) -> Option<Choice> {
        let mut best: Option<Choice> = None;
        let mut moved = self.clone();
        let mut trial = self.clone();
        for pos in arena::cells()
            .filter(|&p| p == self.units[i].pos || preview.mark(p) == TileMark::MoveReachable)
        {
            let path = preview.trace(pos);
            moved.reset_trial(self);
            if !path.is_empty() {
                moved.tackle(i);
                moved.walk(i, &path);
            }
            for target in moved.units.iter().filter(|u| u.hp > 0) {
                for slot in 0..10 {
                    trial.reset_trial(&moved);
                    if trial.cast(i, slot, target.pos).is_err() {
                        continue;
                    }
                    let utility = moved.utility(&trial);
                    if utility == (false, false, 0) {
                        continue;
                    }
                    let rank = (
                        Reverse(utility),
                        path.len(),
                        slot,
                        target.actor_id,
                        pos.y,
                        pos.x,
                    );
                    if best.as_ref().is_none_or(|b| rank < b.rank) {
                        best = Some(Choice {
                            rank,
                            destination: path.last().copied(),
                            slot,
                            target: target.pos,
                        });
                    }
                }
            }
        }
        best
    }

    fn utility(&self, trial: &Self) -> (bool, bool, u32) {
        let mut score = (false, false, 0_u32);
        for (u, v) in self.units.iter().zip(&trial.units) {
            if u.team == Team::Enemy {
                score.0 |= u.hp > 0 && v.hp == 0;
                score.2 += u.hp.saturating_sub(v.hp);
            } else if u.hp > 0 && u.hp * 4 < u.max_hp {
                score.1 |= v.hp > u.hp || v.shield > u.shield;
            }
        }
        score
    }

    fn approach_foe(&mut self, i: usize, preview: &BattlePreview) {
        let score = |p| {
            self.units
                .iter()
                .filter(|u| u.hp > 0 && u.team == Team::Enemy)
                .map(|u| distance(u.pos, p))
                .min()
                .unwrap_or_default()
        };
        let safest = arena::cells()
            .filter(|&p| preview.mark(p) == TileMark::MoveReachable)
            .min_by_key(|&p| (score(p), preview.steps(p), p.y, p.x));
        if let Some(p) = safest
            && score(p) < score(self.units[i].pos)
        {
            let _ = self.move_hero(i, p);
        }
    }
}
