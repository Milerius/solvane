//! A generation binds the hover roster, admission and combat stats.
use super::{ActiveBattle, BattleUnitSnapshot as Unit, Layout, MobKind, Team, distance, facing};
use serde::{Deserialize, Serialize};

/// Member order is stable, leader first. Zero level denotes an unused entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackMember {
    /// `MobKind` wire code.
    pub kind: u8,
    /// Combat level.
    pub level: u8,
    /// Named champion code or zero.
    pub archmonster: u8,
}

/// Fixed capacity to bound world snapshots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pack {
    /// Respawn serial.
    pub generation: u32,
    /// Active reservation or zero while roaming.
    pub reservation: u64,
    /// Invalidates Ready messages when membership changes.
    pub revision: u32,
    /// Admission policy 0 open, 1 friends, 2 invite, 3 closed.
    pub access: u8,
    /// Delayed public rounds enabled.
    pub watchable: bool,
    /// Combined level.
    pub level: u16,
    /// Occupied prefix, up to four.
    pub count: u8,
    /// Board for this encounter.
    pub board_id: kernel::BoardId,
    /// Roster, leader first.
    pub members: [PackMember; 4],
    /// Occupied seats.
    pub seats: u8,
    /// Remaining placement time in ticks.
    pub ticks_left: u16,
    /// Ten-minute idle bonuses.
    pub stars: u8,
}

impl MobKind {
    /// Append-only registry indexed by the wire code.
    pub const ALL: [Self; 17] = [
        Self::BellHound,
        Self::TideSentinel,
        Self::ThornWisp,
        Self::HollowEcho,
        Self::EchoWisp,
        Self::ThornSprout,
        Self::Briarback,
        Self::BellPup,
        Self::WildBellHound,
        Self::ChalkBeetle,
        Self::CloisterSentinel,
        Self::Latchback,
        Self::BellArchon,
        Self::BronzeSentinel,
        Self::TideLurker,
        Self::ThornStalker,
        Self::BelfryEcho,
    ];
}

impl Pack {
    pub(super) const fn single(kind: MobKind) -> Self {
        let mut members = [PackMember {
            kind: 0,
            level: 0,
            archmonster: 0,
        }; 4];
        members[0] = PackMember {
            kind: kind as u8,
            level: 1,
            archmonster: 0,
        };
        Self {
            generation: 0,
            reservation: 0,
            revision: 0,
            access: 0,
            watchable: false,
            board_id: kernel::BoardId(1),
            level: 1,
            count: 1,
            members,
            seats: 0,
            ticks_left: 0,
            stars: 0,
        }
    }

    pub(super) fn profile(id: u8, kind: MobKind, generation: u32) -> Self {
        use MobKind::{
            BellHound, BellPup, Briarback, ChalkBeetle, EchoWisp, ThornWisp, TideSentinel,
            WildBellHound,
        };
        let annex = super::mainland_mob(id).filter(|spec| spec.tier > 0);
        let exported = annex.map(|spec| spec.members());
        let roster: &[(MobKind, u8)] = match id {
            0 => &[(BellHound, 2), (BellHound, 1), (ChalkBeetle, 2)],
            1 => &[(BellHound, 2), (BellHound, 1)],
            2 => &[(TideSentinel, 3), (ThornWisp, 2), (WildBellHound, 3)],
            3 => &[(TideSentinel, 3), (TideSentinel, 3)],
            4 => &[(ThornWisp, 4), (Briarback, 3), (EchoWisp, 3), (BellPup, 2)],
            5 => &[(ThornWisp, 4), (TideSentinel, 3)],
            17 => &[(BellPup, 1)],
            18 => &[(EchoWisp, 2), (BellPup, 1)],
            _ => match (&exported, annex) {
                (Some(members), Some(spec)) => &members[..=usize::from(spec.tier.min(3))],
                _ => &[(kind, 1)],
            },
        };
        let mut p = Self {
            generation,
            ..Self::default()
        };
        p.board_id = kernel::BoardId(match id {
            _ if let Some(spec) = super::mainland_mob(id) => 4 + spec.region as u8,
            14 | 15 => 3,
            16 => 7,
            18 => 2,
            _ => 1,
        });
        for (i, &(species, level)) in roster.iter().enumerate() {
            // Every twentieth roaming generation, staggered across patrols.
            let archmonster = if i == 0
                && generation > 0
                && generation
                    .wrapping_add(u32::from(id) * 3)
                    .is_multiple_of(20)
            {
                match id {
                    0 | 1 => 4,
                    2 | 3 => 5,
                    4 | 5 => 2,
                    7 | 18 => 3,
                    10 | 17 => 1,
                    _ => 0,
                }
            } else {
                0
            };
            p.members[i] = PackMember {
                kind: species as u8,
                level,
                archmonster,
            };
            p.count += 1;
            p.level += u16::from(level);
        }
        p
    }
}

impl ActiveBattle {
    pub(super) fn deploy_pack(&mut self, pack: Pack, layout: Layout) {
        self.pack = pack;
        self.units.truncate(self.anchors.len());
        for (i, m) in pack
            .members
            .into_iter()
            .take(usize::from(pack.count))
            .enumerate()
        {
            let kind = MobKind::ALL[usize::from(m.kind)];
            let id = u8::try_from(self.units.len()).unwrap_or_default();
            let mut u = Unit::monster(id, layout.red[i], layout.blue[0], kind, i == 0);
            u.actor_id = 4 + u8::try_from(i).unwrap_or_default();
            u.leader = i == 0;
            u.level = u16::from(m.level);
            u.archmonster = m.archmonster;
            u.max_hp = kind.stats(u.leader).0 * (100 + 5 * u32::from(m.level - 1)) / 100;
            u.hp = u.max_hp;
            u.initiative = kind.initiative(u.level);
            self.units.push(u);
        }
        self.face_teams();
    }

    pub(super) fn face_teams(&mut self) {
        for i in 0..self.units.len() {
            let u = self.units[i];
            if let Some(target) = self
                .units
                .iter()
                .filter(|v| v.team != u.team && v.hp > 0)
                .min_by_key(|v| (distance(u.pos, v.pos), v.actor_id))
            {
                self.units[i].facing = facing(u.pos, target.pos);
            }
        }
    }

    pub(super) fn order(&self) -> Vec<u8> {
        let side = |team| {
            let mut actors = self
                .units
                .iter()
                .filter(|u| u.team == team)
                .collect::<Vec<_>>();
            actors.sort_unstable_by_key(|u| (std::cmp::Reverse(u.initiative), u.actor_id));
            actors
        };
        let mut blue = side(Team::Ally);
        let mut red = side(Team::Enemy);
        let total = |v: &Vec<&Unit>| v.iter().map(|u| usize::from(u.initiative)).sum::<usize>();
        if total(&blue) * red.len() < total(&red) * blue.len() {
            std::mem::swap(&mut blue, &mut red);
        }
        (0..blue.len().max(red.len()))
            .flat_map(|i| [blue.get(i), red.get(i)])
            .flatten()
            .map(|u| u.id)
            .collect()
    }

    /// Frozen initiative order as indices into the snapshot.
    pub fn timeline(&self) -> Vec<u8> {
        if self.timeline.is_empty() {
            self.order()
        } else {
            self.timeline.clone()
        }
    }

    /// Original generation and level data.
    pub fn pack(&self) -> Pack {
        self.pack
    }
    /// Remaining placement budget.
    pub fn placement_ms(&self) -> u16 {
        self.placement_ms
    }
    /// Board identifier and clockwise rotation.
    pub fn board(&self) -> (kernel::BoardId, u8) {
        (self.arena.board_id, self.arena.rotation)
    }
    /// Opposing deployment pads.
    pub fn red_slots(&self) -> [super::Cell; 6] {
        self.red_slots
    }
}

impl MobKind {
    pub(super) fn initiative(self, level: u16) -> u16 {
        use super::AiArchetype::{Controller, Protector, Pursuer, Skirmisher};
        40 + 2 * level
            + match self.archetype() {
                Pursuer => 6,
                Skirmisher => 10,
                Protector => 0,
                Controller => 4,
            }
    }
}
