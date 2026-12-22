//! Private visits use signed world cells. The server validates every edge
//! independently of client steering and the transient 13 by 13 pick window.
#[cfg(not(target_arch = "wasm32"))]
use super::{ActiveBattle, BELFRY_DUNGEON, Team};
use super::{Cell, CharId, WorldPos, spine};
use bevy_ecs::prelude::Component;
use kernel::SpaceId;
use serde::{Deserialize, Serialize};

#[cfg(not(target_arch = "wasm32"))]
mod legacy;
#[cfg(not(target_arch = "wasm32"))]
pub use legacy::DescentCheckpoint;
#[cfg(not(target_arch = "wasm32"))]
pub(super) use legacy::SavedCells;
#[cfg(not(target_arch = "wasm32"))]
mod routes;

/// Stable admission bits survive initiative sorting.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Component)]
pub struct DungeonRoomProgress {
    /// One-based encounter frontier.
    pub room: u8,
    /// All enemies down.
    pub cleared: bool,
    /// Seats on the far landing.
    pub crossed: u8,
}

/// Far edge of an unlocked passage, or the physical exit.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Component)]
pub struct DoorTrigger {
    /// Centre of the destination landing in world metres.
    pub cell: Cell,
    /// Next private floor or the home map.
    pub target: SpaceId,
}

/// Presentation only. Settlement has already paid the receipt.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Component)]
pub struct BossChest {
    /// Floor socket.
    pub cell: Cell,
    /// Revealed seats.
    pub opened: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Walk {
    progress: DungeonRoomProgress,
    cells: [Cell; 4],
    chest: Option<BossChest>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Walk {
    pub(super) fn cells(self) -> [Cell; 4] {
        self.cells
    }

    pub(super) fn restore_cells(&mut self, cells: [Cell; 4]) {
        self.cells = cells;
    }

    fn unlocked(self) -> u8 {
        self.progress.room - 1 + u8::from(self.progress.cleared)
    }

    fn effective(self, seat: usize) -> u8 {
        spine::room(self.cells[seat])
    }

    pub(super) fn valid(self, room: u8, allies: usize, bell: bool) -> bool {
        let valid_bits = (1_u8 << allies) - 1;
        (1..=3).contains(&room)
            && self.progress.room == room
            && self.progress.crossed & !valid_bits == 0
            && self.progress.crossed != valid_bits
            && self.cells[..allies].iter().enumerate().all(|(i, &cell)| {
                cell != spine::EXIT
                    && spine::walkable(cell, bell, self.unlocked())
                    && (self.effective(i) > room) == (self.progress.crossed & (1 << i) != 0)
            })
            && self.chest.is_some() == (self.unlocked() == 3)
            && self
                .chest
                .is_none_or(|chest| chest.cell == spine::CHEST && chest.opened & !valid_bits == 0)
    }
}

/// World positions stay fixed when the viewer's pick window moves.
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
    /// Number of consecutive defeated packs, including the exit unlock.
    pub unlocked: u8,
    /// Zero-based Resonance tier bound at admission.
    pub tier: u8,
    /// Physical space.
    pub space: SpaceId,
    /// Northwest tile centre at the viewer's pick plane.
    pub origin: WorldPos,
    /// View-local 13 by 13 selection mask. Never used for server collision.
    pub floor: [u16; 13],
    /// Local doorway.
    pub door: DoorTrigger,
    /// Unlocked chest cell.
    pub chest: Option<Cell>,
    /// Guide cell.
    pub guide: Option<Cell>,
    /// Visible players by character, world cell, HP and maximum.
    pub players: Vec<(CharId, Cell, u32, u32)>,
    /// Current and adjacent north patrols by species, world cell and scaled health.
    /// The latter can be seen through the grille but never engaged from here.
    pub pack: Vec<(u8, Cell, u32)>,
}

impl RoomView {
    /// Convert a pick-window index to the centre of its physical tread.
    pub fn point(&self, cell: u8) -> WorldPos {
        let z_mm = self.origin.z_mm + i32::from(cell / 13) * 1000;
        WorldPos {
            x_mm: self.origin.x_mm + i32::from(cell % 13) * 1000,
            y_mm: spine::height_mm(i16::try_from(z_mm / 1000).unwrap_or_default()),
            z_mm,
        }
    }

    /// Recompute geometry and pick window before publishing a private frame.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn valid_floor(&self) -> bool {
        let room = self.flags & 3;
        let bell = self.belfry();
        let cleared = self.unlocked;
        let open = |p| spine::walkable(p, bell, cleared);
        self.run != 0
            && self.revision != 0
            && cleared <= 3
            && room != 0
            && self.flags < 64
            && (self.flags & 8 == 0 || room == cleared + 1)
            && (self.flags & 16 != 0) == (cleared == 3)
            && (self.flags & 32 == 0 || cleared == 3)
            && self.crossed < 15
            && self.tier <= 3
            && room <= cleared + 1
            && self.space == space(bell, room)
            && self.door == door(bell, room)
            && (self.flags & 4 != 0) == (room <= cleared)
            && (1..=4).contains(&self.players.len())
            && self.players.iter().enumerate().all(|(i, p)| {
                open(p.1)
                    && p.1 != spine::EXIT
                    && spine::room(p.1) == room
                    && p.2 <= p.3
                    && p.3 > 0
                    && self.players[..i].iter().all(|q| q.0 != p.0)
            })
            && self
                .players
                .iter()
                .any(|p| routes::window(p.1, bell, cleared) == (self.origin, self.floor))
            && self.pack.len() <= 4
            && self.pack.iter().all(|p| {
                let stage = spine::room(p.1);
                (room..=room + 1).contains(&stage)
                    && stage > cleared
                    && spine::walkable(p.1, bell, 3)
                    && p.1 != spine::EXIT
            })
            && self.chest == (cleared == 3).then_some(spine::CHEST)
            && self.guide == (cleared == 3).then_some(Cell::new(1, -47))
    }

    /// The two themes have different cover, but share the same steps.
    pub fn belfry(&self) -> bool {
        matches!(
            self.space,
            SpaceId::Nave | SpaceId::Gallery | SpaceId::Crown
        )
    }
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
fn door(bell: bool, stage: u8) -> DoorTrigger {
    DoorTrigger {
        cell: spine::landing(stage),
        target: if stage == 3 {
            crate::zone_registry::starting_zone(!bell).space
        } else {
            space(bell, stage + 1)
        },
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

    fn staged_pack(&self, room: u8) -> Vec<(u8, Cell, u32)> {
        let mut next;
        let source = if room == self.dungeon.room {
            self
        } else {
            next = self.clone();
            next.layout_room(room);
            &next
        };
        let row = spine::center(room);
        let cells = if room == 3 {
            [Cell::new(1, row - 6), Cell::new(-1, row - 6)]
        } else {
            [Cell::new(0, row - 2), Cell::new(2, row - 3)]
        };
        source
            .units
            .iter()
            .filter(|u| u.team == Team::Enemy)
            .zip(cells)
            .filter_map(|(u, cell)| Some((u.kind? as u8, cell, u.max_hp)))
            .collect()
    }

    /// Only members sharing this chamber enter the player's interest set.
    pub fn room_view(&self, id: CharId) -> Option<RoomView> {
        let walk = self.walk?;
        let i = self.hero_index(id)?;
        let room = walk.effective(i);
        let p = walk.progress;
        let bell = self.mob_id == BELFRY_DUNGEON;
        let unlocked = walk.unlocked();
        let cleared = room <= unlocked;
        let door = door(bell, room);
        let players = self
            .units
            .iter()
            .enumerate()
            .filter_map(|(j, u)| {
                let owner = u.owner?;
                (walk.effective(j) == room).then_some((owner, walk.cells[j], u.hp, u.max_hp))
            })
            .collect::<Vec<_>>();
        let opened = walk.chest.is_some_and(|c| c.opened & (1 << i) != 0);
        let (origin, floor) = routes::window(walk.cells[i], bell, unlocked);
        let waiting = !cleared && (room != p.room || players.len() < self.anchors.len());
        Some(RoomView {
            run: self.dungeon.run,
            revision: self.dungeon.revision,
            space: space(bell, room),
            origin,
            floor,
            flags: room
                | u8::from(cleared) << 2
                | u8::from(waiting) << 3
                | u8::from(walk.chest.is_some()) << 4
                | u8::from(opened) << 5,
            crossed: p.crossed,
            unlocked,
            tier: self.dungeon.tier,
            door,
            chest: walk.chest.map(|c| c.cell),
            guide: walk.chest.map(|_| Cell::new(1, -47)),
            players,
            pack: (room..=(room + 1).min(3))
                .filter(|&stage| stage > unlocked)
                .flat_map(|stage| self.staged_pack(stage))
                .collect(),
        })
    }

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

    /// At victory each hero stays on their last real combat tile.
    pub fn explore(&mut self, cleared: bool) {
        let room = self.dungeon.room;
        let z = if room == 1 {
            6
        } else {
            spine::landing(room - 1).y
        };
        let mut cells = [
            Cell::new(0, z),
            Cell::new(-1, z),
            Cell::new(1, z),
            Cell::new(0, z - 1),
        ];
        for (i, u) in self.units.iter_mut().take(self.anchors.len()).enumerate() {
            if cleared {
                cells[i] = spine::tile(room, u.pos);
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
                cell: spine::CHEST,
                opened: 0,
            }),
        });
    }

    /// Require proximity and an unsplit party, then await separate placement consent.
    pub fn engage_pack(&mut self, id: CharId) -> Result<(), &'static str> {
        let v = self.room_view(id).ok_or("combat_unavailable")?;
        let i = self.hero_index(id).ok_or("combat_unavailable")?;
        let w = self.walk.ok_or("combat_unavailable")?;
        if v.flags & 0b1100 != 0
            || !v
                .pack
                .iter()
                .any(|p| spine::room(p.1) == w.progress.room && spine::near(w.cells[i], p.1))
        {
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
    pub fn step_room(&mut self, id: CharId, cell: Cell) -> Result<bool, &'static str> {
        let i = self.hero_index(id).ok_or("combat_unavailable")?;
        let mut w = self.walk.ok_or("combat_unavailable")?;
        let from = w.cells[i];
        if !spine::permits(cell, w.unlocked()) || (cell == spine::EXIT && from != Cell::new(0, -47))
        {
            return Err("door_locked");
        }
        if super::distance(from, cell) != 1
            || !spine::walkable(cell, self.mob_id == BELFRY_DUNGEON, w.unlocked())
        {
            return Err("invalid_cell");
        }
        if cell == spine::EXIT {
            self.leave_visit(id);
            return Ok(true);
        }
        w.cells[i] = cell;
        if w.effective(i) > w.progress.room {
            w.progress.crossed |= 1 << i;
        } else {
            w.progress.crossed &= !(1 << i);
        }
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
        if !w.chest.is_some_and(|c| spine::near(w.cells[i], c.cell)) {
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
