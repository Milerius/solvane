//! Personal dungeon grants and difficulty terms.
use super::{Character, DungeonWrite, INVALID, SILENT_CRYPT, Serialize, StoreError, progress};

const TOKEN: &str = "token_boss_relic";

// Preserve the one-in-fifty draw for legacy runs. Accept exactly five
// representatives per result and discard the last six byte values.
pub(super) fn legacy_draw(
    mut next: impl FnMut() -> rusqlite::Result<[u8; 1]>,
) -> rusqlite::Result<u8> {
    loop {
        let [byte] = next()?;
        if byte < 250 {
            return Ok(byte % 50);
        }
    }
}

#[cfg(test)]
#[test]
fn legacy_roll_has_equal_weight_and_propagates_a_failed_redraw() -> rusqlite::Result<()> {
    let mut counts = [0; 50];
    for n in 0..250 {
        let draw = legacy_draw(|| Ok([n]))?;
        counts[usize::from(draw)] += 1;
    }
    assert_eq!(counts, [5; 50]);
    let mut tail = (250..=255).chain([49]);
    let mut next = || {
        tail.next()
            .map(|n| [n])
            .ok_or(rusqlite::Error::QueryReturnedNoRows)
    };
    assert_eq!(legacy_draw(&mut next)?, 49);
    assert!(legacy_draw(next).is_err());
    Ok(())
}

/// Percent of base replay XP and Sunmarks for a paid tier.
pub fn reward_percent(tier: u8) -> Option<u32> {
    match tier {
        1 => Some(140),
        2 => Some(175),
        3 => Some(210),
        _ => None,
    }
}

/// Tier scaling in quarters. Objective credit applies to one track only.
pub fn track_percent(tier: u8, bonus: bool) -> u32 {
    100 + 25 * (u32::from(tier.saturating_sub(1)) + u32::from(bonus))
}

/// Stable equipment order for the two Resonance chests.
pub fn rare_pool(crypt: bool) -> [&'static str; 2] {
    if crypt {
        ["helm_astral_crown", "offhand_spirit_orb"]
    } else {
        ["helm_ranger_hood", "offhand_sun_buckler"]
    }
}

fn grant(hero: &mut Character, item: &str, n: u32) -> Result<(), StoreError> {
    let count = hero.inventory.entry(item.into()).or_default();
    *count = count.checked_add(n).ok_or(StoreError::RewardOverflow)?;
    Ok(())
}

/// Room guests leave their material beside a paid chest. One line per item.
fn guests(mob: u8, items: &mut Vec<(String, u32)>, wins: impl Fn(usize) -> bool) {
    for (slot, row) in crate::SOURCES.iter().enumerate() {
        if row.4 != "room" || !row.2.contains(&mob) || !wins(slot) {
            continue;
        }
        if let Some((_, n)) = items.iter_mut().find(|(item, _)| item == row.5) {
            *n += 1;
        } else {
            items.push((row.5.into(), 1));
        }
    }
}

#[cfg(test)]
#[test]
fn room_guests_merge_their_spoils_and_stay_out_of_the_crypt() {
    let mut items = vec![("mat_ley_herb".to_owned(), 4)];
    guests(SILENT_CRYPT, &mut items, |_| true);
    guests(16, &mut items, |_| false);
    assert_eq!(items.len(), 1);
    guests(16, &mut items, |_| true);
    let list: Vec<_> = items.iter().map(|(k, n)| (k.as_str(), *n)).collect();
    assert_eq!(
        list,
        [
            ("mat_ley_herb", 4),
            ("mat_tally_brass", 1),
            ("mat_reef_thread", 1),
            ("mat_amber_shard", 2)
        ]
    );
}

/// Personal final grant, retained for chest reads after disconnect.
#[derive(Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Chest {
    /// Dungeon ID.
    pub mob: u8,
    /// Difficulty.
    pub tier: u8,
    /// XP before level rollover.
    pub xp: u32,
    /// Credited currency.
    pub sunmarks: u64,
    /// Item IDs and deltas.
    pub items: Vec<(String, u32)>,
}

impl DungeonWrite {
    pub(super) fn reward(
        &self,
        hero: &mut Character,
        plan: Option<&crate::drops::Plan>,
    ) -> Result<Chest, StoreError> {
        let mut chest = Chest {
            mob: self.mob,
            tier: self.tier,
            xp: 0,
            sunmarks: 0,
            items: vec![],
        };
        let crypt = self.mob == SILENT_CRYPT;
        if self.tier == 0 {
            if crypt {
                hero.milestones.insert("dawnbreak_crypt_won".into(), 1);
                hero.milestones.insert("dawnbreak_crypt_clear".into(), 1);
                hero.milestones
                    .insert("quest_done:dawnbreak_crypt_clear".into(), 1);
                chest.xp = 125;
                chest.sunmarks = 40;
                chest.items.push(("cloak_rune_pack".into(), 1));
            } else {
                hero.milestones.insert("belfry_cleared".into(), 1);
                hero.milestones.insert("belfry_room_clear".into(), 3);
                let wins = hero
                    .milestones
                    .get("battle_wins")
                    .copied()
                    .unwrap_or_default();
                let pick = auth::deterministic_loot_drop(
                    0,
                    u64::from(wins),
                    &hero.inventory.keys().cloned().collect(),
                );
                chest.items.push((pick.into(), 1));
            }
        } else {
            if let super::RunEvent::Clear {
                challenge, loot, ..
            } = self.event
            {
                self.resonance(hero, &mut chest, challenge, loot);
            } else {
                self.legacy_chest(hero, &mut chest)?;
            }
            let cleared = hero
                .milestones
                .entry(progress(self.mob).into())
                .or_default();
            *cleared = (*cleared).max(u32::from(self.tier));
        }
        if let Some(p) = plan {
            chest.items.retain(|(item, _)| p.awards(hero.id, item));
            if self.tier > 0 {
                guests(self.mob, &mut chest.items, |slot| p.wins(hero.id, slot));
            }
        }
        hero.award_quest_reward(chest.xp, chest.sunmarks)?;
        for (item, n) in &chest.items {
            grant(hero, item, *n)?;
        }
        Ok(chest)
    }

    fn resonance(&self, hero: &mut Character, chest: &mut Chest, challenge: bool, loot: bool) {
        let crypt = self.mob == SILENT_CRYPT;
        chest.xp =
            (if crypt { 120 } else { 300 }) * track_percent(self.tier, challenge && !loot) / 100;
        let base = if crypt { 2 } else { 4 };
        let quarters = hero
            .milestones
            .entry(format!("_success:quarters:{}", self.mob))
            .or_default();
        let extra = *quarters % 4 + base * (track_percent(self.tier, challenge && loot) - 100) / 25;
        *quarters = extra % 4;
        let pool = rare_pool(crypt);
        let start = usize::from((self.run ^ hero.id.0) & 1 != 0);
        let pick = if hero.inventory.contains_key(pool[start])
            && !hero.inventory.contains_key(pool[1 - start])
        {
            1 - start
        } else {
            start
        };
        chest.items = vec![
            ("mat_ley_herb".into(), base + extra / 4),
            (TOKEN.into(), 1),
            (pool[pick].into(), 1),
            (
                if crypt {
                    "mat_echo_shell"
                } else {
                    "mat_muted_bronze"
                }
                .into(),
                1,
            ),
        ];
        if self.tier >= 2 {
            for (id, _, _, _) in crate::CHEST_MATERIALS {
                chest.items.push((id.into(), 1));
            }
        }
    }

    fn legacy_chest(&self, hero: &Character, chest: &mut Chest) -> Result<(), StoreError> {
        let crypt = self.mob == SILENT_CRYPT;
        let percent = reward_percent(self.tier).ok_or(INVALID)?;
        chest.xp = (if crypt { 120 } else { 300 }) * percent / 100;
        chest.sunmarks = 40 * u64::from(percent) / 100;
        let mut tokens = u32::from(self.tier);
        chest
            .items
            .push(("mat_ley_herb".into(), if crypt { 2 } else { 4 }));
        if self.tier >= 2 {
            for (id, _, _, _) in crate::CHEST_MATERIALS {
                chest.items.push((id.into(), 1));
            }
        }
        if self.tier == 3 {
            if let Some(piece) = crate::EQUIPMENT_SETS[3]
                .pieces
                .into_iter()
                .find(|item| !hero.inventory.contains_key(*item))
            {
                chest.items.push((piece.into(), 1));
            } else {
                tokens += 1;
            }
        }
        chest.items.push((TOKEN.into(), tokens));
        Ok(())
    }
}
