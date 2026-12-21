//! Station recipes and durable profession progress. All mutations share the
//! reactor's per-command savepoint with their corresponding inventory changes.
use crate::sql::CachedSql;
use crate::{DbReactor, DbResult, gameplay::edit, repository::character};
use auth::{Character, CharacterSummary, StoreError};
use kernel::{AccountId, CharId};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

/// Display order is also the persistent ID order.
pub const PROFESSION_NAMES: [&str; 4] = ["Harvester", "Alchemist", "Artificer", "Runesmith"];

/// XP is the remainder towards the next level. Max-level XP is zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, serde::Deserialize)]
pub struct Profession {
    /// Index in the profession catalog.
    pub profession_id: u8,
    /// Current level, one to twenty.
    pub level: u8,
    /// Unspent progress.
    pub xp: u16,
}

impl Profession {
    fn gain(&mut self, amount: u16) {
        self.xp = self.xp.saturating_add(amount);
        while self.level < 20 && self.xp >= 100 * u16::from(self.level) {
            self.xp -= 100 * u16::from(self.level);
            self.level += 1;
        }
        if self.level == 20 {
            self.xp = 0;
        }
    }
}

fn progress(db: &Connection, id: CharId) -> DbResult<[Profession; 4]> {
    let mut list = [0, 1, 2, 3].map(|profession_id| Profession {
        profession_id,
        level: 1,
        xp: 0,
    });
    let mut stmt = db.prepare_cached(
        "SELECT profession_id,level,xp FROM character_professions WHERE char_id=?",
    )?;
    for row in stmt.query_map([id.0], |row| {
        Ok(Profession {
            profession_id: row.get(0)?,
            level: row.get(1)?,
            xp: row.get(2)?,
        })
    })? {
        let p = row?;
        *list
            .get_mut(usize::from(p.profession_id))
            .ok_or(StoreError::InvalidTransaction)? = p;
    }
    Ok(list)
}

pub(super) fn award(db: &Connection, id: CharId, job: u8, xp: u16) -> DbResult<Profession> {
    let mut p = progress(db, id)?[usize::from(job)];
    p.gain(xp);
    db.prepare_cached(
        "INSERT INTO character_professions(char_id,profession_id,level,xp) VALUES(?,?,?,?)
        ON CONFLICT(char_id,profession_id) DO UPDATE SET level=excluded.level,xp=excluded.xp",
    )?
    .execute(params![id.0, job, p.level, p.xp])?;
    if job == 0 && p.level >= 5 {
        crate::achievements::unlock(db, id, "harvester")?;
    }
    Ok(p)
}

/// Output and quantities are chosen exclusively by the server.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Recipe {
    /// Stable recipe key.
    pub recipe_id: &'static str,
    /// Exported stand index.
    pub station_id: u8,
    /// Award recipient.
    pub profession_id: u8,
    /// Required profession level.
    pub minimum_level: u8,
    /// Profession experience per craft.
    pub xp: u16,
    /// Required material IDs and counts.
    pub ingredients: [(&'static str, u32); 2],
    /// One unit minted per order.
    pub output: &'static str,
}

#[path = "family.rs"]
mod family;
pub use family::FAMILY_RECIPES;
const HERB: &str = "mat_ley_herb";
const PEARL: &str = "mat_tide_pearl";
const SHARD: &str = "mat_amber_shard";

/// Bound chest materials substitute one for one after ordinary stock runs out.
/// Entries are (item, display name, rarity, ordinary ingredient).
pub const CHEST_MATERIALS: [(&str, &str, &str, &str); 2] = [
    ("mat_resonant_pearl", "Resonant Pearl", "uncommon", PEARL),
    ("mat_chiming_amber", "Chiming Amber", "rare", SHARD),
];
const fn recipe(
    output: &'static str,
    station_id: u8,
    profession_id: u8,
    first: (&'static str, u32),
    second: (&'static str, u32),
) -> Recipe {
    Recipe {
        recipe_id: output,
        station_id,
        profession_id,
        ingredients: [first, second],
        output,
        xp: 40,
        minimum_level: if profession_id == 0 { 2 } else { 1 },
    }
}

/// New non-equippable items. Gear retains its original socket and model ID.
pub const WORKSHOP_ITEMS: [(&str, &str, &str); 5] = [
    ("key_silent_crypt", "Silent Crypt Key", "key"),
    ("key_bell_belfry", "Bell Belfry Key", "key"),
    ("tonic_sundew", "Sun-Dew Field Tonic", "tonic"),
    ("tonic_saltleaf", "Saltleaf Tonic", "tonic"),
    ("token_boss_relic", "Boss Relic Token", "token"),
];

/// All twelve socket models are craftable alongside two keys and two tonics.
#[rustfmt::skip]
pub const WORKSHOP_RECIPES: [Recipe;16] = [
    recipe("tonic_sundew",0,1,(HERB,2),(PEARL,1)),
    recipe("cloak_warden_cape",1,2,(HERB,3),(SHARD,1)),
    recipe("helm_ranger_hood",1,2,(HERB,3),(PEARL,1)),
    recipe("weapon_astral_staff",2,3,(HERB,2),(PEARL,3)),
    recipe("offhand_aegis_tower",2,2,(SHARD,3),(HERB,1)),
    recipe("key_silent_crypt",3,3,(SHARD,2),(PEARL,1)),
    recipe("helm_astral_crown",3,3,(PEARL,3),(SHARD,2)),
    recipe("weapon_bell_hammer",4,2,(SHARD,3),(HERB,2)),
    recipe("weapon_crescent_blades",4,2,(SHARD,3),(PEARL,2)),
    recipe("helm_sun_crest",4,2,(SHARD,2),(HERB,1)),
    recipe("key_bell_belfry",4,3,(SHARD,3),(PEARL,3)),
    recipe("cloak_guild_mantle",5,2,(HERB,3),(PEARL,2)),
    recipe("cloak_rune_pack",5,3,(HERB,4),(SHARD,3)),
    recipe("offhand_sun_buckler",6,2,(PEARL,2),(SHARD,2)),
    recipe("offhand_spirit_orb",6,3,(PEARL,3),(HERB,2)),
    recipe("tonic_saltleaf",6,0,(HERB,3),(PEARL,2)),
];

/// Island stand families accepted at each mainland landmark.
pub const FAMILIES: [&[u8]; 3] = [&[1, 3, 4], &[0, 6], &[2, 5]];

impl Recipe {
    /// Resolve a global station ID without trusting a client-supplied family.
    pub fn accepts(&self, station: u8) -> bool {
        self.station_id == station
            || station
                .checked_sub(7)
                .and_then(|i| FAMILIES.get(usize::from(i)))
                .is_some_and(|families| families.contains(&self.station_id))
    }
}

fn receipt(
    db: &Connection,
    id: CharId,
    recipe: &str,
    station: u8,
    request: u64,
) -> DbResult<Option<(CharacterSummary, Profession)>> {
    if request == 0 {
        return Err(StoreError::InvalidTransaction.into());
    }
    let Some((s, r, data)) = db
        .row_cached(
            "SELECT station,recipe,receipt FROM workshop_orders WHERE char_id=? AND request_id=?",
            params![id.0, request.to_string()],
            |r| {
                Ok((
                    r.get::<_, u8>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?
    else {
        return Ok(None);
    };
    if s != station || r != recipe {
        return Err(StoreError::InvalidTransaction.into());
    }
    Ok(Some(serde_json::from_str(&data)?))
}

fn consume(hero: &mut Character, item: &str, qty: u32) -> Result<(), StoreError> {
    // The three one-time lessons share stacks with renewable materials.
    let bit = match item {
        HERB => 1,
        PEARL => 2,
        SHARD => 4,
        _ => return crate::dungeon::debit(hero, item, qty),
    };
    let samples = hero
        .milestones
        .get("dawnbreak_sample_mask")
        .copied()
        .unwrap_or_default();
    let reserved = samples & bit != 0 && hero.milestones.get("quest_done:Q0.4") != Some(&1);
    let available = hero
        .inventory
        .get(item)
        .copied()
        .unwrap_or_default()
        .saturating_sub(u32::from(reserved));
    let regular = available.min(qty);
    if regular < qty {
        let (replacement, _, _, _) = CHEST_MATERIALS
            .into_iter()
            .find(|m| m.3 == item)
            .ok_or(StoreError::ItemNotOwned)?;
        crate::dungeon::debit(hero, replacement, qty - regular)?;
    }
    if regular > 0 {
        crate::dungeon::debit(hero, item, regular)?;
    }
    Ok(())
}

impl DbReactor {
    /// Absent rows on a legacy character start at level one.
    pub async fn professions(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<[Profession; 4], StoreError> {
        self.read(move |db| {
            character(db, owner, id, false)?;
            progress(db, id)
        })
        .await
    }

    /// The room verifies physical reach. Recheck recipe binding, ownership and
    /// quantities on the writer before publishing either the item or the XP.
    pub async fn craft(
        &self,
        owner: AccountId,
        id: CharId,
        recipe_id: String,
        station: u8,
    ) -> Result<(CharacterSummary, Profession), StoreError> {
        self.craft_order(owner, id, recipe_id, station, None).await
    }

    /// Check a durable receipt before requiring the actor to return to the stand.
    pub async fn order_receipt(
        &self,
        owner: AccountId,
        id: CharId,
        recipe: String,
        station: u8,
        request: u64,
    ) -> Result<Option<(CharacterSummary, Profession)>, StoreError> {
        self.read(move |db| {
            character(db, owner, id, false)?;
            receipt(db, id, &recipe, station, request)
        })
        .await
    }

    /// An optional legacy order ID is absent only on pre-Act I adapters.
    pub async fn craft_order(
        &self,
        owner: AccountId,
        id: CharId,
        recipe_id: String,
        station: u8,
        request: Option<u64>,
    ) -> Result<(CharacterSummary, Profession), StoreError> {
        self.write(move |db| {
            character(db, owner, id, false)?;
            if let Some(req) = request
                && let Some(reply) = receipt(db, id, &recipe_id, station, req)?
            {
                return Ok(reply);
            }
            crate::dungeon::require_idle(db, id)?;
            let recipe = WORKSHOP_RECIPES
                .iter()
                .chain(FAMILY_RECIPES.iter())
                .find(|r| r.recipe_id == recipe_id && r.accepts(station))
                .ok_or(StoreError::UnknownRecipe)?;
            if progress(db, id)?[usize::from(recipe.profession_id)].level < recipe.minimum_level {
                return Err(StoreError::InvalidTransaction.into());
            }
            let sheet = edit(db, owner, id, |hero| {
                if recipe_id.contains('/') {
                    let gear = crate::GEAR
                        .iter()
                        .find(|g| g.id == recipe.output)
                        .ok_or(StoreError::InvalidItem)?;
                    if hero.level < gear.level
                        || (gear.rarity_id >= 5 && hero.inventory.contains_key(gear.id))
                        || (matches!(gear.code, 35 | 36)
                            && hero
                                .milestones
                                .get("belfry_tier")
                                .copied()
                                .unwrap_or_default()
                                == 0)
                    {
                        return Err(StoreError::InvalidTransaction);
                    }
                }
                for (item, qty) in recipe.ingredients {
                    if qty == 0 {
                        continue;
                    }
                    consume(hero, item, qty)?;
                }
                let count = hero.milestones.entry("_success:crafts".into()).or_default();
                *count = count.saturating_add(1);
                let output = hero.inventory.entry(recipe.output.into()).or_default();
                *output = output.checked_add(1).ok_or(StoreError::RewardOverflow)?;
                Ok(())
            })?;
            let job = award(db, id, recipe.profession_id, recipe.xp)?;
            if let Some(req) = request {
                db.execute_cached(
                    "INSERT INTO workshop_orders VALUES(?,?,?,?,?)",
                    params![
                        id.0,
                        req.to_string(),
                        station,
                        recipe_id,
                        serde_json::to_string(&(&sheet, job))?
                    ],
                )?;
            }
            Ok((sheet, job))
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basic_recipe_ids_and_requirements_are_stable_across_all_stands() {
        for r in WORKSHOP_RECIPES {
            let [first, second] = r.ingredients;
            let made = recipe(r.output, r.station_id, r.profession_id, first, second);
            assert_eq!(made.recipe_id, r.output);
            assert_eq!(made.ingredients, r.ingredients);
            assert_eq!(made.xp, 40);
            assert_eq!(
                made.minimum_level,
                if r.output == "tonic_saltleaf" { 2 } else { 1 }
            );
            assert!(made.accepts(r.station_id));
            assert_eq!((7..10).filter(|s| made.accepts(*s)).count(), 1);
            assert!(!made.accepts(10));
        }
    }

    #[tokio::test]
    async fn lookup_requires_exact_order_owner_stand_and_recipe()
    -> Result<(), Box<dyn std::error::Error>> {
        let db = DbReactor::in_memory()?;
        let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
        let (other, _) = db.create_guest(2, "Sage".into(), [0; 12], None).await?;
        let lookup = |owner, key: &str, station, request| {
            db.order_receipt(owner, c, key.into(), station, request)
        };
        let name = "tonic_sundew";
        assert!(lookup(a, name, 0, 1).await?.is_none());
        assert!(lookup(a, name, 0, 0).await.is_err());
        db.story_action(a, c, |hero| {
            hero.inventory.insert(HERB.into(), 2);
            hero.inventory.insert(PEARL.into(), 1);
            Ok(())
        })
        .await?;
        let (hero, job) = db.craft_order(a, c, name.into(), 0, Some(1)).await?;
        let (replay, stored) = lookup(a, name, 0, 1).await?.ok_or("lost receipt")?;
        assert_eq!(hero.inventory, replay.inventory);
        assert_eq!(stored, job);
        assert!(lookup(a, name, 8, 1).await.is_err());
        assert!(lookup(a, "tonic_saltleaf", 0, 1).await.is_err());
        assert!(lookup(other, name, 0, 1).await.is_err());
        db.close().await?;
        Ok(())
    }

    #[test]
    fn level_cost_rolls_over_and_caps() {
        let mut job = Profession {
            profession_id: 0,
            level: 1,
            xp: 80,
        };
        job.gain(40);
        assert_eq!((job.level, job.xp), (2, 20));
        job.gain(180);
        assert_eq!((job.level, job.xp), (3, 0));
        job.gain(19000);
        job.gain(40);
        assert_eq!((job.level, job.xp), (20, 0));
    }
}
