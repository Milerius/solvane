//! Native chamber scripts. Coordinates follow the glTF tile origins, including
//! the two bells outside the playable square.
use super::{
    ActiveBattle, BELFRY_DUNGEON, BattleAction, BattleStatus, Cell, ClassSpell, CombatLogEvent,
    EffectOp, MobKind, Team, WorldPos, offset,
};

use kernel::dungeon::{BELL_SOCKETS as BELLS, bell_pad};
const START: Cell = Cell::new(2, 6);

fn marked(rows: &[u16; 13], p: Cell) -> bool {
    rows[usize::try_from(p.y).unwrap_or_default()] & (1 << p.x) != 0
}

impl ActiveBattle {
    pub(super) fn belfry_room(&mut self, room: u8) {
        use MobKind::{BelfryEcho, BellArchon, BronzeSentinel, ThornStalker, TideLurker};
        let Some(layout) = super::Layout::new(kernel::BoardId(7), if room == 2 { 2 } else { 0 })
        else {
            return;
        };
        let (x_mm, y_mm, wave): (i32, i32, &[_]) = match room {
            1 => (-24000, 0, &[BronzeSentinel, BelfryEcho]),
            2 => (-6000, 2000, &[TideLurker, ThornStalker]),
            _ => (12000, 4000, &[BellArchon]),
        };
        self.reset_room(
            room,
            WorldPos {
                x_mm,
                y_mm,
                z_mm: -6000,
            },
            layout.chamber(room),
            wave,
        );
        let d = self.dungeon;
        self.dungeon = super::DungeonState {
            room,
            phase: u8::from(room == 3),
            attempt: 1,
            tier: d.tier,
            drank: d.drank,
            run: d.run,
            revision: d.revision,
            managed: d.managed,
            ..Default::default()
        };
    }

    pub(super) fn archon_ticks(&mut self, i: usize) {
        use super::{StateFlag, StatusKind, turns::tick_status};
        self.units[i].status.consume(StateFlag::Shocked);
        tick_status(&mut self.units[i], StatusKind::Rooted);
        // Crossing a threshold on the first tick protects against the next.
        for (status, base, element) in [
            (StatusKind::Burning, 8, super::Element::Solar),
            (StatusKind::Poisoned, 7, super::Element::Root),
        ] {
            if self.units[i].hp > 0 && tick_status(&mut self.units[i], status) {
                let frozen = self.units[i].book.ticks[usize::from(element == super::Element::Root)];
                self.damage(
                    i,
                    if frozen == 0 { base } else { u32::from(frozen) },
                    1000,
                    Some(element),
                );
                self.update_phase();
                if self.units[i].hp == 0 {
                    self.challenge.final_blow(false);
                }
            }
        }
    }

    pub(super) fn update_phase(&mut self) {
        let d = &mut self.dungeon;
        if d.phase == 0 {
            return;
        }
        let boss = &mut self.units[self.anchors.len()];
        let hp = u64::from(boss.hp) * 100;
        let max = u64::from(boss.max_hp);
        let phase = if hp < 30 * max {
            3
        } else if hp < 65 * max {
            2
        } else {
            1
        };
        if phase > d.phase || hp == 0 {
            d.phase = phase;
            d.warning = [0; 13];
            d.power = 0;
            boss.shield = 0;
            boss.status.consume(super::StateFlag::Guarded);
            d.pillar = (phase == 2).then(|| BELLS[usize::try_from(d.run % 4).unwrap_or_default()]);
        }
    }

    fn shatter(&mut self) {
        self.dungeon.pillar = None;
        self.dungeon.exposed = 2;
        self.dungeon.warning = [0; 13];
        self.dungeon.power = 0;
    }

    pub(super) fn strike_bell(
        &mut self,
        i: usize,
        spell: ClassSpell,
        to: Cell,
    ) -> Result<bool, &'static str> {
        let Some(p) = self.dungeon.pillar else {
            return Ok(false);
        };
        let pad = bell_pad(p);
        if (to != p && to != pad) || spell.damage == 0 {
            return Ok(false);
        }
        let to = pad;
        let caster = self.units[i];
        self.arena.validate_aim(&self.units, caster, spell, to)?;
        if spell.id >= 32 {
            self.events.push(super::CombatLogEvent::CastStarted {
                unit: caster.id,
                spell_id: spell.id,
                to,
            });
        }
        self.units[i].pay(spell);
        self.units[i].facing = super::facing(caster.pos, to);
        self.shatter();
        Ok(true)
    }

    pub(super) fn advance_belfry(&mut self, before: &Self, action: BattleAction, index: usize) {
        if self.mob_id != BELFRY_DUNGEON {
            return;
        }
        if !self.dungeon.managed
            && matches!(self.status(), BattleStatus::Victory(_))
            && self.dungeon.room < 3
        {
            self.belfry_room(self.dungeon.room + 1);
            return;
        }
        self.update_phase();
        if let Some(p) = before.dungeon.pillar
            && self.dungeon.pillar.is_some()
            && self.events.iter().any(|e| match *e {
                CombatLogEvent::Moved { unit, to } | CombatLogEvent::Teleported { unit, to } => {
                    usize::from(unit) == index && to == bell_pad(p)
                }
                _ => false,
            })
        {
            self.shatter();
        }
        if matches!(action, BattleAction::CombatCast { .. }) && self.dungeon.phase > 0 {
            let boss = self.anchors.len();
            if before.units[boss].pos != self.units[boss].pos {
                self.dungeon.warning = [0; 13];
                self.dungeon.power = 0;
            }
        }
    }

    fn lane(&self, rows: &mut [u16; 13], seed: Cell, vertical: bool) {
        for step in [-1, 1] {
            let mut p = seed;
            while self.arena.walkable(p) {
                rows[usize::try_from(p.y).unwrap_or_default()] |= 1 << p.x;
                p = offset(p, if vertical { (0, step) } else { (step, 0) });
            }
        }
    }

    // Search joint legal moves in initiative order. A skipped warning never
    // becomes an invisible hit, even when a controller denied all movement.
    fn escapable(&self, rows: &[u16; 13], i: usize) -> bool {
        if i == self.anchors.len() {
            return true;
        }
        let hero = self.units[i];
        if hero.hp == 0 || !marked(rows, hero.pos) {
            return self.escapable(rows, i + 1);
        }
        let mut staged = self.clone();
        if i != usize::from(self.active_unit) {
            staged.start_turn(i);
        }
        let mover = staged.units[i];
        let preview = super::BattlePreview::movement(&staged.arena, &staged.units, mover);
        super::arena::cells().any(|p| {
            if marked(rows, p) || preview.mark(p) != super::TileMark::MoveReachable {
                return false;
            }
            staged.units[i].pos = p;
            staged.escapable(rows, i + 1)
        })
    }

    pub(super) fn publish_warning(&mut self) {
        if self.mob_id != BELFRY_DUNGEON || self.status() != BattleStatus::Active {
            return;
        }
        let d = self.dungeon;
        let mut rows = [0; 13];
        let target = self.units[..self.anchors.len()]
            .iter()
            .cycle()
            .skip(usize::from(d.pattern) % self.anchors.len())
            .take(self.anchors.len())
            .find(|u| u.hp > 0)
            .map_or(START, |u| u.pos);
        let odd = d.pattern % 2 == 1;
        let power = match d.room {
            1 => {
                self.lane(&mut rows, if d.pattern == 0 { START } else { target }, !odd);
                18
            }
            2 => {
                self.lane(
                    &mut rows,
                    if odd {
                        Cell::new(3, 11)
                    } else {
                        Cell::new(12, 4)
                    },
                    odd,
                );
                22
            }
            _ => {
                self.lane(&mut rows, target, odd);
                if d.phase == 3 {
                    self.lane(&mut rows, target, !odd);
                }
                if d.phase == 2 {
                    let mut pair = rows;
                    let shift = if (if odd { target.x } else { target.y }) < 6 {
                        2
                    } else {
                        -2
                    };
                    self.lane(
                        &mut pair,
                        offset(target, if odd { (shift, 0) } else { (0, shift) }),
                        odd,
                    );
                    if self.escapable(&pair, 0) {
                        rows = pair;
                    }
                }
                match d.phase {
                    1 => 28,
                    2 => 36,
                    _ => 44,
                }
            }
        };
        self.dungeon.pattern = d.pattern.wrapping_add(1);
        if self.escapable(&rows, 0) {
            self.dungeon.warning = rows;
            self.dungeon.power = u8::try_from(self.hostile_power(power)).unwrap_or_default();
        }
    }

    pub(super) fn pulse(&mut self) {
        let d = self.dungeon;
        self.dungeon.warning = [0; 13];
        self.dungeon.power = 0;
        self.dungeon.exposed = d.exposed.saturating_sub(1);
        if d.power == 0 {
            return;
        }
        for i in 0..self.units.len() {
            let u = self.units[i];
            if u.hp > 0 && (u.team == Team::Ally || d.room == 1) && marked(&d.warning, u.pos) {
                self.damage(i, u32::from(d.power), 1000, None);
            }
        }
        if d.phase == 1 && self.status() == BattleStatus::Active {
            let i = self.anchors.len();
            if self.units[i].shield == 0 {
                self.effect(i, i, EffectOp::Shield(12), None, self.units[i].pos);
            }
        }
    }
}
