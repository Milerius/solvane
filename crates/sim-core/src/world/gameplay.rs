//! Authoritative gathering and phrase bubbles driven only by the room tick.

use std::collections::BTreeMap;

use bevy_ecs::prelude::Resource;
use kernel::{CharId, RegionId, SpaceId, WorldPos};
use serde::{Deserialize, Serialize};

/// Thirty seconds at the continent's 10 Hz simulation rate.
pub const HARVEST_COOLDOWN_TICKS: u64 = 300;
/// Minimum time between any two phrases from one character.
pub const EMOTE_COOLDOWN_TICKS: u64 = 20;
/// Lifetime of a bubble unless replaced by another phrase.
pub const EMOTE_DISPLAY_TICKS: u64 = 50;
const REACH_MM: u32 = 2400;

/// Gatherable resources in satchel order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum HarvestKind {
    /// Valdoria flora.
    LeyHerb = 0,
    /// Solmere pearls.
    TidePearl = 1,
    /// Aethelwood amber.
    AmberShard = 2,
}

/// A permanent gathering site shared by all characters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HarvestNodeSpec {
    /// Stable wire ID across spaces.
    pub id: u8,
    /// Reward on success.
    pub kind: HarvestKind,
    /// Biome containing this site.
    pub region: RegionId,
    /// Cell center in this site’s coordinate space.
    pub pos: WorldPos,
}

/// Convert a renewable island wire ID to the local resource index.
pub fn renewable_island_site(id: u8) -> Option<u8> {
    (15..=43).contains(&id).then(|| id - 12)
}

impl HarvestNodeSpec {
    /// Squared millimeter distance when close enough to gather, including height.
    pub fn distance_in_reach(&self, pos: WorldPos) -> Option<u32> {
        let dx = pos.x_mm.abs_diff(self.pos.x_mm);
        let dy = pos.y_mm.abs_diff(self.pos.y_mm);
        let dz = pos.z_mm.abs_diff(self.pos.z_mm);
        let reach = if (12..ANNEX).contains(&self.id) {
            1500
        } else {
            REACH_MM
        };
        if dx.max(dy).max(dz) > reach {
            return None;
        }
        let d = dx * dx + dy * dy + dz * dz;
        (d <= reach * reach).then_some(d)
    }
}

const fn node(id: u8, kind: HarvestKind, x_mm: i32, y_mm: i32, z_mm: i32) -> HarvestNodeSpec {
    let region = match kind {
        HarvestKind::LeyHerb => RegionId::Valdoria,
        HarvestKind::TidePearl => RegionId::Solmere,
        HarvestKind::AmberShard => RegionId::Aethelwood,
    };
    HarvestNodeSpec {
        id,
        kind,
        region,
        pos: WorldPos { x_mm, y_mm, z_mm },
    }
}

/// First wire ID behind the island's block. A ready mask has 64 bits, so one
/// mainland holds at most 12 + 20 sites.
const ANNEX: u8 = 44;

/// Sites of a map that exports none.
const FOUNDING_NODES: [HarvestNodeSpec; 12] = [
    // Ancient oak, two banks of the brook, waystone meadow.
    node(0, HarvestKind::LeyHerb, -6250, 0, -2750),
    node(1, HarvestKind::LeyHerb, -750, 0, -2250),
    node(2, HarvestKind::LeyHerb, 2750, 0, -250),
    node(3, HarvestKind::LeyHerb, -2250, 0, -4750),
    // Coastal terrace, lavender walk, west and east sea-arch steps.
    node(4, HarvestKind::TidePearl, 18250, 201, 1750),
    node(5, HarvestKind::TidePearl, 18250, 180, 4750),
    node(6, HarvestKind::TidePearl, 21250, 459, 1750),
    node(7, HarvestKind::TidePearl, 27250, 299, 1750),
    // South and north spring banks, ritual circle, watchtower terrace.
    node(8, HarvestKind::AmberShard, -250, 185, -20250),
    node(9, HarvestKind::AmberShard, 250, 46, -25250),
    node(10, HarvestKind::AmberShard, -5750, 121, -18750),
    node(11, HarvestKind::AmberShard, -3250, 2511, -24750),
];

/// Mainland sites from the exported map, else the founding twelve.
pub const HARVEST_NODES: &[HarvestNodeSpec] = mainland_nodes(crate::continent_map::HARVEST_SITES);

const fn mainland_nodes(exported: &'static [HarvestNodeSpec]) -> &'static [HarvestNodeSpec] {
    if exported.is_empty() {
        &FOUNDING_NODES
    } else {
        exported
    }
}

/// Stable wire IDs. Only the original three are permanent personal samples.
pub const DAWNBREAK_NODES: [HarvestNodeSpec; 32] = island_nodes();

const fn island_nodes() -> [HarvestNodeSpec; 32] {
    use crate::dawnbreak_map::{HARVEST_SITES, MATERIALS};
    let mut sites = [FOUNDING_NODES[0]; HARVEST_SITES.len()];
    let mut index = 0_u8;
    while (index as usize) < sites.len() {
        let i = index as usize;
        let pos = HARVEST_SITES[i].pos;
        sites[i] = node(12 + index, MATERIALS[i], pos.x_mm, pos.y_mm, pos.z_mm);
        index += 1;
    }
    sites
}

/// Protected lesson nodes use permanent receipts instead of timed cooldowns.
pub const fn protected_sample(id: u8) -> bool {
    matches!(id, 12..=14)
}

/// Sites in a single coordinate space.
pub fn harvest_sites(space: SpaceId) -> &'static [HarvestNodeSpec] {
    crate::zone_descriptor(space).sites
}

/// Authoritative receipt for a single gathered item.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HarvestOutcome {
    /// Site that entered cooldown.
    pub node_id: u8,
    /// Region of the validated site.
    pub region: RegionId,
    /// Resource added.
    pub kind: HarvestKind,
    /// Counts after the award in [`HarvestKind`] order.
    pub satchel: [u16; 3],
}

/// A validated gather that no viewer can see until its receipt is durable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StagedHarvest {
    /// Award to persist, then publish.
    pub outcome: HarvestOutcome,
    pub(super) char_id: CharId,
    pub(super) space: SpaceId,
    pub(super) tick: u64,
}

/// Mainland nodes and protected lessons are personal. Renewable island
/// plots are shared and resolve in authoritative command order.
#[derive(Resource, Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct HarvestLedger {
    harvested_at: BTreeMap<(CharId, u8), u64>,
    plots: [Option<u64>; 32],
    satchels: BTreeMap<CharId, [u16; 3]>,
}

impl HarvestLedger {
    /// Restore saved material counts and permanent island sampling receipts.
    pub fn restore(&mut self, id: CharId, counts: [u16; 3], samples: u32) {
        self.satchels.insert(id, counts);
        for site in &DAWNBREAK_NODES[..3] {
            if samples & (1 << site.kind as u8) != 0 {
                self.harvested_at.insert((id, site.id), 0);
            }
        }
    }

    /// Award one item in reach. A full satchel consumes no cooldown.
    pub fn try_harvest(
        &mut self,
        char_id: CharId,
        player_pos: WorldPos,
        player_space: SpaceId,
        node_id: u8,
        now_tick: u64,
    ) -> Result<HarvestOutcome, &'static str> {
        let outcome = self.check(char_id, player_pos, player_space, node_id, now_tick)?;
        self.commit(char_id, &outcome, now_tick);
        Ok(outcome)
    }

    /// Start the cooldown at the accepted tick and publish the new counts.
    pub(super) fn commit(&mut self, char_id: CharId, outcome: &HarvestOutcome, tick: u64) {
        self.satchels.insert(char_id, outcome.satchel);
        if let Some(plot) = renewable_island_site(outcome.node_id) {
            self.plots[usize::from(plot)] = Some(tick);
        } else {
            self.harvested_at.insert((char_id, outcome.node_id), tick);
        }
    }

    /// Validate one gather and compute its award without changing anything.
    pub(super) fn check(
        &self,
        char_id: CharId,
        player_pos: WorldPos,
        player_space: SpaceId,
        node_id: u8,
        now_tick: u64,
    ) -> Result<HarvestOutcome, &'static str> {
        if harvest_sites(player_space).is_empty() {
            return Err("harvest_exterior_only");
        }
        let site = harvest_sites(player_space)
            .iter()
            .find(|site| site.id == node_id)
            .ok_or("harvest_unknown_node")?;
        site.distance_in_reach(player_pos)
            .ok_or("harvest_too_far")?;
        if self.cooldown_remaining_ticks(char_id, node_id, now_tick) != 0 {
            return Err("harvest_cooldown");
        }
        let mut satchel = self.satchel(char_id);
        let count = &mut satchel[site.kind as usize];
        *count = count.checked_add(1).ok_or("satchel_full")?;
        Ok(HarvestOutcome {
            node_id,
            kind: site.kind,
            region: site.region,
            satchel,
        })
    }

    /// Remaining delay, including the harvest tick. Zero means ready.
    pub fn cooldown_remaining_ticks(&self, char_id: CharId, node_id: u8, now_tick: u64) -> u64 {
        if let Some(plot) = renewable_island_site(node_id) {
            return self.plots[usize::from(plot)].map_or(0, |tick| {
                let resource = crate::dawnbreak_map::RESOURCES[usize::from(plot)];
                let delay: u64 = match resource {
                    "sunwheat" | "windwood" | "ley_herb" => 1800,
                    _ => 1200,
                };
                delay.saturating_sub(now_tick.saturating_sub(tick))
            });
        }
        self.harvested_at
            .get(&(char_id, node_id))
            .map_or(0, |&last| {
                if protected_sample(node_id) {
                    u64::MAX
                } else {
                    HARVEST_COOLDOWN_TICKS.saturating_sub(now_tick.saturating_sub(last))
                }
            })
    }

    /// One bit per ready node, independent of viewer position.
    pub fn ready_mask(&self, id: CharId, tick: u64) -> u64 {
        self.ready_mask_in(id, tick, SpaceId::Exterior)
    }

    /// Show only sites in the viewer's space, using stable node IDs as bit positions.
    pub fn ready_mask_in(&self, id: CharId, tick: u64, space: SpaceId) -> u64 {
        harvest_sites(space).iter().fold(0, |mask, node| {
            let ready = self.cooldown_remaining_ticks(id, node.id, tick) == 0;
            mask | (u64::from(ready) << node.id)
        })
    }

    /// Current counts in [`HarvestKind`] order, initially all zero.
    pub fn satchel(&self, char_id: CharId) -> [u16; 3] {
        self.satchels.get(&char_id).copied().unwrap_or_default()
    }
}

/// Predefined phrases rendered in the viewer's locale.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum EmoteKind {
    /// Wave hello.
    Wave = 0,
    /// Bow politely.
    Bow = 1,
    /// Call attention to the speaker.
    OverHere = 2,
    /// Greet using the speaker's class.
    ClassGreeting = 3,
}

/// Latest phrase from a character.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct ActiveEmote {
    /// Speaker.
    pub char_id: CharId,
    /// Selected phrase.
    pub emote: EmoteKind,
    /// First display tick, inclusive.
    pub started_tick: u64,
}

/// One bubble and one shared phrase cooldown per speaker.
#[derive(Resource, Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct EmoteLedger {
    latest: BTreeMap<CharId, ActiveEmote>,
}

impl EmoteLedger {
    /// Replace the speaker's bubble if the previous phrase is at least 20 ticks old.
    pub fn trigger_emote(
        &mut self,
        char_id: CharId,
        emote: EmoteKind,
        now_tick: u64,
    ) -> Result<ActiveEmote, &'static str> {
        if self
            .latest
            .get(&char_id)
            .is_some_and(|last| now_tick.saturating_sub(last.started_tick) < EMOTE_COOLDOWN_TICKS)
        {
            return Err("emote_cooldown");
        }
        let active = ActiveEmote {
            char_id,
            emote,
            started_tick: now_tick,
        };
        self.latest.insert(char_id, active);
        Ok(active)
    }

    /// Release expired entries on the monotonic room clock, including disconnected speakers.
    pub fn expire(&mut self, now_tick: u64) {
        self.latest
            .retain(|_, e| now_tick.saturating_sub(e.started_tick) < EMOTE_DISPLAY_TICKS);
    }

    /// Read one visible bubble without copying the complete ledger into a second index.
    pub fn active_for(&self, id: CharId, now_tick: u64) -> Option<ActiveEmote> {
        self.latest
            .get(&id)
            .copied()
            .filter(|e| e.visible(now_tick))
    }

    /// Visible bubbles in stable character order, excluding the expiry tick.
    pub fn active_emotes(&self, now_tick: u64) -> Vec<ActiveEmote> {
        self.latest
            .values()
            .copied()
            .filter(|e| e.visible(now_tick))
            .collect()
    }
}

impl ActiveEmote {
    fn visible(self, now_tick: u64) -> bool {
        now_tick
            .checked_sub(self.started_tick)
            .is_some_and(|age| age < EMOTE_DISPLAY_TICKS)
    }
}

#[cfg(test)]
mod tests;

#[test]
fn compiled_harvest_ids_match_the_registry_and_protected_receipts_do_not_overlap() {
    let island = island_nodes();
    assert_eq!(island, DAWNBREAK_NODES);
    for (n, site) in FOUNDING_NODES.into_iter().chain(island).enumerate() {
        let WorldPos { x_mm, y_mm, z_mm } = site.pos;
        assert_eq!(usize::from(site.id), n);
        assert_eq!(node(site.id, site.kind, x_mm, y_mm, z_mm), site);
        assert_eq!(site.region as u8, site.kind as u8);
        assert_eq!(protected_sample(site.id), (12..=14).contains(&n));
        assert_eq!(renewable_island_site(site.id).is_some(), n >= 15);
    }
}

#[test]
fn mainland_sites_fall_back_and_never_share_an_island_id() {
    use crate::FreeWorldMap as Map;
    static ONE: [HarvestNodeSpec; 1] = [HarvestNodeSpec {
        id: ANNEX,
        ..FOUNDING_NODES[7]
    }];
    assert_eq!(mainland_nodes(&[]), FOUNDING_NODES);
    assert_eq!(mainland_nodes(&ONE), ONE);
    // Exported sites keep the wide mainland reach and a personal cooldown.
    let mut near = ONE[0].pos;
    near.x_mm += 2000;
    assert_eq!(ONE[0].distance_in_reach(near), Some(4_000_000));
    assert_eq!(renewable_island_site(ANNEX), None);
    let mut mask = 0_u64;
    for site in HARVEST_NODES.iter().chain(&DAWNBREAK_NODES) {
        assert!(site.id < 64 && mask & (1 << site.id) == 0, "{}", site.id);
        mask |= 1 << site.id;
    }
    for site in HARVEST_NODES {
        assert!(!(12..ANNEX).contains(&site.id));
        assert_eq!(Map::region_at_mm(site.pos.x_mm, site.pos.z_mm), site.region);
    }
}
