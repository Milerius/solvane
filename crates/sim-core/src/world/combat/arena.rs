//! One-meter tiles centered on the challenged leader. Rows increase towards +Z.

use super::{BattleUnitSnapshot, ClassSpell, Facing, SpellEffect};
use super::{CellKind, Layout};
use crate::TacticalBoard;
use kernel::{CellCoord as Cell, SpaceId, WorldPos};
use std::collections::VecDeque;

#[cfg(test)]
pub(super) const CENTER: Cell = Cell::new(4, 4);
pub(super) const STEPS: [(i16, i16); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

pub(super) fn distance(a: Cell, b: Cell) -> u32 {
    sim_math::manhattan_distance(a.x, a.y, b.x, b.y)
}

pub(super) fn facing(a: Cell, b: Cell) -> Facing {
    if b.x.abs_diff(a.x) > b.y.abs_diff(a.y) {
        if b.x > a.x {
            Facing::East
        } else {
            Facing::West
        }
    } else if b.y > a.y {
        Facing::South
    } else {
        Facing::North
    }
}

pub(super) fn offset(a: Cell, (dx, dz): (i16, i16)) -> Cell {
    Cell::new(a.x + dx, a.y + dz)
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct Arena {
    pub space: SpaceId,
    pub origin: WorldPos,
    pub mask: [u16; 13],
    pub board: TacticalBoard,
    pub pits: [u16; 13],
    pub board_id: kernel::BoardId,
    pub rotation: u8,
}

impl Arena {
    pub(super) fn instance(origin: WorldPos, space: SpaceId, b: Layout) -> Self {
        Self {
            space,
            board_id: b.board_id,
            rotation: b.rotation,
            ..Self::with_masks(origin, b.floor, b.pillars, b.pits)
        }
    }
    pub(super) fn from_mask(
        origin: WorldPos,
        mask: [u16; 13],
        _units: &[BattleUnitSnapshot],
    ) -> Self {
        Self::with_masks(origin, mask, mask.map(|m| !m & 8191), [0; 13])
    }
    pub(super) fn with_masks(
        origin: WorldPos,
        mask: [u16; 13],
        opaque: [u16; 13],
        pits: [u16; 13],
    ) -> Self {
        let pillars = cells()
            .filter(|&p| opaque[index(p) / 13] & (1 << p.x) != 0)
            .collect();
        Self {
            origin,
            space: SpaceId::Exterior,
            mask,
            pits,
            board_id: kernel::BoardId(0),
            rotation: 0,
            board: TacticalBoard {
                width: 13,
                height: 13,
                pillars,
            },
        }
    }

    pub fn kind(&self, p: Cell) -> CellKind {
        if !self.board.in_bounds(p) {
            return CellKind::Void;
        }
        if self.board.is_pillar(p) {
            return CellKind::Pillar;
        }
        let bit = 1 << p.x;
        let z = index(p) / 13;
        if self.mask[z] & bit != 0 {
            CellKind::Walkable
        } else if self.pits[z] & bit != 0 {
            CellKind::Pit
        } else {
            CellKind::Void
        }
    }

    // Exclude the shooter even when testing a hypothetical AI firing tile.
    pub(super) fn has_line_of_sight(
        &self,
        units: &[BattleUnitSnapshot],
        shooter: u8,
        from: Cell,
        to: Cell,
    ) -> bool {
        self.board.clear_line(from, to, |p| {
            units
                .iter()
                .any(|u| u.hp > 0 && u.id != shooter && u.pos == p)
        })
    }

    pub(super) fn validate_aim(
        &self,
        units: &[BattleUnitSnapshot],
        hero: BattleUnitSnapshot,
        spell: ClassSpell,
        target: Cell,
    ) -> Result<(), &'static str> {
        if !hero.available(spell) || hero.ap < spell.ap_cost || hero.lp < spell.lp_cost {
            return Err("no_points");
        }
        if !self.walkable(target) {
            return Err("invalid_cell");
        }
        let range = u32::from(spell.min_range)..=u32::from(spell.max_range);
        if !range.contains(&distance(hero.pos, target)) {
            return Err("out_of_range");
        }
        if !spell.aligned(hero.pos, target)
            || (super::spell_rule(spell.id).is_none_or(|r| r[6] != 0)
                && !self.has_line_of_sight(units, hero.id, hero.pos, target))
        {
            return Err("combat_blocked");
        }
        Ok(())
    }

    pub(super) fn validate(
        &self,
        units: &[BattleUnitSnapshot],
        hero: BattleUnitSnapshot,
        spell: ClassSpell,
        target: Cell,
    ) -> Result<(), &'static str> {
        self.validate_aim(units, hero, spell, target)?;
        let occupant = units.iter().find(|u| u.hp > 0 && u.pos == target);
        let enemy = occupant.is_some_and(|u| u.team != hero.team);
        if let Some(r) = super::spell_rule(spell.id) {
            return match r[8] {
                0 if !enemy => Err("combat_need_enemy"),
                1 if !occupant.is_some_and(|u| u.team == hero.team) => Err("invalid_cell"),
                3 if occupant.is_some()
                    || (matches!(spell.id, 71 | 79)
                        && units.iter().any(|u| u.field() == Some(target))) =>
                {
                    Err("invalid_cell")
                }
                2 | 4
                    if (r[8] == 4 || r[9] == 3)
                        && !units.iter().any(|u| {
                            u.hp > 0
                                && u.team != hero.team
                                && self.affected(spell, hero.pos, target, u.pos)
                        }) =>
                {
                    Err("combat_need_enemy")
                }
                _ => Ok(()),
            };
        }
        match spell.effect {
            SpellEffect::Damage | SpellEffect::Push(_) if !enemy => Err("combat_need_enemy"),
            SpellEffect::Teleport if occupant.is_some() => Err("invalid_cell"),
            _ => Ok(()),
        }
    }

    pub(super) fn affected(&self, s: ClassSpell, from: Cell, to: Cell, p: Cell) -> bool {
        s.covers(from, to, p) && self.board.clear_line(to, p, |_| false)
    }
    pub fn walkable(&self, cell: Cell) -> bool {
        self.kind(cell) == CellKind::Walkable
    }
    pub fn can_step(&self, _from: Cell, to: Cell) -> bool {
        self.walkable(to)
    }

    /// Shortest route excluding the starting tile, with stable cardinal tie breaks.
    pub fn path(
        &self,
        start: Cell,
        occupied: &[Cell],
        goal: impl Fn(Cell) -> bool,
    ) -> Option<Vec<Cell>> {
        let mut map = BattlePreview::empty();
        let end = self.search(&mut map, start, occupied, u8::MAX, goal)?;
        Some(map.path(end))
    }

    fn search(
        &self,
        map: &mut BattlePreview,
        start: Cell,
        occupied: &[Cell],
        limit: u8,
        goal: impl Fn(Cell) -> bool,
    ) -> Option<Cell> {
        let mut queue = VecDeque::from([(start, limit)]);
        while let Some((cur, remaining)) = queue.pop_front() {
            if goal(cur) {
                return Some(cur);
            }
            if remaining == 0 {
                continue;
            }
            for step in STEPS {
                let next = offset(cur, step);
                if next != start
                    && map.predecessor(next).is_none()
                    && !occupied.contains(&next)
                    && self.can_step(cur, next)
                {
                    map.marks[index(next)] = TileMark::MoveReachable;
                    map.parents[index(next)] = Some(cur);
                    queue.push_back((next, remaining - 1));
                }
            }
        }
        None
    }
}

pub(super) fn cells() -> impl Iterator<Item = Cell> {
    (0..13).flat_map(|z| (0..13).map(move |x| Cell::new(x, z)))
}

// Callers check board bounds before indexing.
fn index(p: Cell) -> usize {
    usize::try_from(p.y * 13 + p.x).unwrap_or_default()
}

/// Actual resources forfeit when leaving an opposing zone of control.
pub(super) fn tackle_cost(mover: BattleUnitSnapshot, units: &[BattleUnitSnapshot]) -> (u8, u8) {
    let lock = units
        .iter()
        .filter(|u| {
            u.hp > 0
                && u.team != mover.team
                && !u.status.has(super::StateFlag::Shocked)
                && distance(u.pos, mover.pos) == 1
        })
        .map(|u| u.lock)
        .max()
        .unwrap_or_default();
    let (ap, mp) = sim_math::lock_dodge_loss(mover.dodge, lock);
    (ap.min(mover.ap), mp.min(mover.mp))
}

/// Shortest cardinal steps, excluding the origin. An unreachable goal gives no steps.
pub fn find_battle_path(
    origin: WorldPos,
    mask: [u16; 13],
    units: &[BattleUnitSnapshot],
    from: Cell,
    to: Cell,
) -> Vec<Cell> {
    let arena = Arena::from_mask(origin, mask, units);
    if !arena.walkable(from) || !arena.walkable(to) {
        return vec![];
    }
    let occupied: Vec<_> = units.iter().filter(|u| u.hp > 0).map(|u| u.pos).collect();
    arena.path(from, &occupied, |p| p == to).unwrap_or_default()
}

/// Tile visibility and action legality are distinct for single-target spells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileMark {
    /// Outside the active preview.
    None,
    /// Walkable within available movement points.
    MoveReachable,
    /// Visible but not a legal target.
    SpellInRange,
    /// In range behind terrain or a living unit.
    SpellBlockedLoS,
    /// Legal cast center, including self and empty area targets.
    SpellValidTarget,
}

/// One cached target map per snapshot and spell selection. Movement entries
/// hold the preceding step, using the same stable BFS order as `Arena::path`.
pub struct BattlePreview {
    /// AP and MP lost once, in addition to the steps of any legal movement.
    pub tackle: (u8, u8),
    parents: [Option<Cell>; 169],
    marks: [TileMark; 169],
}

impl BattlePreview {
    fn empty() -> Self {
        Self {
            tackle: (0, 0),
            parents: [None; 169],
            marks: [TileMark::None; 169],
        }
    }

    /// Build from the room's terrain bits, live occupants and available points.
    pub fn new(
        origin: WorldPos,
        mask: [u16; 13],
        units: &[BattleUnitSnapshot],
        spell: Option<ClassSpell>,
    ) -> Self {
        Self::for_unit(origin, mask, units, 0, spell)
    }

    /// Build the map for the acting ally in a shared battle.
    pub fn for_unit(
        origin: WorldPos,
        mask: [u16; 13],
        units: &[BattleUnitSnapshot],
        active_unit: u8,
        spell: Option<ClassSpell>,
    ) -> Self {
        let arena = Arena::from_mask(origin, mask, units);
        Self::build(&arena, units, active_unit, spell)
    }

    /// Use the full shaped board including transparent pits and cut edges.
    pub fn for_view(view: &impl super::BattleView, spell: Option<ClassSpell>) -> Self {
        let (origin, mask, units) = view.battlefield();
        let (opaque, pits) = view.obstacles();
        let arena = Arena::with_masks(origin, mask, opaque, pits);
        let slot = view.acting_unit().unwrap_or_default();
        let mut map = Self::build(&arena, units, slot, spell);
        if let (Some(pad), Some(s), Some(&hero)) =
            (view.device(), spell, units.get(usize::from(slot)))
            && s.damage > 0
            && arena.validate_aim(units, hero, s, pad).is_ok()
        {
            map.marks[index(pad)] = TileMark::SpellValidTarget;
            map.parents[index(pad)] = Some(hero.pos);
        }
        map
    }

    fn build(
        arena: &Arena,
        units: &[BattleUnitSnapshot],
        active_unit: u8,
        spell: Option<ClassSpell>,
    ) -> Self {
        let mut result = Self::empty();
        let Some(&hero) = units
            .get(usize::from(active_unit))
            .filter(|u| u.hp > 0 && arena.walkable(u.pos))
        else {
            return result;
        };
        if let Some(spell) = spell {
            let range = u32::from(spell.min_range)..=u32::from(spell.max_range);
            for p in
                cells().filter(|&p| arena.walkable(p) && range.contains(&distance(hero.pos, p)))
            {
                result.marks[index(p)] = if arena.validate(units, hero, spell, p).is_ok() {
                    result.parents[index(p)] = Some(hero.pos);
                    TileMark::SpellValidTarget
                } else if spell.max_range == 0 {
                    TileMark::None
                } else if arena.has_line_of_sight(units, hero.id, hero.pos, p) {
                    TileMark::SpellInRange
                } else {
                    TileMark::SpellBlockedLoS
                };
            }
            return result;
        }
        Self::movement(arena, units, hero)
    }

    pub(super) fn movement(
        arena: &Arena,
        units: &[BattleUnitSnapshot],
        hero: BattleUnitSnapshot,
    ) -> Self {
        let mut result = Self::empty();
        let occupied: Vec<_> = units.iter().filter(|u| u.hp > 0).map(|u| u.pos).collect();
        result.tackle = tackle_cost(hero, units);
        let mp_lost = result.tackle.1;
        arena.search(&mut result, hero.pos, &occupied, hero.mp - mp_lost, |_| {
            false
        });
        result
    }

    /// Non-actionable cells can still have a range or obstruction highlight.
    pub fn mark(&self, p: Cell) -> TileMark {
        if (0..13).contains(&p.x) && (0..13).contains(&p.y) {
            self.marks[index(p)]
        } else {
            TileMark::None
        }
    }

    /// Movement steps in travel order, one per MP, without the starting tile.
    pub fn path(&self, mut p: Cell) -> Vec<Cell> {
        let mut path = vec![];
        while self.mark(p) == TileMark::MoveReachable {
            path.push(p);
            let Some(prev) = self.predecessor(p) else {
                break;
            };
            p = prev;
        }
        path.reverse();
        path
    }

    /// The preceding move tile or the caster's tile for a legal spell target.
    pub fn predecessor(&self, p: Cell) -> Option<Cell> {
        if (0..13).contains(&p.x) && (0..13).contains(&p.y) {
            self.parents[index(p)]
        } else {
            None
        }
    }
}
