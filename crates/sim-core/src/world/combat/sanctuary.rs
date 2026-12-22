//! Private starter encounters. The Crypt reuses the clear tactical floor as an
//! instanced board. The free-world actor remains at the courtyard entrance.

use super::{
    ActiveBattle, Arena, BattleLoot, BattleStatus, BattleUnitSnapshot, HOLLOW_ECHO, MobKind,
    MobSnapshot, RegionId, Team, WorldPeerState,
};
use crate::{FreeWorldMap as Map, dawnbreak_map as isle, zone_registry::starting_zone};

/// Challenge this patrol at the Crypt gate for all three rooms.
pub use kernel::dungeon::SILENT_CRYPT;
/// Short practice against a weakened Latchback after the charm lesson.
pub const CRYPT_REHEARSAL: u8 = 15;

const SHUTTLE_MS: u16 = 6000;

pub(super) fn patrol(id: u8, elapsed: u16) -> Option<MobSnapshot> {
    let index = usize::from(id.checked_sub(HOLLOW_ECHO.id)?);
    let anchor = *isle::MONSTER_PATROL_ANCHORS.get(index)?;
    let mut mob = MobSnapshot {
        id,
        kind: isle::SPECIES[index] as u8,
        pack: super::Pack::profile(id, isle::SPECIES[index], 0),
        pos: anchor.pos,
        ..HOLLOW_ECHO
    };
    if id != HOLLOW_ECHO.id && id != SILENT_CRYPT {
        let space = starting_zone(true).space;
        let p = &mut mob.pos;
        let (x, z) = (p.x_mm, p.z_mm);
        let direction = if Map::can_slide(space, (x, z), (x + 500, z)) {
            1
        } else {
            -1
        };
        // Half a meter out, a stop, half a meter back and another stop.
        let phase = elapsed % (2 * SHUTTLE_MS);
        let walk = i32::from((phase % SHUTTLE_MS).min(1000)) / 2;
        let out = phase < SHUTTLE_MS;
        p.x_mm += direction * if out { walk } else { 500 - walk };
        p.y_mm = Map::sample_height_mm(space, p.x_mm, p.z_mm);
        mob.yaw_mrad = if out == (direction > 0) { 1571 } else { -1571 };
    }
    Some(mob)
}

/// The gate and the adjacent boss marker both lead to the courtyard encounter.
pub(super) fn at_crypt(point: kernel::WorldPos) -> bool {
    isle::FIXTURES[1].contains(point) || isle::MONSTER_PATROL_ANCHORS[8].contains(point)
}

/// One-time island awards. The Ring pays exclusively through the Chronicle.
pub fn sanctuary_loot(mob: u8) -> Option<BattleLoot> {
    let (xp_gained, kamas_gained) = match mob {
        17 => (15, 0),
        18 => (25, 0),
        6 | CRYPT_REHEARSAL => (0, 0),
        7 | 8 => (45, 8),
        9 | 11 | 12 => (65, 12),
        10 => (35, 5),
        13 => (85, 15),
        SILENT_CRYPT => (125, 40),
        _ => return None,
    };
    Some(BattleLoot {
        xp_gained,
        kamas_gained,
        region_seal: RegionId::Valdoria,
    })
}

/// Return the one-based room for an active or terminal Crypt frame.
pub fn crypt_room(mob: u8, units: &[BattleUnitSnapshot]) -> Option<u8> {
    if !matches!(mob, SILENT_CRYPT | CRYPT_REHEARSAL) {
        return None;
    }
    match units.iter().find_map(|u| u.kind)? {
        MobKind::EchoWisp => Some(1),
        MobKind::CloisterSentinel => Some(2),
        MobKind::Latchback => Some(3),
        _ => None,
    }
}

/// Hazard tiles for the current turn, indexed like the walkable mask.
pub fn crypt_stripes(room: u8, turn: u16) -> [u16; 13] {
    let mut rows = [0; 13];
    for p in super::arena::cells() {
        if match room {
            1 => matches!(p.x, 4 | 8),
            3 if turn % 2 == 1 => p.x == 4,
            3 => p.y == 6,
            _ => false,
        } {
            let q = super::templates::rotate(p, room.saturating_sub(1));
            rows[usize::try_from(q.y).unwrap_or_default()] |= 1 << q.x;
        }
    }
    rows
}

impl ActiveBattle {
    pub(super) fn sanctuary(
        player: &WorldPeerState,
        mob: u8,
        level: u16,
        elapsed: u16,
    ) -> Result<Self, &'static str> {
        if matches!(mob, SILENT_CRYPT | CRYPT_REHEARSAL) {
            if !at_crypt(player.pos) {
                return Err("combat_too_far");
            }
            let minimum = if mob == SILENT_CRYPT { 4 } else { 2 };
            if level < minimum {
                return Err("combat_unavailable");
            }
            let mut battle = Self::ring(player, level)?;
            battle.mob_id = mob;
            battle.open_room(if mob == SILENT_CRYPT { 1 } else { 3 });
            return Ok(battle);
        }
        let pose = patrol(mob, elapsed).ok_or("combat_unavailable")?;
        if !pose.in_reach(player.pos) {
            return Err("combat_too_far");
        }
        Self::from_pack(player, level, mob, pose.pos, pose.pack)
    }

    pub(super) fn reset_room(
        &mut self,
        room: u8,
        origin: kernel::WorldPos,
        layout: super::Layout,
        wave: &[MobKind],
    ) {
        self.dungeon.room = room;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.dungeon.attempt = 1;
        }
        self.arena = Arena::instance(origin, self.arena.space, layout);
        self.placement_slots = layout.blue;
        self.red_slots = layout.red;
        self.units.truncate(self.anchors.len());
        for (u, p) in self.units.iter_mut().zip(layout.blue) {
            u.pos = p;
            u.hp = u.max_hp;
            u.book = super::Book {
                slots: u.book.slots,
                gear: u.book.gear,
                resist: u.book.resist,
                ..Default::default()
            };
            u.shield = 0;
            u.lp = u.max_lp;
            u.status = super::UnitStatus::default();
            super::turns::refill(u, |_| {});
        }
        let n = u8::try_from(wave.len()).unwrap_or_default();
        let mut pack = super::Pack {
            board_id: layout.board_id,
            revision: self.pack.revision.wrapping_add(1),
            count: n,
            level: n.into(),
            ..Default::default()
        };
        for (m, &k) in pack.members.iter_mut().zip(wave) {
            m.kind = k as u8;
            m.level = 1;
        }
        self.deploy_pack(pack, layout);
        if self.mob_id == CRYPT_REHEARSAL {
            let u = &mut self.units[1];
            u.max_hp = 80;
            u.hp = 80;
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.scale_enemies();
        self.placement_ms = 30000;
        self.turn = 0;
        self.active_unit = 0;
        self.timeline.clear();
        self.dungeon.ready = 0;
        self.events.clear();
    }

    pub(super) fn open_room(&mut self, room: u8) {
        let Some(layout) = super::Layout::new(kernel::BoardId(3), room - 1) else {
            return;
        };
        let wave: &[_] = match room {
            1 => &[MobKind::EchoWisp],
            2 => &[MobKind::CloisterSentinel, MobKind::ChalkBeetle],
            _ => &[MobKind::Latchback],
        };
        let mut origin = isle::RING_ORIGIN;
        origin.x_mm -= 2000;
        origin.z_mm -= 2000;
        self.reset_room(room, origin, layout, wave);
    }

    pub(super) fn advance_crypt(&mut self) {
        if self.mob_id == SILENT_CRYPT
            && !self.dungeon.managed
            && !self.has_living(Team::Enemy)
            && matches!(self.status(), BattleStatus::Victory(_))
            && let Some(room @ 1..=2) = crypt_room(self.mob_id, &self.units)
        {
            self.open_room(room + 1);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn resolve_stripes(&mut self) {
        let Some(room) = crypt_room(self.mob_id, &self.units) else {
            return;
        };
        let rows = crypt_stripes(room, self.turn);
        let mut safe = true;
        for i in 0..self.anchors.len() {
            let u = self.units[i];
            if u.hp > 0 && rows[usize::try_from(u.pos.y).unwrap_or_default()] & (1 << u.pos.x) != 0
            {
                safe = false;
                self.damage(
                    i,
                    u32::from(self.hostile_power(if room == 1 { 10 } else { 24 })),
                    1000,
                    None,
                );
            }
        }
        if safe && room == 3 {
            self.damage(self.anchors.len(), 12, 1000, None);
        }
    }
}
