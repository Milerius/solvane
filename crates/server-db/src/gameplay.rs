//! Owner-scoped operations for equipment, Chronicle counters and progression.

use crate::{
    DbReactor, DbResult,
    repository::{character, receipt, save_character},
};
use auth::{
    Character, CharacterSummary, EquipSlot, ItemKind, StatBonus, StatKind, StoreError, find_item,
};
use kernel::{AccountId, CharId, RegionId};
use rusqlite::Connection;
use std::collections::BTreeSet;

/// Trusted settlement terms from the zone's quest registry.
#[derive(Clone, Copy)]
pub struct QuestGrant {
    /// Case-sensitive story identifier.
    pub id: &'static str,
    /// Receipt required before this grant.
    pub prereq: Option<&'static str>,
    /// Public Chronicle progress key.
    pub milestone_id: &'static str,
    /// Noncombat experience.
    pub xp_reward: u32,
    /// Sunmarks credited alongside the experience.
    pub sunmarks_reward: u64,
}

pub(super) fn edit(
    db: &Connection,
    owner: AccountId,
    id: CharId,
    change: impl FnOnce(&mut Character) -> Result<(), StoreError>,
) -> DbResult<CharacterSummary> {
    let before = character(db, owner, id, false)?;
    let mut hero = before.clone();
    change(&mut hero)?;
    if hero != before {
        save_character(db, owner, Some(&before), &hero)?;
    }
    Ok(crate::builds::project(db, &hero)?.sheet)
}

impl DbReactor {
    /// Validate and settle a story step in one writer savepoint. Replays bypass
    /// both objective costs and awards, returning the latest owned sheet.
    pub async fn complete_quest(
        &self,
        owner: AccountId,
        id: CharId,
        grant: QuestGrant,
        objective: impl FnOnce(&mut Character) -> Result<(), StoreError> + Send + 'static,
    ) -> Result<(CharacterSummary, bool), StoreError> {
        self.write(move |db| {
            if grant.id == "dawnbreak_crypt_clear" {
                crate::dungeon::require_idle(db, id)?;
            }
            let mut newly_completed = false;
            let sheet = edit(db, owner, id, |hero| {
                let key = format!("quest_done:{}", grant.id);
                if hero.milestones.get(&key) == Some(&1) {
                    return Ok(());
                }
                if let Some(prereq) = grant.prereq
                    && hero.milestones.get(&format!("quest_done:{prereq}")) != Some(&1)
                {
                    return Err(StoreError::InvalidTransaction);
                }
                objective(hero)?;
                hero.award_quest_reward(grant.xp_reward, grant.sunmarks_reward)?;
                hero.milestones.insert(grant.milestone_id.into(), 1);
                hero.milestones.insert(key, 1);
                newly_completed = true;
                Ok(())
            })?;
            Ok((sheet, newly_completed))
        })
        .await
    }

    /// Apply a room-verified world interaction to one saved hero.
    pub async fn story_action(
        &self,
        owner: AccountId,
        id: CharId,
        action: impl FnOnce(&mut Character) -> Result<(), StoreError> + Send + 'static,
    ) -> Result<(), StoreError> {
        self.write(move |db| {
            edit(db, owner, id, action)?;
            Ok(())
        })
        .await
    }

    /// Resolve an owned character and compute its current sheet.
    pub async fn character_sheet(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<CharacterSummary, StoreError> {
        self.read(move |db| {
            Ok(crate::builds::project(db, &character(db, owner, id, false)?)?.sheet)
        })
        .await
    }

    /// Return the level and only the additive modifiers consumed by combat.
    pub async fn combat_stats_for(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<(u16, StatBonus), StoreError> {
        let sheet = self.character_sheet(owner, id).await?;
        Ok((sheet.level, sheet.stats.combat_bonus))
    }

    /// Equip an owned item in its socket, or clear that socket.
    pub async fn equip_item(
        &self,
        owner: AccountId,
        id: CharId,
        slot: EquipSlot,
        item_id: Option<String>,
    ) -> Result<CharacterSummary, StoreError> {
        self.equip(
            owner,
            id,
            kernel::paperdoll::VISUAL[slot as usize],
            item_id,
            None,
        )
        .await
        .map(|b| b.sheet)
    }

    /// Atomically spend characteristic points.
    pub async fn allocate_stat(
        &self,
        owner: AccountId,
        id: CharId,
        kind: StatKind,
        points: u16,
    ) -> Result<CharacterSummary, StoreError> {
        self.write(move |db| {
            edit(db, owner, id, |hero| {
                hero.allocated_stats.allocate(kind, points)
            })
        })
        .await
    }

    /// Credit harvested materials and their Chronicle counter together.
    pub async fn record_harvest(
        &self,
        owner: AccountId,
        id: CharId,
        item_id: String,
        qty: u32,
    ) -> Result<CharacterSummary, StoreError> {
        self.record_harvest_at(owner, id, item_id, qty, None).await
    }

    /// Save a renewable harvest and the island-local discovery bit in one savepoint.
    /// The discovery mask is independent of cooldowns and permanent lesson flags.
    pub async fn record_harvest_at(
        &self,
        owner: AccountId,
        id: CharId,
        item_id: String,
        qty: u32,
        island_site: Option<u8>,
    ) -> Result<CharacterSummary, StoreError> {
        self.write(move |db| {
            let sheet = edit(db, owner, id, |hero| {
                if qty == 0 || !find_item(&item_id).is_some_and(|i| i.kind == ItemKind::Material) {
                    return Err(StoreError::InvalidItem);
                }
                if let Some(site) = island_site {
                    if !(3..32).contains(&site) {
                        return Err(StoreError::InvalidTransaction);
                    }
                    *hero
                        .milestones
                        .entry("dawnbreak_gathered_sites".into())
                        .or_default() |= 1_u32 << site;
                }
                let stack = hero.inventory.entry(item_id.clone()).or_default();
                *stack = stack.checked_add(qty).ok_or(StoreError::RewardOverflow)?;
                if island_site.is_none()
                    && item_id == "mat_ley_herb"
                    && hero.milestones.get("span_patch_accepted") == Some(&1)
                {
                    let n = hero
                        .milestones
                        .entry("span_patch_count".into())
                        .or_default();
                    *n = n.saturating_add(1).min(3);
                }
                let total = hero.milestones.entry("harvest_total".into()).or_default();
                *total = total.checked_add(qty).ok_or(StoreError::RewardOverflow)?;
                Ok(())
            })?;
            crate::workshop::award(db, id, 0, 20)?;
            Ok(sheet)
        })
        .await
    }

    /// Credit an island sample once per character, outside the mainland counter.
    pub async fn gather_sample(
        &self,
        owner: AccountId,
        id: CharId,
        item: &'static str,
    ) -> Result<CharacterSummary, StoreError> {
        self.write(move |db| {
            let sheet = edit(db, owner, id, |hero| {
                let bit = match item {
                    "mat_ley_herb" => 1,
                    "mat_tide_pearl" => 2,
                    "mat_amber_shard" => 4,
                    _ => return Err(StoreError::InvalidItem),
                };
                let mask = hero
                    .milestones
                    .entry("dawnbreak_sample_mask".into())
                    .or_default();
                if *mask & bit != 0 {
                    return Err(StoreError::AlreadyUnlocked);
                }
                *mask |= bit;
                let stack = hero.inventory.entry(item.into()).or_default();
                *stack = stack.checked_add(1).ok_or(StoreError::RewardOverflow)?;
                Ok(())
            })?;
            crate::workshop::award(db, id, 0, 20)?;
            Ok(sheet)
        })
        .await
    }

    /// Advance an absolute Chronicle counter. Replays and stale values are harmless.
    pub async fn record_milestone(
        &self,
        owner: AccountId,
        id: CharId,
        milestone_id: String,
        progress: u32,
    ) -> Result<CharacterSummary, StoreError> {
        self.write(move |db| {
            edit(db, owner, id, |hero| {
                if milestone_id.trim().is_empty()
                    || milestone_id.len() > 128
                    || milestone_id.contains(char::is_control)
                {
                    return Err(StoreError::InvalidTransaction);
                }
                let count = hero.milestones.entry(milestone_id).or_default();
                *count = (*count).max(progress);
                Ok(())
            })
        })
        .await
    }

    /// Replay the original receipt or spend the recipe cost and record the unlock.
    pub async fn craft_charm(
        &self,
        owner: AccountId,
        id: CharId,
        recipe_id: String,
        tx_id: String,
    ) -> Result<CharacterSummary, StoreError> {
        self.write(move |db| {
            let before = character(db, owner, id, false)?;
            if let Some(reply) = receipt(db, id, &tx_id)? {
                return Ok(reply);
            }
            let mut hero = before.clone();
            hero.craft_recipe(&recipe_id, &tx_id)?;
            let reply = crate::builds::project(db, &hero)?.sheet;
            hero.craft_receipts.insert(tx_id, reply.clone());
            if hero != before {
                save_character(db, owner, Some(&before), &hero)?;
            }
            Ok(reply)
        })
        .await
    }

    /// Apply one victory to unique, verified party members in input order.
    /// Any failed member rolls back the entire party, including all earlier drops.
    pub async fn award_party(
        &self,
        owners: Vec<(CharId, AccountId)>,
        xp: u32,
        kamas: u64,
        region: RegionId,
    ) -> Result<Vec<CharacterSummary>, StoreError> {
        self.write(move |db| {
            let mut seen = BTreeSet::new();
            owners
                .into_iter()
                .map(|(id, owner)| {
                    if !seen.insert(id) {
                        return Err(StoreError::InvalidTransaction.into());
                    }
                    edit(db, owner, id, |hero| {
                        hero.award_battle_reward(xp, kamas, region)
                    })
                })
                .collect()
        })
        .await
    }
}
