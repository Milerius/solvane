//! Act I Chronicle. Only the zone resolves IDs to progression terms and dialogue.

mod chapter0;
mod errands;
mod mainland;
mod metadata;
pub(crate) mod steps;
pub(super) use errands::workshop;

use auth::{Character, StoreError};
use kernel::SpaceId;
use serde_json::{Value, json};
use server_db::QuestGrant;

pub(super) const BOARD: &str = "dawnbreak_board_skiff";
pub(super) const WIN: &str = "dawnbreak_win_ring";
pub(super) const SAMPLES: [&str; 3] = server_db::SATCHEL_ITEMS;

/// The generic Chronicle endpoint cannot attest to a world action or a payout.
pub(super) fn reserved(key: &str) -> bool {
    [
        "_success:",
        "quest_done:",
        "dawnbreak_",
        "span_",
        "tide_",
        "root_",
        "belfry_",
    ]
    .iter()
    .any(|prefix| key.starts_with(prefix))
}

enum Objective {
    Talk,
    Gather,
    WinRing,
    Forge,
    Evidence(&'static [(&'static str, u32)]),
}

pub(super) struct Quest {
    pub grant: QuestGrant,
    chapter: u8,
    title: &'static str,
    summary: &'static str,
    // guide_id follows the lore registry. npc_id is the interaction target for the client.
    npc_id: &'static str,
    npc_name: &'static str,
    guide_id: &'static str,
    region: &'static str,
    objective: Objective,
    dialogue: &'static [(&'static str, &'static str)],
}

impl Quest {
    fn json(&self) -> Value {
        let space = if self.chapter == 0 {
            SpaceId::Dawnbreak
        } else {
            SpaceId::Exterior
        };
        let dialogue: Vec<_> = self
            .dialogue
            .iter()
            .map(|(speaker, line)| json!({"speaker":speaker,"line":line}))
            .collect();
        let evidence = if let Objective::Evidence(checks) = self.objective {
            checks
        } else {
            &[]
        };
        let cast_node = match self.npc_id {
            "bellkeeper" => Some("NPC_BridgeKeeper"),
            "tide_cantor" => Some("NPC_TideCantor"),
            "root_warden" => Some("NPC_RootWarden"),
            _ => None,
        };
        let rewards = self.reward_items();
        json!({
            "npc_voice_id":self.voice(), "target_coords":self.target(),
            "reward_items":rewards, "reward_item_count":u8::from(!rewards.is_empty()),
            "evidence":evidence,"cast_node":cast_node,
            "optional":self.grant.id == "Q0.C" || self.grant.id.contains(".S"),
            "id":self.grant.id, "chapter":self.chapter, "title":self.title, "summary":self.summary,
            "npc_id":self.npc_id, "npc_name":self.npc_name, "guide_id":self.guide_id,
            "region":self.region, "space":space, "space_id":space as u8,
            "prereq":self.grant.prereq, "milestone_id":self.grant.milestone_id,
            "xp_reward":self.grant.xp_reward, "sunmarks_reward":self.grant.sunmarks_reward,
            "dialogue":dialogue
        })
    }

    /// Invoked only inside the writer, after checking ownership and receipts.
    pub fn settle(&self, hero: &mut Character, answer: Option<u32>) -> Result<(), StoreError> {
        let count = |key: &str| hero.milestones.get(key).copied().unwrap_or_default();
        let ready = match self.objective {
            // Completing this dialogue is the Talk action.
            Objective::Talk => true,
            Objective::Gather => {
                count("dawnbreak_sample_mask") == 7
                    || (count("dawnbreak_gathered_sites") == 0
                        && SAMPLES.iter().all(|key| hero.inventory.contains_key(*key)))
            }
            Objective::WinRing if count(WIN) == 1 => return wearable(hero),
            Objective::WinRing => false,
            Objective::Forge => return forge(hero),
            Objective::Evidence(checks) => checks.iter().all(|&(key, min)| count(key) >= min),
        };
        if !ready {
            return Err(StoreError::ItemNotOwned);
        }
        if self.grant.id == "Q3.1" {
            let choice = answer
                .filter(|n| matches!(n, 1 | 2))
                .ok_or(StoreError::ItemNotOwned)?;
            hero.milestones.insert("belfry_wax_heard".into(), 1);
            hero.milestones.insert("belfry_reply".into(), choice);
            hero.milestones.insert("belfry_title".into(), 1);
            let tokens = hero.inventory.entry(RELIC.into()).or_default();
            *tokens = tokens.checked_add(1).ok_or(StoreError::RewardOverflow)?;
        }
        Ok(())
    }
}

const RELIC: &str = "token_boss_relic";
const RING_GEAR: [&str; 4] = [
    "cloak_warden_cape",
    "helm_sun_crest",
    "offhand_aegis_tower",
    "weapon_bell_hammer",
];

fn wearable(hero: &mut Character) -> Result<(), StoreError> {
    let (choice, key) = (1_u32..)
        .zip(RING_GEAR)
        .min_by_key(|&(_, key)| {
            let Some(item) = auth::find_item(key) else {
                return 4;
            };
            let Some(slot) = item.slot else { return 4 };
            let equipped = hero.equipment_bytes[slot as usize];
            if hero.inventory.contains_key(key) {
                2 + u8::from(equipped == item.piece_index)
            } else {
                u8::from(equipped != 0)
            }
        })
        .ok_or(StoreError::InvalidItem)?;
    let stack = hero.inventory.entry(key.into()).or_default();
    *stack = stack.checked_add(1).ok_or(StoreError::RewardOverflow)?;
    hero.milestones
        .insert("dawnbreak_drop_choice".into(), choice);
    Ok(())
}

fn forge(hero: &mut Character) -> Result<(), StoreError> {
    if hero.unlocked_charms.iter().any(|id| id == "initiate_charm") {
        return Ok(());
    }
    hero.kamas = hero
        .kamas
        .checked_sub(20)
        .ok_or(StoreError::InsufficientFunds)?;
    for item in SAMPLES {
        let qty = hero
            .inventory
            .get_mut(item)
            .ok_or(StoreError::ItemNotOwned)?;
        *qty = qty.checked_sub(1).ok_or(StoreError::ItemNotOwned)?;
        if *qty == 0 {
            hero.inventory.remove(item);
        }
    }
    hero.unlocked_charms.push("initiate_charm".into());
    Ok(())
}

#[cfg(test)]
#[tokio::test]
async fn quest_recovery_prefers_unowned_gear_and_never_charges_twice_for_a_charm()
-> Result<(), Box<dyn std::error::Error>> {
    let db = server_db::DbReactor::in_memory()?;
    let (a, _) = db.create_guest(5, "Lyn".into(), [0; 12], None).await?;
    let mut hero = db.active_character(a).await?;
    hero.inventory.clear();
    hero.inventory.insert("cloak_warden_cape".into(), 1);
    hero.equipment_bytes = [0; 4];
    wearable(&mut hero)?;
    assert_eq!(hero.inventory["helm_sun_crest"], 1);
    assert_eq!(hero.inventory["cloak_warden_cape"], 1);
    assert_eq!(hero.milestones["dawnbreak_drop_choice"], 2);
    hero.kamas = 40;
    for material in SAMPLES {
        hero.inventory.insert(material.into(), 2);
    }
    forge(&mut hero)?;
    let once = hero.clone();
    forge(&mut hero)?;
    assert_eq!(hero, once);
    assert_eq!(hero.kamas, 20);
    assert!(SAMPLES.iter().all(|key| hero.inventory[*key] == 1));
    db.close().await?;
    Ok(())
}

// Both lookup and the public catalog follow the same chapter order.
fn quests() -> impl Iterator<Item = &'static Quest> {
    chapter0::QUESTS
        .iter()
        .chain(errands::QUESTS)
        .chain(mainland::QUESTS)
}

pub(super) fn find(id: &str) -> Option<&'static Quest> {
    quests().find(|q| q.grant.id == id)
}

pub(super) fn catalog() -> Value {
    use sim_core::dawnbreak_map as isle;
    let npcs = isle::NPCS.iter().enumerate().map(|(id,stand)| {
        json!({"id":id,"key":stand.key,"name":isle::npc_name(stand.key),"district":stand.district})
    }).collect::<Vec<_>>();
    let workshops = isle::WORKSHOPS
        .iter()
        .enumerate()
        .filter_map(|(id, stand)| {
            let w = workshop(stand.key)?;
            Some(json!({"id":id,"key":w.key,"resource":w.resource,"milestone_id":w.receipt}))
        })
        .collect::<Vec<_>>();
    let gate = sim_core::BELFRY_GATE_POS;
    let at = |p: kernel::WorldPos| json!({"x_mm":p.x_mm,"z_mm":p.z_mm});
    // Travel links of the running map. The client keeps no mainland coordinates.
    let stands = json!({"bridge":at(sim_core::SPAWN_POS),"shrine_door":at(sim_core::SHRINE_ENTRANCE_POS),
        "cove":at(sim_core::SKIFF_AETHELWOOD_DOCK),
        "herbs":sim_core::HARVEST_NODES.iter().filter(|n| n.kind == sim_core::HarvestKind::LeyHerb)
            .map(|n| at(n.pos)).collect::<Vec<_>>()});
    json!({"quests": quests().map(Quest::json).collect::<Vec<_>>(), "workshops": workshops, "npcs":npcs,
        "story_steps":steps::catalog(),"stands":stands,
        "belfry":{"challenge":sim_core::BELFRY_DUNGEON,"x_mm":gate.x_mm,"z_mm":gate.z_mm,"radius_mm":1500,
        "answers":["knock","lift"],"title":"Hand Under the Bell"},
        "silent_crypt":{"challenge":sim_core::SILENT_CRYPT,"level":4,
        "rehearsal":sim_core::CRYPT_REHEARSAL,"rehearsal_level":2}})
}
