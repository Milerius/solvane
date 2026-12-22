//! Shared strike and displacement rules for the room and client hover.
use super::{
    ActiveBattle, Arena, BattleUnitSnapshot as Unit, Cell, ClassSpell, Element, STEPS, SpellEffect,
    WorldPos, distance, facing, offset,
};
use sim_math::{apply_damage, facing_multiplier_permille, scale_damage_permille};

/// Read-only combat data supplied by the room or a wire snapshot.
pub trait BattleView {
    /// Acting hero slot while accepting combat commands.
    fn acting_unit(&self) -> Option<u8>;
    /// Arena origin, walkability rows and stable unit slots.
    fn battlefield(&self) -> (WorldPos, [u16; 13], &[Unit]);
    /// Opaque terrain and transparent hazard rows.
    fn obstacles(&self) -> ([u16; 13], [u16; 13]);
    /// Nonoccupying bell target, when a device is lit.
    fn device(&self) -> Option<Cell> {
        None
    }
    /// Active Chime Shield and remaining vulnerable rounds.
    fn archon_state(&self) -> (bool, u8) {
        (false, 0)
    }
}

impl BattleView for ActiveBattle {
    fn device(&self) -> Option<Cell> {
        self.dungeon.pillar.map(kernel::dungeon::bell_pad)
    }
    fn obstacles(&self) -> ([u16; 13], [u16; 13]) {
        let mut rows = [0; 13];
        for p in &self.arena.board.pillars {
            rows[usize::try_from(p.y).unwrap_or_default()] |= 1 << p.x;
        }
        (rows, self.arena.pits)
    }
    fn archon_state(&self) -> (bool, u8) {
        (self.dungeon.pillar.is_some(), self.dungeon.exposed)
    }

    fn acting_unit(&self) -> Option<u8> {
        (self.phase() == super::BattlePhase::Active).then_some(self.active_unit())
    }

    fn battlefield(&self) -> (WorldPos, [u16; 13], &[Unit]) {
        (self.origin(), self.walkable_mask(), self.units())
    }
}

/// One enemy's actual losses, including absorbed guard and capped overkill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitPreview {
    /// Stable enemy slot.
    pub unit: u8,
    /// Initial damage, before any collision.
    pub damage: u32,
    /// Signed resistance when it changes the actual loss, including overkill limits.
    pub resistance: i16,
    /// Direction only, in whole percent before elemental reactions.
    pub facing_multiplier: u8,
    /// Rear attack bonus.
    pub backstab: bool,
    /// Side attack bonus.
    pub flank: bool,
    /// Push destination. None if the strike kills or has no displacement.
    pub landing: Option<Cell>,
    /// Additional points removed at the landing tile.
    pub collision: u32,
    /// Health remaining after the strike and any collision.
    pub hp_after: u32,
    /// Guard remaining after both damage applications.
    pub shield_after: u32,
}

pub(super) fn factor(from: Cell, target: Unit) -> u16 {
    facing_multiplier_permille(
        from.x,
        from.y,
        target.pos.x,
        target.pos.y,
        target.facing.axis(),
    )
}

pub(super) fn incoming(battle: &impl BattleView, kind: Option<super::MobKind>, base: u32) -> u32 {
    if kind != Some(super::MobKind::BellArchon) {
        return base;
    }
    match battle.archon_state() {
        (true, _) => 0,
        (false, 0) => base,
        _ => base.saturating_add(base / 4),
    }
}

pub(super) fn deal(unit: &mut Unit, base: u32, multiplier: u16, element: Option<Element>) -> u32 {
    let mut damage = scale_damage_permille(base, multiplier);
    if let Some(affinity) = element {
        damage = sim_math::apply_elemental_resist(
            damage,
            unit.kind.map_or_else(
                || i16::from(unit.book.resist[affinity as usize]),
                |k| k.resistances()[affinity as usize],
            ),
        );
    }
    let hit = apply_damage(unit.hp, unit.shield, damage);
    let amount = hit.hp_lost + (unit.shield - hit.shield_after);
    unit.hp = hit.hp_after;
    unit.shield = hit.shield_after;
    if unit.shield == 0 {
        unit.status.consume(super::StateFlag::Guarded);
    }
    amount
}

pub(super) const COLLISION: u32 = 8;

pub(super) fn displace(
    arena: &Arena,
    units: &[Unit],
    from: Cell,
    to: Cell,
    steps: u8,
    pull: bool,
) -> (Cell, u32) {
    displace_by(arena, from, to, steps, pull, |next| {
        units.iter().any(|u| u.hp > 0 && u.pos == next)
    })
}

pub(super) fn displace_by(
    arena: &Arena,
    from: Cell,
    mut to: Cell,
    steps: u8,
    pull: bool,
    occupied: impl Fn(Cell) -> bool,
) -> (Cell, u32) {
    let direction = if pull {
        facing(to, from)
    } else {
        facing(from, to)
    };
    let dir = STEPS[usize::from(direction.axis())];
    for _ in 0..steps {
        let next = offset(to, dir);
        if !arena.can_step(to, next) || occupied(next) {
            return (
                to,
                if arena.kind(next) == super::CellKind::Pit {
                    12
                } else {
                    COLLISION
                },
            );
        }
        to = next;
    }
    (to, 0)
}

// Rosters hold at most eight fighters. The general library sort adds more than
// two kilobytes to the browser module for this one key type.
fn sort_few(rows: &mut [(u8, usize)]) {
    for end in 1..rows.len() {
        let mut i = end;
        while i > 0 && rows[i] < rows[i - 1] {
            rows.swap(i, i - 1);
            i -= 1;
        }
    }
}

// The authoritative roster is bounded to eight slots. BattleView can also
// be supplied by an external preview, so preserve larger inputs without truncation.
pub(super) fn targets<'a>(
    scratch: &'a mut [(u8, usize); 8],
    units: &[Unit],
    include: impl Fn(usize, &Unit) -> bool,
) -> std::borrow::Cow<'a, [(u8, usize)]> {
    let selected = units
        .iter()
        .enumerate()
        .filter(|(index, unit)| include(*index, unit))
        .map(|(index, unit)| (unit.actor_id, index));
    if units.len() > scratch.len() {
        let mut all = selected.collect::<Vec<_>>();
        sort_few(&mut all);
        return std::borrow::Cow::Owned(all);
    }
    let mut len = 0;
    for entry in selected {
        scratch[len] = entry;
        len += 1;
    }
    sort_few(&mut scratch[..len]);
    std::borrow::Cow::Borrowed(&scratch[..len])
}

fn strike_preview(
    battle: &impl BattleView,
    spell: ClassSpell,
    hero: Unit,
    enemy: &mut Unit,
) -> HitPreview {
    let multiplier = factor(hero.pos, *enemy);
    let base = incoming(battle, enemy.kind, hero.strike_power(spell, enemy.status));
    let neutral =
        scale_damage_permille(base, multiplier).min(enemy.hp.saturating_add(enemy.shield));
    let damage = deal(enemy, base, multiplier, Some(spell.element));
    HitPreview {
        unit: enemy.id,
        damage,
        resistance: if damage == neutral {
            0
        } else {
            enemy
                .kind
                .map_or(0, |k| k.resistances()[spell.element as usize])
        },
        facing_multiplier: u8::try_from(multiplier / 10).unwrap_or(100),
        backstab: multiplier == 1250,
        flank: multiplier == 1100,
        landing: None,
        collision: 0,
        hp_after: enemy.hp,
        shield_after: enemy.shield,
    }
}

/// Forecast all struck enemies in event order. Invalid or non-damaging casts have no hits.
pub fn preview_hit(battle: &impl BattleView, spell: ClassSpell, target: Cell) -> Vec<HitPreview> {
    if spell.damage > 0 && battle.device() == Some(target) {
        return vec![];
    }
    let (origin, mask, units) = battle.battlefield();
    let mut hits = vec![];
    let (opaque, pits) = battle.obstacles();
    let arena = Arena::with_masks(origin, mask, opaque, pits);
    let Some(&hero) = battle
        .acting_unit()
        .and_then(|id| units.get(usize::from(id)))
    else {
        return hits;
    };
    if hero.hp == 0 || spell.damage == 0 || arena.validate(units, hero, spell, target).is_err() {
        return hits;
    }

    let mut slots = [(0, 0); 8];
    let selected = targets(&mut slots, units, |_, u| {
        u.team != hero.team && u.hp > 0 && arena.affected(spell, hero.pos, target, u.pos)
    });
    let mut local = [hero; 8];
    let mut overflow;
    let projected = if !matches!(spell.effect, SpellEffect::Push(_)) {
        &mut [][..]
    } else if units.len() <= local.len() {
        local[..units.len()].copy_from_slice(units);
        &mut local[..units.len()]
    } else {
        overflow = units.to_vec();
        overflow.as_mut_slice()
    };
    hits.reserve(selected.len());
    for &(_, i) in selected.iter() {
        let mut enemy = units[i];
        let hit = strike_preview(battle, spell, hero, &mut enemy);
        if let Some(slot) = projected.get_mut(i) {
            *slot = enemy;
        }
        hits.push(hit);
    }
    if let SpellEffect::Push(n) = spell.effect {
        let pull = spell.pulls();
        for (&(_, i), hit) in selected.iter().zip(&mut hits) {
            if projected[i].hp == 0 || incoming(battle, projected[i].kind, 1) == 0 {
                continue;
            }
            let pos = projected[i].pos;
            let (to, collision) = displace(&arena, projected, hero.pos, pos, n, pull);
            hit.landing = Some(to);
            projected[i].pos = to;
            hit.collision = deal(&mut projected[i], collision, 1000, None);
            if to != pos
                && let Some(j) = projected.iter().position(|u| u.field() == Some(to))
            {
                projected[j].book.cairn = [0; 2];
                if projected[j].team != projected[i].team {
                    hit.collision += deal(&mut projected[i], 14, 1000, None);
                }
            }
            hit.hp_after = projected[i].hp;
            hit.shield_after = projected[i].shield;
        }
    }
    hits
}

/// How an enemy could reach a target after its next turn-start effects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Threat {
    /// No available shot.
    #[default]
    None,
    /// Within range and clear sight at the current position.
    Immediate,
    /// Requires movement and enough AP after Tackle.
    AfterMove,
}

/// Next-activation shots indexed by row then column. The enemy's previous
/// position does not block its own hypothetical line of sight.
pub fn threat_rows(battle: &impl BattleView, slot: u8) -> [[Threat; 13]; 13] {
    use super::{BattlePreview, Team, TileMark, arena, turns};
    let (origin, mask, units) = battle.battlefield();
    let mut rows = [[Threat::None; 13]; 13];
    let Some(mut enemy) = units
        .get(usize::from(slot))
        .copied()
        .filter(|u| u.team == Team::Enemy && u.hp > 0)
    else {
        return rows;
    };
    let Some((range, _)) = turns::attack(enemy) else {
        return rows;
    };
    turns::refill(&mut enemy, |_| {});
    if enemy.hp == 0 {
        return rows;
    }
    let (opaque, pits) = battle.obstacles();
    let arena = Arena::with_masks(origin, mask, opaque, pits);
    let moves = BattlePreview::movement(&arena, units, enemy);
    let mobile = moves.tackle.0 < enemy.ap;
    for from in arena::cells()
        .filter(|&p| p == enemy.pos || (mobile && moves.mark(p) == TileMark::MoveReachable))
    {
        for (cell, to) in rows.iter_mut().flatten().zip(arena::cells()) {
            if range.contains(&distance(from, to))
                && arena.walkable(to)
                && !units
                    .iter()
                    .any(|u| u.team == Team::Enemy && u.hp > 0 && u.pos == to)
                && arena.has_line_of_sight(units, enemy.id, from, to)
            {
                if from == enemy.pos {
                    *cell = Threat::Immediate;
                } else if *cell == Threat::None {
                    *cell = Threat::AfterMove;
                }
            }
        }
    }
    rows
}
