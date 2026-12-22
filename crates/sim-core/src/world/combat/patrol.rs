//! One encounter per roaming group. Only the authoritative room advances the patrol clock.

use super::{ActiveBattle, BattlePhase, BattleStatus, MobKind, encounters::EncounterIndex};
use crate::{
    FreeWorldMap as Map, WorldEvent,
    world::{Actor, change_class},
    zone_registry::{Encounters, zone_descriptor},
};
use MobKind::{BellHound, Briarback, ThornWisp, TideSentinel};
use bevy_ecs::prelude::Resource;
use kernel::MatchId;
use kernel::{CharId, RegionId, SpaceId, SpaceId::Exterior, WorldPos};
use serde::{Deserialize, Serialize};

/// A named group follows a square from its north-west corner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MobSpec {
    /// Index in the continent catalog.
    pub id: u8,
    /// Localization key for the encounter.
    pub key: &'static str,
    /// Vault seal granted on victory.
    pub region: RegionId,
    /// Legacy leader pair. Use `roster()` for the complete current pack.
    pub enemies: [MobKind; 2],
    /// North-west corner in millimeters.
    pub start: (i32, i32),
}

impl MobSpec {
    /// Initial composition used by the encyclopedia and the public marker.
    pub fn roster(self) -> super::Pack {
        super::Pack::profile(self.id, self.enemies[0], 0)
    }
    /// Guaranteed regional rewards before progression rollover.
    pub fn loot(self) -> super::BattleLoot {
        let extra = 10 * u32::from(self.region as u8);
        super::BattleLoot {
            xp_gained: 45 + extra,
            kamas_gained: 25 + u64::from(extra),
            region_seal: self.region,
        }
    }
}

const fn group(id: u8, key: &'static str, enemies: [MobKind; 2], start: (i32, i32)) -> MobSpec {
    MobSpec {
        id,
        key,
        enemies,
        start,
        region: RegionId::from_u8(id / 2),
    }
}

/// Two patrols per region, in wire order.
#[rustfmt::skip]
pub const ROAMING_MOBS: [MobSpec; 6] = [
    group(0, "mob_plaza_patrol", [BellHound, BellHound], (2750, 250)),
    group(1, "mob_waterfall_prowler", [BellHound, BellHound], (-2750, -3250)),
    group(2, "mob_abbey_watch", [TideSentinel, ThornWisp], (28750, 1250)),
    group(3, "mob_quay_wardens", [TideSentinel, TideSentinel], (19750, -3250)),
    group(4, "mob_glade_spirits", [ThornWisp, Briarback], (-2750, -19750)),
    group(5, "mob_monolith_guard", [ThornWisp, TideSentinel], (-6750, -19750)),
];

/// Single representative on the continent.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MobSnapshot {
    /// Frozen roster and combined level.
    pub pack: super::Pack,
    /// Stable group index.
    pub id: u8,
    /// Leader's monster catalog code.
    pub kind: u8,
    /// Grounded exterior position.
    pub pos: WorldPos,
    /// Milliradians from south towards east.
    pub yaw_mrad: i16,
    /// False during the respawn delay.
    pub alive: bool,
    /// True while another challenge is blocked by a fight.
    pub in_combat: bool,
    /// Placement is open, a seat is free and the host is connected.
    pub joinable: bool,
}

/// Personal practice patrol at the exported Ring center.
pub const HOLLOW_ECHO: MobSnapshot = MobSnapshot {
    pack: super::Pack::single(MobKind::HollowEcho),
    id: 6,
    kind: MobKind::HollowEcho as u8,
    pos: crate::dawnbreak_map::MONSTER_PATROL_ANCHORS[0].pos,
    yaw_mrad: -1571,
    alive: true,
    in_combat: false,
    joinable: false,
};

/// Maximum mainland challenge distance, including elevation.
pub const CHALLENGE_MM: u32 = 3500;
impl MobSnapshot {
    /// Spherical reach shared by the challenge prompt and the room.
    pub fn in_reach(self, point: WorldPos) -> bool {
        if self.id == super::SILENT_CRYPT {
            return super::sanctuary::at_crypt(point);
        }
        let dx = point.x_mm.abs_diff(self.pos.x_mm);
        let dy = point.y_mm.abs_diff(self.pos.y_mm);
        let dz = point.z_mm.abs_diff(self.pos.z_mm);
        let reach = if self.id == HOLLOW_ECHO.id {
            2500
        } else {
            CHALLENGE_MM
        };
        dx.max(dy).max(dz) <= reach && dx * dx + dy * dy + dz * dz <= reach * reach
    }
}

const RESPAWN_MS: u16 = 25_000;

/// One side of the square: a short walk, then a long stop at the corner.
const LEG_MS: u16 = 6000;
pub(super) const CIRCUIT_MS: u16 = 4 * LEG_MS;

#[derive(Default, Debug)]
pub(super) struct Patrol {
    pub(super) phase_ms: u16,
    respawn_ms: u16,
    pub(super) generation: u32,
    pub(super) idle_ms: u32,
    reservation: Option<MatchId>,
}

impl Patrol {
    fn advance(&mut self, elapsed: u16) {
        if self.reservation.is_none() {
            let walking = elapsed.saturating_sub(self.respawn_ms);
            self.respawn_ms = self.respawn_ms.saturating_sub(elapsed);
            self.phase_ms = (self.phase_ms + walking % CIRCUIT_MS) % CIRCUIT_MS;
            self.idle_ms = self.idle_ms.saturating_add(u32::from(walking));
        }
    }

    pub(super) fn snapshot(&self, spec: MobSpec, active: Option<&ActiveBattle>) -> MobSnapshot {
        let stroll = super::ecology::stroll_ms(spec.enemies[0]);
        let t = i32::from((self.phase_ms % LEG_MS).min(stroll)) * 1000 / i32::from(stroll);
        let (x, z, yaw_mrad) = match self.phase_ms / LEG_MS {
            0 => (t, 0, 1571),
            1 => (1000, t, 0),
            2 => (1000 - t, 1000, -1571),
            _ => (0, 1000 - t, 3142),
        };
        let (x_mm, z_mm) = (spec.start.0 + x, spec.start.1 + z);
        let y_mm = Map::sample_height_mm(Exterior, x_mm, z_mm);
        self.decorate(
            MobSnapshot {
                pack: super::Pack::profile(spec.id, spec.enemies[0], self.generation),
                id: spec.id,
                kind: spec.enemies[0] as u8,
                pos: WorldPos { x_mm, y_mm, z_mm },
                yaw_mrad,
                alive: self.respawn_ms == 0,
                in_combat: active.is_some(),
                joinable: false,
            },
            active,
        )
    }

    fn decorate(&self, mut pose: MobSnapshot, active: Option<&ActiveBattle>) -> MobSnapshot {
        pose.alive = self.respawn_ms == 0;
        pose.in_combat = active.is_some();
        if pose.id < 6 {
            pose.pack.stars = u8::try_from((self.idle_ms / 600_000).min(3)).unwrap_or_default();
        }
        if let Some(b) = active {
            pose.pack = b.pack;
            pose.pack.reservation = b.battle_id.0;
            pose.pack.seats = u8::try_from(b.anchors.len()).unwrap_or_default();
            pose.pack.ticks_left = b.placement_ms.div_ceil(100);
            pose.joinable = b.phase() == BattlePhase::Placement
                && b.pack.access != 3
                && pose.pack.seats < 4
                && b.placement_ms > 0;
        }
        pose
    }
    pub(super) fn island(&self, id: u8, active: Option<&ActiveBattle>) -> Option<MobSnapshot> {
        let anchor = match id {
            17 => 10,
            18 => 7,
            _ => id,
        };
        let mut pose = super::sanctuary::patrol(anchor, self.phase_ms)?;
        pose.id = id;
        pose.pack = super::Pack::profile(id, MobKind::ALL[usize::from(pose.kind)], self.generation);
        if matches!(id, 17 | 18) {
            // Distinct marker, on the opposite side of the story anchor. The whole
            // walk decides the side. A choice per step made the pack jump across.
            let space = crate::zone_registry::starting_zone(true).space;
            let ends = [0, 1000].map(|ms| super::sanctuary::patrol(anchor, ms).map(|m| m.pos));
            let side = [(0, 1500), (0, -1500), (-1500, 0), (1500, 0)]
                .into_iter()
                .find(|&(dx, dz)| {
                    ends.into_iter()
                        .flatten()
                        .all(|p| Map::surface_at_mm(space, p.x_mm + dx, p.z_mm + dz).is_walkable())
                });
            if let Some((dx, dz)) = side {
                let p = &mut pose.pos;
                p.x_mm += dx;
                p.z_mm += dz;
                p.y_mm = Map::sample_height_mm(space, p.x_mm, p.z_mm);
            }
        }
        Some(self.decorate(pose, active))
    }
}

pub(super) fn public(id: u8) -> bool {
    matches!(id,0..=5|7..=13|17|18)
}

/// Patrol clocks and read indexes. The combat schedule owns encounter entities.
/// A shared immutable view preserves the synchronous battle lookup API.
#[derive(Default, Resource, Debug)]
pub struct CombatRoom {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) rules: super::BattleRules,
    pub(super) patrols: [Patrol; 19],
    pub(super) encounters: EncounterIndex,
    pub(super) sanctuary_ms: u16,
    independent: bool,
    pub(super) next_id: u64,
    pending: Vec<WorldEvent>,
}

impl ActiveBattle {
    pub(super) fn ended(&self) -> WorldEvent {
        WorldEvent::BattleEnded {
            battle_id: self.battle_id,
            space: self.arena.space,
            victory: matches!(self.status(), BattleStatus::Victory(_)),
        }
    }
}

impl CombatRoom {
    /// Enable v12 per-player readiness and expiry. Legacy hosts use party-wide leases.
    pub fn independent_seats(&mut self) {
        self.independent = true;
    }
    pub(in crate::world) fn events(&mut self) -> impl Iterator<Item = WorldEvent> + '_ {
        self.pending.drain(..)
    }

    pub(super) fn reserve(&mut self, battle: &mut ActiveBattle) -> Result<(), &'static str> {
        self.next_id = self.next_id.checked_add(1).ok_or("combat_unavailable")?;
        battle.independent = self.independent;
        battle.battle_id = kernel::MatchId(self.next_id);
        Ok(())
    }

    pub(in crate::world) fn advance(&mut self, dt_ms: u16) {
        self.sanctuary_ms = (self.sanctuary_ms + dt_ms % CIRCUIT_MS) % CIRCUIT_MS;
        for patrol in &mut self.patrols {
            patrol.advance(dt_ms);
        }
    }

    /// All six public poses, including flags for dormant groups.
    pub fn mobs(&self) -> Vec<MobSnapshot> {
        self.public_mobs().collect()
    }

    fn public_mobs(&self) -> impl Iterator<Item = MobSnapshot> {
        ROAMING_MOBS
            .iter()
            .zip(&self.patrols)
            .map(|(&s, p)| p.snapshot(s, self.reservation(s.id)))
    }

    /// Only show encounters in the viewer's space. The Ring has no shared queue.
    pub fn mobs_for(&self, id: CharId, space: SpaceId) -> Vec<MobSnapshot> {
        let mut out = Vec::new();
        self.mobs_into(id, space, &mut out);
        out
    }

    /// Refresh the viewer's patrol poses in a retained output buffer.
    pub fn mobs_into(&self, id: CharId, space: SpaceId, out: &mut Vec<MobSnapshot>) {
        out.clear();
        match zone_descriptor(space).encounters {
            Encounters::Patrols => out.extend(self.public_mobs()),
            Encounters::Sanctuary => {
                let active = self.battle(id).map(ActiveBattle::mob_id);
                out.extend(
                    (HOLLOW_ECHO.id..=super::SILENT_CRYPT)
                        .chain([17, 18])
                        .filter_map(|mob| {
                            if public(mob) {
                                return self.patrols[usize::from(mob)]
                                    .island(mob, self.reservation(mob));
                            }
                            let mut pose = super::sanctuary::patrol(mob, self.sanctuary_ms)?;
                            pose.in_combat = active == Some(mob)
                                || (mob == super::SILENT_CRYPT
                                    && active == Some(super::CRYPT_REHEARSAL));
                            Some(pose)
                        }),
                );
            }
            Encounters::None => {}
        }
    }

    /// One authoritative encounter shared by all participants.
    pub fn battle(&self, id: CharId) -> Option<&ActiveBattle> {
        self.encounters.battle(id)
    }

    /// Stable match order for server checkpoints.
    pub fn battles(&self) -> impl Iterator<Item = &ActiveBattle> {
        self.encounters.battles()
    }

    pub(in crate::world) fn disconnect(&mut self, id: CharId) {
        self.encounters.connection(id, false);
    }

    pub(in crate::world) fn resume(&mut self, player: &mut Actor) {
        let id = player.identity.char_id;
        if let Some(b) = self.battle(id)
            && let Some(slot) = b.hero_index(id)
            && let Some(class) = b.units[slot].class
        {
            let (anchor, attuned_mask) = b.anchors[slot];
            player.lease.battle_id = b.walk.is_none().then_some(b.battle_id);
            player.zone.attuned_mask = attuned_mask;
            player.travel().arrive(b.arena.space, anchor);
            change_class(&mut player.identity, &mut player.visual, class);
            self.encounters.connection(id, true);
        }
    }

    /// At most one forced command per battle per pass.
    pub fn due(&self) -> Vec<(CharId, super::BattleAction)> {
        self.encounters.due()
    }

    /// Current reservation for a public patrol.
    pub fn reservation(&self, mob: u8) -> Option<&ActiveBattle> {
        self.encounters
            .view(self.patrols.get(usize::from(mob))?.reservation?)
    }

    /// Publish an accepted transition. Standalone callers see it immediately.
    /// The next Combat set applies queued component changes before advancing time.
    pub fn commit(&mut self, mut next: ActiveBattle) {
        // Standalone simulations can submit an unassigned public encounter.
        if next.battle_id.0 == 0
            && let Some(previous) = self.reservation(next.mob_id)
        {
            next.battle_id = previous.battle_id;
        }
        if next.status() == BattleStatus::Active {
            if self.encounters.view(next.battle_id).is_none() {
                self.pending.push(WorldEvent::BattleStarted {
                    battle_id: next.battle_id,
                    space: next.arena.space,
                });
            }
            if public(next.mob_id) {
                self.patrols[usize::from(next.mob_id)].reservation = Some(next.battle_id);
            }
            self.encounters.publish(next);
        } else {
            self.finish(&next);
        }
    }

    pub(super) fn finish(&mut self, battle: &ActiveBattle) {
        self.pending.push(battle.ended());
        self.encounters.remove(battle.battle_id);
        if public(battle.mob_id) {
            let p = &mut self.patrols[usize::from(battle.mob_id)];
            p.reservation = None;
            if matches!(battle.status(), BattleStatus::Victory(_)) {
                p.generation = p.generation.wrapping_add(1);
                p.idle_ms = 0;
                p.respawn_ms = RESPAWN_MS;
            }
        }
    }
}

#[test]
fn patrol_catalog_preserves_leaders_and_regional_reward_scaling() {
    let mut keys = std::collections::BTreeSet::new();
    for (index, spec) in ROAMING_MOBS.into_iter().enumerate() {
        let row = group(spec.id, spec.key, spec.enemies, spec.start);
        assert_eq!(row, spec);
        assert_eq!(usize::from(row.id), index);
        assert!(keys.insert(row.key));
        assert_eq!(row.roster().members[0].kind, row.enemies[0] as u8);
        let extra = u32::from(row.id / 2) * 10;
        assert_eq!(row.loot().xp_gained, 45 + extra);
        assert_eq!(row.loot().kamas_gained, 25 + u64::from(extra));
        assert_eq!(row.loot().region_seal, row.region);
    }
}
