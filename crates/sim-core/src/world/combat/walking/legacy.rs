//! Native-only reader for paid visits written before the continuous floors.
//! Authenticate the old layout and seats before translating. New writes always
//! use world cells, including the independent motion journal.
use super::{
    ActiveBattle, BELFRY_DUNGEON, BossChest, Cell, DungeonRoomProgress, Walk, WorldPos, spine,
};
use crate::world::combat::{Arena, Layout, SILENT_CRYPT, arena::cells, distance};
use kernel::BoardId;
use serde::{Deserialize, Serialize};

const INVALID: &str = "combat_unavailable";

/// Read a paid checkpoint at the persistence boundary, never on a client packet.
#[derive(Deserialize)]
pub struct DescentCheckpoint {
    #[serde(default)]
    walk: Option<SavedWalk>,
    #[serde(flatten)]
    battle: ActiveBattle,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedWalk {
    World(Walk),
    Local {
        progress: DungeonRoomProgress,
        cells: [u8; 4],
        chest: Option<LocalChest>,
    },
}

#[derive(Deserialize)]
struct LocalChest {
    cell: u8,
    opened: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub(in crate::world::combat) enum SavedCells {
    World([Cell; 4]),
    Local([u8; 4]),
}

impl SavedCells {
    pub(in crate::world::combat) fn resolve(
        self,
        b: &ActiveBattle,
    ) -> Result<[Cell; 4], &'static str> {
        match self {
            Self::World(points) => Ok(points),
            Self::Local(ids) => translate(b, b.walk.ok_or(INVALID)?.progress, ids),
        }
    }
}

fn translate(
    b: &ActiveBattle,
    p: DungeonRoomProgress,
    ids: [u8; 4],
) -> Result<[Cell; 4], &'static str> {
    let count = b.anchors.len();
    let bell = b.mob_id == BELFRY_DUNGEON;
    if !(1..=4).contains(&count)
        || !(1..=3).contains(&p.room)
        || (p.crossed != 0 && (!p.cleared || p.room == 3))
    {
        return Err(INVALID);
    }
    let mut points = [Cell::new(0, 6); 4];
    for (i, &id) in ids[..count].iter().enumerate() {
        let room = p.room + ((p.crossed >> i) & 1);
        let door = match (bell, room) {
            (true, 1 | 2) => 4,
            (false, 2) => 5,
            _ => 6,
        };
        let (x, y) = (id % 13, id / 13);
        let valid = if bell {
            x < 9 && y < 9 && !matches!((room, x, y), (1, 2 | 6, 3) | (2, 4, 4) | (3, 2 | 6, 4))
        } else {
            Layout::new(BoardId(3), room - 1)
                .is_some_and(|l| y < 13 && l.floor[usize::from(y)] & (1 << x) != 0)
        };
        if !valid || id == door {
            return Err(INVALID);
        }
        let shift = if bell { 2 } else { 0 };
        let old = spine::tile(room, Cell::new(i16::from(x) + shift, i16::from(y) + shift));
        points[i] = cells()
            .map(|q| spine::tile(room, q))
            .filter(|&q| spine::walkable(q, bell, room - 1))
            .min_by_key(|&q| distance(old, q))
            .ok_or(INVALID)?;
    }
    Ok(points)
}

fn original(bell: bool, room: u8) -> Option<(WorldPos, Layout)> {
    if !bell {
        let mut origin = crate::dawnbreak_map::RING_ORIGIN;
        origin.x_mm -= 2000;
        origin.z_mm -= 2000;
        return Some((origin, Layout::new(BoardId(3), room - 1)?));
    }
    let mut layout = Layout::new(BoardId(7), if room == 2 { 2 } else { 0 })?;
    let (x_mm, y_mm, cover): (_, _, &[_]) = match room {
        1 => (-24000, 0, &[(4, 5), (8, 5)]),
        2 => (-6000, 2000, &[(6, 6)]),
        _ => (12000, 4000, &[(4, 6), (8, 6)]),
    };
    for &(x, z) in cover {
        layout.floor[z] &= !(1 << x);
        layout.pillars[z] |= 1 << x;
    }
    Some((
        WorldPos {
            x_mm,
            y_mm,
            z_mm: -6000,
        },
        layout,
    ))
}

impl DescentCheckpoint {
    /// Preserve the original run, terms, turn order, health and chest rights.
    pub fn into_battle(self) -> Result<ActiveBattle, &'static str> {
        let mut b = self.battle;
        let room = b.dungeon.room;
        let bell = b.mob_id == BELFRY_DUNGEON;
        if b.dungeon.run == 0
            || !matches!(b.mob_id, BELFRY_DUNGEON | SILENT_CRYPT)
            || !(1..=3).contains(&room)
            || b.arena.genesis.is_some()
        {
            return Err(INVALID);
        }
        let legacy = b.arena.board_id.0 == if bell { 7 } else { 3 };
        b.walk = match (legacy, self.walk) {
            (_, None) => None,
            (false, Some(SavedWalk::World(w))) => Some(w),
            (
                true,
                Some(SavedWalk::Local {
                    progress,
                    cells,
                    chest,
                }),
            ) => {
                if chest
                    .as_ref()
                    .is_some_and(|c| c.cell != if bell { 30 } else { 31 })
                {
                    return Err(INVALID);
                }
                Some(Walk {
                    progress,
                    cells: translate(&b, progress, cells)?,
                    chest: chest.map(|c| BossChest {
                        cell: spine::CHEST,
                        opened: c.opened,
                    }),
                })
            }
            _ => return Err(INVALID),
        };
        if legacy {
            let (origin, layout) = original(bell, room).ok_or(INVALID)?;
            if b.arena.origin != origin {
                return Err(INVALID);
            }
            b.validate_with_layout(layout)?;
            rebase(&mut b, spine::board(room, bell))?;
        }
        b.validate_checkpoint()?;
        Ok(b)
    }
}

fn rebase(b: &mut ActiveBattle, board: Layout) -> Result<(), &'static str> {
    b.arena = Arena::instance(spine::origin(b.dungeon.room), b.arena.space, board);
    for i in 0..b.units.len() {
        let old = b.units[i].pos;
        if b.turn == 0 {
            let (before, after) = if i < b.anchors.len() {
                (b.placement_slots, board.blue)
            } else {
                (b.red_slots, board.red)
            };
            if let Some(slot) = before.iter().position(|&p| p == old) {
                b.units[i].pos = after[slot];
                continue;
            }
        }
        if !b.arena.walkable(old) {
            b.units[i].pos = cells()
                .filter(|&q| b.arena.walkable(q) && b.units.iter().all(|u| u.pos != q))
                .min_by_key(|&q| distance(q, old))
                .ok_or(INVALID)?;
        }
    }
    b.pack.board_id = board.board_id;
    b.placement_slots = board.blue;
    b.red_slots = board.red;
    for (row, valid) in b.dungeon.warning.iter_mut().zip(board.floor) {
        *row &= valid;
    }
    b.events.clear();
    Ok(())
}
