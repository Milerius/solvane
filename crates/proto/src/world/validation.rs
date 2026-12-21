//! Native frame checks. An invalid action must fail before persistence.
use super::{
    BattleSnapshot, CellCoord, CombatLogEvent as Event, WireError, WorldServerEnvelope as Frame,
};
use kernel::Team;

fn valid(p: CellCoord) -> bool {
    (0..13).contains(&p.x) && (0..13).contains(&p.y)
}

impl BattleSnapshot {
    fn floor(&self, p: CellCoord) -> bool {
        valid(p) && self.walkable_mask[usize::try_from(p.y).unwrap_or_default()] & (1 << p.x) != 0
    }

    fn valid_event(&self, e: Event) -> bool {
        let id = match e {
            Event::CastStarted { unit, spell_id, to } => {
                if !self.floor(to) || sim_core::spell_rule(spell_id).is_none() {
                    return false;
                }
                unit
            }
            Event::Moved { unit, to }
            | Event::Teleported { unit, to }
            | Event::Pushed { unit, to } => {
                if !self.floor(to) {
                    return false;
                }
                unit
            }
            Event::Damaged { unit, .. }
            | Event::Shielded { unit, .. }
            | Event::Healed { unit, .. }
            | Event::StatusTick { unit, .. }
            | Event::Tackled { unit, .. }
            | Event::Defeated(unit) => unit,
        };
        usize::from(id) < self.units.len()
    }

    fn valid_board(&self) -> bool {
        let n = self.units.len();
        if !(2..=8).contains(&n)
            || self.timeline.len() != n
            || self.events.len() > 256
            || usize::from(self.active_unit) >= n
            || self.rotation > 3
            || !(1..=7).contains(&self.board_id.0)
        {
            return false;
        }
        for y in 0..13 {
            let (f, p, h) = (self.walkable_mask[y], self.pillar_mask[y], self.pit_mask[y]);
            if (f | p | h | self.warning[y]) > 8191 || ((f & p) | (f & h) | (p & h)) != 0 {
                return false;
            }
        }
        for (i, u) in self.units.iter().enumerate() {
            if usize::from(u.id) != i
                || !self.timeline.contains(&u.id)
                || !self.floor(u.pos)
                || u.actor_id >= 8
                || (u.actor_id < 4) != (u.team == Team::Ally)
                || self.units[..i]
                    .iter()
                    .any(|v| v.actor_id == u.actor_id || (v.pos == u.pos && v.hp > 0 && u.hp > 0))
            {
                return false;
            }
        }
        self.placement_slots
            .iter()
            .chain(&self.red_slots)
            .all(|&p| self.floor(p))
            && self.events.iter().all(|e| self.valid_event(*e))
    }
}

pub(super) fn check(frame: &Frame) -> Result<(), WireError> {
    let valid = match frame {
        Frame::Welcome {
            battle: Some(b), ..
        }
        | Frame::BattleUpdate(Some(b)) => b.valid_board(),
        Frame::Dungeon(Some(v)) => {
            let floor =
                |cell: u8| cell < 169 && v.floor[usize::from(cell / 13)] & (1 << (cell % 13)) != 0;
            v.run != 0
                && v.revision != 0
                && v.flags & 3 != 0
                && v.door.cell < 13
                && (1..=4).contains(&v.players.len())
                && v.players.iter().all(|p| floor(p.1) && p.2 <= p.3)
                && v.pack.len() <= 4
                && v.pack.iter().all(|p| floor(p.1))
                && v.floor.iter().all(|&row| row < 8192)
                && v.chest.is_none_or(floor)
                && (floor(v.door.cell) == (v.flags & 4 != 0))
        }
        Frame::WatchUpdate(Some(r)) => r.actors.len() <= 8 && r.actors.iter().all(|a| valid(a.3)),
        _ => true,
    };
    if valid {
        Ok(())
    } else {
        Err(WireError::InvalidBattle)
    }
}
