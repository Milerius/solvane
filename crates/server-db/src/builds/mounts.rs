//! Stable unlocks. A milestone opens a stall and the first saddling claims it.
use crate::sql::CachedSql;
use crate::{DbReactor, DbResult, repository::character};
use auth::{Character, StoreError};
use kernel::{AccountId, CharId, mount::Mount};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeMap;

/// Saved quest that opens each stall. Every hero owns the Sun Strider.
const fn milestone(mount: Mount) -> Option<&'static str> {
    match mount {
        Mount::SunStrider => None,
        // Solmere's chapter, then the Act I finale.
        Mount::ReefSkimmer => Some("quest_done:Q2.1"),
        Mount::SkyDrake => Some("quest_done:Q3.1"),
    }
}

type Counters = BTreeMap<String, u32>;

fn unlocked(inventory: &Counters, milestones: &Counters, mount: Mount) -> bool {
    inventory.contains_key(mount.key())
        || milestone(mount).is_none_or(|key| milestones.get(key) == Some(&1))
}

pub(super) fn grant(db: &Connection, id: CharId, mount: Mount) -> DbResult<()> {
    db.execute_cached(
        "INSERT OR IGNORE INTO character_inventory(char_id,item_id,quantity) VALUES(?,?,1)",
        params![id.0, mount.key()],
    )?;
    Ok(())
}

/// Bring a mount to the saddle. A fitting may try any stall without owning it.
pub(super) fn stable(
    db: &Connection,
    h: &mut Character,
    mount: Mount,
    preview: bool,
) -> DbResult<()> {
    if h.inventory.contains_key(mount.key()) {
        return Ok(());
    }
    if !preview {
        if !unlocked(&h.inventory, &h.milestones, mount) {
            return Err(StoreError::ItemNotOwned.into());
        }
        grant(db, h.id, mount)?;
    }
    h.inventory.insert(mount.key().to_owned(), 1);
    Ok(())
}

/// Runs once per database. The saddle column marks completion.
pub fn migrate(db: &Connection) -> DbResult<()> {
    if db
        .prepare("SELECT 1 FROM pragma_table_info('character_positions') WHERE name='mounted'")?
        .exists([])?
    {
        return Ok(());
    }
    db.execute_batch(
        "ALTER TABLE character_positions ADD COLUMN mounted INTEGER NOT NULL DEFAULT 0
           CHECK(mounted IN (0,1));",
    )?;
    db.execute(
        "INSERT OR IGNORE INTO character_inventory SELECT char_id,?,1 FROM characters",
        [Mount::SunStrider.key()],
    )?;
    Ok(())
}

impl super::Build {
    /// Mount worn in slot 11.
    pub fn mount(&self) -> Option<Mount> {
        self.slots[kernel::paperdoll::Slot::Mount as usize].and_then(Mount::from_key)
    }

    /// Open stalls in stable order.
    pub fn stalls(&self) -> [bool; 3] {
        Mount::ALL.map(|m| unlocked(&self.sheet.inventory, &self.sheet.milestones, m))
    }
}

impl DbReactor {
    /// Slot 11 at the join boundary.
    pub async fn mount(&self, owner: AccountId, id: CharId) -> Result<Option<Mount>, StoreError> {
        self.read(move |db| {
            let key: Option<String> = db
                .column_cached(
                    "SELECT item_id FROM character_equipment JOIN characters USING(char_id)
                     WHERE account_id=? AND char_id=? AND slot=11",
                    params![owner.0, id.0],
                )
                .optional()?;
            Ok(key.as_deref().and_then(Mount::from_key))
        })
        .await
    }

    /// Open every stall for a local test hero. The caller checks the environment.
    pub async fn unlock_mounts(&self, owner: AccountId, id: CharId) -> Result<(), StoreError> {
        self.write(move |db| {
            character(db, owner, id, false)?;
            for mount in Mount::ALL {
                grant(db, id, mount)?;
            }
            db.execute_cached(
                "UPDATE characters SET version=version+1 WHERE char_id=?",
                [id.0],
            )?;
            Ok(())
        })
        .await
    }
}
