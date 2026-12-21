//! Round transitions. Enemies resolve immediately between player actions.
use super::{ActiveBattle, CombatLogEvent, Element, MobKind, StatusKind, Team, forecast};

impl ActiveBattle {
    pub(super) fn begin_rounds(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.invitations.clear();
        self.placement_ms = 0;
        self.turn = 1;
        self.timeline = self.order();
        self.face_teams();
        let first = usize::from(self.timeline[0]);
        #[cfg(not(target_arch = "wasm32"))]
        if self.dungeon.room == 0 {
            self.scale_enemies();
        }
        self.start_turn(first);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.publish_warning();
            self.human_count = u8::try_from(self.participants().count()).unwrap_or_default();
            if self.units[first].owner.is_none() {
                self.automatic_turn(first);
                self.end_turn(first);
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn end_turn(&mut self, current: usize) {
        let queue = self.timeline();
        let mut cursor = queue
            .iter()
            .position(|&slot| usize::from(slot) == current)
            .unwrap_or_default();
        self.expire(current);
        while self.status() == super::BattleStatus::Active {
            cursor = (cursor + 1) % queue.len();
            if cursor == 0 {
                for u in &mut self.units {
                    u.book.used &= match u.class {
                        Some(kernel::ClassId::AEGISWARDEN) => !2,
                        Some(kernel::ClassId::GOLEMSMITH) => !1,
                        _ => u8::MAX,
                    };
                }
                self.resolve_stripes();
                if self.mob_id == super::BELFRY_DUNGEON {
                    self.pulse();
                }
                if self.status() != super::BattleStatus::Active {
                    return;
                }
                self.turn = self.turn.saturating_add(1);
                self.publish_warning();
            }
            let i = usize::from(queue[cursor]);
            if self.units[i].hp == 0 {
                continue;
            }
            self.start_turn(i);
            if self.units[i].hp == 0 {
                continue;
            }
            if self.units[i].owner.is_some() {
                return;
            }
            self.automatic_turn(i);
            self.expire(i);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn expire(&mut self, i: usize) {
        let u = &mut self.units[i];
        u.status.flags &= !u.book.fading;
    }

    pub(super) fn start_turn(&mut self, i: usize) {
        self.active_unit = self.units[i].id;
        #[cfg(not(target_arch = "wasm32"))]
        if self.units[i].kind == Some(MobKind::BellArchon) {
            self.archon_ticks(i);
            return;
        }
        refill(&mut self.units[i], |event| self.events.push(event));
        if self.units[i].hp > 0 && self.units[i].book.gear != 0 {
            self.sigils(i);
        }
        if self.units[i].hp == 0 && self.units[i].team == Team::Enemy {
            self.challenge.final_blow(false);
        }
    }
}

pub(super) fn attack(
    enemy: super::BattleUnitSnapshot,
) -> Option<(std::ops::RangeInclusive<u32>, u16)> {
    Some(match enemy.kind {
        Some(MobKind::BellHound) => (1..=1, if enemy.leader { 18 } else { 13 }),
        Some(MobKind::TideSentinel) => (2..=4, 17),
        Some(MobKind::ThornWisp) => (1..=2, 16),
        Some(MobKind::HollowEcho) => (1..=2, 6),
        Some(MobKind::EchoWisp) => (1..=4, 10),
        Some(MobKind::ThornSprout) => (1..=5, 12),
        Some(MobKind::Briarback) => (1..=2, 15),
        Some(MobKind::BellPup) => (1..=1, 8),
        Some(MobKind::WildBellHound | MobKind::ThornStalker) => (1..=1, 16),
        Some(MobKind::ChalkBeetle) => (1..=1, 14),
        Some(MobKind::CloisterSentinel | MobKind::BronzeSentinel) => (1..=3, 18),
        Some(MobKind::Latchback) => (1..=3, 23),
        Some(MobKind::BelfryEcho) => (1..=4, 13),
        Some(MobKind::TideLurker) => (1..=3, 17),
        Some(MobKind::BellArchon) | None => return None,
    })
}

pub(super) fn refill(unit: &mut super::BattleUnitSnapshot, mut emit: impl FnMut(CombatLogEvent)) {
    let b = &mut unit.book;
    b.casts = [0; 10];
    b.cooldown = b.cooldown.map(|n| n.saturating_sub(1));
    b.used &= match unit.class {
        Some(kernel::ClassId::AEGISWARDEN) => 2,
        Some(kernel::ClassId::GOLEMSMITH) => 1,
        _ => 0,
    };
    b.cairn[1] = b.cairn[1].saturating_sub(1);
    b.free_step = unit.status.rooted > 0;
    b.fading = unit.status.flags & (2 | 4 | 64);
    (unit.ap, unit.mp) = unit.kind.map_or((6, 3), MobKind::points);
    unit.ap = unit.ap.saturating_add(unit.points[0]);
    unit.mp = unit.mp.saturating_add(unit.points[1]);
    if unit.status.has(super::StateFlag::Hasted) {
        unit.status.consume(super::StateFlag::Hasted);
        unit.mp = unit.mp.saturating_add(1);
    }

    unit.lp = unit.lp.saturating_add(1).min(unit.max_lp);
    for effect in [
        StatusKind::Burning,
        StatusKind::Poisoned,
        StatusKind::Rooted,
    ] {
        if !tick_status(unit, effect) {
            continue;
        }
        let amount = match effect {
            StatusKind::Burning => forecast::deal(
                unit,
                u32::from(unit.book.ticks[0].max(8)),
                1000,
                Some(Element::Solar),
            ),
            StatusKind::Poisoned => forecast::deal(
                unit,
                u32::from(unit.book.ticks[1].max(7)),
                1000,
                Some(Element::Root),
            ),
            StatusKind::Rooted => {
                let lost = unit.mp;
                unit.mp -= lost;
                u32::from(lost)
            }
        };
        emit(CombatLogEvent::StatusTick {
            unit: unit.id,
            status: effect as u8,
            amount,
        });
        if unit.hp == 0 {
            emit(CombatLogEvent::Defeated(unit.id));
            return;
        }
    }
}

pub(super) fn tick_status(unit: &mut super::BattleUnitSnapshot, effect: StatusKind) -> bool {
    let duration = match effect {
        StatusKind::Burning => &mut unit.status.burning,
        StatusKind::Poisoned => &mut unit.status.poisoned,
        StatusKind::Rooted => &mut unit.status.rooted,
    };
    if *duration == 0 {
        return false;
    }
    *duration -= 1;
    if *duration == 0 {
        unit.status.consume(match effect {
            StatusKind::Burning => super::StateFlag::Burned,
            StatusKind::Rooted => super::StateFlag::Rooted,
            StatusKind::Poisoned => super::StateFlag::Poisoned,
        });
    }
    true
}
