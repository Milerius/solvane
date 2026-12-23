//! SQLite configuration and first-boot import.

use crate::repository;
use auth::AccountStore;
use rusqlite::{Connection, TransactionBehavior};
use std::{fs, io, path::Path};

// The writer shares this cache across every character, lease and savepoint.
// Leave headroom for the full runtime statement set and first-boot import.
const STATEMENT_CACHE: usize = 160;

// Negative cache_size is KiB. mmap_size is an upper bound for file-backed
// readers. Production retains FULL sync for committed account changes.
const SETTINGS: &str = "
PRAGMA busy_timeout = 5000;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA cache_size = -65536;
PRAGMA mmap_size = 268435456;
PRAGMA temp_store = MEMORY;
PRAGMA foreign_keys = ON;
";

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS accounts (
    account_id INTEGER PRIMARY KEY,
    google_sub TEXT UNIQUE,
    username TEXT,
    username_key TEXT UNIQUE,
    email TEXT,
    email_key TEXT UNIQUE,
    password_hash TEXT,
    session_epoch INTEGER NOT NULL,
    preferred_realm TEXT,
    highest_deleted_char_id INTEGER
);
CREATE INDEX IF NOT EXISTS idx_deleted_char ON accounts(highest_deleted_char_id);
CREATE TABLE IF NOT EXISTS content_archives (
    digest BLOB PRIMARY KEY NOT NULL CHECK(length(digest)=32),
    canonical BLOB NOT NULL CHECK(length(canonical) BETWEEN 1 AND 1048576)
);
CREATE TABLE IF NOT EXISTS content_versions (
    version INTEGER PRIMARY KEY CHECK(version>0),
    digest BLOB NOT NULL REFERENCES content_archives(digest)
);
CREATE TABLE IF NOT EXISTS account_identities (
    id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    provider TEXT NOT NULL CHECK(provider IN ('privy','facebook','google','steam','apple','twitch','discord')),
    provider_subject TEXT NOT NULL CHECK(length(provider_subject) BETWEEN 1 AND 266),
    email TEXT,
    wallet_address TEXT COLLATE NOCASE CHECK(wallet_address IS NULL OR (
        provider='privy' AND length(wallet_address)=42 AND substr(wallet_address,1,2)='0x'
        AND substr(wallet_address,3) NOT GLOB '*[^0-9a-f]*')),
    linked_at_ms INTEGER NOT NULL CHECK(linked_at_ms >= 0),
    UNIQUE(provider,provider_subject)
);
CREATE INDEX IF NOT EXISTS identities_owner ON account_identities(account_id);
CREATE UNIQUE INDEX IF NOT EXISTS one_wallet ON account_identities(wallet_address)
    WHERE wallet_address IS NOT NULL;
CREATE TABLE IF NOT EXISTS characters (
    char_id INTEGER PRIMARY KEY,
    account_id INTEGER NOT NULL REFERENCES accounts ON DELETE CASCADE,
    realm_id TEXT NOT NULL,
    request_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    appearance BLOB NOT NULL CHECK(length(appearance) = 12),
    level INTEGER NOT NULL CHECK(level BETWEEN 1 AND 65535),
    xp INTEGER NOT NULL,
    kamas INTEGER NOT NULL,
    seals_valdoria INTEGER NOT NULL,
    seals_solmere INTEGER NOT NULL,
    seals_aethelwood INTEGER NOT NULL,
    unspent_stat_points INTEGER NOT NULL,
    vitality INTEGER NOT NULL,
    power INTEGER NOT NULL,
    lock INTEGER NOT NULL,
    dodge INTEGER NOT NULL,
    solar INTEGER NOT NULL,
    tide INTEGER NOT NULL,
    gale INTEGER NOT NULL,
    root INTEGER NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE(account_id,realm_id,request_id)
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_characters_account_realm
    ON characters(account_id,realm_id,char_id);
CREATE TABLE IF NOT EXISTS character_positions (
 char_id INTEGER PRIMARY KEY REFERENCES characters ON DELETE CASCADE,
 space_id INTEGER NOT NULL, x_mm INTEGER NOT NULL,y_mm INTEGER NOT NULL,z_mm INTEGER NOT NULL,
 yaw_mrad INTEGER NOT NULL, attuned INTEGER NOT NULL DEFAULT 0, updated_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS party_results (
 room_id INTEGER NOT NULL,battle_id INTEGER NOT NULL,terms TEXT NOT NULL,result TEXT NOT NULL,PRIMARY KEY(room_id,battle_id)
);
CREATE TABLE IF NOT EXISTS character_achievements (
 char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
 achievement_id TEXT NOT NULL, unlocked_at INTEGER NOT NULL,
 claimed INTEGER NOT NULL DEFAULT 0 CHECK(claimed IN (0,1)), PRIMARY KEY(char_id,achievement_id)
);
CREATE TABLE IF NOT EXISTS account_active_chars (
    account_id INTEGER NOT NULL,
    realm_id TEXT NOT NULL,
    char_id INTEGER NOT NULL,
    PRIMARY KEY(account_id,realm_id),
    FOREIGN KEY(account_id,realm_id,char_id)
        REFERENCES characters(account_id,realm_id,char_id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS encounter_sequence (
    singleton INTEGER PRIMARY KEY CHECK(singleton=1),
    room_id INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS encounter_receipts (
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    room_id INTEGER NOT NULL,
    battle_id INTEGER NOT NULL,
    challenge_id INTEGER NOT NULL CHECK(challenge_id BETWEEN 0 AND 5),
    challenge_status INTEGER NOT NULL CHECK(challenge_status BETWEEN 1 AND 2),
    xp INTEGER NOT NULL,
    sunmarks INTEGER NOT NULL,
    PRIMARY KEY(char_id,room_id,battle_id)
);
CREATE TABLE IF NOT EXISTS active_battles (
 room_id INTEGER NOT NULL, battle_id INTEGER NOT NULL UNIQUE,
 checkpoint TEXT NOT NULL CHECK(length(checkpoint) BETWEEN 1 AND 262144),
 plan_digest BLOB CHECK(plan_digest IS NULL OR length(plan_digest)=32),
 PRIMARY KEY(room_id,battle_id)
);
CREATE TABLE IF NOT EXISTS active_battle_seats (
 room_id INTEGER NOT NULL, battle_id INTEGER NOT NULL,
 seat INTEGER NOT NULL CHECK(seat BETWEEN 0 AND 3),
 char_id INTEGER NOT NULL UNIQUE REFERENCES characters ON DELETE RESTRICT,
 PRIMARY KEY(room_id,battle_id,seat),
 FOREIGN KEY(room_id,battle_id) REFERENCES active_battles ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS battle_drop_plans (
    room_id INTEGER NOT NULL, battle_id INTEGER NOT NULL,
    plan TEXT NOT NULL CHECK(length(plan) BETWEEN 1 AND 2048),
    PRIMARY KEY(room_id,battle_id),
    FOREIGN KEY(room_id,battle_id) REFERENCES active_battles ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS dungeon_drop_plans (
    run_id INTEGER PRIMARY KEY REFERENCES dungeon_runs ON DELETE CASCADE,
    plan TEXT NOT NULL CHECK(length(plan) BETWEEN 1 AND 2048)
);
CREATE TABLE IF NOT EXISTS dungeon_runs (
    run_id INTEGER PRIMARY KEY,
    plan_digest BLOB CHECK(plan_digest IS NULL OR length(plan_digest)=32),
    mob INTEGER NOT NULL,
    tier INTEGER NOT NULL CHECK(tier BETWEEN 0 AND 3),
    revision INTEGER NOT NULL,
    checkpoint TEXT NOT NULL,
    event TEXT NOT NULL,
    result INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS dungeon_progress (
    run_id INTEGER PRIMARY KEY REFERENCES dungeon_runs ON DELETE CASCADE,
    revision INTEGER NOT NULL CHECK(revision>0),
    progress TEXT NOT NULL CHECK(length(progress) BETWEEN 1 AND 4096)
);
CREATE TABLE IF NOT EXISTS dungeon_seats (
    run_id INTEGER NOT NULL REFERENCES dungeon_runs,
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    active INTEGER NOT NULL DEFAULT 1,
    tonic INTEGER,
    receipt TEXT,
    PRIMARY KEY(run_id,char_id)
);
CREATE UNIQUE INDEX IF NOT EXISTS one_active_run ON dungeon_seats(char_id) WHERE active=1;
CREATE TABLE IF NOT EXISTS workshop_orders (
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    request_id TEXT NOT NULL,
    station INTEGER NOT NULL,
    recipe TEXT NOT NULL,
    receipt TEXT NOT NULL,
    PRIMARY KEY(char_id,request_id)
);
CREATE TABLE IF NOT EXISTS character_professions (
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    profession_id INTEGER NOT NULL CHECK(profession_id BETWEEN 0 AND 3),
    level INTEGER NOT NULL CHECK(level BETWEEN 1 AND 20),
    xp INTEGER NOT NULL CHECK(xp >= 0 AND xp < 100 * level),
    PRIMARY KEY(char_id,profession_id)
);
CREATE TABLE IF NOT EXISTS character_inventory (
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    item_id TEXT NOT NULL,
    quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 4294967295),
    PRIMARY KEY(char_id,item_id)
);
CREATE INDEX IF NOT EXISTS idx_inventory_char ON character_inventory(char_id,item_id,quantity);
CREATE TABLE IF NOT EXISTS character_equipment (
    char_id INTEGER NOT NULL,
    slot INTEGER NOT NULL CHECK(slot BETWEEN 0 AND 3),
    item_id TEXT NOT NULL,
    PRIMARY KEY(char_id,slot),
    FOREIGN KEY(char_id,item_id) REFERENCES character_inventory(char_id,item_id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS character_charms (
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    charm_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    PRIMARY KEY(char_id,charm_id),
    UNIQUE(char_id,position)
);
CREATE TABLE IF NOT EXISTS character_milestones (
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    milestone_id TEXT NOT NULL,
    progress INTEGER NOT NULL CHECK(progress BETWEEN 0 AND 4294967295),
    PRIMARY KEY(char_id,milestone_id)
);
CREATE TABLE IF NOT EXISTS tx_receipts (
    char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
    tx_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    receipt TEXT,
    PRIMARY KEY(char_id,tx_id)
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_receipts_char ON tx_receipts(char_id,position,tx_id);
";

pub(super) fn open(path: Option<&Path>, legacy: Option<&Path>) -> io::Result<Connection> {
    let mut db = if let Some(path) = path {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            fs::OpenOptions::new()
                .create(true)
                .append(true)
                .mode(0o600)
                .open(path)?;
        }
        Connection::open(path)
    } else {
        Connection::open_in_memory()
    }
    .map_err(io::Error::other)?;
    db.set_prepared_statement_cache_capacity(STATEMENT_CACHE);
    db.execute_batch(SETTINGS).map_err(io::Error::other)?;
    if std::env::var("SOLVANE_ENV").as_deref() == Ok("prod") {
        db.pragma_update(None, "synchronous", "FULL")
            .map_err(io::Error::other)?;
    }
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(io::Error::other)?;
    tx.execute_batch(SCHEMA).map_err(io::Error::other)?;
    tx.execute_batch(crate::travel::SCHEMA)
        .map_err(io::Error::other)?;
    tx.execute_batch(crate::prestige::SCHEMA)
        .map_err(io::Error::other)?;
    migrate_title(&tx).map_err(io::Error::other)?;
    migrate_draws(&tx).map_err(io::Error::other)?;
    crate::builds::migrate(&tx).map_err(io::Error::other)?;
    crate::builds::migrate_mounts(&tx).map_err(io::Error::other)?;
    if let Some(path) = legacy
        && !tx
            .query_row("SELECT EXISTS(SELECT 1 FROM accounts)", [], |r| {
                r.get::<_, bool>(0)
            })
            .map_err(io::Error::other)?
        && path.try_exists()?
    {
        let store = AccountStore::load(path)?;
        for account in store.accounts() {
            repository::save_account(&tx, None, account).map_err(io::Error::other)?;
        }
    }
    // Reopen an existing link without rewriting its proof metadata. A subject
    // mapped to a different owner must trigger the unique constraint and roll
    // back the migration, even when both records predate the current writer.
    tx.execute_batch(
        "INSERT INTO account_identities(account_id,provider,provider_subject,linked_at_ms)
         SELECT a.account_id,'google',a.google_sub,0 FROM accounts a
         WHERE a.google_sub IS NOT NULL AND NOT EXISTS (
             SELECT 1 FROM account_identities i WHERE i.provider='google'
             AND i.provider_subject=a.google_sub AND i.account_id=a.account_id
         );",
    )
    .map_err(io::Error::other)?;
    tx.commit().map_err(io::Error::other)?;
    Ok(db)
}

// All databases pass through the same immediate transaction on open.
// Existing characters start with no selection, even if they own titles.
fn migrate_title(db: &Connection) -> rusqlite::Result<()> {
    if !db
        .prepare("SELECT 1 FROM pragma_table_info('characters') WHERE name='active_title'")?
        .exists([])?
    {
        db.execute_batch("ALTER TABLE characters ADD COLUMN active_title TEXT")?;
    }
    Ok(())
}

// A legacy run is the only case where both the draw and its commitment can be
// absent. Never repair a changed or missing draw when reopening a current DB.
fn migrate_draws(db: &Connection) -> rusqlite::Result<()> {
    for (table, join) in [
        (
            "active_battles",
            "battle_drop_plans USING(room_id,battle_id)",
        ),
        ("dungeon_runs", "dungeon_drop_plans USING(run_id)"),
    ] {
        if db
            .prepare("SELECT 1 FROM pragma_table_info(?) WHERE name='plan_digest'")?
            .exists([table])?
        {
            continue;
        }
        db.execute_batch(&format!(
            "ALTER TABLE {table} ADD COLUMN plan_digest BLOB
             CHECK(plan_digest IS NULL OR length(plan_digest)=32)"
        ))?;
        let mut read = db.prepare(&format!("SELECT a.rowid,plan FROM {table} a JOIN {join}"))?;
        let mut write = db.prepare(&format!("UPDATE {table} SET plan_digest=? WHERE rowid=?"))?;
        let mut rows = read.query([])?;
        while let Some(row) = rows.next()? {
            let plan: String = row.get(1)?;
            let digest = auth::crypto::sha256(plan.as_bytes());
            write.execute(rusqlite::params![digest, row.get::<_, i64>(0)?])?;
        }
    }
    Ok(())
}

#[test]
fn legacy_hands_migrate_once_without_consuming_the_offhand()
-> Result<(), Box<dyn std::error::Error>> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(SETTINGS)?;
    db.execute_batch(SCHEMA)?;
    db.execute_batch(crate::prestige::SCHEMA)?;
    db.execute_batch("
    INSERT INTO accounts(account_id,session_epoch) VALUES(1,1);
    INSERT INTO characters VALUES(1,1,'orelia',1,'Mira',zeroblob(12),1,0,0,0,0,0,2,0,4,0,0,0,0,0,0,1);
    INSERT INTO character_inventory VALUES(1,'helm_sun_crest',1),(1,'weapon_bell_hammer',1),
      (1,'offhand_aegis_tower',1),(1,'cloak_guild_mantle',1);
    INSERT INTO character_equipment VALUES(1,0,'helm_sun_crest'),(1,1,'weapon_bell_hammer'),
      (1,2,'offhand_aegis_tower'),(1,3,'cloak_guild_mantle');
    ")?;
    migrate_title(&db)?;
    migrate_title(&db)?;
    crate::builds::migrate(&db)?;
    crate::builds::migrate(&db)?;
    let hero = repository::character(&db, kernel::AccountId(1), kernel::CharId(1), false)?;
    let b = crate::builds::project(&db, &hero)?;
    assert_eq!(b.active_title, None);
    assert_eq!(
        b.slots[..4],
        [
            Some("helm_sun_crest"),
            Some("cloak_guild_mantle"),
            Some("weapon_bell_hammer"),
            None
        ]
    );
    assert_eq!(hero.inventory["offhand_aegis_tower"], 1);
    assert_eq!(hero.allocated_stats.unspent_points, 6);
    assert_eq!(&b.deck.slots[..3], &[32, 33, 34]);
    Ok(())
}
