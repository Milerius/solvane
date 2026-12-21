//! Static first objective for each chart. Later objectives still follow the
//! player's evidence and the story step registry. All chart positions use metres.
use super::{Objective, Quest, RELIC, RING_GEAR, steps, workshop};
use kernel::SpaceId;
use serde_json::{Value, json};
use sim_core::dawnbreak_map as isle;

pub(super) fn coords(space: SpaceId, x: i32, z: i32, district: char) -> Value {
    json!({"space":space,"x":f64::from(x)/1000.0,"z":f64::from(z)/1000.0,"district":district})
}

impl Quest {
    // Voice casting is independent of interaction IDs. Side characters
    // share one of the seven recorded roles.
    pub(super) fn voice(&self) -> &'static str {
        match self.npc_id {
            "bellkeeper" | "drill_guide" => "bridge_keeper",
            "tide_cantor" => "tide_cantor",
            "root_warden" | "herbalist" | "forester" => "root_warden",
            "merchant" | "dawn_skiff" | "ferrymaster" | "innkeeper" | "miller" => "merchant",
            "tailor" | "tally_forge" | "smith" => "tailor",
            "crypt_keeper" | "crypt_gate" | "grove_archivist" => "crypt_keeper",
            _ => "elder_bellkeeper",
        }
    }

    // Only items issued by settle(). The Ring chooses one piece at payout.
    // A forged charm is an unlock and a dungeon chest is a separate receipt.
    pub(super) fn reward_items(&self) -> &'static [&'static str] {
        match self.objective {
            Objective::WinRing => &RING_GEAR,
            _ if self.grant.id == "Q3.1" => &[RELIC],
            _ => &[],
        }
    }

    pub(super) fn target(&self) -> Option<Value> {
        let first = match self.objective {
            Objective::Evidence(checks) => checks.first()?.0,
            _ => self.npc_id,
        };
        if self.chapter == 0 {
            let stand = self.island_target(first)?;
            return Some(coords(
                SpaceId::Dawnbreak,
                stand.pos.x_mm,
                stand.pos.z_mm,
                stand.district,
            ));
        }
        let key = match first {
            "span_patch_count" => "span_patch_accepted",
            "root_span_crossed" => "root_span_south",
            "span_patrol_won" => {
                let (x, z) = sim_core::ROAMING_MOBS[1].start;
                return Some(coords(SpaceId::Exterior, x, z, 'M'));
            }
            "tide_cove_boarded" => {
                let p = sim_core::SKIFF_AETHELWOOD_DOCK;
                return Some(coords(SpaceId::Exterior, p.x_mm, p.z_mm, 'M'));
            }
            "span_attune_arch" => "span_hatch_seen",
            _ => first,
        };
        steps::STEPS
            .iter()
            .find(|step| step.key == key)
            .map(steps::Step::coords)
    }

    fn island_target(&self, first: &str) -> Option<isle::Stand> {
        let key = match self.objective {
            Objective::Gather => return isle::HARVEST_SITES.first().copied(),
            Objective::WinRing => "hollow_echo",
            Objective::Forge => "tally_bowl",
            Objective::Evidence(_) if first == super::BOARD => "boarding_ring",
            Objective::Evidence(_) if first == "dawnbreak_echo_wisp" => "echo_wisp",
            _ => self.npc_id,
        };
        isle::WORKSHOPS
            .iter()
            .chain(&isle::FIXTURES)
            .chain(&isle::MONSTER_PATROL_ANCHORS)
            .chain(&isle::NPCS)
            .find(|s| s.key == key || workshop(s.key).is_some_and(|job| job.receipt == first))
            .copied()
    }
}
