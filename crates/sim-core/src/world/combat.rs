//! Deterministic private encounters on the shared continent.

mod arena;
mod forecast;
mod patrol;
mod spells;

use crate::FreePlayer;
use arena::{Arena, CENTER, STEPS, distance, facing, offset};
pub use arena::{BattlePreview, TileMark, find_battle_path};
pub use forecast::{BattleView, HitPreview, preview_hit};
use kernel::{CellCoord as Cell, CharId, ClassId, RegionId, WorldPos};
pub use patrol::*;
use serde::{Deserialize, Serialize};
pub use spells::*;

/// Actions are bound to the socket's character, never a client-supplied actor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BattleAction {
    /// Walk via the shortest accessible route.
    CombatMove(Cell),
    /// Cast a slot from the current Order.
    CombatCast {
        /// Zero-based index within the kit.
        spell_slot: u8,
        /// Local tactical tile.
        target: Cell,
    },
    /// Resolve enemy turns in unit order.
    CombatEndTurn,
    /// Abandon the fight without loot.
    CombatRetreat,
}

/// Events since the last accepted action. Unit indices are stable through defeat.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CombatLogEvent {
    /// One cardinal step along the actual path.
    Moved {
        /// Moving unit.
        unit: u8,
        /// New tile.
        to: Cell,
    },
    /// Damage absorbed by shield and health.
    Damaged {
        /// Damaged unit.
        unit: u8,
        /// Actual points removed.
        amount: u32,
        /// Rear hit.
        backstab: bool,
        /// Side hit.
        flank: bool,
    },
    /// Guard gained.
    Shielded {
        /// Recipient.
        unit: u8,
        /// Shield added.
        amount: u32,
    },
    /// Health restored.
    Healed {
        /// Recipient.
        unit: u8,
        /// Actual recovery.
        amount: u32,
    },
    /// Blink without spending MP.
    Teleported {
        /// Caster.
        unit: u8,
        /// Landing tile.
        to: Cell,
    },
    /// Forced displacement, including collisions without movement.
    Pushed {
        /// Displaced enemy.
        unit: u8,
        /// Final tile.
        to: Cell,
    },
    /// Unit reduced to zero HP.
    Defeated(u8),
}

/// Compact combatant state. The hero, leader and companion occupy slots 0, 1 and 2.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BattleUnitSnapshot {
    /// Stable index, also used in events.
    pub id: u8,
    /// None for the hero.
    pub kind: Option<MobKind>,
    /// Local column and row.
    pub pos: Cell,
    /// South, east, north or west in that order.
    pub facing: u8,
    /// Current health.
    pub hp: u32,
    /// Health cap.
    pub max_hp: u32,
    /// Guard absorbed before HP.
    pub shield: u32,
    /// Action points remaining.
    pub ap: u8,
    /// Movement points remaining.
    pub mp: u8,
    /// Ley points remaining.
    pub lp: u8,
    /// Ley point capacity.
    pub max_lp: u8,
}

impl BattleUnitSnapshot {
    /// Resolve the three archetypes and the two roles in a hound pack.
    pub fn mob_name_key(&self, mob_id: u8) -> Option<&'static str> {
        Some(match self.kind? {
            MobKind::BellHound if mob_id < 2 && self.id == 1 => "mob_bell_hound_alpha",
            MobKind::BellHound if mob_id < 2 => "mob_bell_hound_pup",
            MobKind::BellHound => "mob_bell_hound",
            MobKind::TideSentinel => "mob_tide_sentinel",
            MobKind::ThornWisp => "mob_thorn_wisp",
        })
    }

    fn new(id: u8, pos: Cell, look: Cell, kind: Option<MobKind>, level: u16) -> Self {
        let hp = match kind {
            None => 140 + 12 * u32::from(level.saturating_sub(1)),
            Some(MobKind::BellHound) if id == 2 => 48,
            Some(MobKind::BellHound) => 72,
            Some(MobKind::TideSentinel) => 82,
            Some(MobKind::ThornWisp) => 68,
        };
        let lp = if kind.is_none() { 6 } else { 0 };
        Self {
            id,
            kind,
            pos,
            facing: facing(pos, look),
            hp,
            max_hp: hp,
            shield: 0,
            ap: if kind.is_none() { 6 } else { 1 },
            mp: 3,
            lp,
            max_lp: lp,
        }
    }
}

/// Simulation award pending the account store's atomic commit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BattleLoot {
    /// Experience before level rollover.
    pub xp_gained: u32,
    /// Currency awarded.
    pub kamas_gained: u64,
    /// Region receiving one seal.
    pub region_seal: RegionId,
}

/// Terminal results distinguish a defeat from a voluntary exit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BattleStatus {
    /// Waiting for the hero.
    Active,
    /// All enemies were defeated.
    Victory(BattleLoot),
    /// Hero defeated.
    Defeat,
    /// Voluntary exit.
    Retreat,
}

/// One encounter. Only validated transitions can alter its combat state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActiveBattle {
    owner: CharId,
    anchor: WorldPos,
    attuned_mask: u8,
    class: ClassId,
    mob_id: u8,
    arena: Arena,
    turn: u16,
    units: [BattleUnitSnapshot; 3],
    events: Vec<CombatLogEvent>,
    retreated: bool,
}

impl ActiveBattle {
    fn new(
        player: &FreePlayer,
        level: u16,
        spec: MobSpec,
        center: WorldPos,
    ) -> Result<Self, &'static str> {
        let arena = Arena::new(center);
        let (hero, companion) = arena.deploy(player.pos).ok_or("combat_unavailable")?;
        Ok(Self {
            owner: player.char_id,
            anchor: player.pos,
            attuned_mask: player.attuned_mask,
            class: player.class,
            mob_id: spec.id,
            arena,
            turn: 1,
            units: [
                BattleUnitSnapshot::new(0, hero, CENTER, None, level),
                BattleUnitSnapshot::new(1, CENTER, hero, Some(spec.enemies[0]), 1),
                BattleUnitSnapshot::new(2, companion, hero, Some(spec.enemies[1]), 1),
            ],
            events: vec![],
            retreated: false,
        })
    }

    /// Group index for the world marker.
    pub fn mob_id(&self) -> u8 {
        self.mob_id
    }

    /// World position of tile (0, 0). Adjacent tiles are 1000 mm apart.
    pub fn origin(&self) -> WorldPos {
        self.arena.origin
    }

    /// Bit x in row z indicates walkable terrain.
    pub fn walkable_mask(&self) -> [u16; 9] {
        self.arena.mask
    }

    /// One-based hero turn.
    pub fn turn(&self) -> u16 {
        self.turn
    }

    /// Stable unit order, including defeated units.
    pub fn units(&self) -> &[BattleUnitSnapshot] {
        &self.units
    }

    /// Events for the latest accepted action.
    pub fn events(&self) -> &[CombatLogEvent] {
        &self.events
    }

    /// Each successive region raises the reward by ten.
    pub fn status(&self) -> BattleStatus {
        if self.retreated {
            BattleStatus::Retreat
        } else if self.units[0].hp == 0 {
            BattleStatus::Defeat
        } else if self.units[1..].iter().all(|u| u.hp == 0) {
            let region_seal = ROAMING_MOBS[usize::from(self.mob_id)].region;
            let extra = 10 * u32::from(region_seal as u8);
            BattleStatus::Victory(BattleLoot {
                xp_gained: 45 + extra,
                kamas_gained: 25 + u64::from(extra),
                region_seal,
            })
        } else {
            BattleStatus::Active
        }
    }

    /// Compute the next state without publishing it, so a failed save can be retried.
    pub fn after(&self, action: BattleAction) -> Result<Self, &'static str> {
        if self.status() != BattleStatus::Active {
            return Err("not_your_turn");
        }
        let mut next = self.clone();
        next.events.clear();
        match action {
            BattleAction::CombatMove(to) => next.move_hero(to)?,
            BattleAction::CombatCast { spell_slot, target } => next.cast(spell_slot, target)?,
            BattleAction::CombatEndTurn => next.enemy_turns(),
            BattleAction::CombatRetreat => next.retreated = true,
        }
        Ok(next)
    }

    fn occupied(&self) -> Vec<Cell> {
        self.units
            .iter()
            .filter(|u| u.hp > 0)
            .map(|u| u.pos)
            .collect()
    }

    fn move_hero(&mut self, to: Cell) -> Result<(), &'static str> {
        let hero = self.units[0];
        let path = self
            .arena
            .path(hero.pos, &self.occupied(), |p| p == to)
            .filter(|p| !p.is_empty())
            .ok_or("invalid_cell")?;
        if path.len() > usize::from(hero.mp) {
            return Err("no_points");
        }
        self.walk(0, &path);
        Ok(())
    }

    fn walk(&mut self, index: usize, path: &[Cell]) {
        let u = &mut self.units[index];
        for &to in path.iter().take(usize::from(u.mp)) {
            u.facing = facing(u.pos, to);
            u.pos = to;
            u.mp -= 1;
            self.events.push(CombatLogEvent::Moved { unit: u.id, to });
        }
    }

    fn cast(&mut self, slot: u8, target: Cell) -> Result<(), &'static str> {
        let spell = *class_spells(self.class)
            .and_then(|kit| kit.get(usize::from(slot)))
            .ok_or("unknown_spell")?;
        self.arena.validate(&self.units, spell, target)?;
        let hero = &mut self.units[0];
        hero.ap -= spell.ap_cost;
        hero.lp -= spell.lp_cost;
        if hero.pos != target {
            hero.facing = facing(hero.pos, target);
        }
        if spell.effect == SpellEffect::Teleport {
            hero.pos = target;
            self.events.push(CombatLogEvent::Teleported {
                unit: 0,
                to: target,
            });
        }
        if spell.damage > 0 {
            let radius = u32::from(spell.effect == SpellEffect::CrossAoe);
            for i in 1..self.units.len() {
                let enemy = self.units[i];
                if enemy.hp > 0 && distance(enemy.pos, target) <= radius {
                    self.strike(0, i, u32::from(spell.damage));
                    if let SpellEffect::Push(n) = spell.effect
                        && self.units[i].hp > 0
                    {
                        self.push(i, n);
                    }
                }
            }
        }
        self.restore(spell);
        Ok(())
    }

    fn restore(&mut self, spell: ClassSpell) {
        let hero = &mut self.units[0];
        if spell.heal > 0 {
            let amount = u32::from(spell.heal).min(hero.max_hp - hero.hp);
            hero.hp += amount;
            self.events.push(CombatLogEvent::Healed { unit: 0, amount });
        }
        if spell.shield > 0 {
            let amount = u32::from(spell.shield).min(u32::MAX - hero.shield);
            hero.shield += amount;
            self.events
                .push(CombatLogEvent::Shielded { unit: 0, amount });
        }
    }

    fn strike(&mut self, from: usize, to: usize, base: u32) {
        let a = self.units[from].pos;
        let b = self.units[to];
        let factor = forecast::factor(a, b);
        self.damage(to, base, factor);
    }

    fn damage(&mut self, index: usize, base: u32, factor: u16) {
        let u = &mut self.units[index];
        let amount = forecast::deal(u, base, factor);
        self.events.push(CombatLogEvent::Damaged {
            unit: u.id,
            amount,
            backstab: factor == 1250,
            flank: factor == 1100,
        });
        if u.hp == 0 {
            self.events.push(CombatLogEvent::Defeated(u.id));
        }
    }

    fn push(&mut self, index: usize, steps: u8) {
        let enemy = self.units[index];
        let (to, collision) = forecast::landing(&self.arena, &self.units, enemy.pos, steps);
        self.units[index].pos = to;
        self.events
            .push(CombatLogEvent::Pushed { unit: enemy.id, to });
        if collision {
            self.damage(index, forecast::COLLISION, 1000);
        }
    }

    fn enemy_turns(&mut self) {
        for i in 1..self.units.len() {
            if self.units[0].hp == 0 {
                return;
            }
            if self.units[i].hp > 0 {
                self.attack_hero(i);
            }
        }
        let hero = &mut self.units[0];
        if hero.hp > 0 {
            hero.ap = 6;
            hero.mp = 3;
            hero.lp = (hero.lp + 1).min(hero.max_lp);
            self.turn = self.turn.saturating_add(1);
        }
    }

    fn attack_hero(&mut self, i: usize) {
        let enemy = &mut self.units[i];
        let (range, damage) = match enemy.kind {
            Some(MobKind::BellHound) => (1..=1, if i == 1 { 18 } else { 13 }),
            Some(MobKind::TideSentinel) => (2..=4, 17),
            Some(MobKind::ThornWisp) => (1..=2, 16),
            None => return,
        };
        enemy.mp = 3;
        enemy.ap = 1;
        let start = enemy.pos;
        let target = self.units[0].pos;
        let firing_tile = |p| {
            range.contains(&distance(p, target))
                && self
                    .arena
                    .has_line_of_sight(&self.units, self.units[i].id, p, target)
        };
        if let Some(path) = self.arena.path(start, &self.occupied(), firing_tile) {
            let can_fire = path.len() <= usize::from(self.units[i].mp);
            self.walk(i, &path);
            if can_fire {
                self.units[i].ap -= 1;
                self.units[i].facing = facing(self.units[i].pos, target);
                self.strike(i, 0, damage);
            }
        }
    }
}

#[cfg(test)]
mod tests;
