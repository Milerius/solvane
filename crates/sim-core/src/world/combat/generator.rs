//! Seeded open-world arenas. Integer only, no floats, no clock, native only.
//! Every board equals its own half turn, so both teams face the same geometry.
//! A seed yields a board that passed `check`, or none. No rule is relaxed.
use super::{Arena, Cell, Layout, distance};
use crate::{FreeWorldMap as Map, TacticalBoard, zone_registry::zone_descriptor};
use kernel::BoardId;
use serde::{Deserialize, Serialize};
use sim_math::{
    BoardRows as Rows, cut_pair, draw_below, flood_step, half_turn_cell, half_turn_rows, mix_seed,
    teams_separated,
};

/// Current algorithm. Raise it with every change that alters any board.
pub(super) const GENERATOR: u8 = 1;
/// Identifier of the first constellation. Canonical templates end at 7.
pub(super) const FIRST_GENERATED: u8 = 8;
/// ADR-0026 opening distance between opposing pads.
const SEPARATION: u32 = 7;
const TRIES: u8 = 16;
const EDGE: [i16; 13] = [4, 2, 1, 1, 0, 0, 0, 0, 0, 1, 1, 2, 4];
const BRIDGE: u8 = 5;

type Pad = (i16, i16);

/// Blue anchors, leader first. Red is always the half turn of blue.
const CONSTELLATIONS: [[Pad; 6]; 6] = [
    // Vanguard and backline.
    [(2, 6), (3, 4), (2, 8), (1, 5), (1, 7), (0, 6)],
    // Split flanks.
    [(2, 2), (3, 1), (1, 3), (2, 10), (2, 11), (1, 9)],
    // Diagonal skirmish.
    [(4, 8), (3, 7), (5, 9), (2, 8), (3, 9), (4, 10)],
    // Center chokepoint.
    [(2, 6), (2, 5), (2, 7), (1, 6), (1, 4), (1, 8)],
    // Staggered ambush.
    [(3, 7), (2, 1), (3, 4), (1, 5), (1, 8), (2, 11)],
    // Bridge duel.
    [(2, 6), (2, 4), (2, 8), (1, 5), (1, 7), (0, 6)],
];

/// Inclusive pillar pairs, then pit pairs: meadow, coast, forest, crag.
const THEMES: [[(u32, u32); 2]; 4] = [
    [(2, 4), (2, 5)],
    [(2, 4), (4, 7)],
    [(3, 5), (1, 3)],
    [(3, 5), (3, 6)],
];

/// Everything a checkpoint needs to rebuild the same battlefield.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Genesis {
    pub version: u8,
    pub theme: u8,
    pub seed: u64,
}

impl Genesis {
    /// Bind the arena to its zone, patrol, reservation and position.
    pub(super) fn of(zone: u8, theme: u8, pack: u8, fight: u64, at: kernel::WorldPos) -> Self {
        let seed = [
            u64::from(zone),
            u64::from(pack),
            fight,
            i64::from(at.x_mm).cast_unsigned(),
            i64::from(at.z_mm).cast_unsigned(),
        ]
        .into_iter()
        .fold(mix_seed(0x534F_4C56_414E_4533), |h, v| mix_seed(h ^ v));
        Self {
            version: GENERATOR,
            theme,
            seed,
        }
    }

    /// The board of this seed, or none when no attempt satisfies every rule.
    pub(super) fn layout(self) -> Option<Layout> {
        let mut d = Draw(self.seed);
        let kind = u8::try_from(d.below(6)).unwrap_or_default();
        (0..TRIES)
            .map(|_| attempt(&mut d, kind, usize::from(self.theme % 4)))
            .find(check)
    }
}

struct Draw(u64);

impl Draw {
    fn below(&mut self, n: u32) -> i16 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        i16::try_from(draw_below(self.0, n)).unwrap_or_default()
    }
    fn within(&mut self, (lo, hi): (u32, u32)) -> i16 {
        i16::try_from(lo).unwrap_or_default() + self.below(hi - lo + 1)
    }
    fn wobble(&mut self) -> i16 {
        self.below(3) - 1
    }
}

fn turn(p: Cell) -> Cell {
    let (x, y) = half_turn_cell(p.x, p.y);
    Cell::new(x, y)
}

fn has(m: &Rows, p: Cell) -> bool {
    (0..13).contains(&p.x)
        && usize::try_from(p.y)
            .ok()
            .and_then(|y| m.get(y))
            .is_some_and(|row| row & (1 << p.x) != 0)
}

fn put(m: &mut Rows, p: Cell) {
    if (0..13).contains(&p.x)
        && let Some(row) = usize::try_from(p.y).ok().and_then(|y| m.get_mut(y))
    {
        *row |= 1 << p.x;
    }
}

fn set(pads: &[Cell]) -> Rows {
    let mut m = [0; 13];
    for &p in pads {
        put(&mut m, p);
    }
    m
}

fn count(m: &Rows) -> u32 {
    m.iter().map(|r| r.count_ones()).sum()
}

/// Everything reachable on foot from the start set.
fn flood(floor: &Rows, mut reached: Rows) -> Rows {
    loop {
        let next = flood_step(floor, &reached);
        if next == reached {
            return reached;
        }
        reached = next;
    }
}

fn pads(b: &Layout) -> impl Iterator<Item = Cell> {
    b.blue.into_iter().chain(b.red)
}

/// All floor is one component and every pad keeps two exits.
fn open(b: &Layout) -> bool {
    flood(&b.floor, set(&b.blue[..1])) == b.floor
        && pads(b).all(|p| count(&flood_step(&b.floor, &set(&[p]))) >= 3)
}

/// Remove a cell and its half turn if the arena stays open.
fn carve(b: &mut Layout, p: Cell) -> bool {
    let twin = turn(p);
    if !has(&b.floor, p) || pads(b).any(|pad| pad == p || pad == twin) {
        return false;
    }
    let before = b.floor;
    let (Ok(x), Ok(y)) = (u8::try_from(p.x), u8::try_from(p.y)) else {
        return false;
    };
    cut_pair(&mut b.floor, x, y);
    if !open(b) {
        b.floor = before;
        return false;
    }
    true
}

fn scatter(b: &mut Layout, d: &mut Draw, range: (u32, u32), midfield: bool) -> Rows {
    let mut left = d.within(range);
    let mut out = [0; 13];
    for _ in 0..64 {
        if left == 0 {
            break;
        }
        let x = if midfield {
            3 + d.below(7)
        } else {
            d.below(13)
        };
        let p = Cell::new(x, d.below(13));
        if p != turn(p) && carve(b, p) {
            put(&mut out, p);
            put(&mut out, turn(p));
            left -= 1;
        }
    }
    out
}

/// A chasm across the middle column with one random lane on each half.
fn moat(b: &mut Layout, d: &mut Draw) {
    let lane = 5 - d.below(4);
    for y in (0..6).filter(|&y| y != lane) {
        let p = Cell::new(6, y);
        if carve(b, p) {
            put(&mut b.pits, p);
            put(&mut b.pits, turn(p));
        }
    }
    let center = Cell::new(6, 6);
    // The center is its own half turn. The draw happens only after a cut.
    if carve(b, center) {
        if d.below(2) == 1 {
            put(&mut b.pits, center);
        } else {
            put(&mut b.floor, center);
        }
    }
}

fn deploy(d: &mut Draw, kind: u8) -> [Cell; 6] {
    let mut blue = CONSTELLATIONS[usize::from(kind)];
    if d.below(2) == 1 {
        blue = blue.map(|(x, y)| (x, 12 - y));
    }
    for i in 0..6 {
        let c = (blue[i].0 + d.wobble(), blue[i].1 + d.wobble());
        let mut moved = blue;
        moved[i] = c;
        if (0..=5).contains(&c.0)
            && (0..13).contains(&c.1)
            && !blue.iter().enumerate().any(|(j, &p)| j != i && p == c)
            && teams_separated(&moved, SEPARATION)
        {
            blue = moved;
        }
    }
    blue.map(|(x, y)| Cell::new(x, y))
}

fn attempt(d: &mut Draw, kind: u8, theme: usize) -> Layout {
    let left: [i16; 13] = std::array::from_fn(|y| (EDGE[y] + d.wobble()).clamp(0, 5));
    let mut floor: Rows =
        std::array::from_fn(|y| (left[y]..13 - left[12 - y]).fold(0, |row, x| row | (1 << x)));
    let blue = deploy(d, kind);
    for p in blue {
        let inward = if p.y < 6 { p.y + 1 } else { p.y - 1 };
        for q in [p, Cell::new(p.x + 1, p.y), Cell::new(p.x, inward)] {
            put(&mut floor, q);
            put(&mut floor, turn(q));
        }
    }
    let mut b = Layout {
        board_id: BoardId(FIRST_GENERATED + kind),
        rotation: 0,
        floor: flood(&floor, set(&blue[..1])),
        pillars: [0; 13],
        pits: [0; 13],
        blue,
        red: blue.map(turn),
    };
    if kind == BRIDGE {
        moat(&mut b, d);
    } else {
        b.pits = scatter(&mut b, d, THEMES[theme][1], false);
    }
    b.pillars = scatter(&mut b, d, THEMES[theme][0], true);
    b
}

/// The complete acceptance rule, shared by the generator and by recovery of a
/// save from an older generator.
pub(super) fn check(b: &Layout) -> bool {
    let masks = [&b.floor, &b.pillars, &b.pits];
    (FIRST_GENERATED..FIRST_GENERATED + 6).contains(&b.board_id.0)
        && b.rotation == 0
        && (96..=150).contains(&count(&b.floor))
        && count(&b.pillars) > 0
        && count(&b.pits) > 0
        && (0..13).all(|y| {
            let (f, p, h) = (b.floor[y], b.pillars[y], b.pits[y]);
            (f & p) | (f & h) | (p & h) == 0 && (f | p | h) <= sim_math::arena_row_mask()
        })
        && masks.into_iter().all(|m| *m == half_turn_rows(m))
        && b.red == b.blue.map(turn)
        && pads(b).all(|p| has(&b.floor, p))
        && count(&set(&b.blue)) + count(&set(&b.red)) == 12
        && teams_separated(&b.blue.map(|p| (p.x, p.y)), SEPARATION)
        && open(b)
        && !pluggable(b)
        && opening(b).is_some_and(|n| n >= 3)
}

/// True if one body can separate the teams.
fn pluggable(b: &Layout) -> bool {
    super::arena::cells()
        .filter(|&p| has(&b.floor, p))
        .any(|p| {
            let plug = set(&[p]);
            let without = |m: &Rows| std::array::from_fn(|y| m[y] & !plug[y]);
            let seen = flood(&without(&b.floor), without(&set(&b.blue)));
            !b.red.iter().any(|&r| r != p && has(&seen, r))
        })
}

/// Steps until a blue fighter reaches a range-4 sight line. None above six.
fn opening(b: &Layout) -> Option<u8> {
    let board = TacticalBoard {
        width: 13,
        height: 13,
        pillars: super::arena::cells()
            .filter(|&p| has(&b.pillars, p))
            .collect(),
    };
    let mut seen = set(&b.blue);
    for n in 0..=6 {
        let sighted = super::arena::cells().filter(|&p| has(&seen, p)).any(|p| {
            b.red
                .iter()
                .any(|&r| distance(p, r) <= 4 && board.clear_line(p, r, |_| false))
        });
        if sighted {
            return Some(n);
        }
        seen = flood_step(&b.floor, &seen);
    }
    None
}

impl super::ActiveBattle {
    /// Give a freshly reserved patrol its own arena. The canonical template
    /// stays in place if the seed is rejected.
    pub(super) fn rearrange(&mut self) {
        let Arena { origin, space, .. } = self.arena;
        let region = Map::region_in(space, origin.x_mm + 6000, origin.z_mm + 6000);
        let theme = zone_descriptor(space).arena_themes[usize::from(region as u8)];
        let genesis = Genesis::of(space as u8, theme, self.mob_id, self.battle_id.0, origin);
        let Some(layout) = genesis.layout() else {
            return;
        };
        self.arena = Arena::instance(origin, space, layout);
        self.arena.genesis = Some(genesis);
        self.pack.board_id = layout.board_id;
        self.placement_slots = layout.blue;
        self.red_slots = layout.red;
        let allies = self.anchors.len();
        let (blue, red) = self.units.split_at_mut(allies);
        for (u, p) in blue.iter_mut().zip(layout.blue) {
            u.pos = p;
        }
        for (u, p) in red.iter_mut().zip(layout.red) {
            u.pos = p;
        }
        self.face_teams();
    }

    /// The layout this save must match: an authored template, the regenerated
    /// seed, or a board of an older generator that still passes every rule.
    pub(super) fn expected_layout(&self) -> Option<Layout> {
        let a = &self.arena;
        let Some(genesis) = a.genesis else {
            if matches!(
                self.mob_id,
                super::BELFRY_DUNGEON | super::SILENT_CRYPT | super::CRYPT_REHEARSAL
            ) {
                let room = self.dungeon.room;
                return ((1..=3).contains(&room) && a.origin == super::spine::origin(room))
                    .then(|| super::spine::board(room, self.mob_id == super::BELFRY_DUNGEON));
            }
            return Layout::new(a.board_id, a.rotation);
        };
        if !super::patrol::public(self.mob_id) {
            return None;
        }
        if genesis.version == GENERATOR {
            return genesis.layout();
        }
        let saved = Layout {
            board_id: a.board_id,
            rotation: a.rotation,
            floor: a.mask,
            pillars: set(&a.board.pillars),
            pits: a.pits,
            blue: self.placement_slots,
            red: self.red_slots,
        };
        (genesis.version < GENERATOR && check(&saved)).then_some(saved)
    }
}
