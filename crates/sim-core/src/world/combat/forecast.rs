//! Shared strike and displacement rules for the room and client hover.
use super::{
    ActiveBattle, Arena, BattleUnitSnapshot as Unit, Cell, ClassSpell, CombatLogEvent, Element,
    STEPS, WorldPos, distance, facing, offset,
};
use sim_math::{facing_multiplier_permille, preview_push, preview_strike};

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

/// One fighter that a cast would change, after the last step of that cast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitPreview {
    /// Stable slot.
    pub unit: u8,
    /// Health and guard removed by the strike, before any collision.
    pub damage: u32,
    /// Signed percentage of a monster against the element of the spell.
    pub resistance: i16,
    /// Direction only, in whole percent before elemental reactions.
    pub facing_multiplier: u8,
    /// Rear attack bonus.
    pub backstab: bool,
    /// Side attack bonus.
    pub flank: bool,
    /// End of a push, a pull or a blink. None if the strike kills first.
    pub landing: Option<Cell>,
    /// Points removed after the shove, by a collision or a hostile field.
    pub collision: u32,
    /// Health after the whole cast. Zero is a defeat.
    pub hp_after: u32,
    /// Guard after the whole cast.
    pub shield_after: u32,
    /// State bits after the whole cast.
    pub flags: u8,
    /// Movement points returned by a passive.
    pub mp_gain: u8,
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
    let resist = element.map_or(0, |affinity| {
        unit.kind.map_or_else(
            || i16::from(unit.book.resist[affinity as usize]),
            |k| k.resistances()[affinity as usize],
        )
    });
    let hit = preview_strike(unit.hp, unit.shield, base, multiplier, resist);
    unit.hp = hit.hp_after;
    unit.shield = hit.shield_after;
    if unit.shield == 0 {
        unit.status.consume(super::StateFlag::Guarded);
    }
    hit.amount
}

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
    to: Cell,
    steps: u8,
    pull: bool,
    occupied: impl Fn(Cell) -> bool,
) -> (Cell, u32) {
    let direction = if pull {
        facing(to, from)
    } else {
        facing(from, to)
    };
    let (dx, dz) = STEPS[usize::from(direction.axis())];
    let ahead = |n: u8| offset(to, (dx * i16::from(n), dz * i16::from(n)));
    let (mut closed, mut pits) = (0, 0);
    // The board is 13 tiles wide, so a lane always fits in the mask.
    for bit in 0..steps.min(13) {
        let next = ahead(bit + 1);
        closed |= u16::from(!arena.can_step(to, next) || occupied(next)) << bit;
        pits |= u16::from(arena.kind(next) == super::CellKind::Pit) << bit;
    }
    let shove = preview_push(steps, closed, pits);
    (ahead(shove.tiles), shove.damage)
}

// Rosters hold at most eight fighters. The general library sort adds more than
// two kilobytes to the browser module for this one key type.
pub(super) fn sort_few(rows: &mut [(u8, usize)]) {
    for end in 1..rows.len() {
        let mut i = end;
        while i > 0 && rows[i] < rows[i - 1] {
            rows.swap(i, i - 1);
            i -= 1;
        }
    }
}

impl ActiveBattle {
    /// A throwaway copy of the visible fight for the rules of a single cast.
    fn rehearsal(battle: &impl BattleView) -> Self {
        let (shielded, exposed) = battle.archon_state();
        let nowhere = Cell::new(-1, -1);
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            rules: super::BattleRules::default(),
            #[cfg(not(target_arch = "wasm32"))]
            invitations: Vec::new(),
            battle_id: kernel::MatchId(0),
            mob_id: 0,
            arena: Arena::of(battle),
            placement_slots: [nowhere; 6],
            red_slots: [nowhere; 6],
            timeline: vec![],
            pack: super::Pack::default(),
            placement_ms: 0,
            backstabs: 0,
            independent: false,
            human_count: 0,
            abandon: 0,
            loot_track: false,
            anchors: vec![],
            turn: 1,
            active_unit: 0,
            units: battle.battlefield().2.to_vec(),
            events: vec![],
            retreated: false,
            dungeon: super::DungeonState {
                pillar: shielded.then_some(nowhere),
                exposed,
                ..Default::default()
            },
            walk: None,
            entry_hp: [0; 4],
            challenge: super::challenge::Objective::new(0),
        }
    }
}

/// Every fighter a cast would change, opponents first and then the side of the
/// caster. An illegal cast has no hits.
pub fn preview_hit(battle: &impl BattleView, spell: ClassSpell, target: Cell) -> Vec<HitPreview> {
    preview_cast(battle, spell, target).0
}

/// The changed fighters and the floor tiles of a cast, one row per word. The
/// room's own `resolve_spell` runs on a copy, so reactions, passives, collisions
/// and states need no second description. Pits transmit a blast and pillars stop it.
pub fn preview_cast(
    battle: &impl BattleView,
    spell: ClassSpell,
    target: Cell,
) -> (Vec<HitPreview>, [u16; 13]) {
    let (mut hits, mut rows) = (vec![], [0; 13]);
    let mut next = ActiveBattle::rehearsal(battle);
    let (_, _, units) = battle.battlefield();
    let Some((index, &hero)) = battle
        .acting_unit()
        .and_then(|id| Some((usize::from(id), units.get(usize::from(id))?)))
        .filter(|(_, u)| u.hp > 0)
    else {
        return (hits, rows);
    };
    let covers = |arena: &Arena, p| arena.affected(spell, hero.pos, target, p);
    for p in super::arena::cells().filter(|&p| next.arena.walkable(p) && covers(&next.arena, p)) {
        rows[usize::from(p.y.unsigned_abs())] |= 1 << p.x;
    }
    if (spell.damage > 0 && battle.device() == Some(target))
        || next.arena.validate(units, hero, spell, target).is_err()
    {
        return (hits, rows);
    }
    next.resolve_spell(index, spell, target);
    for foes in [true, false] {
        for (old, new) in units.iter().zip(&next.units) {
            // An immune boss still answers with zero.
            let struck = foes && old.hp > 0 && spell.damage > 0 && covers(&next.arena, old.pos);
            let shown = |u: &Unit| (u.hp, u.shield, u.pos, u.status.flags, u.mp);
            if (old.team != hero.team) == foes && (struck || shown(old) != shown(new)) {
                hits.push(summary(old, new, spell.element, &next.events));
            }
        }
    }
    (hits, rows)
}

/// The pillar or fighter that hides a tile from the acting unit.
pub fn sight_blocker(battle: &impl BattleView, target: Cell) -> Option<Cell> {
    let (_, _, units) = battle.battlefield();
    let hero = units.get(usize::from(battle.acting_unit()?))?;
    Arena::of(battle).sight_blocker(units, hero.id, hero.pos, target)
}

// Split the accepted log into the strike and everything that follows a shove.
fn summary(old: &Unit, new: &Unit, element: Element, events: &[CombatLogEvent]) -> HitPreview {
    let mut hit = HitPreview {
        unit: new.id,
        damage: 0,
        resistance: old.kind.map_or(0, |k| k.resistances()[element as usize]),
        facing_multiplier: 100,
        backstab: false,
        flank: false,
        landing: None,
        collision: 0,
        hp_after: new.hp,
        shield_after: new.shield,
        flags: new.status.flags,
        mp_gain: new.mp.saturating_sub(old.mp),
    };
    for &event in events {
        match event {
            CombatLogEvent::Damaged { unit, amount, .. }
                if unit == new.id && hit.landing.is_some() =>
            {
                hit.collision += amount;
            }
            CombatLogEvent::Damaged {
                unit,
                amount,
                backstab,
                flank,
            } if unit == new.id => {
                hit.damage = amount;
                (hit.backstab, hit.flank) = (backstab, flank);
                hit.facing_multiplier = match (backstab, flank) {
                    (true, _) => 125,
                    (_, true) => 110,
                    _ => 100,
                };
            }
            CombatLogEvent::Pushed { unit, to } | CombatLogEvent::Teleported { unit, to }
                if unit == new.id =>
            {
                hit.landing = Some(to);
            }
            _ => {}
        }
    }
    hit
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
    let (_, _, units) = battle.battlefield();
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
    let arena = Arena::of(battle);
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
