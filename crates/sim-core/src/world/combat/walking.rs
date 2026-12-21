//! Private, integer-cell exploration. Asset offsets never extend the physical floor.
#[cfg(not(target_arch = "wasm32"))]
use super::{ActiveBattle, BELFRY_DUNGEON, Layout, Team};
use super::{Arena, Cell, CharId, WorldPos};
use bevy_ecs::prelude::Component;
use kernel::SpaceId;
use serde::{Deserialize, Serialize};

/// Stable admission bits survive initiative sorting.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Component)]
pub struct DungeonRoomProgress {
    /// One-based stage.
    pub room: u8,
    /// All enemies down.
    pub cleared: bool,
    /// Seats on the far landing.
    pub crossed: u8,
}
/// Reach the sill from its southern neighbour.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Component)]
pub struct DoorTrigger {
    /// Row times 13 plus column.
    pub cell: u8,
    /// Next private floor or the home map.
    pub target: SpaceId,
}
/// Presentation only. Settlement has already paid the receipt.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Component)]
pub struct BossChest {
    /// Floor socket.
    pub cell: u8,
    /// Revealed seats.
    pub opened: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Walk {
    progress: DungeonRoomProgress,
    cells: [u8; 4],
    chest: Option<BossChest>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Walk {
    pub(super) fn cells(self) -> [u8; 4] {
        self.cells
    }

    pub(super) fn restore_cells(&mut self, cells: [u8; 4]) {
        self.cells = cells;
    }

    pub(super) fn valid(self, room: u8, allies: usize, bell: bool) -> bool {
        let valid_bits = (1_u8 << allies) - 1;
        self.progress.room == room
            && self.progress.crossed & !valid_bits == 0
            && (self.progress.crossed == 0 || (room < 3 && self.progress.cleared))
            && self.cells[..allies]
                .iter()
                .enumerate()
                .all(|(seat, &cell)| {
                    // Crossing the sill is always a separate committed action.
                    let side = self.effective(seat);
                    cell < 169
                        && cell != doorway(bell, side)
                        && floor(bell, side)[usize::from(cell / 13)] & (1 << (cell % 13)) != 0
                })
            && self.chest.is_some() == (room == 3 && self.progress.cleared)
            && self.chest.is_none_or(|chest| {
                room == 3
                    && self.progress.cleared
                    && chest.cell == if bell { 30 } else { 31 }
                    && chest.opened & !valid_bits == 0
            })
    }
}

/// Private room projection. Every cell uses stride 13, even in a 9x9 chamber.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RoomView {
    /// Durable run.
    pub run: u64,
    /// Last saved action.
    pub revision: u64,
    /// Room in bits 0..1, cleared, waiting, chest, opened in 2..5.
    pub flags: u8,
    /// Seat mask.
    pub crossed: u8,
    /// Physical space.
    pub space: SpaceId,
    /// Northwest tile centre.
    pub origin: WorldPos,
    /// Walk mask including the sill only when open.
    pub floor: [u16; 13],
    /// Local doorway.
    pub door: DoorTrigger,
    /// Unlocked chest cell.
    pub chest: Option<u8>,
    /// Guide cell.
    pub guide: Option<u8>,
    /// Visible players by character, cell, HP and maximum.
    pub players: Vec<(CharId, u8, u32, u32)>,
    /// Waiting enemies by species, cell and scaled health.
    pub pack: Vec<(u8, u8, u32)>,
}

impl RoomView {
    /// Convert a floor coordinate to the centre in asset space.
    pub fn point(&self, cell: u8) -> WorldPos {
        WorldPos {
            x_mm: self.origin.x_mm + i32::from(cell % 13) * 1000,
            z_mm: self.origin.z_mm + i32::from(cell / 13) * 1000,
            ..self.origin
        }
    }
    /// Validate every step, excluding side entry into the door.
    pub fn path(&self, id: CharId, x: i32, z: i32) -> Result<Vec<u8>, &'static str> {
        let (_, pos, _, _) = self
            .players
            .iter()
            .find(|p| p.0 == id)
            .ok_or("combat_unavailable")?;
        let start = Cell::new((pos % 13).into(), (pos / 13).into());
        let index = |v: i32, origin: i32| {
            i16::try_from((i64::from(v) - i64::from(origin) + 500).div_euclid(1000))
                .ok()
                .filter(|n| (0..13).contains(n))
                .ok_or("invalid_cell")
        };
        let mut end = Cell::new(index(x, self.origin.x_mm)?, index(z, self.origin.z_mm)?);
        let door = Cell::new(self.door.cell.into(), 0);
        let crossing = end == door;
        if crossing {
            if self.flags & 4 == 0 {
                return Err("door_locked");
            }
            end.y = 1;
        }
        let mut floor = self.floor;
        floor[0] &= !(1 << door.x);
        let arena = Arena::from_mask(self.origin, floor, &[]);
        let mut path = if start == end {
            vec![]
        } else {
            arena
                .path(start, &[], |p| p == end)
                .ok_or("invalid_cell")?
                .into_iter()
                .map(|p| u8::try_from(p.y * 13 + p.x).unwrap_or_default())
                .collect::<Vec<_>>()
        };
        if crossing {
            path.push(self.door.cell);
        }
        Ok(path)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn floor(bell: bool, room: u8) -> [u16; 13] {
    if !bell {
        return Layout::new(kernel::BoardId(3), room - 1).map_or([0; 13], |l| l.floor);
    }
    let mut rows = [0; 13];
    rows[..9].fill(511);
    match room {
        1 => rows[3] &= !0b0100_0100,
        2 => rows[4] &= !16,
        _ => rows[4] &= !0b0100_0100,
    }
    rows
}
#[cfg(not(target_arch = "wasm32"))]
fn space(bell: bool, room: u8) -> SpaceId {
    use SpaceId::{Bell, Crown, Gallery, Hall, Nave, Silt};
    (if bell {
        [Nave, Gallery, Crown]
    } else {
        [Silt, Hall, Bell]
    })[usize::from(room - 1)]
}
#[cfg(not(target_arch = "wasm32"))]
fn doorway(bell: bool, room: u8) -> u8 {
    match (bell, room) {
        (true, 1 | 2) => 4,
        (false, 2) => 5,
        _ => 6,
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn landing(bell: bool) -> [u8; 4] {
    if bell {
        [108, 107, 109, 95]
    } else {
        [149, 148, 150, 151]
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn near(a: u8, b: u8) -> bool {
    (a % 13).abs_diff(b % 13) <= 1 && (a / 13).abs_diff(b / 13) <= 1
}
#[cfg(not(target_arch = "wasm32"))]
impl Walk {
    fn effective(self, i: usize) -> u8 {
        self.progress.room + u8::from(self.progress.crossed & (1 << i) != 0)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl ActiveBattle {
    /// Free exploration never advances a combat clock.
    pub fn walking(&self) -> bool {
        self.walk.is_some()
    }
    /// Run components for the currently committed checkpoint.
    pub fn progress(&self) -> Option<(DungeonRoomProgress, Option<BossChest>)> {
        self.walk.map(|w| (w.progress, w.chest))
    }
    /// Viewer sees only the party on this side of the door.
    pub fn room_view(&self, id: CharId) -> Option<RoomView> {
        let walk = self.walk?;
        let i = self.hero_index(id)?;
        let room = walk.effective(i);
        let p = walk.progress;
        let bell = self.mob_id == BELFRY_DUNGEON;
        let cleared = p.cleared && room == p.room;
        let door = DoorTrigger {
            cell: doorway(bell, room),
            target: if room == 3 {
                self.arena.space
            } else {
                space(bell, room + 1)
            },
        };
        let mut mask = floor(bell, room);
        if !cleared {
            mask[0] &= !(1 << door.cell);
        }
        let mut pack = vec![];
        if !cleared {
            let cells = match (bell, room) {
                (true, 1) => [29, 31],
                (true, 2) => [42, 44],
                (true, _) => [43, 0],
                (false, 1) => [71, 0],
                (false, 2) => [83, 85],
                (false, _) => [84, 0],
            };
            let mut next;
            let source = if room == p.room {
                self
            } else {
                next = self.clone();
                next.layout_room(room);
                &next
            };
            pack.extend(
                source
                    .units
                    .iter()
                    .filter(|u| u.team == Team::Enemy)
                    .zip(cells)
                    .filter_map(|(u, cell)| Some((u.kind? as u8, cell, u.max_hp))),
            );
        }
        let players = self
            .units
            .iter()
            .enumerate()
            .filter_map(|(j, u)| {
                let owner = u.owner?;
                (walk.effective(j) == room).then_some((owner, walk.cells[j], u.hp, u.max_hp))
            })
            .collect();
        let opened = walk.chest.is_some_and(|c| c.opened & (1 << i) != 0);
        let origin = room_origin(bell, room);
        Some(RoomView {
            run: self.dungeon.run,
            revision: self.dungeon.revision,
            space: space(bell, room),
            origin,
            floor: mask,
            flags: room
                | u8::from(cleared) << 2
                | u8::from(room != p.room) << 3
                | u8::from(walk.chest.is_some()) << 4
                | u8::from(opened) << 5,
            crossed: p.crossed,
            door,
            chest: walk.chest.map(|c| c.cell),
            guide: walk.chest.map(|_| if bell { 20 } else { 21 }),
            players,
            pack,
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl ActiveBattle {
    fn layout_room(&mut self, room: u8) {
        if self.mob_id == BELFRY_DUNGEON {
            self.belfry_room(room);
        } else {
            self.open_room(room);
        }
    }
    /// Admission does not spend the first initiative roll.
    pub fn start_visit(&mut self) {
        self.layout_room(1);
        self.explore(false);
    }
    /// Close the grid after admission, victory or a wipe.
    pub fn explore(&mut self, cleared: bool) {
        let bell = self.mob_id == BELFRY_DUNGEON;
        let room = self.dungeon.room;
        let mut cells = landing(bell);
        let mask = floor(bell, room);
        for (i, u) in self.units.iter_mut().take(self.anchors.len()).enumerate() {
            if cleared {
                let shift = if bell { 2 } else { 0 };
                let x = u.pos.x - shift;
                let y = u.pos.y - shift;
                let nearest = (0u8..169)
                    .filter(|&v| {
                        v >= 26
                            && !cells[..i].contains(&v)
                            && mask[usize::from(v / 13)] & (1 << (v % 13)) != 0
                    })
                    .min_by_key(|&v| x.abs_diff((v % 13).into()) + y.abs_diff((v / 13).into()));
                cells[i] = nearest.unwrap_or(cells[i]);
                u.hp = if self.dungeon.tier == 0 {
                    u.max_hp
                } else {
                    u.hp.max(u.max_hp.div_ceil(2))
                };
            } else if self.entry_hp[i] != 0 {
                u.hp = self.entry_hp[i];
            }
            self.entry_hp[i] = u.hp;
        }
        self.events.clear();
        self.dungeon.warning = [0; 13];
        self.dungeon.power = 0;
        self.walk = Some(Walk {
            progress: DungeonRoomProgress {
                room,
                cleared,
                crossed: 0,
            },
            cells,
            chest: (cleared && room == 3).then_some(BossChest {
                cell: if bell { 30 } else { 31 },
                opened: 0,
            }),
        });
    }
    /// Require proximity and an unsplit party, then await separate placement consent.
    pub fn engage_pack(&mut self, id: CharId) -> Result<(), &'static str> {
        let v = self.room_view(id).ok_or("combat_unavailable")?;
        let i = self.hero_index(id).ok_or("combat_unavailable")?;
        let w = self.walk.ok_or("combat_unavailable")?;
        if v.crossed != 0 || !v.pack.iter().any(|p| near(w.cells[i], p.1)) {
            return Err("combat_too_far");
        }
        self.walk = None;
        self.dungeon.ready = 0;
        self.placement_ms = 30000;
        self.turn = 0;
        self.timeline.clear();
        self.active_unit = 0;
        Ok(())
    }
    /// Advance exactly one cardinal step. Returns true on a home exit.
    pub fn step_room(&mut self, id: CharId, cell: u8) -> Result<bool, &'static str> {
        let i = self.hero_index(id).ok_or("combat_unavailable")?;
        let v = self.room_view(id).ok_or("combat_unavailable")?;
        let mut w = self.walk.ok_or("combat_unavailable")?;
        let from = w.cells[i];
        if (from % 13).abs_diff(cell % 13) + (from / 13).abs_diff(cell / 13) != 1
            || cell >= 169
            || v.floor[usize::from(cell / 13)] & (1 << (cell % 13)) == 0
        {
            return Err("invalid_cell");
        }
        w.cells[i] = cell;
        if cell == v.door.cell {
            if from != cell + 13 || v.flags & 4 == 0 {
                return Err("door_locked");
            }
            if w.progress.room == 3 {
                self.leave_visit(id);
                return Ok(true);
            }
            w.cells[i] = landing(self.mob_id == BELFRY_DUNGEON)[i];
            w.progress.crossed |= 1 << i;
            if w.progress.crossed.count_ones() as usize == self.anchors.len() {
                w.progress.room += 1;
                w.progress.crossed = 0;
                w.progress.cleared = false;
                self.layout_room(w.progress.room);
                for (u, hp) in self
                    .units
                    .iter_mut()
                    .zip(self.entry_hp)
                    .take(self.anchors.len())
                {
                    u.hp = hp;
                }
            }
        }
        self.walk = Some(w);
        Ok(false)
    }
    /// Forget a settled seat without renumbering anyone else.
    pub fn leave_visit(&mut self, id: CharId) {
        if let Some(i) = self.hero_index(id) {
            self.units[i].owner = None;
            self.retreated = self.units.iter().all(|u| u.owner.is_none());
        }
    }
    /// Reapply persisted reveal bits after a restart.
    pub fn mark_open(&mut self, id: CharId) {
        if let Some(i) = self.hero_index(id)
            && let Some(chest) = self.walk.as_mut().and_then(|w| w.chest.as_mut())
        {
            chest.opened |= 1 << i;
        }
    }
    /// No grant is ever computed here.
    pub fn reveal(&mut self, id: CharId) -> Result<(), &'static str> {
        let i = self.hero_index(id).ok_or("combat_unavailable")?;
        let w = self.walk.ok_or("combat_unavailable")?;
        if !w.chest.is_some_and(|c| near(w.cells[i], c.cell)) {
            return Err("combat_too_far");
        }
        self.mark_open(id);
        Ok(())
    }
    /// Paid intermission. Reuse the combat debit bit but refund the AP.
    pub fn rest(&mut self, id: CharId, code: u8) -> Result<(), &'static str> {
        let i = self.hero_index(id).ok_or("combat_unavailable")?;
        if !self.walk.is_some_and(|w| {
            w.progress.cleared && w.effective(i) == w.progress.room && w.chest.is_none()
        }) {
            return Err("combat_unavailable");
        }
        let ap = self.units[i].ap;
        self.units[i].ap = 2;
        let result = self.drink(i, code);
        self.units[i].ap = ap;
        result?;
        self.entry_hp[i] = self.units[i].hp;
        Ok(())
    }
    /// Unanimous abandonment for the frozen roster.
    pub fn abandon_walk(&mut self, id: CharId) -> Result<(), &'static str> {
        if self.walk.is_none_or(|w| w.chest.is_some()) {
            return Err("combat_unavailable");
        }
        self.withdraw(self.hero_index(id).ok_or("combat_unavailable")?)?;
        if self.retreated {
            self.walk = None;
        }
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn room_origin(bell: bool, room: u8) -> WorldPos {
    if bell {
        WorldPos {
            x_mm: -22000 + 18000 * i32::from(room - 1),
            y_mm: 2000 * i32::from(room - 1),
            z_mm: -4000,
        }
    } else {
        WorldPos {
            x_mm: -6000,
            y_mm: 0,
            z_mm: -6000,
        }
    }
}
