//! Named mainland packs. An exported map may move the founding six and add more.

use super::MobKind::{self, BellHound, Briarback, ThornWisp, TideSentinel};
use kernel::RegionId;

/// A named group follows a square from its north-west corner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MobSpec {
    /// Stable wire ID. The island owns 6 through 18.
    pub id: u8,
    /// Localization key for the encounter.
    pub key: &'static str,
    /// Vault seal granted on victory.
    pub region: RegionId,
    /// Legacy leader pair. Use `roster()` for the complete current pack.
    pub enemies: [MobKind; 2],
    /// North-west corner in millimeters.
    pub start: (i32, i32),
    /// Followers of an exported pack, 1 to 3. Zero keeps a founding roster.
    pub tier: u8,
}

/// One `patrol_anchors` row of the exported map.
pub(crate) struct Anchor {
    pub key: &'static str,
    pub region: RegionId,
    pub leader: MobKind,
    pub tier: u8,
    pub start: (i32, i32),
}

impl MobSpec {
    /// Initial composition used by the encyclopedia and the public marker.
    pub fn roster(self) -> super::Pack {
        super::Pack::profile(self.id, self.enemies[0], 0)
    }
    /// Guaranteed regional rewards before progression rollover.
    pub fn loot(self) -> super::BattleLoot {
        let extra = 10 * (u32::from(self.region as u8) + u32::from(self.tier));
        super::BattleLoot {
            xp_gained: 45 + extra,
            kamas_gained: 25 + u64::from(extra),
            region_seal: self.region,
        }
    }
    /// Leader first. Levels rise by region and tier from the founding range.
    pub(super) fn members(self) -> [(MobKind, u8); 4] {
        let level = 1 + self.region as u8 + self.tier;
        let [leader, follower] = self.enemies;
        [
            (leader, level),
            (follower, level - 1),
            (follower, level - 1),
            (follower, level - 1),
        ]
    }
}

const fn group(id: u8, key: &'static str, enemies: [MobKind; 2], start: (i32, i32)) -> MobSpec {
    MobSpec {
        id,
        key,
        enemies,
        start,
        region: RegionId::from_u8(id / 2),
        tier: 0,
    }
}

/// Two patrols per region, in wire order.
#[rustfmt::skip]
const FOUNDING: [MobSpec; 6] = [
    group(0, "mob_plaza_patrol", [BellHound, BellHound], (2750, 250)),
    group(1, "mob_waterfall_prowler", [BellHound, BellHound], (-2750, -3250)),
    group(2, "mob_abbey_watch", [TideSentinel, ThornWisp], (28750, 1250)),
    group(3, "mob_quay_wardens", [TideSentinel, TideSentinel], (19750, -3250)),
    group(4, "mob_glade_spirits", [ThornWisp, Briarback], (-2750, -19750)),
    group(5, "mob_monolith_guard", [ThornWisp, TideSentinel], (-6750, -19750)),
];

/// Most mainland packs one map may export. One more would break the 15 kB/s
/// promise of a crowded plaza, see `valdoria_plaza_200_clients_10hz_under_15kbps`.
pub const PACK_SLOTS: usize = 23;
/// First wire ID behind the island's block.
const ANNEX: u8 = 19;

/// Founding packs keep their identity and roster and only move. Later rows
/// become new packs. Without exported rows the founding six stay in place.
const fn roaming<const N: usize>(anchors: &[Anchor]) -> [MobSpec; N] {
    let mut specs = [FOUNDING[0]; N];
    let mut i = 0;
    while i < N {
        let founder = i < FOUNDING.len();
        if founder {
            specs[i] = FOUNDING[i];
        }
        if i < anchors.len() {
            let Anchor {
                key,
                region,
                leader,
                tier,
                start,
            } = anchors[i];
            if founder {
                specs[i].region = region;
                specs[i].start = start;
            } else {
                #[expect(clippy::cast_possible_truncation, reason = "at most PACK_SLOTS packs")]
                let id = ANNEX + (i - FOUNDING.len()) as u8;
                let follower = match region {
                    RegionId::Valdoria => MobKind::BellPup,
                    RegionId::Solmere => MobKind::ChalkBeetle,
                    RegionId::Aethelwood => MobKind::ThornSprout,
                };
                specs[i] = MobSpec {
                    id,
                    key,
                    region,
                    enemies: [leader, follower],
                    start,
                    tier,
                };
            }
        }
        i += 1;
    }
    specs
}

const EXPORTED: &[Anchor] = crate::continent_map::PATROL_ANCHORS;
const COUNT: usize = if EXPORTED.is_empty() {
    FOUNDING.len()
} else {
    EXPORTED.len()
};
const _: () = assert!(FOUNDING.len() <= COUNT && COUNT <= PACK_SLOTS);
const _: () =
    assert!(ANNEX as usize + PACK_SLOTS - FOUNDING.len() == kernel::LAST_ENCOUNTER as usize + 1);

/// Every mainland pack in marker order, the founding six first.
pub const ROAMING_MOBS: [MobSpec; COUNT] = roaming(EXPORTED);

/// Resolve a mainland wire ID. Island and dungeon encounters return `None`.
pub fn mainland_mob(id: u8) -> Option<&'static MobSpec> {
    static SPECS: [MobSpec; COUNT] = ROAMING_MOBS;
    SPECS.iter().find(|spec| spec.id == id)
}

/// Whether several heroes may share this encounter.
pub fn public_mob(id: u8) -> bool {
    matches!(id, 7..=13 | 17 | 18) || mainland_mob(id).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FreeWorldMap as Map, zone_registry::starting_zone};
    use std::collections::BTreeSet;

    #[test]
    fn founding_packs_keep_their_leaders_and_regional_reward_scaling() {
        for (index, spec) in (0..).zip(FOUNDING) {
            assert_eq!(group(index, spec.key, spec.enemies, spec.start), spec);
            assert_eq!(spec.roster().members[0].kind, spec.enemies[0] as u8);
            let extra = u32::from(spec.region as u8) * 10;
            assert_eq!(spec.loot().xp_gained, 45 + extra);
            assert_eq!(spec.loot().kamas_gained, 25 + u64::from(extra));
            assert_eq!(spec.loot().region_seal, spec.region);
        }
    }

    #[test]
    fn a_map_without_anchors_keeps_the_founding_six() {
        assert_eq!(roaming::<6>(&[]), FOUNDING);
    }

    #[test]
    fn eighteen_exported_packs_move_the_founders_and_never_reuse_an_island_id() {
        const ROWS: [Anchor; 18] = {
            const ROW: Anchor = Anchor {
                key: "mob_tide_lurker",
                region: RegionId::Solmere,
                leader: MobKind::TideLurker,
                tier: 3,
                start: (100_250, -20_250),
            };
            [ROW; 18]
        };
        const PACKS: [MobSpec; 18] = roaming(&ROWS);
        for (now, before) in PACKS.iter().zip(FOUNDING) {
            assert_eq!((now.id, now.key), (before.id, before.key));
            assert_eq!((now.enemies, now.tier), (before.enemies, 0));
            assert_eq!(now.start, (100_250, -20_250));
            assert_eq!(now.region, RegionId::Solmere);
        }
        let ids = PACKS.map(|p| p.id);
        assert_eq!(ids[6..], [19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30]);
        let annex = PACKS[17];
        assert_eq!(annex.key, "mob_tide_lurker");
        assert_eq!(annex.enemies[0], MobKind::TideLurker);
        assert_eq!(annex.members()[0], (MobKind::TideLurker, 5));
        assert_eq!(annex.members()[3], (MobKind::ChalkBeetle, 4));
        assert_eq!(annex.loot().xp_gained, 45 + 40);
    }

    #[test]
    fn the_shipped_catalog_is_unique_and_walks_on_dry_ground() {
        let mainland = starting_zone(false).space;
        let mut keys = BTreeSet::new();
        for spec in ROAMING_MOBS {
            assert_eq!(mainland_mob(spec.id), Some(&spec));
            assert!(public_mob(spec.id) && !(6..ANNEX).contains(&spec.id));
            assert!(keys.insert(spec.id));
            let roster = spec.roster();
            assert_eq!(roster.members[0].kind, spec.enemies[0] as u8);
            assert_eq!(roster.board_id.0, 4 + spec.region as u8);
            let (x, z) = spec.start;
            assert_eq!(Map::region_at_mm(x, z), spec.region);
            for corner in [(0, 0), (1000, 0), (1000, 1000), (0, 1000)] {
                let surface = Map::surface_at_mm(mainland, x + corner.0, z + corner.1);
                assert!(surface.is_walkable(), "{} at {corner:?}", spec.key);
            }
        }
        assert_eq!(mainland_mob(6), None);
        assert!(!public_mob(6) && !public_mob(14) && public_mob(18));
        assert!(!public_mob(u8::MAX));
    }
}
