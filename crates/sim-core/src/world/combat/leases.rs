//! Individual departures never renumber a committed initiative queue.
use super::{ActiveBattle, BattleAction, BattlePhase};

#[cfg(not(target_arch = "wasm32"))]
impl ActiveBattle {
    /// Invitations belong to the placement, independently of any connection.
    /// Keep a canonical order so duplicate deliveries are idempotent.
    pub fn invite(
        &mut self,
        host: kernel::CharId,
        guest: kernel::CharId,
    ) -> Result<(), &'static str> {
        if self.participants().next() != Some(host)
            || self.phase() != BattlePhase::Placement
            || self.dungeon.room != 0
            || guest.0 == 0
            || crate::is_bot_id(guest)
            || self.participants().any(|id| id == guest)
        {
            return Err("combat_unavailable");
        }
        if let Err(index) = self.invitations.binary_search(&guest) {
            if self.invitations.len() >= 8 {
                return Err("combat_unavailable");
            }
            self.invitations.insert(index, guest);
        }
        Ok(())
    }

    /// The caller also checks party ownership, realm, distance and current access.
    pub fn invited(&self, id: kernel::CharId) -> bool {
        self.invitations.binary_search(&id).is_ok()
    }

    pub(super) fn valid_invitations(&self) -> bool {
        self.invitations.is_empty()
            || (self.turn == 0
                && self.dungeon.room == 0
                && self.invitations.len() <= 8
                && self.invitations.windows(2).all(|pair| pair[0] < pair[1])
                && self
                    .invitations
                    .iter()
                    .all(|&id| id.0 != 0 && !crate::is_bot_id(id)))
    }
}

impl ActiveBattle {
    pub(super) fn withdraw(&mut self, i: usize) -> Result<(), &'static str> {
        if self.participants().count() == 1 {
            self.retreated = true;
        } else if self.dungeon.run != 0 {
            if self.abandon & (1 << i) != 0 {
                return Err("combat_unavailable");
            }
            self.abandon |= 1 << i;
            self.retreated = self.abandon.count_ones() as usize == self.anchors.len();
        } else if self.phase() == BattlePhase::Placement {
            #[cfg(not(target_arch = "wasm32"))]
            if i == 0 {
                self.invitations.clear();
            }
            self.pack.revision = self.pack.revision.wrapping_add(1);
            self.anchors.remove(i);
            self.units.remove(i);
            for (slot, u) in self.units.iter_mut().enumerate() {
                u.id = u8::try_from(slot).unwrap_or_default();
            }
            self.human_count -= 1;
            self.reset_consent();
            self.face_teams();
        } else {
            self.units[i].owner = None;
            self.units[i].hp = 0;
            #[cfg(not(target_arch = "wasm32"))]
            if usize::from(self.active_unit) == i && self.has_living(super::Team::Ally) {
                self.end_turn(i);
            }
        }
        Ok(())
    }

    /// Two or more human seats share one turn clock. Solo fights stay untimed.
    pub(super) fn timed(&self) -> bool {
        self.phase() == BattlePhase::Active && self.participants().nth(1).is_some()
    }

    /// The mailbox applies timeouts through the normal durable action path.
    pub(super) fn timeout(
        &self,
        offline: &[Option<u16>; 4],
        turn_over: bool,
    ) -> Option<(super::CharId, BattleAction)> {
        if self.walk.is_some() {
            return None;
        }
        if self.dungeon.run == 0 {
            for (seat, timer) in offline.iter().enumerate().take(self.anchors.len()) {
                if let Some(owner) = self.units[seat].owner
                    && *timer == Some(0)
                {
                    return Some((owner, BattleAction::CombatRetreat));
                }
            }
        }
        if self.phase() == BattlePhase::Active && turn_over {
            return Some((
                self.units[usize::from(self.active_unit)].owner?,
                BattleAction::CombatEndTurn,
            ));
        }
        if self.phase() != BattlePhase::Placement || self.placement_ms != 0 || self.dungeon.run != 0
        {
            return None;
        }
        if self.dungeon.managed {
            return Some((self.units[0].owner?, BattleAction::CombatRetreat));
        }
        let seat = (0..self.anchors.len())
            .find(|&i| self.units[i].owner.is_some() && offline[i].is_some());
        if let Some(i) = seat {
            return Some((self.units[i].owner?, BattleAction::CombatRetreat));
        }
        let i = (0..self.anchors.len()).find(|i| self.dungeon.ready & (1 << i) == 0)?;
        Some((self.units[i].owner?, BattleAction::CombatReady))
    }
}
