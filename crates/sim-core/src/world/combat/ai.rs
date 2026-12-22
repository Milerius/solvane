//! Native-only utility search. Traverse reachable cells in row order, targets by slot,
//! then directions clockwise. Equal scores retain the first candidate.
use super::{
    ActiveBattle, AiArchetype as Role, BattlePreview, BattleUnitSnapshot as Unit, Cell, EffectOp,
    Facing, StateFlag, Team, TileMark, arena, crypt_room, crypt_stripes, distance, forecast, turns,
};

#[derive(Clone, Copy)]
enum Skill {
    Strike,
    Guard,
    Control(EffectOp),
}

struct Plan {
    score: i32,
    from: Cell,
    target: usize,
    skill: Skill,
    facing: Facing,
}

fn proximity(d: u32) -> i32 {
    10 - i32::try_from(d.min(10)).unwrap_or_default()
}

fn angle(factor: u16) -> i32 {
    match factor {
        1250 => 10,
        1100 => 4,
        _ => 0,
    }
}

impl ActiveBattle {
    fn heroes(&self) -> impl Iterator<Item = &Unit> {
        self.units
            .iter()
            .filter(|u| u.hp > 0 && u.team == Team::Ally)
    }

    fn nearest(&self, cell: Cell) -> u32 {
        self.heroes()
            .map(|u| distance(u.pos, cell))
            .min()
            .unwrap_or(16)
    }

    // Minimize exposure to nearby heroes, including when guarding a friendly target.
    fn cover(&self, mut unit: Unit, cell: Cell) -> (Facing, i32) {
        unit.pos = cell;
        let mut best = (Facing::North, i32::MAX);
        for dir in [Facing::North, Facing::East, Facing::South, Facing::West] {
            unit.facing = dir;
            let risk = self
                .heroes()
                .map(|hero| {
                    angle(forecast::factor(hero.pos, unit))
                        * (1 + proximity(distance(hero.pos, cell)))
                })
                .sum();
            if risk < best.1 {
                best = (dir, risk);
            }
        }
        best
    }

    fn control(&self, actor: Unit, from: Cell, target: Unit) -> (Skill, i32) {
        let stripes = crypt_room(self.mob_id, &self.units).map_or([0; 13], |room| {
            crypt_stripes(room, self.turn.saturating_add(1))
        });
        let occupied = |pos| {
            self.units.iter().enumerate().any(|(i, u)| {
                u.hp > 0
                    && (if i == usize::from(actor.id) {
                        from
                    } else {
                        u.pos
                    }) == pos
            })
        };
        let mut best = (Skill::Strike, -1);
        for pull in [false, true] {
            if pull && distance(from, target.pos) <= 1 {
                continue;
            }
            let (to, collision) =
                forecast::displace_by(&self.arena, from, target.pos, 1, pull, occupied);
            let danger = stripes[usize::try_from(to.y).unwrap_or_default()] & (1 << to.x) != 0;
            let score = if danger {
                10
            } else if collision > 0 {
                6
            } else if pull {
                2
            } else {
                4
            };
            let op = if pull {
                EffectOp::Pull(1)
            } else {
                EffectOp::Push(1)
            };
            if score > best.1 {
                best = (Skill::Control(op), score);
            }
        }
        let fresh = [StateFlag::Rooted, StateFlag::Wet, StateFlag::Weakened]
            .into_iter()
            .map(|flag| i32::from(!target.status.has(flag)))
            .sum::<i32>();
        (best.0, best.1 * 4 + fresh * 20)
    }

    fn plan(&self, actor: Unit, role: Role, moves: &BattlePreview) -> Option<Plan> {
        let (range, _) = turns::attack(actor)?;
        let mut best: Option<Plan> = None;
        for from in arena::cells() {
            // The practice target keeps its mark while a hero is in reach.
            if actor.kind == Some(super::MobKind::HollowEcho) && from != actor.pos {
                continue;
            }
            if from != actor.pos
                && (moves.mark(from) != TileMark::MoveReachable || moves.tackle.0 >= actor.ap)
            {
                continue;
            }
            let (facing, exposure) = self.cover(actor, from);
            let steps = i32::from(moves.steps(from));
            for (target, &u) in self.units.iter().enumerate() {
                if u.hp == 0 || u.id == actor.id {
                    continue;
                }
                let d = distance(from, u.pos);
                let rear = angle(forecast::factor(from, u));
                let (skill, utility) = if u.team == actor.team {
                    if role != Role::Protector || u.hp == u.max_hp || u.shield > 0 || d > 2 {
                        continue;
                    }
                    // A tile between the nearest threat and the patient wins over stepping behind.
                    let block = self.nearest(from) + d == self.nearest(u.pos);
                    (Skill::Guard, 200 + 50 * i32::from(block) + 8 * proximity(d))
                } else if range.contains(&d) {
                    match role {
                        Role::Pursuer => (Skill::Strike, 10 * rear + 3 * proximity(d)),
                        Role::Skirmisher => {
                            // Fire before withdrawing if already in range. Otherwise look for a clear long shot.
                            let shoot_now = i32::from(from == actor.pos);
                            (
                                Skill::Strike,
                                8 * proximity(d.abs_diff(*range.end())) + rear + 40 * shoot_now,
                            )
                        }
                        Role::Protector => (Skill::Strike, 8 * proximity(d) + rear),
                        Role::Controller => self.control(actor, from, u),
                    }
                } else {
                    continue;
                };
                if !self
                    .arena
                    .has_line_of_sight(&self.units, actor.id, from, u.pos)
                {
                    continue;
                }
                let score = utility * 10 - exposure - steps;
                if best.as_ref().is_none_or(|p| score > p.score) {
                    best = Some(Plan {
                        score,
                        from,
                        target,
                        skill,
                        facing,
                    });
                }
            }
        }
        best
    }

    fn approach(&mut self, i: usize, range: std::ops::RangeInclusive<u32>) {
        let actor = self.units[i];
        let path = self.arena.route(actor.pos, &self.units, |cell| {
            self.heroes().any(|u| {
                range.contains(&distance(cell, u.pos))
                    && self
                        .arena
                        .has_line_of_sight(&self.units, actor.id, cell, u.pos)
            })
        });
        if let Some(path) = path
            && !path.is_empty()
            && actor.mp > 0
        {
            self.tackle(i);
            self.walk(i, &path);
        }
        self.units[i].facing = self.cover(actor, self.units[i].pos).0;
    }

    fn kite(&mut self, i: usize, optimal: u32) {
        let actor = self.units[i];
        let moves = BattlePreview::movement(&self.arena, &self.units, actor);
        let mut best = (self.nearest(actor.pos).min(optimal), actor.pos);
        for cell in arena::cells().filter(|&p| moves.mark(p) == TileMark::MoveReachable) {
            let score = self.nearest(cell).min(optimal);
            if score > best.0 {
                best = (score, cell);
            }
        }
        if best.1 != actor.pos {
            self.tackle(i);
            self.walk(i, &moves.trace(best.1));
            self.units[i].facing = self.cover(actor, best.1).0;
        }
    }

    pub(super) fn attack_hero(&mut self, i: usize) {
        let actor = self.units[i];
        let (Some(kind), Some((range, power))) = (actor.kind, turns::attack(actor)) else {
            return;
        };
        let role = kind.archetype();
        let moves = BattlePreview::movement(&self.arena, &self.units, actor);
        let Some(p) = self.plan(actor, role, &moves) else {
            if kind == super::MobKind::HollowEcho {
                return;
            }
            self.approach(i, range);
            return;
        };
        if p.from != actor.pos {
            self.tackle(i);
            self.walk(i, &moves.trace(p.from));
        }
        if self.units[i].hp == 0 {
            return;
        }
        self.units[i].ap -= 1;
        self.units[i].facing = p.facing;
        // Spell zero is a natural attack. Presentation needs its wind-up even
        // when the action heals, guards or is fully absorbed.
        self.events.push(super::CombatLogEvent::CastStarted {
            unit: actor.id,
            spell_id: 0,
            to: self.units[p.target].pos,
        });
        let apply = |battle: &mut Self, op| {
            let target = battle.units[p.target].pos;
            battle.effect(i, p.target, op, None, target);
        };
        if matches!(p.skill, Skill::Guard) {
            apply(self, EffectOp::Shield(18));
            return;
        }
        apply(
            self,
            EffectOp::Damage(
                self.hostile_power(power * (100 + 2 * actor.level.saturating_sub(1)) / 100),
            ),
        );
        if self.units[p.target].hp == 0 {
            return;
        }
        if let Skill::Control(displacement) = p.skill {
            // Alternate pinning and weakening so a lone controller cannot permanently root a hero.
            if self.units[p.target].status.has(StateFlag::Wet) {
                apply(self, EffectOp::ConsumeState(StateFlag::Wet));
                apply(self, EffectOp::ApplyState(StateFlag::Weakened));
            } else {
                apply(self, EffectOp::ApplyState(StateFlag::Wet));
                apply(self, EffectOp::ApplyState(StateFlag::Rooted));
            }
            apply(self, displacement);
        } else if role == Role::Skirmisher && self.units[i].mp > 0 {
            self.kite(i, *range.end());
        }
    }
}
