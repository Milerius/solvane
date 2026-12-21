//! Indexed reads and incremental relational writes. Only historical craft
//! responses use JSON. The live sheet is always projected from current rows.

use crate::DbResult;
use auth::{
    Account, AccountStore, AllocatedStats, Character, CharacterSummary, StoreError,
    starter_items_for_class,
};
use kernel::{AccountId, CharId, CharacterAppearance};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::collections::BTreeMap;

// SQLite's signed 64-bit integers also carry opaque unsigned request keys,
// epochs and balances. Keep their bit patterns and do arithmetic only in Rust.
fn read_character(r: &Row<'_>) -> rusqlite::Result<Character> {
    let appearance =
        CharacterAppearance::from_bytes(r.get(4)?).ok_or(rusqlite::Error::InvalidQuery)?;
    Ok(Character {
        id: CharId(r.get(0)?),
        request_id: r.get::<_, i64>(1)?.cast_unsigned(),
        realm_id: r.get(2)?,
        name: r.get(3)?,
        appearance,
        level: r.get(5)?,
        xp: r.get(6)?,
        kamas: r.get::<_, i64>(7)?.cast_unsigned(),
        seals: [r.get(8)?, r.get(9)?, r.get(10)?],
        allocated_stats: AllocatedStats {
            unspent_points: r.get(11)?,
            vitality: r.get(12)?,
            power: r.get(13)?,
            lock: r.get(14)?,
            dodge: r.get(15)?,
            solar: r.get(16)?,
            tide: r.get(17)?,
            gale: r.get(18)?,
            root: r.get(19)?,
        },
        equipment_bytes: [0; 4],
        inventory: BTreeMap::new(),
        milestones: BTreeMap::new(),
        unlocked_charms: Vec::new(),
        processed_txs: Vec::new(),
        craft_receipts: BTreeMap::new(),
    })
}

fn counters(db: &Connection, sql: &str, id: CharId) -> rusqlite::Result<BTreeMap<String, u32>> {
    db.prepare_cached(sql)?
        .query_map([id.0], crate::sql::pair)?
        .collect()
}

// Read the borrowed item key once. Legacy visual projection skips unknown
// items, whereas loadout validation must reject them.
pub(super) fn equipment(
    db: &Connection,
    id: CharId,
    mut visit: impl FnMut(usize, Option<&'static crate::Item>) -> DbResult<()>,
) -> DbResult<()> {
    let mut gear =
        db.prepare_cached("SELECT slot,item_id FROM character_equipment WHERE char_id=?")?;
    let mut rows = gear.query([id.0])?;
    while let Some(row) = rows.next()? {
        let key = row
            .get_ref(1)?
            .as_str()
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        visit(row.get(0)?, crate::GEAR.iter().find(|g| g.id == key))?;
    }
    Ok(())
}

pub(super) fn character(
    db: &Connection,
    owner: AccountId,
    id: CharId,
    history: bool,
) -> DbResult<Character> {
    let hero = db
        .prepare_cached(
            "SELECT char_id,request_id,realm_id,name,appearance,level,xp,kamas,
        seals_valdoria,seals_solmere,seals_aethelwood,unspent_stat_points,
        vitality,power,lock,dodge,solar,tide,gale,root
        FROM characters WHERE account_id=? AND char_id=?",
        )?
        .query_row([owner.0, id.0], read_character)
        .optional()?;
    let Some(mut hero) = hero else {
        if db
            .prepare_cached("SELECT 1 FROM accounts WHERE account_id=?")?
            .exists([owner.0])?
        {
            return Err(StoreError::UnknownCharacter.into());
        }
        return Err(StoreError::UnknownAccount.into());
    };
    hero.inventory = counters(
        db,
        "SELECT item_id,quantity FROM character_inventory WHERE char_id=?",
        id,
    )?;
    hero.milestones = counters(
        db,
        "SELECT milestone_id,progress FROM character_milestones WHERE char_id=?",
        id,
    )?;
    hero.unlocked_charms = db
        .prepare_cached("SELECT charm_id FROM character_charms WHERE char_id=? ORDER BY position")?
        .query_map([id.0], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    equipment(db, id, |slot, gear| {
        if let Some(i) = kernel::paperdoll::VISUAL.iter().position(|&n| n == slot)
            && let Some(item) = gear
        {
            hero.equipment_bytes[i] = item.piece_index;
        }
        Ok(())
    })?;
    let mut query = db.prepare_cached(
        "SELECT tx_id,CASE WHEN ? THEN receipt END FROM tx_receipts
        WHERE char_id=? ORDER BY position DESC LIMIT 64",
    )?;
    let mut rows = query.query(params![history, id.0])?;
    while let Some(row) = rows.next()? {
        let key: String = row.get(0)?;
        if let Some(json) = row.get::<_, Option<String>>(1)? {
            hero.craft_receipts
                .insert(key.clone(), serde_json::from_str(&json)?);
        }
        hero.processed_txs.push(key);
    }
    hero.processed_txs.reverse();
    Ok(hero)
}

pub(super) fn account(db: &Connection, id: AccountId) -> DbResult<Account> {
    let mut account = db
        .prepare_cached(
            "SELECT google_sub,username,email,password_hash,session_epoch,preferred_realm,
        highest_deleted_char_id,EXISTS(SELECT 1 FROM account_identities i
        WHERE i.account_id=accounts.account_id) FROM accounts WHERE account_id=?",
        )?
        .query_row([id.0], |r| {
            Ok(Account {
                id,
                google_sub: r.get(0)?,
                has_linked_identity: r.get(7)?,
                username: r.get(1)?,
                email: r.get(2)?,
                password_hash: r.get(3)?,
                session_epoch: r.get::<_, i64>(4)?.cast_unsigned(),
                preferred_realm: r.get(5)?,
                highest_deleted_char_id: r.get::<_, Option<u64>>(6)?.map(CharId),
                characters: Vec::new(),
                active_char_by_realm: BTreeMap::new(),
            })
        })
        .optional()?
        .ok_or(StoreError::UnknownAccount)?;
    account.active_char_by_realm = db
        .prepare_cached("SELECT realm_id,char_id FROM account_active_chars WHERE account_id=?")?
        .query_map([id.0], |r| Ok((r.get(0)?, CharId(r.get(1)?))))?
        .collect::<rusqlite::Result<_>>()?;
    let mut ids =
        db.prepare_cached("SELECT char_id FROM characters WHERE account_id=? ORDER BY char_id")?;
    for row in ids.query_map([id.0], |r| r.get(0))? {
        account
            .characters
            .push(character(db, id, CharId(row?), true)?);
    }
    Ok(account)
}

/// One validated roster suffices for all creation, edit and identity rules.
/// The writer transaction protects the global allocator and login indexes.
pub(super) fn edit_roster<T>(
    db: &Connection,
    owner: Option<AccountId>,
    edit: impl FnOnce(&mut AccountStore) -> Result<T, StoreError>,
) -> DbResult<T> {
    let before = owner.map(|id| account(db, id)).transpose()?;
    let mut store = AccountStore::from_accounts(before.clone().into_iter().collect())?;
    let (a, c) = db
        .prepare_cached(
            "SELECT
        COALESCE((SELECT MAX(account_id) FROM accounts),0),
        MAX(COALESCE((SELECT MAX(char_id) FROM characters),0),
            COALESCE((SELECT MAX(highest_deleted_char_id) FROM accounts),0))",
        )?
        .query_row([], crate::sql::pair)?;
    store.reserve_ids(a, c);
    let result = edit(&mut store)?;
    for record in store.accounts() {
        let mut after = record.clone();
        // Creation may select a subset of the kit. Only the legacy importer
        // may restore preexisting gear outside the kit.
        for hero in &mut after.characters {
            if before
                .as_ref()
                .is_some_and(|a| a.characters.iter().any(|c| c.id == hero.id))
            {
                continue;
            }
            let kit = starter_items_for_class(hero.appearance.class);
            if hero
                .inventory
                .keys()
                .any(|key| !kit.contains(&key.as_str()))
            {
                return Err(StoreError::ItemNotOwned.into());
            }
            hero.inventory = crate::GEAR
                .iter()
                .filter(|g| g.code == 21 || g.code >= 58)
                .map(|g| (g.id.to_owned(), 1))
                .collect();
            let weapon = hero.equipment_bytes[1];
            if hero.equipment_bytes != [0; 4] {
                hero.equipment_bytes = [1, weapon, if weapon >= 2 { 2 } else { 0 }, 0];
            }
        }
        if before.as_ref() != Some(&after) {
            save_account(db, before.as_ref(), &after)?;
        }
    }
    Ok(result)
}

pub(super) fn save_account(db: &Connection, before: Option<&Account>, a: &Account) -> DbResult<()> {
    let username = a.username.as_ref().map(|s| s.to_ascii_lowercase());
    let email = a.email.as_ref().map(|s| s.to_lowercase());
    if let Some(key) = &username
        && db
            .prepare_cached("SELECT 1 FROM accounts WHERE username_key=? AND account_id<>?")?
            .exists(params![key, a.id.0])?
    {
        return Err(StoreError::UsernameTaken.into());
    }
    if let Some(key) = &email
        && db
            .prepare_cached("SELECT 1 FROM accounts WHERE email_key=? AND account_id<>?")?
            .exists(params![key, a.id.0])?
    {
        return Err(StoreError::EmailTaken.into());
    }
    db.prepare_cached(
        "INSERT INTO accounts(account_id,google_sub,username,username_key,email,email_key,
        password_hash,session_epoch,preferred_realm,highest_deleted_char_id) VALUES(?,?,?,?,?,?,?,?,?,?)
        ON CONFLICT(account_id) DO UPDATE SET google_sub=excluded.google_sub,username=excluded.username,
        username_key=excluded.username_key,email=excluded.email,email_key=excluded.email_key,
        password_hash=excluded.password_hash,session_epoch=excluded.session_epoch,
        preferred_realm=excluded.preferred_realm,highest_deleted_char_id=excluded.highest_deleted_char_id",
    )?
    .execute(params![
        a.id.0,
        a.google_sub,
        a.username,
        username,
        a.email,
        email,
        a.password_hash,
        a.session_epoch.cast_signed(),
        a.preferred_realm,
        a.highest_deleted_char_id.map(|c|c.0),
    ])?;
    if let Some(old) = before {
        for hero in &old.characters {
            if !a.characters.iter().any(|c| c.id == hero.id) {
                crate::dungeon::require_idle(db, hero.id)?;
                db.prepare_cached("DELETE FROM characters WHERE account_id=? AND char_id=?")?
                    .execute([a.id.0, hero.id.0])?;
            }
        }
    }
    for hero in &a.characters {
        let old = before.and_then(|b| b.characters.iter().find(|c| c.id == hero.id));
        if old != Some(hero) {
            save_character(db, a.id, old, hero)?;
        }
    }
    for (realm, id) in &a.active_char_by_realm {
        if !a
            .characters
            .iter()
            .any(|c| c.id == *id && c.realm_id == *realm)
        {
            continue;
        }
        db.prepare_cached(
            "INSERT INTO account_active_chars(account_id,realm_id,char_id) VALUES(?,?,?)
            ON CONFLICT(account_id,realm_id) DO UPDATE SET char_id=excluded.char_id",
        )?
        .execute(params![a.id.0, realm, id.0])?;
    }
    Ok(())
}

pub(super) fn save_character(
    db: &Connection,
    owner: AccountId,
    old: Option<&Character>,
    c: &Character,
) -> DbResult<()> {
    if old.is_some_and(|h| h.equipment_bytes != c.equipment_bytes) {
        crate::dungeon::require_idle(db, c.id)?;
    }
    if old.is_some_and(|h| {
        h.name == c.name
            && h.appearance == c.appearance
            && h.level == c.level
            && h.xp == c.xp
            && h.kamas == c.kamas
            && h.seals == c.seals
            && h.allocated_stats == c.allocated_stats
    }) {
        // Background discovery is private and must not invalidate an equipment edit.
        if old.is_some_and(|h| {
            h.inventory != c.inventory
                || h.equipment_bytes != c.equipment_bytes
                || h.unlocked_charms != c.unlocked_charms
                || c.milestones.iter().any(|(key, n)| {
                    !key.starts_with("_success:") && h.milestones.get(key) != Some(n)
                })
        }) {
            db.prepare_cached(
                "UPDATE characters SET version=version+1 WHERE char_id=? AND account_id=?",
            )?
            .execute([c.id.0, owner.0])?;
        }
    } else {
        save_progression(db, owner, c)?;
    }
    // Quest crafting can exhaust a stack. SQLite permits positive counts only.
    if let Some(previous) = old {
        for key in previous
            .inventory
            .keys()
            .filter(|k| !c.inventory.contains_key(*k))
        {
            db.prepare_cached("DELETE FROM character_inventory WHERE char_id=? AND item_id=?")?
                .execute(params![c.id.0, key])?;
        }
    }
    for (key, qty) in &c.inventory {
        if old.and_then(|h| h.inventory.get(key)) != Some(qty) {
            db.prepare_cached(
                "INSERT INTO character_inventory(char_id,item_id,quantity) VALUES(?,?,?)
                ON CONFLICT(char_id,item_id) DO UPDATE SET quantity=excluded.quantity",
            )?
            .execute(params![c.id.0, key, qty])?;
        }
    }
    for (key, count) in &c.milestones {
        if old.and_then(|h| h.milestones.get(key)) != Some(count) {
            db.prepare_cached(
                "INSERT INTO character_milestones(char_id,milestone_id,progress) VALUES(?,?,?)
                ON CONFLICT(char_id,milestone_id) DO UPDATE SET progress=excluded.progress",
            )?
            .execute(params![c.id.0, key, count])?;
        }
    }
    crate::builds::sync(db, c, old)?;
    save_unlocks(db, old, c)?;
    crate::achievements::evaluate(db, c)
}

fn save_progression(db: &Connection, owner: AccountId, c: &Character) -> DbResult<()> {
    let a = c.allocated_stats;
    db.prepare_cached(
        "INSERT INTO characters(char_id,account_id,realm_id,request_id,name,appearance,
        level,xp,kamas,seals_valdoria,seals_solmere,seals_aethelwood,unspent_stat_points,vitality,
        power,lock,dodge,solar,tide,gale,root) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)
        ON CONFLICT(char_id) DO UPDATE SET version=version+1,name=excluded.name,
        appearance=excluded.appearance,level=excluded.level,xp=excluded.xp,kamas=excluded.kamas,
        seals_valdoria=excluded.seals_valdoria,seals_solmere=excluded.seals_solmere,
        seals_aethelwood=excluded.seals_aethelwood,unspent_stat_points=excluded.unspent_stat_points,
        vitality=excluded.vitality,power=excluded.power,lock=excluded.lock,dodge=excluded.dodge,
        solar=excluded.solar,tide=excluded.tide,gale=excluded.gale,root=excluded.root",
    )?
    .execute(params![
        c.id.0,
        owner.0,
        c.realm_id,
        c.request_id.cast_signed(),
        c.name,
        c.appearance.to_bytes(),
        c.level,
        c.xp,
        c.kamas.cast_signed(),
        c.seals[0],
        c.seals[1],
        c.seals[2],
        a.unspent_points,
        a.vitality,
        a.power,
        a.lock,
        a.dodge,
        a.solar,
        a.tide,
        a.gale,
        a.root
    ])?;
    Ok(())
}

fn save_unlocks(db: &Connection, old: Option<&Character>, c: &Character) -> DbResult<()> {
    for (position, id) in c
        .unlocked_charms
        .iter()
        .enumerate()
        .skip(old.map_or(0, |h| h.unlocked_charms.len()))
    {
        db.prepare_cached("INSERT INTO character_charms(char_id,charm_id,position) VALUES(?,?,?)")?
            .execute(params![c.id.0, id, position])?;
    }
    for key in &c.processed_txs {
        if old.is_some_and(|h| h.processed_txs.contains(key)) {
            continue;
        }
        let receipt = c
            .craft_receipts
            .get(key)
            .map(serde_json::to_string)
            .transpose()?;
        db.prepare_cached(
            "INSERT INTO tx_receipts(char_id,tx_id,position,receipt)
            SELECT ?1,?2,COALESCE(MAX(position),0)+1,?3 FROM tx_receipts WHERE char_id=?1",
        )?
        .execute(params![c.id.0, key, receipt])?;
    }
    Ok(())
}

pub(super) fn receipt(
    db: &Connection,
    id: CharId,
    key: &str,
) -> DbResult<Option<CharacterSummary>> {
    let reply: Option<String> = db
        .prepare_cached("SELECT receipt FROM tx_receipts WHERE char_id=? AND tx_id=?")?
        .query_row(params![id.0, key], |r| r.get(0))
        .optional()?
        .flatten();
    Ok(reply.map(|json| serde_json::from_str(&json)).transpose()?)
}
