//! Battle rewards, level progression and idempotent altar purchases.

use super::{AccountStore, Character, CharacterSummary, MAX_PROCESSED_TXS, StoreError};
use crate::CRAFT_RECIPES;
use kernel::{AccountId, CharId, RegionId};

impl AccountStore {
    /// Apply a single server-computed victory to a globally unique character.
    /// Check all counters before publishing any change. At the level cap XP is capped too.
    pub fn award_battle_reward(
        &mut self,
        char_id: CharId,
        xp: u32,
        kamas: u64,
        region_seal: RegionId,
    ) -> Result<&Character, StoreError> {
        let hero = self
            .accounts
            .values_mut()
            .flat_map(|a| &mut a.characters)
            .find(|c| c.id == char_id)
            .ok_or(StoreError::UnknownCharacter)?;
        hero.award_battle_reward(xp, kamas, region_seal)?;
        Ok(hero)
    }

    /// Spend both prices and record the unlock and retry result as one edit.
    /// Use the same single-writer snapshot commit as for battle awards.
    pub fn craft_recipe(
        &mut self,
        account_id: AccountId,
        char_id: CharId,
        recipe_id: &str,
        tx_id: &str,
    ) -> Result<CharacterSummary, StoreError> {
        self.character_mut(account_id, char_id)?
            .craft_recipe(recipe_id, tx_id)
    }
}

impl Character {
    /// Apply a victory, its regional drop and all earned points atomically.
    pub fn award_battle_reward(
        &mut self,
        xp: u32,
        kamas: u64,
        region_seal: RegionId,
    ) -> Result<(), StoreError> {
        let total = self.seals[region_seal as usize]
            .checked_add(1)
            .ok_or(StoreError::RewardOverflow)?;
        let wins = self
            .milestones
            .get("battle_wins")
            .copied()
            .unwrap_or_default()
            .checked_add(1)
            .ok_or(StoreError::RewardOverflow)?;
        let owned = self.inventory.keys().cloned().collect();
        let drop_id = crate::deterministic_loot_drop(region_seal as u8, u64::from(wins), &owned);
        let qty = self
            .inventory
            .get(drop_id)
            .copied()
            .unwrap_or_default()
            .checked_add(1)
            .ok_or(StoreError::RewardOverflow)?;
        self.award_quest_reward(xp, kamas)?;
        self.inventory.insert(drop_id.to_owned(), qty);
        self.milestones.insert("battle_wins".into(), wins);
        self.seals[region_seal as usize] = total;
        Ok(())
    }

    /// Apply XP, level points and Sunmarks atomically without a patrol win or seal.
    pub fn award_quest_reward(&mut self, xp: u32, sunmarks: u64) -> Result<(), StoreError> {
        let balance = self
            .kamas
            .checked_add(sunmarks)
            .ok_or(StoreError::RewardOverflow)?;
        let mut remaining = u64::from(self.xp) + u64::from(xp);
        let mut level = self.level;
        while level < u16::MAX {
            let cost = u64::from(sim_math::xp_for_next_level(level));
            if remaining < cost {
                break;
            }
            remaining -= cost;
            level += 1;
        }
        let points = (level - self.level)
            .checked_mul(5)
            .and_then(|gain| self.allocated_stats.unspent_points.checked_add(gain))
            .ok_or(StoreError::RewardOverflow)?;
        self.allocated_stats.unspent_points = points;
        self.level = level;
        self.xp = u32::try_from(remaining).unwrap_or(u32::MAX);
        self.kamas = balance;
        Ok(())
    }

    /// Purchase an altar reward once per transaction key.
    pub fn craft_recipe(
        &mut self,
        recipe_id: &str,
        tx_id: &str,
    ) -> Result<CharacterSummary, StoreError> {
        let hero = self;
        if tx_id.trim().is_empty() || tx_id.len() > 128 || tx_id.contains(char::is_control) {
            return Err(StoreError::InvalidTransaction);
        }
        if hero.processed_txs.iter().any(|key| key == tx_id) {
            return Ok(hero
                .craft_receipts
                .get(tx_id)
                .cloned()
                .unwrap_or_else(|| CharacterSummary::from(&*hero)));
        }
        let recipe = CRAFT_RECIPES
            .iter()
            .find(|r| r.id == recipe_id)
            .ok_or(StoreError::UnknownRecipe)?;
        if hero.unlocked_charms.iter().any(|id| id == recipe.id) {
            return Err(StoreError::AlreadyUnlocked);
        }
        let seals = &mut hero.seals[recipe.region as usize];
        let remaining = seals
            .checked_sub(recipe.seal_cost)
            .ok_or(StoreError::InsufficientFunds)?;
        let (balance, _) = sim_math::transfer_kamas(hero.kamas, 0, recipe.kamas_cost)
            .ok_or(StoreError::InsufficientFunds)?;

        *seals = remaining;
        hero.kamas = balance;
        hero.unlocked_charms.push(recipe.id.to_owned());
        if hero.processed_txs.len() == MAX_PROCESSED_TXS {
            let oldest = hero.processed_txs.remove(0);
            hero.craft_receipts.remove(&oldest);
        }
        hero.processed_txs.push(tx_id.to_owned());
        let forged = hero.milestones.entry("charm_forged".into()).or_default();
        *forged = forged.saturating_add(1);
        let summary = CharacterSummary::from(&*hero);
        hero.craft_receipts
            .insert(tx_id.to_owned(), summary.clone());
        Ok(summary)
    }
}
