//! One writer owns both hand changes, deck initialization and derived combat totals.
use crate::sql::CachedSql;
use crate::{
    DbReactor, DbResult, GEAR, Item, PANOPLIES, dungeon::require_idle, repository::character,
};
use auth::{Character, CharacterSummary, StoreError};
use kernel::{
    AccountId, CharId, ClassId,
    deck::Deck,
    mount::Mount,
    paperdoll::{Grants, Slots, VISUAL},
};
use rusqlite::{Connection, OptionalExtension, params};

mod mounts;
mod orders;
pub(super) use mounts::migrate as migrate_mounts;
pub use orders::EquipmentOrder;
const INVALID: StoreError = StoreError::InvalidItem;
fn item(id: &str) -> Result<&'static Item, StoreError> {
    GEAR.iter().find(|g| g.id == id).ok_or(INVALID)
}

pub(super) fn migrate(db: &Connection) -> DbResult<()> {
    db.execute_batch("
    CREATE TABLE IF NOT EXISTS character_decks (
      char_id INTEGER PRIMARY KEY REFERENCES characters ON DELETE CASCADE,
      slots_json TEXT NOT NULL, passive_id INTEGER NOT NULL DEFAULT 0);
    CREATE TABLE IF NOT EXISTS equipment_orders(
        char_id INTEGER NOT NULL REFERENCES characters ON DELETE CASCADE,
        request_id INTEGER NOT NULL, terms TEXT NOT NULL, receipt TEXT NOT NULL,
        PRIMARY KEY(char_id,request_id));
    CREATE TABLE IF NOT EXISTS equipment_schema(singleton INTEGER PRIMARY KEY CHECK(singleton=1),version INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS equipment_legacy_access(char_id INTEGER NOT NULL,item_id TEXT NOT NULL,
      PRIMARY KEY(char_id,item_id), FOREIGN KEY(char_id,item_id) REFERENCES character_inventory ON DELETE CASCADE);
    CREATE TABLE IF NOT EXISTS character_builds(char_id INTEGER PRIMARY KEY REFERENCES characters ON DELETE CASCADE,
      refunded INTEGER NOT NULL, initiative INTEGER NOT NULL DEFAULT 0);
    CREATE TABLE IF NOT EXISTS dungeon_draws(run_id INTEGER,char_id INTEGER,draw INTEGER NOT NULL,PRIMARY KEY(run_id,char_id),FOREIGN KEY(run_id,char_id) REFERENCES dungeon_seats ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED);
    CREATE TABLE IF NOT EXISTS dungeon_visits(run_id INTEGER,char_id INTEGER UNIQUE,opened INTEGER NOT NULL DEFAULT 0,PRIMARY KEY(run_id,char_id),FOREIGN KEY(run_id,char_id) REFERENCES dungeon_seats ON DELETE CASCADE);
    ")?;
    let v = db
        .query_row(
            "SELECT version FROM equipment_schema WHERE singleton=1",
            [],
            |r| r.get::<_, u8>(0),
        )
        .optional()?;
    if v == Some(2) {
        return Ok(());
    }
    if v.is_some() || db.prepare("PRAGMA foreign_key_check")?.exists([])? {
        return Err(INVALID.into());
    }
    let mut q = db.prepare("SELECT slot,item_id FROM character_equipment")?;
    let mut rows = q.query([])?;
    while let Some(r) = rows.next()? {
        if VISUAL.get(r.get::<_, usize>(0)?)
            != Some(&usize::from(item(&r.get::<_, String>(1)?)?.slot_id))
        {
            return Err(INVALID.into());
        }
    }
    drop(rows);
    drop(q);
    db.execute_batch("
    ALTER TABLE character_equipment RENAME TO old_slots;
    CREATE TABLE character_equipment(char_id INTEGER NOT NULL,
      slot INTEGER NOT NULL CHECK(slot BETWEEN 0 AND 11),item_id TEXT NOT NULL,
      PRIMARY KEY(char_id,slot), UNIQUE(char_id,item_id),
      FOREIGN KEY(char_id,item_id) REFERENCES character_inventory ON DELETE CASCADE);
    INSERT INTO character_equipment SELECT char_id,CASE slot WHEN 1 THEN 2 WHEN 2 THEN 3 WHEN 3 THEN 1 ELSE 0 END,item_id
      FROM old_slots AS a WHERE NOT (slot=2 AND EXISTS(SELECT 1 FROM old_slots b WHERE b.char_id=a.char_id AND b.item_id='weapon_bell_hammer'));
    DROP TABLE old_slots;
    INSERT INTO character_builds(char_id,refunded) SELECT char_id,power FROM characters;
    UPDATE characters SET unspent_stat_points=unspent_stat_points+power,power=0;
    INSERT INTO equipment_schema VALUES(1,2);")?;
    for g in GEAR.iter().filter(|g| g.code <= 15) {
        db.execute("INSERT INTO equipment_legacy_access SELECT char_id,item_id FROM character_inventory WHERE item_id=?",[g.id])?;
    }
    let mut q = db.prepare("SELECT char_id,appearance,level FROM characters")?;
    let mut rows = q.query([])?;
    while let Some(r) = rows.next()? {
        let look: [u8; 12] = r.get(1)?;
        store(
            db,
            CharId(r.get(0)?),
            Deck::BLANK.fill(ClassId(look[0]), r.get(2)?),
        )?;
    }
    Ok(())
}

fn store(db: &Connection, id: CharId, deck: Deck) -> DbResult<()> {
    db.execute_cached(
        "INSERT INTO character_decks VALUES(?,?,?) ON CONFLICT(char_id) DO UPDATE SET
        slots_json=excluded.slots_json,passive_id=excluded.passive_id",
        params![id.0, serde_json::to_string(&deck.slots)?, deck.passive_id],
    )?;
    Ok(())
}
fn deck(db: &Connection, h: &Character) -> DbResult<Deck> {
    let class = ClassId(h.appearance.to_bytes()[0]);
    let row = db
        .row_cached(
            "SELECT slots_json,passive_id FROM character_decks WHERE char_id=?",
            [h.id.0],
            crate::sql::pair::<String, _>,
        )
        .optional()?;
    let saved = if let Some((json, passive_id)) = row {
        Deck {
            slots: serde_json::from_str(&json)?,
            passive_id,
        }
    } else {
        Deck::BLANK
    };
    let d = saved.fill(class, h.level);
    if !class.playable() {
        return Ok(Deck::BLANK);
    }
    if !d.valid(class, h.level) {
        return Err(INVALID.into());
    }
    Ok(d)
}

fn slots(db: &Connection, id: CharId) -> DbResult<Slots> {
    let mut slots = [None; 12];
    crate::repository::equipment(db, id, |i, gear| {
        *slots.get_mut(i).ok_or(INVALID)? = Some(gear.ok_or(INVALID)?.id);
        Ok(())
    })?;
    Ok(slots)
}
pub(super) fn sync(db: &Connection, h: &Character, old: Option<&Character>) -> DbResult<()> {
    let id = h.id;
    if old.is_none() {
        db.execute_cached(
            "INSERT INTO character_builds(char_id,refunded) VALUES(?,0)",
            [id.0],
        )?;
        if !h.inventory.contains_key("weapon_practice_mallet") {
            db.execute_cached("INSERT INTO equipment_legacy_access SELECT char_id,item_id FROM character_inventory WHERE char_id=?",[id.0])?;
        }
        mounts::grant(db, id, Mount::SunStrider)?;
    }
    if old.is_none_or(|o| {
        o.level != h.level || o.appearance.to_bytes()[0] != h.appearance.to_bytes()[0]
    }) {
        let next = if old.is_some_and(|o| o.appearance.to_bytes()[0] != h.appearance.to_bytes()[0])
        {
            Deck::BLANK.fill(ClassId(h.appearance.to_bytes()[0]), h.level)
        } else {
            deck(db, h)?
        };
        store(db, id, next)?;
    }
    if old.is_some_and(|o| o.equipment_bytes == h.equipment_bytes) {
        return Ok(());
    }
    let mut gear = slots(db, id)?;
    for slot in auth::EquipSlot::ALL {
        let i = slot as usize;
        let model = h.equipment_bytes[i];
        if old.is_some_and(|o| o.equipment_bytes[i] == model) {
            continue;
        }
        let fits = |g: &&Item| {
            usize::from(g.slot_id) == VISUAL[i]
                && g.piece_index == model
                && h.inventory.contains_key(g.id)
        };
        gear[VISUAL[i]] = if model == 0 {
            None
        } else {
            Some(
                GEAR.iter()
                    .find(|g| fits(g) && (g.code == 21 || g.code >= 58))
                    .or_else(|| GEAR.iter().find(fits))
                    .ok_or(StoreError::ItemNotOwned)?
                    .id,
            )
        };
    }
    if gear[2].is_some_and(|k| item(k).is_ok_and(|g| g.two_handed)) {
        gear[3] = None;
    }
    save(db, h, gear)
}
fn validate(db: &Connection, h: &Character, gear: Slots) -> DbResult<()> {
    let mut limited = [false; 2];
    for (i, key) in gear.iter().enumerate() {
        let Some(key) = *key else { continue };
        let g = item(key)?;
        if gear[..i].contains(&Some(key))
            || (usize::from(g.slot_id) != i && !(i == 9 && g.slot_id == 8))
            || (g.two_handed && gear[3].is_some())
        {
            return Err(INVALID.into());
        }
        if g.rarity_id >= 5 && std::mem::replace(&mut limited[usize::from(g.rarity_id - 5)], true) {
            return Err(INVALID.into());
        }
        if !h.inventory.contains_key(key) {
            return Err(StoreError::ItemNotOwned.into());
        }
        if h.level < g.level
            && !db
                .prepare_cached(
                    "SELECT 1 FROM equipment_legacy_access WHERE char_id=? AND item_id=?",
                )?
                .exists(params![h.id.0, key])?
        {
            return Err(INVALID.into());
        }
    }
    Ok(())
}
fn save(db: &Connection, h: &Character, gear: Slots) -> DbResult<()> {
    validate(db, h, gear)?;
    db.execute_cached("DELETE FROM character_equipment WHERE char_id=?", [h.id.0])?;
    let mut insert = db.prepare_cached("INSERT INTO character_equipment VALUES(?,?,?)")?;
    for (i, id) in gear.into_iter().enumerate() {
        if let Some(key) = id {
            insert.execute(params![h.id.0, i, key])?;
        }
    }
    Ok(())
}

/// Complete owner-private build at one SQLite revision.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Build {
    /// Selected achievement title. Legacy equipment receipts predate titles.
    #[serde(default)]
    pub active_title: Option<String>,
    /// Worn nameplate ornament.
    #[serde(default)]
    pub active_ornament_id: Option<String>,
    /// Hat on the traveler's Trivet.
    #[serde(default)]
    pub active_trivet_hat_id: Option<String>,
    /// Displaced secondary item for this operation.
    pub auto_removed: Option<String>,
    /// IDs grandfathered by migration.
    pub legacy_access: Vec<String>,
    /// True for preview and previously applied orders.
    #[serde(skip)]
    pub read_only: bool,
    /// Final capped stats.
    pub sheet: CharacterSummary,
    /// Ten active slots and preferred passive badge.
    pub deck: Deck,
    /// Position-indexed inventory identities.
    #[serde(deserialize_with = "orders::decode_slots")]
    pub slots: Slots,
    /// Pieces per panoply.
    pub counts: [u8; 8],
    /// Grant breakdown.
    pub grants: Grants,
    /// Total turn priority.
    pub initiative: u16,
    /// Monotone character revision.
    pub version: u64,
}

pub(super) fn project(db: &Connection, h: &Character) -> DbResult<Build> {
    project_slots(db, h, slots(db, h.id)?)
}
fn project_slots(db: &Connection, h: &Character, slots: Slots) -> DbResult<Build> {
    let mut counts = [0u8; 8];
    let mut grants = Grants::default();
    for key in slots.into_iter().flatten() {
        let g = item(key)?;
        grants.add(g.stats);
        if let Some(index) = g.set {
            counts[index] += 1;
        }
    }
    for (set, n) in PANOPLIES.iter().zip(counts) {
        for &b in set.thresholds.iter().take(usize::from(n.saturating_sub(1))) {
            grants.add(b);
        }
    }
    let mut plain = h.clone();
    plain.equipment_bytes = [0; 4];
    let mut sheet = CharacterSummary::from(&plain);
    sheet.equipment_bytes = VISUAL.map(|i| {
        slots[i]
            .and_then(|id| item(id).ok())
            .map_or(0, |g| g.piece_index)
    });
    let class = ClassId(sheet.appearance_bytes[0]);
    let (lock, dodge) = class.tackle_stats();
    let s = &mut sheet.stats;
    s.max_hp += grants.max_hp;
    s.combat_bonus.max_hp += grants.max_hp;
    s.combat_bonus.lock = s.combat_bonus.lock.saturating_add(grants.lock);
    s.combat_bonus.dodge = s.combat_bonus.dodge.saturating_add(grants.dodge);
    s.lock = lock.saturating_add(s.combat_bonus.lock);
    s.dodge = dodge.saturating_add(s.combat_bonus.dodge);
    s.ap = (6 + grants.ap).min(10);
    s.mp = (3 + grants.mp).min(6);
    s.damage_pct = s.damage_pct.min(50);
    s.combat_bonus.damage_pct = s.damage_pct;
    for (v, extra) in [
        &mut s.solar_pct,
        &mut s.tide_pct,
        &mut s.gale_pct,
        &mut s.root_pct,
    ]
    .into_iter()
    .zip(grants.elements)
    {
        *v = v.saturating_add(extra + grants.mastery).min(150);
    }
    let (version, invested, active_title) = db.row_cached(
        "SELECT version,initiative,active_title FROM characters JOIN character_builds USING(char_id) WHERE char_id=?",
        [h.id.0], |r| Ok((r.get(0)?, r.get::<_,u16>(1)?, r.get(2)?)),
    )?;
    let legacy_access = db
        .prepare_cached(
            "SELECT item_id FROM equipment_legacy_access WHERE char_id=? ORDER BY item_id",
        )?
        .query_map([h.id.0], |r| r.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let (active_ornament_id, active_trivet_hat_id) = crate::prestige::worn(db, h.id)?;
    Ok(Build {
        active_title,
        active_ornament_id,
        active_trivet_hat_id,
        auto_removed: None,
        read_only: false,
        legacy_access,
        sheet,
        grants,
        counts,
        slots,
        deck: deck(db, h)?,
        version,
        initiative: class.initiative() + 3 * invested + grants.initiative,
    })
}

impl DbReactor {
    /// Read all equipment and combat facts at a single revision.
    pub async fn build(&self, owner: AccountId, id: CharId) -> Result<Build, StoreError> {
        self.read(move |db| project(db, &character(db, owner, id, false)?))
            .await
    }
    /// Validate every slot before replacing the old loadout.
    pub async fn equip(
        &self,
        owner: AccountId,
        id: CharId,
        slot: usize,
        key: Option<String>,
        expected: Option<u64>,
    ) -> Result<Build, StoreError> {
        self.equipment_order(
            owner,
            id,
            EquipmentOrder {
                slot,
                key,
                expected,
                request: None,
                preview: false,
            },
            false,
        )
        .await
    }
    /// No client-provided level or Order is trusted.
    pub async fn set_deck(
        &self,
        owner: AccountId,
        id: CharId,
        next: Deck,
    ) -> Result<Build, StoreError> {
        self.write(move |db| {
            let h = character(db, owner, id, false)?;
            require_idle(db, id)?;
            if !next.valid(ClassId(h.appearance.to_bytes()[0]), h.level) {
                return Err(INVALID.into());
            }
            if deck(db, &h)? == next {
                return project(db, &h);
            }
            store(db, id, next)?;
            db.execute_cached(
                "UPDATE characters SET version=version+1 WHERE char_id=?",
                [id.0],
            )?;
            project(db, &h)
        })
        .await
    }
}

impl DbReactor {
    /// Spend points in an available Way or a secondary characteristic.
    pub async fn invest(
        &self,
        owner: AccountId,
        id: CharId,
        stat: String,
        n: u16,
    ) -> Result<Build, StoreError> {
        self.write(move|db|{
            require_idle(db,id)?;
            let mut h=character(db,owner,id,false)?;
            let before=h.clone();
            let class=h.appearance.class;
            let a=&mut h.allocated_stats;
            if n==0 || n>a.unspent_points{return Err(StoreError::InsufficientStatPoints.into())}
            if stat=="initiative"{
                if db.execute_cached("UPDATE character_builds SET initiative=initiative+? WHERE char_id=? AND initiative+?<=20",params![n,id.0,n])?!=1{
                    return Err(StoreError::InvalidStatKind.into());
                }
                a.unspent_points-=n;
            }else{
                use auth::StatKind::{Dodge,Lock,Gale,Root,Solar,Tide,Power,Vitality};
                let kind=stat.parse()?;
                let invalid=match kind{
                    Power=>true,Vitality=>false,
                    Dodge=>a.dodge.saturating_add(n)>20,Lock=>a.lock.saturating_add(n)>20,
                    Solar=>a.solar.saturating_add(n)>50,
                    Tide=>class==ClassId::AEGISWARDEN || a.tide.saturating_add(n)>50,
                    Root=>matches!(class.0,1|6)|| a.root.saturating_add(n)>50,
                    Gale=>matches!(class.0,2..=4)||a.gale.saturating_add(n)>50,
                };
                if invalid{return Err(StoreError::InvalidStatKind.into())}
                a.allocate(kind,n)?;
            }
            crate::repository::save_character(db,owner,Some(&before),&h)?;
            project(db,&h)
        }).await
    }
}
