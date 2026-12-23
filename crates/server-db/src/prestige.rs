//! Success claims, the points ladder, worn cosmetics and collected pages.
//! One receipt table serves Successes and rungs, so each can pay exactly once.
use crate::sql::CachedSql;
use crate::{DbReactor, DbResult, gameplay::edit, repository::character};
use auth::{Character, CharacterSummary, StoreError};
use kernel::{AccountId, CharId, regalia::Regalia};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

mod catalog;
pub use catalog::{
    CATEGORIES, Gate, HATS, LADDER, LORE, LoreDoc, ORNAMENTS, Row, Rung, Source, TITLES, Title,
    rows,
};

const LOCKED: StoreError = StoreError::InvalidTransaction;
const UNKNOWN: StoreError = StoreError::InvalidItem;

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS character_prestige (
    char_id INTEGER PRIMARY KEY REFERENCES characters ON DELETE CASCADE,
    ornament_id TEXT, hat_id TEXT
);
CREATE TABLE IF NOT EXISTS character_lore (
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    lore_id TEXT NOT NULL, found_at INTEGER NOT NULL,
    PRIMARY KEY(char_id,lore_id)
);
";

/// Which socket of the Prestige Wardrobe an order addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrestigeSlot {
    /// Exact text under the hero name.
    Title,
    /// Five-piece frame around the hero name.
    Ornament,
    /// Trivet's hat.
    TrivetHat,
}

/// A single receipt, or everything waiting in the chest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimOrder {
    /// A Success or rung ID.
    One(String),
    /// Includes rungs crossed by the same claim.
    All,
}

/// One Success with its live evidence.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[expect(
    missing_docs,
    clippy::struct_excessive_bools,
    reason = "Fields mirror the public JSON contract in ADR-0040"
)]
pub struct SuccessState {
    pub id: &'static str,
    pub category: &'static str,
    pub points: u32,
    pub xp: u32,
    pub sunmarks: u64,
    pub live: bool,
    pub meta: bool,
    pub complete: bool,
    pub claimed: bool,
    pub unlocked_at: Option<i64>,
    pub titles: Vec<&'static str>,
    pub ornaments: Vec<&'static str>,
}

/// One rung with the cosmetics it opens.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[expect(
    missing_docs,
    reason = "Fields mirror the public JSON contract in ADR-0040"
)]
pub struct RungState {
    pub id: &'static str,
    pub points: u32,
    pub sunmarks: u64,
    pub reserved: Option<&'static str>,
    pub reached: bool,
    pub claimed: bool,
    pub titles: Vec<&'static str>,
    pub ornaments: Vec<&'static str>,
    pub trivet_hats: Vec<&'static str>,
}

/// Progress toward the next rung.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[expect(
    missing_docs,
    reason = "Fields mirror the public JSON contract in ADR-0040"
)]
pub struct LadderState {
    pub points: u32,
    pub next: Option<u32>,
    pub max: u32,
    pub rungs: Vec<RungState>,
}

/// A title, ornament or hat and whether this hero may wear it.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[expect(
    missing_docs,
    reason = "Fields mirror the public JSON contract in ADR-0040"
)]
pub struct CosmeticState {
    pub id: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<&'static str>,
    pub source: &'static str,
    pub unlocked: bool,
}

/// Complete owner-private prestige at one writer revision.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[expect(
    missing_docs,
    reason = "Fields mirror the public JSON contract in ADR-0040"
)]
pub struct Prestige {
    pub character_id: CharId,
    pub points: u32,
    pub categories: [&'static str; 6],
    pub successes: Vec<SuccessState>,
    /// Paid Successes and rungs.
    pub claimed_success_ids: Vec<&'static str>,
    /// Everything the chest holds, rungs last.
    pub unclaimed: Vec<&'static str>,
    pub ladder: LadderState,
    pub titles: Vec<CosmeticState>,
    pub ornaments: Vec<CosmeticState>,
    pub trivet_hats: Vec<CosmeticState>,
    pub active_title_id: Option<&'static str>,
    pub active_ornament_id: Option<String>,
    pub active_trivet_hat_id: Option<String>,
    pub discovered_lore_ids: Vec<String>,
    /// Pages whose evidence is settled, touched or not.
    pub reachable_lore_ids: Vec<&'static str>,
}

/// The exact result of one claim command.
#[derive(Clone, Debug)]
pub struct ClaimReceipt {
    /// Sheet after payment.
    pub sheet: CharacterSummary,
    /// Paid by this command only. Empty on a replay.
    pub newly_claimed: Vec<&'static str>,
    /// Total paid by this command.
    pub granted: Granted,
    /// Snapshot in the same savepoint.
    pub prestige: Prestige,
}

/// Sum of the rows paid by one command.
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
#[expect(
    missing_docs,
    reason = "Fields mirror the public JSON contract in ADR-0040"
)]
pub struct Granted {
    pub points: u32,
    pub xp: u32,
    pub sunmarks: u64,
}

struct Ledger {
    receipts: BTreeMap<String, (i64, bool)>,
    lore: BTreeSet<String>,
}

impl Ledger {
    /// Backfill evidence, then read every receipt of this hero.
    fn load(db: &Connection, h: &Character) -> DbResult<Self> {
        crate::achievements::evaluate(db, h)?;
        let lore: BTreeSet<String> = db
            .prepare_cached("SELECT lore_id FROM character_lore WHERE char_id=?")?
            .query_map([h.id.0], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        let shelf = |prefix: &str| {
            LORE.iter()
                .filter(|d| d.0.starts_with(prefix))
                .all(|d| lore.contains(d.0))
        };
        let full = crate::builds::project(db, h)?
            .counts
            .iter()
            .zip(&crate::PANOPLIES)
            .any(|(n, set)| usize::from(*n) >= set.pieces.len().min(5));
        for (id, earned) in [
            ("initiate_charm", done(h, "quest_done:Q0.4")),
            ("full_panoply_equipped", full),
            ("chronicle_tomes_read", shelf("era_")),
            ("meta_order_codices", shelf("codex_")),
        ] {
            if earned {
                crate::achievements::unlock(db, h.id, id)?;
            }
        }
        let mut ledger = Self {
            receipts: BTreeMap::new(),
            lore,
        };
        ledger.read(db, h.id)?;
        ledger.reach(db, h.id)?;
        Ok(ledger)
    }

    fn read(&mut self, db: &Connection, id: CharId) -> DbResult<()> {
        self.receipts = db
            .prepare_cached(
                "SELECT achievement_id,unlocked_at,claimed FROM character_achievements WHERE char_id=?",
            )?
            .query_map([id.0], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?
            .collect::<Result<_, _>>()?;
        Ok(())
    }

    /// Paid points open rungs. A rung never adds points of its own.
    fn reach(&mut self, db: &Connection, id: CharId) -> DbResult<()> {
        let points = self.points();
        let mut fresh = false;
        for rung in LADDER.iter().filter(|r| r.points <= points) {
            if !self.receipts.contains_key(rung.id) {
                crate::achievements::unlock(db, id, rung.id)?;
                fresh = true;
            }
        }
        if fresh { self.read(db, id) } else { Ok(()) }
    }

    fn claimed(&self, id: &str) -> bool {
        self.receipts.get(id).is_some_and(|r| r.1)
    }

    fn points(&self) -> u32 {
        rows()
            .filter(|r| self.claimed(r.id))
            .map(|r| r.points)
            .sum()
    }

    fn waiting(&self) -> Vec<&'static str> {
        rows()
            .map(|r| r.id)
            .chain(LADDER.iter().map(|r| r.id))
            .filter(|id| self.receipts.get(*id).is_some_and(|r| !r.1))
            .collect()
    }

    fn opens(&self, h: &Character, source: Source) -> bool {
        match source {
            Source::Success(id) | Source::Rung(id) => self.claimed(id),
            Source::Quest(key) => done(h, key),
        }
    }
}

fn done(h: &Character, key: &str) -> bool {
    h.milestones.get(key).is_some_and(|n| *n > 0)
}

fn terms(id: &str) -> Option<Granted> {
    if let Some(r) = rows().find(|r| r.id == id) {
        return Some(Granted {
            points: r.points,
            xp: r.points * 2,
            sunmarks: u64::from(r.points),
        });
    }
    LADDER.iter().find(|r| r.id == id).map(|r| Granted {
        sunmarks: r.sunmarks,
        ..Granted::default()
    })
}

/// Unlock conditions of one cosmetic, or nothing for an unknown ID.
fn source_of(slot: PrestigeSlot, id: &str) -> Option<Source> {
    match slot {
        PrestigeSlot::Title => TITLES.iter().find(|t| t.0 == id).map(|t| t.2),
        PrestigeSlot::Ornament => ORNAMENTS.iter().find(|o| o.0 == id).map(|o| o.1),
        PrestigeSlot::TrivetHat => HATS.iter().find(|o| o.0 == id).map(|o| o.1),
    }
}

fn source_id(source: Source) -> &'static str {
    match source {
        Source::Success(id) | Source::Rung(id) => id,
        Source::Quest(key) => key.trim_start_matches("quest_done:"),
    }
}

fn opened_by(list: &[(&'static str, Source)], source: Source) -> Vec<&'static str> {
    list.iter().filter(|o| o.1 == source).map(|o| o.0).collect()
}

fn titles_of(source: Source) -> Vec<&'static str> {
    TITLES
        .iter()
        .filter(|t| t.2 == source)
        .map(|t| t.0)
        .collect()
}

pub(super) fn worn(db: &Connection, id: CharId) -> DbResult<(Option<String>, Option<String>)> {
    Ok(db
        .row_cached(
            "SELECT ornament_id,hat_id FROM character_prestige WHERE char_id=?",
            [id.0],
            crate::sql::pair,
        )
        .optional()?
        .unwrap_or_default())
}

fn snapshot(db: &Connection, h: &Character, ledger: &Ledger) -> DbResult<Prestige> {
    let points = ledger.points();
    let cosmetic = |list: &[(&'static str, Source)]| {
        list.iter()
            .map(|&(id, source)| CosmeticState {
                id,
                name: None,
                source: source_id(source),
                unlocked: ledger.opens(h, source),
            })
            .collect::<Vec<_>>()
    };
    let title: Option<String> = db.column_cached(
        "SELECT active_title FROM characters WHERE char_id=?",
        [h.id.0],
    )?;
    let (active_ornament_id, active_trivet_hat_id) = worn(db, h.id)?;
    Ok(Prestige {
        character_id: h.id,
        points,
        categories: CATEGORIES,
        successes: successes(ledger),
        claimed_success_ids: rows()
            .map(|r| r.id)
            .chain(LADDER.iter().map(|r| r.id))
            .filter(|id| ledger.claimed(id))
            .collect(),
        unclaimed: ledger.waiting(),
        ladder: ladder(ledger, points),
        titles: TITLES
            .iter()
            .map(|&(id, name, source)| CosmeticState {
                id,
                name: Some(name),
                source: source_id(source),
                unlocked: ledger.opens(h, source),
            })
            .collect(),
        ornaments: cosmetic(&ORNAMENTS),
        trivet_hats: cosmetic(&HATS),
        active_title_id: TITLES
            .iter()
            .find(|t| Some(t.1) == title.as_deref())
            .map(|t| t.0),
        active_ornament_id,
        active_trivet_hat_id,
        discovered_lore_ids: ledger.lore.iter().cloned().collect(),
        reachable_lore_ids: LORE
            .iter()
            .filter(|d| open_page(h, d.1))
            .map(|d| d.0)
            .collect(),
    })
}

fn successes(ledger: &Ledger) -> Vec<SuccessState> {
    rows()
        .map(|r| {
            let receipt = ledger.receipts.get(r.id);
            SuccessState {
                id: r.id,
                category: r.category,
                points: r.points,
                xp: r.points * 2,
                sunmarks: u64::from(r.points),
                live: r.live,
                meta: r.id.starts_with("meta_"),
                complete: receipt.is_some(),
                claimed: receipt.is_some_and(|r| r.1),
                unlocked_at: receipt.map(|r| r.0),
                titles: titles_of(Source::Success(r.id)),
                ornaments: opened_by(&ORNAMENTS, Source::Success(r.id)),
            }
        })
        .collect()
}

fn ladder(ledger: &Ledger, points: u32) -> LadderState {
    LadderState {
        points,
        next: LADDER.iter().map(|r| r.points).find(|n| *n > points),
        max: LADDER[LADDER.len() - 1].points,
        rungs: LADDER
            .iter()
            .map(|r| RungState {
                id: r.id,
                points: r.points,
                sunmarks: r.sunmarks,
                reserved: r.reserved,
                reached: r.points <= points,
                claimed: ledger.claimed(r.id),
                titles: titles_of(Source::Rung(r.id)),
                ornaments: opened_by(&ORNAMENTS, Source::Rung(r.id)),
                trivet_hats: opened_by(&HATS, Source::Rung(r.id)),
            })
            .collect(),
    }
}

fn open_page(h: &Character, gate: Gate) -> bool {
    match gate {
        Gate::Open => true,
        Gate::Quest(key) => done(h, key),
        Gate::Later => false,
    }
}

/// Flag one waiting receipt as paid. A second attempt changes no row.
fn pay(db: &Connection, id: CharId, key: &str) -> DbResult<bool> {
    let changed = db.execute_cached(
        "UPDATE character_achievements SET claimed=1
         WHERE char_id=? AND achievement_id=? AND claimed=0",
        params![id.0, key],
    )?;
    Ok(changed == 1)
}

/// Pay every waiting row, then any rung those points opened.
fn sweep(db: &Connection, id: CharId, ledger: &mut Ledger) -> DbResult<Vec<&'static str>> {
    let mut paid = vec![];
    loop {
        let waiting = ledger.waiting();
        if waiting.is_empty() {
            return Ok(paid);
        }
        for key in waiting {
            if pay(db, id, key)? {
                paid.push(key);
            }
        }
        ledger.read(db, id)?;
        ledger.reach(db, id)?;
    }
}

mod commands;

#[cfg(test)]
mod tests;
