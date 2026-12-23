//! Writer commands. Each runs in one savepoint: a failed payment leaves no receipt.
use super::{
    AccountId, CachedSql, CharId, ClaimOrder, ClaimReceipt, DbReactor, Granted, LADDER, LOCKED,
    LORE, Ledger, ORNAMENTS, OptionalExtension, Prestige, PrestigeSlot, Regalia, StoreError,
    TITLES, UNKNOWN, character, edit, open_page, params, pay, rows, snapshot, source_of, sweep,
    terms,
};

impl DbReactor {
    /// Backfill evidence and read the whole prestige sheet.
    pub async fn prestige(&self, owner: AccountId, id: CharId) -> Result<Prestige, StoreError> {
        self.write(move |db| {
            let h = character(db, owner, id, false)?;
            snapshot(db, &h, &Ledger::load(db, &h)?)
        })
        .await
    }

    /// What a hero wears over the name, as catalog positions for the wire.
    ///
    /// # Errors
    /// `UnknownCharacter` for a hero of another account.
    pub async fn regalia(&self, owner: AccountId, id: CharId) -> Result<Regalia, StoreError> {
        self.read(move |db| {
            let (title, ornament): (Option<String>, Option<String>) = db
                .row_cached(
                    "SELECT active_title,ornament_id FROM characters
                     LEFT JOIN character_prestige USING(char_id)
                     WHERE account_id=? AND char_id=?",
                    params![owner.0, id.0],
                    crate::sql::pair,
                )
                .optional()?
                .ok_or(StoreError::UnknownCharacter)?;
            // A retired catalog row leaves its socket empty.
            let code = |at: Option<usize>| {
                at.and_then(|i| u8::try_from(i + 1).ok())
                    .unwrap_or_default()
            };
            Ok(Regalia {
                ornament: code(
                    ORNAMENTS
                        .iter()
                        .position(|o| Some(o.0) == ornament.as_deref()),
                ),
                title: code(TITLES.iter().position(|t| Some(t.1) == title.as_deref())),
            })
        })
        .await
    }

    /// Flags, XP, Sunmarks and rung unlocks commit together, exactly once.
    pub async fn claim_successes(
        &self,
        owner: AccountId,
        id: CharId,
        order: ClaimOrder,
    ) -> Result<ClaimReceipt, StoreError> {
        self.write(move |db| {
            let h = character(db, owner, id, false)?;
            let mut ledger = Ledger::load(db, &h)?;
            let newly_claimed = match order {
                ClaimOrder::All => sweep(db, id, &mut ledger)?,
                ClaimOrder::One(key) => {
                    let known = rows()
                        .map(|r| r.id)
                        .chain(LADDER.iter().map(|r| r.id))
                        .find(|k| *k == key)
                        .ok_or(UNKNOWN)?;
                    if !ledger.receipts.contains_key(known) {
                        return Err(LOCKED.into());
                    }
                    let fresh = pay(db, id, known)?;
                    ledger.read(db, id)?;
                    ledger.reach(db, id)?;
                    if fresh { vec![known] } else { vec![] }
                }
            };
            let mut granted = Granted::default();
            let sheet = edit(db, owner, id, |hero| {
                for t in newly_claimed.iter().filter_map(|key| terms(key)) {
                    hero.award_quest_reward(t.xp, t.sunmarks)?;
                    granted.points += t.points;
                    granted.xp += t.xp;
                    granted.sunmarks += t.sunmarks;
                }
                Ok(())
            })?;
            let h = character(db, owner, id, false)?;
            Ok(ClaimReceipt {
                sheet,
                newly_claimed,
                granted,
                prestige: snapshot(db, &h, &ledger)?,
            })
        })
        .await
    }

    /// Wear one unlocked cosmetic, or clear its socket.
    ///
    /// # Errors
    /// `InvalidItem` for an unknown ID, `InvalidTransaction` while it is locked.
    pub async fn equip_prestige(
        &self,
        owner: AccountId,
        id: CharId,
        slot: PrestigeSlot,
        item: Option<String>,
    ) -> Result<Prestige, StoreError> {
        self.write(move |db| {
            let h = character(db, owner, id, false)?;
            let ledger = Ledger::load(db, &h)?;
            if let Some(key) = item.as_deref() {
                let source = source_of(slot, key).ok_or(UNKNOWN)?;
                if !ledger.opens(&h, source) {
                    return Err(LOCKED.into());
                }
            }
            match slot {
                PrestigeSlot::Title => {
                    // The column keeps exact text for clients of the first title API.
                    let text = item
                        .as_deref()
                        .and_then(|key| TITLES.iter().find(|t| t.0 == key))
                        .map(|t| t.1);
                    db.execute_cached(
                        "UPDATE characters SET active_title=? WHERE char_id=?",
                        params![text, id.0],
                    )?;
                }
                PrestigeSlot::Ornament => {
                    db.execute_cached(
                        "INSERT INTO character_prestige(char_id,ornament_id) VALUES(?,?)
                         ON CONFLICT(char_id) DO UPDATE SET ornament_id=excluded.ornament_id",
                        params![id.0, item],
                    )?;
                }
                PrestigeSlot::TrivetHat => {
                    db.execute_cached(
                        "INSERT INTO character_prestige(char_id,hat_id) VALUES(?,?)
                         ON CONFLICT(char_id) DO UPDATE SET hat_id=excluded.hat_id",
                        params![id.0, item],
                    )?;
                }
            }
            snapshot(db, &h, &ledger)
        })
        .await
    }

    /// File one touched page. The flag is true only for the first touch.
    ///
    /// # Errors
    /// `InvalidItem` for an unknown page, `InvalidTransaction` before its evidence.
    pub async fn discover_lore(
        &self,
        owner: AccountId,
        id: CharId,
        page: String,
    ) -> Result<(Prestige, bool), StoreError> {
        self.write(move |db| {
            let h = character(db, owner, id, false)?;
            let doc = LORE.iter().find(|d| d.0 == page).ok_or(UNKNOWN)?;
            if !open_page(&h, doc.1) {
                return Err(LOCKED.into());
            }
            let fresh = db.execute_cached(
                "INSERT INTO character_lore VALUES(?,?,unixepoch())
                 ON CONFLICT(char_id,lore_id) DO NOTHING",
                params![id.0, doc.0],
            )? == 1;
            Ok((snapshot(db, &h, &Ledger::load(db, &h)?)?, fresh))
        })
        .await
    }
}
