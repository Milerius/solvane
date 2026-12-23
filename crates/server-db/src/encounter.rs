//! Durable, party-wide settlement for repeatable mainland encounters.
use crate::sql::CachedSql;
use crate::{DbReactor, gameplay::edit};
use auth::{CharacterSummary, StoreError};
use kernel::{AccountId, CharId, MatchId, RegionId};
use rusqlite::params;

/// Private counter tracking the last win that dropped a particular item.
pub const DROP_PREFIX: &str = "_zone_drop:";

/// Only the room supplies these already-resolved victory terms.
#[derive(Clone, Copy, serde::Serialize)]
pub struct EncounterGrant {
    /// Writer-issued namespace surviving process restarts.
    pub room_id: i64,
    /// Room-local monotone reservation.
    pub battle_id: MatchId,
    /// Original objective roll.
    pub challenge_id: u8,
    /// Final objective outcome.
    pub challenge_status: u8,
    /// Total experience including any bonus.
    pub xp: u32,
    /// Total currency including any bonus.
    pub sunmarks: u64,
    /// Loot table and seal.
    pub region: RegionId,
    /// Original patrol ID for personal Chronicle credit.
    pub mob: u8,
}

impl DbReactor {
    /// Allocate once per room so restarting the zone can safely reuse local battle IDs.
    pub async fn reserve_room(&self) -> Result<i64, StoreError> {
        self.write(|db| {
            Ok(db.column_cached(
                "INSERT INTO encounter_sequence VALUES(1,1)
                ON CONFLICT(singleton) DO UPDATE SET room_id=room_id+1 RETURNING room_id",
                [],
            )?)
        })
        .await
    }

    /// Reject duplicate members and already paid encounters. A conflict or failed
    /// participant rolls back every grant and receipt in this command.
    pub async fn settle_encounter(
        &self,
        owners: Vec<(CharId, AccountId)>,
        grant: EncounterGrant,
    ) -> Result<Vec<CharacterSummary>, StoreError> {
        let credit = crate::CombatCredit {
            group: owners.len() > 1,
            challenge: grant.challenge_status == 1,
            ..Default::default()
        };
        self.settle_party(
            owners.into_iter().map(|(id, a)| (id, a, credit)).collect(),
            grant,
            None,
        )
        .await
        .map(|rows| rows.into_iter().map(|(h, _)| h).collect())
    }

    /// Settle all seats, replaying only matching signed terms.
    pub async fn settle_party(
        &self,
        owners: Vec<(CharId, AccountId, crate::CombatCredit)>,
        grant: EncounterGrant,
        island: Option<&'static str>,
    ) -> Result<Vec<(CharacterSummary, bool)>, StoreError> {
        self.settle(owners, grant, island, false).await
    }

    /// A live zone win requires a durable reservation and its original draw
    /// plan. Matching receipt retries remain valid after the reservation closes.
    pub async fn settle_reserved_party(
        &self,
        owners: Vec<(CharId, AccountId, crate::CombatCredit)>,
        grant: EncounterGrant,
        island: Option<&'static str>,
    ) -> Result<Vec<(CharacterSummary, bool)>, StoreError> {
        self.settle(owners, grant, island, true).await
    }

    async fn settle(
        &self,
        owners: Vec<(CharId, AccountId, crate::CombatCredit)>,
        grant: EncounterGrant,
        island: Option<&'static str>,
        reserved: bool,
    ) -> Result<Vec<(CharacterSummary, bool)>, StoreError> {
        use rusqlite::OptionalExtension;
        self.write(move |db| {
            let terms = serde_json::to_string(&(&owners, grant, island))?;
            if let Some((saved, result)) = db
                .row_cached(
                    "SELECT terms,result FROM party_results WHERE room_id=? AND battle_id=?",
                    params![grant.room_id, grant.battle_id.0],
                    crate::sql::pair::<String, String>,
                )
                .optional()?
            {
                if saved != terms {
                    return Err(StoreError::InvalidTransaction.into());
                }
                return Ok(serde_json::from_str(&result)?);
            }
            if owners.len() > 4
                || owners
                    .iter()
                    .enumerate()
                    .any(|(i, (id, a, _))| owners[..i].iter().any(|(c, o, _)| id == c || a == o))
            {
                return Err(StoreError::InvalidTransaction.into());
            }
            if owners.is_empty()
                || !matches!(grant.challenge_status, 1 | 2)
                || grant.challenge_id >= 6
            {
                return Err(StoreError::InvalidTransaction.into());
            }
            let plan = grant.consume_plan(db, &owners, reserved)?;
            let mut statement = db.prepare_cached(
                "INSERT INTO encounter_receipts
                (char_id,room_id,battle_id,challenge_id,challenge_status,xp,sunmarks)
                VALUES(?,?,?,?,?,?,?) ON CONFLICT(char_id,room_id,battle_id) DO NOTHING",
            )?;
            let results = owners
                .into_iter()
                .map(|(id, owner, credit)| {
                    let mut first = true;
                    if grant.mob == 14 {
                        crate::dungeon::require_idle(db, id)?;
                    }
                    let sheet = edit(db, owner, id, |hero| {
                        credit.apply(hero);
                        materials(hero, grant.mob, plan.as_ref(), island)?;
                        award(hero, grant, island, &mut first)
                    })?;
                    let inserted = statement.execute(params![
                        id.0,
                        grant.room_id,
                        grant.battle_id.0,
                        grant.challenge_id,
                        grant.challenge_status,
                        if first { grant.xp } else { 0 },
                        if first { grant.sunmarks } else { 0 }
                    ])?;
                    if inserted == 0 {
                        return Err(StoreError::InvalidTransaction.into());
                    }
                    Ok((sheet, first))
                })
                .collect::<crate::DbResult<Vec<_>>>()?;
            db.execute_cached(
                "INSERT INTO party_results VALUES(?,?,?,?)",
                params![
                    grant.room_id,
                    grant.battle_id.0,
                    terms,
                    serde_json::to_string(&results)?
                ],
            )?;
            Ok(results)
        })
        .await
    }
}

impl EncounterGrant {
    fn consume_plan(
        self,
        db: &rusqlite::Connection,
        owners: &[(CharId, AccountId, crate::CombatCredit)],
        reserved: bool,
    ) -> crate::DbResult<Option<crate::drops::Plan>> {
        let key = crate::BattleKey {
            room_id: self.room_id,
            battle_id: self.battle_id,
        };
        let plan = crate::drops::Plan::encounter(db, key)?;
        if let Some(p) = &plan {
            p.check_mob(self.mob)?;
        } else if reserved {
            return Err(StoreError::InvalidTransaction.into());
        }
        if plan.is_some()
            || db
                .prepare_cached("SELECT 1 FROM active_battles WHERE room_id=? AND battle_id=?")?
                .exists(params![key.room_id, key.battle_id.0])?
        {
            let seats: Vec<_> = owners
                .iter()
                .map(|&(hero, owner, _)| (hero, owner))
                .collect();
            key.transfer(db, &seats)?;
        }
        Ok(plan)
    }
}

fn award(
    hero: &mut auth::Character,
    grant: EncounterGrant,
    island: Option<&str>,
    first: &mut bool,
) -> Result<(), StoreError> {
    if let Some(key) = island {
        if grant.mob == 6 {
            hero.milestones.insert(key.into(), 1);
            return Ok(());
        }
        if grant.mob == 15 && hero.milestones.get("quest_done:Q0.4") != Some(&1) {
            return Err(StoreError::InvalidTransaction);
        }
        *first = hero.milestones.insert(format!("quest_done:{key}"), 1) != Some(1);
        if *first {
            hero.milestones.insert(key.into(), 1);
            if matches!(grant.mob, 14 | 15) {
                hero.milestones.insert("dawnbreak_crypt_won".into(), 1);
            }
            if grant.mob == 14 {
                let n = hero.inventory.entry("cloak_rune_pack".into()).or_default();
                *n = n.checked_add(1).ok_or(StoreError::RewardOverflow)?;
            }
            hero.award_quest_reward(grant.xp, grant.sunmarks)?;
        }
        return Ok(());
    }
    let before = hero.inventory.clone();
    hero.award_battle_reward(grant.xp, grant.sunmarks, grant.region)?;
    let evidence = match grant.mob {
        1 => Some(("quest_done:Q1.1", "span_patrol_won")),
        3 => Some(("tide_cantor_met", "tide_patrol_won")),
        4 => Some(("root_warden_met", "root_patrol_won")),
        _ => None,
    };
    if let Some((required, key)) = evidence
        && hero.milestones.get(required) == Some(&1)
    {
        hero.milestones.insert(key.into(), 1);
    }
    if let Some((item, _)) = hero
        .inventory
        .iter()
        .find(|(key, n)| before.get(*key) != Some(*n))
    {
        hero.milestones.insert(
            format!("{DROP_PREFIX}{item}"),
            hero.milestones["battle_wins"],
        );
    }
    Ok(())
}

/// Zone, family, encounters, species, mode and material. Private draws are separate.
type Source = (
    &'static str,
    &'static str,
    &'static [u8],
    u8,
    &'static str,
    &'static str,
);
/// Rows present in the first signed plans. Later rows are only ever appended.
pub const FIRST_SOURCES: usize = 11;
/// Act I materials and personal boss awards. A `room` row belongs to a dungeon
/// room guest and is paid with the final chest. The `lesson` row pays once.
#[rustfmt::skip]
pub static SOURCES:[Source;21]=[
    ("dawnbreak","sun_meadow",&[17],7,"practice","mat_meadow_down"),
    ("dawnbreak","sun_meadow",&[18],7,"practice","mat_bridge_bell"),
    ("dawnbreak","hollow",&[18],4,"practice","mat_dew_filament"),
    ("dawnbreak","hollow",&[14],11,"replay","mat_echo_shell"),
    ("valdoria","clockwork",&[0,1],0,"patrol","mat_tally_brass"),
    ("valdoria","clockwork",&[16],12,"replay","mat_muted_bronze"),
    ("solmere","salt_reef",&[2,3],1,"patrol","mat_reef_thread"),
    ("aethelwood","briar_thorn",&[4,5],2,"patrol","mat_sap_braid"),
    ("dawnbreak","hollow",&[14],11,"replay","token_boss_relic"),
    ("valdoria","clockwork",&[16],12,"replay","token_boss_relic"),
    ("valdoria","clockwork",&[16],12,"replay","amulet_unrung_heart"),
    ("dawnbreak","hollow",&[6],3,"lesson","mat_dew_filament"),
    ("dawnbreak","briar_thorn",&[8],5,"practice","mat_sap_braid"),
    ("dawnbreak","briar_thorn",&[9],6,"practice","mat_sap_braid"),
    ("dawnbreak","sun_meadow",&[11],8,"practice","mat_bridge_bell"),
    ("dawnbreak","sun_meadow",&[12],9,"practice","mat_meadow_down"),
    ("dawnbreak","hollow",&[13],10,"practice","mat_ley_herb"),
    ("valdoria","clockwork",&[16],13,"room","mat_tally_brass"),
    ("valdoria","salt_reef",&[16],14,"room","mat_reef_thread"),
    ("valdoria","briar_thorn",&[16],15,"room","mat_amber_shard"),
    ("valdoria","clockwork",&[16],16,"room","mat_amber_shard"),
];

fn materials(
    hero: &mut auth::Character,
    mob: u8,
    plan: Option<&crate::drops::Plan>,
    island: Option<&str>,
) -> Result<(), StoreError> {
    for (slot, &(_, _, mobs, _, mode, id)) in SOURCES.iter().enumerate() {
        // The stationary Ring lesson leaves its keepsake on the first win only.
        let paid = match mode {
            "replay" | "room" => false,
            "lesson" => island.is_some_and(|key| !hero.milestones.contains_key(key)),
            _ => true,
        };
        if !paid || !mobs.contains(&mob) || plan.is_some_and(|p| !p.wins(hero.id, slot)) {
            continue;
        }
        let n = hero.inventory.entry(id.into()).or_default();
        *n = n.checked_add(1).ok_or(StoreError::RewardOverflow)?;
    }
    Ok(())
}

#[cfg(test)]
#[tokio::test]
async fn a_lesson_pays_once_and_a_room_guest_never_pays_in_the_fight() -> Result<(), StoreError> {
    let db = DbReactor::in_memory().map_err(|_| StoreError::InvalidTransaction)?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let lesson = Some("dawnbreak_echo_wisp");
    let fight =
        |mob, island| db.write(move |c0| edit(c0, a, c, |h| materials(h, mob, None, island)));
    let filaments =
        |bag: &std::collections::BTreeMap<String, u32>| bag.get("mat_dew_filament").copied();
    assert_eq!(filaments(&fight(6, None).await?.inventory), None);
    assert_eq!(filaments(&fight(6, lesson).await?.inventory), Some(1));
    db.record_milestone(a, c, "dawnbreak_echo_wisp".into(), 1)
        .await?;
    assert_eq!(filaments(&fight(6, lesson).await?.inventory), Some(1));
    let before = db.character_sheet(a, c).await?.inventory;
    assert_eq!(fight(16, None).await?.inventory, before);
    Ok(())
}
