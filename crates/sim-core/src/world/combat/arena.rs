//! One-meter tiles centered on the challenged leader. Rows increase towards +Z.

use super::{BattleUnitSnapshot, ClassSpell, Facing, SpellEffect};
use super::{CellKind, Layout};
use crate::TacticalBoard;
use kernel::{CellCoord as Cell, SpaceId, WorldPos};
mod search;
use search::Floor;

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
    /// Seed of a generated board. Authored templates and old saves have none.
    #[cfg(not(target_arch = "wasm32"))]
    #[serde(default)]
    pub genesis: Option<super::generator::Genesis>,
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
            #[cfg(not(target_arch = "wasm32"))]
            genesis: None,
            board: TacticalBoard {
                width: 13,
                height: 13,
                pillars,
            },
        }
    }

    /// The board of a live room or of a wire snapshot.
    pub(super) fn of(view: &impl super::BattleView) -> Self {
        let (origin, mask, _) = view.battlefield();
        let (opaque, pits) = view.obstacles();
        Self::with_masks(origin, mask, opaque, pits)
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
        self.sight_blocker(units, shooter, from, to).is_none()
    }

    pub(super) fn sight_blocker(
        &self,
        units: &[BattleUnitSnapshot],
        shooter: u8,
        from: Cell,
        to: Cell,
    ) -> Option<Cell> {
        self.board.line_blocker(from, to, |p| {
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
        s.covers(from, to, p) && self.board.has_line_of_sight(to, p)
    }
    pub fn walkable(&self, cell: Cell) -> bool {
        self.kind(cell) == CellKind::Walkable
    }
    pub fn can_step(&self, _from: Cell, to: Cell) -> bool {
        self.walkable(to)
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
    _origin: WorldPos,
    mask: [u16; 13],
    units: &[BattleUnitSnapshot],
    from: Cell,
    to: Cell,
) -> Vec<Cell> {
    let floor = Floor(mask);
    if !floor.contains(from) || !floor.contains(to) {
        return Vec::new();
    }
    floor
        .exclude(units)
        .route(from, |p| p == to)
        .map_or_else(Vec::new, |p| p.to_vec())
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
    depth: [u8; 169],
    marks: [TileMark; 169],
}

impl BattlePreview {
    fn empty() -> Self {
        Self {
            tackle: (0, 0),
            parents: [None; 169],
            depth: [0; 169],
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
        let (_, _, units) = view.battlefield();
        let arena = Arena::of(view);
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
                } else if super::spell_rule(spell.id).is_some_and(|r| r[6] == 0)
                    || arena.has_line_of_sight(units, hero.id, hero.pos, p)
                {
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
        result.tackle = tackle_cost(hero, units);
        let budget = hero.mp - result.tackle.1;
        arena
            .floor()
            .exclude(units)
            .search(&mut result, hero.pos, budget, |_| false);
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
    pub fn path(&self, p: Cell) -> Vec<Cell> {
        self.trace(p).to_vec()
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
