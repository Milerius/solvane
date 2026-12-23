//! Private per-encounter entropy is committed with the first placement. Each
//! saved hero and table row has its own stable draw, even across a seat reorder.

use crate::sql::CachedSql;
use crate::{BattleKey, BattleWrite, DbReactor, DbResult, FIRST_SOURCES, SOURCES};
use auth::{
    StoreError,
    crypto::{hmac_sha256, random_bytes, sha256},
};
use kernel::CharId;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

const INVALID: StoreError = StoreError::InvalidTransaction;

/// One exact basis-point probability per canonical personal source.
pub type DropRates = [u16; SOURCES.len()];

/// Trusted writer terms, never accepted from a player.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropTerms {
    /// Encounter group selecting the allowed item sources.
    pub mob: u8,
    /// Durable generation selected at placement.
    pub version: u64,
    /// Canonical public content identity.
    pub digest: [u8; 32],
    /// In stable source ID order, starting at ID one. Zero marks a source that
    /// was appended after this encounter was admitted. It can never pay.
    #[serde(deserialize_with = "padded")]
    pub rates: DropRates,
}

// Plans signed before the table grew keep their exact terms.
fn padded<'de, D: serde::Deserializer<'de>>(input: D) -> Result<DropRates, D::Error> {
    let saved = Vec::<u16>::deserialize(input)?;
    widen(&saved).ok_or_else(|| serde::de::Error::custom("invalid drop rates"))
}

/// Accept a full table, or a shorter historical one at an exact release size.
pub fn widen(saved: &[u16]) -> Option<DropRates> {
    let mut rates = [0; SOURCES.len()];
    if saved.len() != FIRST_SOURCES && saved.len() != rates.len() {
        return None;
    }
    rates[..saved.len()].copy_from_slice(saved);
    Some(rates)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    pub(super) terms: DropTerms,
    seed: [u8; 32],
}

impl DropTerms {
    fn check(&self) -> Result<(), StoreError> {
        if self.version == 0
            || self.mob > kernel::LAST_ENCOUNTER
            || self.rates[..FIRST_SOURCES].contains(&0)
            || self.rates.iter().any(|&bp| bp > 10_000)
        {
            return Err(INVALID);
        }
        Ok(())
    }
}

impl DbReactor {
    /// Reserve personal drops in the same savepoint as the durable encounter.
    pub async fn admit_battle(
        &self,
        battle: BattleWrite,
        terms: DropTerms,
    ) -> Result<(), StoreError> {
        terms.check()?;
        let seed = random_bytes().ok_or(StoreError::StorageUnavailable)?;
        self.write(move |db| {
            let plan = serde_json::to_string(&Plan { terms, seed })?;
            let BattleKey { room_id, battle_id } = battle.key;
            battle.save(db)?;
            db.execute_cached(
                "INSERT INTO battle_drop_plans(room_id,battle_id,plan) VALUES(?,?,?)",
                params![room_id, battle_id.0, plan],
            )?;
            db.execute_cached(
                "UPDATE active_battles SET plan_digest=? WHERE room_id=? AND battle_id=?",
                params![sha256(plan.as_bytes()), room_id, battle_id.0],
            )?;
            Ok(())
        })
        .await
    }

    /// Check encounter terms at startup without exposing draw inputs.
    pub async fn battle_terms(&self, key: BattleKey) -> Result<Option<DropTerms>, StoreError> {
        self.read(move |db| Ok(Plan::encounter(db, key)?.map(|p| p.terms)))
            .await
    }

    /// Validate the terms that moved from placement to the paid run at Ready.
    pub async fn dungeon_terms(&self, run: u64) -> Result<Option<DropTerms>, StoreError> {
        self.read(move |db| Ok(Plan::dungeon(db, run)?.map(|p| p.terms)))
            .await
    }
}

#[derive(Default)]
struct Commitment {
    digest: Option<[u8; 32]>,
    plan: Option<String>,
}

impl Commitment {
    fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            digest: row.get(0)?,
            plan: row.get(1)?,
        })
    }

    fn decode(self) -> DbResult<Option<Plan>> {
        match (self.digest, self.plan) {
            (None, None) => Ok(None),
            (Some(d), Some(s)) if sha256(s.as_bytes()) == d => {
                let p: Plan = serde_json::from_str(&s)?;
                p.terms.check()?;
                Ok(Some(p))
            }
            _ => Err(StoreError::StorageUnavailable.into()),
        }
    }
}

impl Plan {
    pub(super) fn encounter(db: &Connection, key: BattleKey) -> DbResult<Option<Self>> {
        db.row_cached(
                "SELECT plan_digest,plan FROM active_battles
                 LEFT JOIN battle_drop_plans USING(room_id,battle_id) WHERE room_id=? AND battle_id=?",
                params![key.room_id, key.battle_id.0],
                Commitment::read,
            )
            .optional()?.unwrap_or_default().decode()
    }

    pub(super) fn attach(&self, db: &Connection, run: u64, mob: u8) -> DbResult<()> {
        self.check_mob(mob)?;
        let plan = serde_json::to_string(self)?;
        db.execute_cached(
            "INSERT INTO dungeon_drop_plans(run_id,plan) VALUES(?,?)",
            params![run, plan],
        )?;
        db.execute_cached(
            "UPDATE dungeon_runs SET plan_digest=? WHERE run_id=?",
            params![sha256(plan.as_bytes()), run],
        )?;
        Ok(())
    }

    pub(super) fn dungeon(db: &Connection, run: u64) -> DbResult<Option<Self>> {
        db.row_cached(
            "SELECT plan_digest,plan FROM dungeon_runs
                 LEFT JOIN dungeon_drop_plans USING(run_id) WHERE run_id=?",
            [run],
            Commitment::read,
        )
        .optional()?
        .unwrap_or_default()
        .decode()
    }

    pub(super) fn check_mob(&self, mob: u8) -> DbResult<()> {
        if self.terms.mob != mob {
            return Err(INVALID.into());
        }
        Ok(())
    }

    pub(super) fn awards(&self, hero: CharId, item: &str) -> bool {
        let Some(slot) = SOURCES
            .iter()
            .position(|row| row.5 == item && row.4 != "room" && row.2.contains(&self.terms.mob))
        else {
            // Fixed rotations and quarter carry rewards do not belong to these pools.
            return true;
        };
        self.wins(hero, slot)
    }

    pub(super) fn wins(&self, hero: CharId, slot: usize) -> bool {
        let chance = self.terms.rates[slot];
        chance == 10_000 || self.draw(hero, slot as u64) < chance
    }

    fn draw(&self, hero: CharId, slot: u64) -> u16 {
        let mut input = Vec::from(b"solvane/personal-drop/v1".as_slice());
        input.extend_from_slice(&self.terms.digest);
        input.extend_from_slice(&hero.0.to_be_bytes());
        input.extend_from_slice(&slot.to_be_bytes());
        self.sample(hmac_sha256(&self.seed, &input))
    }

    fn sample(&self, mut block: [u8; 32]) -> u16 {
        loop {
            // A whole multiple of 10,000 avoids favoring any bucket.
            for pair in block.as_chunks::<2>().0 {
                let v = u16::from_be_bytes(*pair);
                if v < 60_000 {
                    return v % 10_000;
                }
            }
            block = hmac_sha256(&self.seed, &block);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Plan {
        Plan {
            terms: DropTerms {
                mob: 0,
                version: 1,
                digest: [42; 32],
                rates: [10_000; SOURCES.len()],
            },
            seed: [9; 32],
        }
    }

    #[test]
    fn personal_draw_is_stable_per_hero_and_source_with_exact_basis_point_boundaries() {
        let mut plan = example();
        let item = "mat_tally_brass";
        assert_eq!(plan.draw(CharId(1), 4), 229);
        assert_eq!(plan.draw(CharId(2), 4), 770);
        assert_eq!(plan.draw(CharId(1), 5), 9776);
        assert!(plan.sample([0xff; 32]) < 10_000);
        assert!(plan.awards(CharId(1), item));
        plan.terms.rates[4] = 229;
        assert!(!plan.awards(CharId(1), item));
        plan.terms.rates[4] = 230;
        assert!(plan.awards(CharId(1), item));
        assert!(!plan.awards(CharId(2), item));
        assert!(plan.awards(CharId(2), "mat_ley_herb"));
    }

    #[test]
    fn a_plan_signed_before_the_table_grew_keeps_its_terms() -> Result<(), serde_json::Error> {
        let mut old = serde_json::to_value(example())?;
        old["terms"]["mob"] = 16.into();
        let mut size = |n: usize| {
            old["terms"]["rates"] = vec![10_000; n].into();
            let plan = old.to_string();
            Commitment {
                digest: Some(sha256(plan.as_bytes())),
                plan: Some(plan),
            }
            .decode()
        };
        for n in [0, FIRST_SOURCES - 1, FIRST_SOURCES + 1, SOURCES.len() + 1] {
            assert!(size(n).is_err(), "{n}");
        }
        assert!(size(SOURCES.len()).is_ok());
        let plan = size(FIRST_SOURCES).ok().flatten();
        for (slot, row) in SOURCES.iter().enumerate() {
            let paid = plan.as_ref().map(|p| p.wins(CharId(1), slot));
            assert_eq!(paid, Some(slot < FIRST_SOURCES), "{}", row.5);
        }
        // A room guest's row never intercepts the chest's own fixed amber.
        assert_eq!(
            plan.map(|p| p.awards(CharId(1), "mat_amber_shard")),
            Some(true)
        );
        Ok(())
    }

    #[test]
    fn invalid_terms_are_rejected_on_admission_and_recovery() -> Result<(), serde_json::Error> {
        let decode = |plan: String| {
            Commitment {
                digest: Some(sha256(plan.as_bytes())),
                plan: Some(plan),
            }
            .decode()
        };
        for case in 0..4 {
            let mut plan = example();
            match case {
                0 => plan.terms.version = 0,
                1 => plan.terms.mob = kernel::LAST_ENCOUNTER + 1,
                2 => plan.terms.rates[2] = 0,
                _ => plan.terms.rates[10] = 10_001,
            }
            assert_eq!(plan.terms.check(), Err(INVALID));
            assert!(decode(serde_json::to_string(&plan)?).is_err());
        }
        for mob in 0..=kernel::LAST_ENCOUNTER {
            let mut plan = example();
            plan.terms.mob = mob;
            assert_eq!(plan.terms.check(), Ok(()), "{mob}");
        }
        assert!(decode("{}".into()).is_err());
        Ok(())
    }
}
