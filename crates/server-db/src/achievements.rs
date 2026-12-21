//! Completion evidence is produced only by trusted room and writer commands.
use crate::sql::CachedSql;
use crate::{DbReactor, DbResult, gameplay::edit, repository::character};
use auth::{Character, CharacterSummary, StoreError};
use kernel::{AccountId, CharId};
use rusqlite::{Connection, params};
use serde::Serialize;

/// Family indices for `MobKind` codes 0 through 16.
pub const FAMILY_BY_KIND: [usize; 17] = [3, 4, 1, 2, 2, 1, 1, 0, 0, 0, 2, 2, 3, 3, 4, 1, 3];

/// Evidence recorded with the same savepoint as personal battle loot.
#[derive(Clone, Copy, Debug, Default, Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent combat facts can co-occur"
)]
pub struct CombatCredit {
    /// Species defeated by the party.
    pub species: u32,
    /// Defeated a named champion.
    pub archmonster: bool,
    /// This hero landed a rear hit.
    pub backstab: bool,
    /// Cooperative victory.
    pub group: bool,
    /// Objective completed.
    pub challenge: bool,
}
impl CombatCredit {
    pub(crate) fn apply(self, h: &mut Character) {
        *h.milestones.entry("_success:species".into()).or_default() |= self.species;
        for (earned, id) in [
            (self.archmonster, "archmonster"),
            (self.group, "group"),
            (self.backstab, "backstab"),
            (self.challenge, "challenges"),
        ] {
            if earned {
                let n = h.milestones.entry(format!("_success:{id}")).or_default();
                *n = n.saturating_add(1);
            }
        }
    }
}

/// Public Success definition.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Achievement {
    /// Immutable receipt identifier.
    pub id: &'static str,
    /// Index tab.
    pub category: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Exact requirement.
    pub description: &'static str,
    /// Score awarded at claim.
    pub points: u32,
    /// Experience.
    pub xp: u32,
    /// Currency.
    pub sunmarks: u64,
    /// Cosmetic title.
    pub title: Option<&'static str>,
}

const fn success(
    id: &'static str,
    category: &'static str,
    name: &'static str,
    description: &'static str,
    points: u32,
    title: Option<&'static str>,
) -> Achievement {
    Achievement {
        id,
        category,
        name,
        description,
        points,
        xp: points * 2,
        sunmarks: points as u64,
        title,
    }
}

/// Definitions are private to the server build.
#[rustfmt::skip]
pub const ACHIEVEMENTS:[Achievement;23]=[
    success("districts","exploration","Seven Bells","Visit a landmark in every Dawnbreak district.",25,Some("Isle Cartographer")),
    success("valdoria","exploration","First Footing","Reach Valdoria.",5,None),
    success("solmere","exploration","Salt on the Wind","Reach Solmere.",10,None),
    success("aethelwood","exploration","Under the Canopy","Reach Aethelwood.",10,None),
    success("skiff","exploration","Skyfarer","Ride the Dawn-Skiff to the mainland.",10,Some("Skyfarer")),
    success("prologue","chronicles","Dawn-Skiff Certification","Finish the Dawnbreak prologue.",15,None),
    success("errands","chronicles","Helping Hands","Complete five side errands.",20,Some("Good Neighbor")),
    success("act1","chronicles","Third Knock","Finish the mainland Chronicle through Q3.1.",40,Some("Hand Under the Bell")),
    success("group","combat","In Concert","Win with another hero.",10,None),
    success("backstab","combat","Backstabber","Land a rear strike and win the encounter.",15,Some("Shadowstep")),
    success("challenges","combat","Three Challenges","Win three fights with their objectives complete.",20,None),
    success("archmonster","combat","Archmonster Hunter","Defeat a named golden champion.",30,Some("Gilded Hunter")),
    success("sun_meadow","combat","Family Completion: Sun-Meadow Kin","Defeat every Sun-Meadow species.",15,None),
    success("briar_thorn","combat","Family Completion: Briar-Thorn Brood","Defeat every Briar-Thorn species.",20,None),
    success("hollow","combat","Family Completion: Hollow Bell-Echoes","Defeat every Hollow Bell-Echo species.",20,None),
    success("clockwork","combat","Family Completion: Clockwork Belfry Wardens","Defeat every Clockwork species.",30,None),
    success("salt_reef","combat","Family Completion: Salt-Reef Lurkers","Defeat every Salt-Reef species.",25,None),
    success("crypt","dungeons","Silent Crypt","Clear all three Crypt chambers.",20,Some("Keeper of Silence")),
    success("belfry","dungeons","Belfry Archon","Defeat the Bell-Archon.",35,Some("Chimebreaker")),
    success("resonance","dungeons","Perfect Resonance","Clear a tier 3 descent.",50,Some("Resonant")),
    success("harvester","professions","Seasoned Harvester","Reach Harvester level five.",10,None),
    success("crafts","professions","Workshop Regular","Complete five workshop orders.",15,None),
    success("panoply","professions","3pc Panoply","Equip three distinct pieces of one set.",20,Some("Outfitter")),
];

/// Durable progress for one catalog row.
#[derive(Serialize)]
pub struct Success {
    /// Server rewards and completion conditions.
    #[serde(flatten)]
    pub achievement: Achievement,
    /// Unix time of first completion.
    pub unlocked_at: Option<i64>,
    /// All rewards have been paid.
    pub claimed: bool,
}

pub(super) fn unlock(db: &Connection, id: CharId, key: &str) -> DbResult<()> {
    db.prepare_cached(
        "INSERT INTO character_achievements(char_id,achievement_id,unlocked_at)
        VALUES(?,?,unixepoch()) ON CONFLICT(char_id,achievement_id) DO NOTHING",
    )?
    .execute(params![id.0, key])?;
    Ok(())
}

pub(super) fn evaluate(db: &Connection, h: &Character) -> DbResult<()> {
    let n = |k: &str| h.milestones.get(k).copied().unwrap_or_default();
    let visits = n("_success:visits");
    let errands = h
        .milestones
        .iter()
        .filter(|(k, v)| k.starts_with("quest_done:Q") && k.contains(".S") && **v != 0)
        .count();
    let species = n("_success:species");
    for (i, key) in [
        "sun_meadow",
        "briar_thorn",
        "hollow",
        "clockwork",
        "salt_reef",
    ]
    .iter()
    .enumerate()
    {
        if FAMILY_BY_KIND
            .iter()
            .enumerate()
            .all(|(k, &family)| family != i || species & (1 << k) != 0)
        {
            unlock(db, h.id, key)?;
        }
    }
    for (key, earned) in [
        ("districts", visits & 127 == 127),
        ("valdoria", visits & 128 != 0),
        ("solmere", visits & 256 != 0),
        ("aethelwood", visits & 512 != 0),
        ("skiff", n("dawnbreak_board_skiff") > 0),
        ("prologue", n("quest_done:Q0.5") > 0),
        ("act1", n("quest_done:Q3.1") > 0),
        ("errands", errands >= 5),
        ("group", n("_success:group") > 0),
        ("backstab", n("_success:backstab") > 0),
        ("archmonster", n("_success:archmonster") > 0),
        ("challenges", n("_success:challenges") >= 3),
        ("crypt", n("dawnbreak_crypt_clear") > 0),
        ("belfry", n("belfry_cleared") > 0),
        (
            "resonance",
            n("dawnbreak_crypt_tier").max(n("belfry_tier")) >= 3,
        ),
        ("crafts", n("_success:crafts") >= 5),
        (
            "panoply",
            crate::equipped_sets(h.equipment_bytes).any(|(_, count)| count == 3),
        ),
    ] {
        if earned {
            unlock(db, h.id, key)?;
        }
    }
    Ok(())
}

fn active_title(db: &Connection, id: CharId) -> DbResult<Option<String>> {
    Ok(db.column_cached(
        "SELECT active_title FROM characters WHERE char_id=?",
        [id.0],
    )?)
}

impl DbReactor {
    /// Check ownership, a catalog match and its paid receipt in one savepoint.
    pub async fn set_active_title(
        &self,
        owner: AccountId,
        id: CharId,
        title: Option<String>,
    ) -> Result<Option<String>, StoreError> {
        self.write(move |db| {
            if !db.prepare_cached("SELECT 1 FROM characters WHERE char_id=? AND account_id=?")?
                .exists(params![id.0, owner.0])? {
                return Err(StoreError::UnknownCharacter.into());
            }
            if let Some(name) = title.as_deref() {
                let grant = ACHIEVEMENTS.iter()
                    .find(|row| row.title == Some(name))
                    .ok_or(StoreError::InvalidTransaction)?;
                if !db.prepare_cached(
                    "SELECT 1 FROM character_achievements WHERE char_id=? AND achievement_id=? AND claimed=1",
                )?.exists(params![id.0,grant.id])? {
                    return Err(StoreError::InvalidTransaction.into());
                }
            }
            db.prepare_cached("UPDATE characters SET active_title=? WHERE char_id=? AND account_id=?")?
                .execute(params![title,id.0,owner.0])?;
            Ok(title)
        }).await
    }

    /// Backfill existing saves and return the full catalog, including locked rows.
    pub async fn achievements(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<Vec<Success>, StoreError> {
        self.achievement_ledger(owner, id)
            .await
            .map(|(rows, _)| rows)
    }

    /// Read all claims and the equipped title in the same writer snapshot.
    pub async fn achievement_ledger(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<(Vec<Success>, Option<String>), StoreError> {
        self.write(move |db| {
            let h = character(db,owner,id,false)?;
            evaluate(db,&h)?;
            let mut query = db.prepare_cached(
                "SELECT achievement_id,unlocked_at,claimed FROM character_achievements WHERE char_id=?",
            )?;
            let mut rows = query.query([id.0])?;
            let mut result = ACHIEVEMENTS.map(|achievement| Success {
                achievement, unlocked_at:None, claimed:false,
            });
            while let Some(row) = rows.next()? {
                let key:String = row.get(0)?;
                if let Some(s) = result.iter_mut().find(|s|s.achievement.id==key) {
                    s.unlocked_at = Some(row.get(1)?);
                    s.claimed = row.get(2)?;
                }
            }
            Ok((result.into(), active_title(db, id)?))
        }).await
    }

    /// Conditional update and progression grant share one writer savepoint.
    pub async fn claim_achievement(
        &self,
        owner: AccountId,
        id: CharId,
        key: String,
    ) -> Result<(CharacterSummary, bool), StoreError> {
        self.write(move |db| {
            let reward = ACHIEVEMENTS
                .iter()
                .find(|a| a.id == key)
                .ok_or(StoreError::InvalidTransaction)?;
            let h = character(db, owner, id, false)?;
            evaluate(db, &h)?;
            let args = params![id.0, key];
            let paid = db.execute_cached(
                "UPDATE character_achievements SET claimed=1
                 WHERE char_id=? AND achievement_id=? AND claimed=0",
                args,
            )?;
            if paid == 0 {
                if !db
                    .prepare_cached(
                        "SELECT 1 FROM character_achievements WHERE char_id=? AND achievement_id=?",
                    )?
                    .exists(args)?
                {
                    return Err(StoreError::InvalidTransaction.into());
                }
                return Ok((crate::builds::project(db, &h)?.sheet, false));
            }
            let sheet = edit(db, owner, id, |hero| {
                hero.award_quest_reward(reward.xp, reward.sunmarks)
            })?;
            Ok((sheet, true))
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_achievement_has_a_unique_id_and_conserves_the_catalog_reward_ratio() {
        let mut keys = std::collections::BTreeSet::new();
        for a in ACHIEVEMENTS {
            assert!(keys.insert(a.id));
            let row = success(a.id, a.category, a.name, a.description, a.points, a.title);
            assert!(
                !row.category.is_empty() && !row.name.is_empty() && !row.description.is_empty()
            );
            assert_eq!(row.xp, a.points * 2);
            assert_eq!(row.sunmarks, u64::from(a.points));
            assert_eq!(
                serde_json::to_value(row).unwrap(),
                serde_json::to_value(a).unwrap()
            );
        }
    }
}
