//! Public world guide and authenticated personal Success ledger.
mod atlas;
mod field_book;
mod tactics;
pub(super) use atlas::dawnbreak;

use super::{Auth, Failure, bearer, store_error, workshop};
use crate::http_cache::{Cached, JsonCache};
use axum::{
    Json,
    extract::{Path, Query, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
};
use i18n::Locale;
use kernel::CharId;
use serde_json::{Value, json};
use sim_core::MobKind;
use std::{collections::BTreeMap, sync::Arc};

pub(super) async fn collision() -> Cached {
    static DATA: std::sync::OnceLock<Cached> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        Cached::new(
            sim_core::dawnbreak_map::COLLISION.into(),
            "application/octet-stream",
        )
    })
    .clone()
}

pub(super) async fn quests() -> Result<Cached, StatusCode> {
    static DATA: JsonCache = JsonCache::new();
    DATA.get(crate::quests::catalog)
}

pub(super) async fn locale(Path(file): Path<String>) -> Result<Cached, Failure> {
    static BUNDLES: [JsonCache; 5] = [const { JsonCache::new() }; 5];
    let code = file.strip_suffix(".json").unwrap_or_default();
    let lang = Locale::from_code(code);
    if lang.code() != code {
        return Err((StatusCode::NOT_FOUND, "unknown_locale"));
    }
    BUNDLES[lang as usize]
        .get(|| {
            lang.bundle_source()
                .lines()
                .filter_map(|s| s.split_once('='))
                .map(|(k, v)| (k.trim(), v.trim()))
                .collect::<BTreeMap<_, _>>()
        })
        .map_err(|status| (status, "invalid_locale"))
}

pub(super) async fn achievements(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    Query(params): Query<BTreeMap<String, u64>>,
) -> Result<Json<Value>, Failure> {
    let account = auth.verify(bearer(&headers)?).await?;
    let id = CharId(
        *params
            .get("character_id")
            .ok_or((StatusCode::BAD_REQUEST, "invalid_character"))?,
    );
    let (list, active_title) = auth
        .accounts
        .db
        .achievement_ledger(account.id, id)
        .await
        .map_err(store_error)?;
    let points: u32 = list
        .iter()
        .filter(|s| s.claimed)
        .map(|s| s.achievement.points)
        .sum();
    let titles = list
        .iter()
        .filter(|s| s.claimed)
        .filter_map(|s| s.achievement.title)
        .collect::<Vec<_>>();
    Ok(Json(
        json!({"character_id":id,"points":points,"titles":titles,"active_title":active_title,"achievements":list}),
    ))
}

pub(super) async fn title(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_title");
    let (account, _guard, body) = auth.edit(&headers, payload, invalid).await?;
    let id = CharId(body["character_id"].as_u64().ok_or(invalid)?);
    // Only explicit null clears a previously equipped title.
    let title = match body.get("title") {
        Some(Value::String(name)) => Some(name.clone()),
        Some(Value::Null) => None,
        _ => return Err(invalid),
    };
    let db = auth
        .accounts
        .db
        .for_session(account.id, account.session_epoch);
    let active = auth
        .accounts
        .write(db.set_active_title(account.id, id, title))
        .await
        .map_err(|err| match err {
            auth::StoreError::InvalidTransaction => (StatusCode::CONFLICT, "title_locked"),
            _ => store_error(err),
        })?;
    Ok(Json(json!({"character_id":id, "active_title":active})))
}

pub(super) async fn claim(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_achievement");
    let (a, _guard, body) = auth.edit(&headers, payload, invalid).await?;
    let id = CharId(body["character_id"].as_u64().ok_or(invalid)?);
    let key = body["achievement_id"].as_str().ok_or(invalid)?;
    let (sheet, first) = auth
        .accounts
        .write(auth.accounts.db.claim_achievement(a.id, id, key.into()))
        .await
        .map_err(|e| {
            if e == auth::StoreError::InvalidTransaction {
                (StatusCode::CONFLICT, "achievement_locked")
            } else {
                store_error(e)
            }
        })?;
    Ok(Json(
        json!({"character_id":id,"achievement_id":key,"claimed":true,"newly_claimed":first,"character":auth.sheet(a.id,&sheet).await?}),
    ))
}

#[rustfmt::skip]
fn zones()->Vec<Value>{
    [
        ("dawnbreak","Dawnbreak Isle",[1,15],"","","music_dawnbreak"),
        ("valdoria","Valdoria Mainland",[15,25],"Ch. 0: Dawn-Skiff Certification","Sky-Harbor Pier","music_valdoria"),
        ("solmere","Solmere Marshes",[25,35],"Ch. 1: The Bridge-Keeper's Oath","Restore the Mainland Waystone Seal","music_solmere"),
        ("aethelwood","Aethelwood Canopy",[35,45],"Ch. 1: The Bridge-Keeper's Oath","Restore the Mainland Waystone Seal","music_aethelwood"),
        ("vaelen_koi","Vaelen-Koi",[30,45],"Bridge of Four Lanterns","Speak with the Tide-Cantor",""),
        ("coralis","Coralis Canopy",[45,65],"Charts of the Singing Reef","Craft a Resonance Compass",""),
        ("rimehold","Rimehold",[65,110],"The Brass Icebreaker","Forge a Solar-Core Hull Plate",""),
        ("chorus_rift","Chorus Rift",[110,200],"Reassembly of the Six Shards","",""),
    ].into_iter().enumerate().map(|(i,(id,name,band,quest,requires,music))|{
        let quest_id=match i{1=>Some("Q0.5"),2|3=>Some("Q1.3"),_=>None};
        json!({"id":id,"name":name,"level_range":band,"unlock_quest":quest,"quest_id":quest_id,
            "requires":requires,"charted_only":i>=4,"locked":i>=4,"music_id":music})
    }).collect()
}

pub(super) fn dungeons() -> Value {
    let tiers = (1..=3)
        .map(|tier| {
            json!({"tier":tier,"enemy_pct":sim_core::enemy_percent(tier),
        "policy_version":12,"reward_pct":server_db::track_percent(tier,false),"objective_pct":server_db::track_percent(tier,true),"tokens":1,"sunmarks":0})
        })
        .collect::<Vec<_>>();
    json!([
        {"id":14,"name":"Silent Crypt","zone_id":"dawnbreak","level_range":[8,12],"music_id":"music_silent_crypt","base_xp":120,"herbs":2,"rare_pool":server_db::rare_pool(true),
         "rooms":["Avoid the paired stripes","Use sarcophagus cover","Alternate lane and crossbar"],"tiers":tiers},
        {"id":16,"name":"Belfry of the Bell-Archon","zone_id":"valdoria","level_range":[20,25],"music_id":"music_belfry_boss","base_xp":300,"herbs":4,"rare_pool":server_db::rare_pool(false),
         "rooms":["Evade the bell sweep","Cross the moving lane","Break the Chime Shield"],"tiers":tiers}
    ])
}

#[rustfmt::skip]
const FAMILIES:[(&str,&str,&str,&str,&str);9]=[
    ("sun_meadow","Sun-Meadow Kin","dawnbreak","dawnbreak_initiate","Meadow bells taught the first pack to track the missing beat of the Broken Chorus."),
    ("briar_thorn","Briar-Thorn Brood","aethelwood","aethelwood_root_woven","Roots carry a splinter of the Broken Chorus from the grove to the canopy."),
    ("hollow","Hollow Bell-Echoes","dawnbreak","sun_dew_artisan","The mute cloister holds a note the Broken Chorus could never finish."),
    ("clockwork","Clockwork Belfry Wardens","valdoria","valdoria_vanguard","The Archon wound its sentries to keep time after the Broken Chorus fell silent."),
    ("salt_reef","Salt-Reef Lurkers","solmere","solmere_tide_caller","At low tide, the reef repeats the drowned voices of the Broken Chorus."),
    ("archmonsters","Archmonsters","","","Golden overtones mark champions touched by the Broken Chorus."),
    ("ink_spirits","Four-Lantern Ink-Spirits","vaelen_koi","","Mist calligraphers trace four voices of the Broken Chorus."),
    ("alchimeras","Singing-Reef Alchimeras","coralis","","Glass coral preserves a living score of the Broken Chorus."),
    ("gearwolves","Frost-Bound Gearwolves","rimehold","","Brass hearts keep the Broken Chorus alive beneath the ice."),
];

const CHAMPIONS: [(&str, MobKind); 5] = [
    ("Gildwing the First", MobKind::BellPup),
    ("Bramblemaw the Untamed", MobKind::ThornWisp),
    ("Vesper the Unrung", MobKind::EchoWisp),
    ("Pendulum-Seven", MobKind::BellHound),
    ("Skerry the Salt-Crowned", MobKind::TideSentinel),
];

fn drops(kind: MobKind, champion: bool, packs: &[Value]) -> Vec<Value> {
    // Champions can only replace the leader of a roaming pack.
    let eligible = |id: &Value| {
        !champion
            || packs.iter().any(|p| {
                p["id"] == *id && p["dungeon"] != true && p["members"][0]["kind"] == kind as u8
            })
    };
    let mut list = super::equipment::sources()
        .into_iter()
        .filter(|row| row["kind"] == kind as u8)
        .filter(|row| {
            row["encounter_ids"]
                .as_array()
                .is_some_and(|ids| ids.iter().any(eligible))
        })
        .collect::<Vec<_>>();
    for (region, name) in ["Valdoria", "Solmere", "Aethelwood"]
        .into_iter()
        .enumerate()
    {
        let ids =
            sim_core::ROAMING_MOBS
                .iter()
                .filter(|s| {
                    s.region as usize == region
                        && s.roster().members.iter().enumerate().any(|(i, m)| {
                            (!champion || i == 0) && m.level > 0 && m.kind == kind as u8
                        })
                })
                .map(|s| s.id)
                .collect::<Vec<_>>();
        if ids.is_empty() && kind != MobKind::BellArchon {
            continue;
        }
        if kind == MobKind::BellArchon && region != 0 {
            continue;
        }
        let gear = auth::ITEM_CATALOG
            .iter()
            .filter(|i| i.drop_region == Some(name));
        let rotation = gear
            .clone()
            .filter(|i| i.kind == auth::ItemKind::Gear)
            .map(|i| i.id)
            .collect::<Vec<_>>();
        let fallback = gear
            .filter(|i| i.kind == auth::ItemKind::Material)
            .map(|i| i.id)
            .next();
        let condition = if kind == MobKind::BellArchon {
            "Belfry story clear"
        } else {
            "Mainland pack victory"
        };
        list.push(json!({"condition":condition,"region":name,"pack_ids":ids,"percent":100,"rotation":rotation,
            "rule":"One personal drop. Start at prior wins modulo four and skip owned pieces.","fallback":fallback}));
    }
    if field_book::is_boss(kind) {
        let crypt = kind == MobKind::Latchback;
        list.push(json!({"condition":"Resonance final chest","percent":100,
            "items":[{"id":"mat_ley_herb","base_count":if crypt{2}else{4}}],
            "pick_one":server_db::rare_pool(crypt),
            "rule":"One piece per hero. The chest favors a piece you do not own."}));
        list.push(json!({"condition":"Tier 2 or 3 Final Chest","percent":100,
            "items":server_db::CHEST_MATERIALS.map(|(id,_,_,_)|json!({"id":id,"count":1}))}));
    }
    if kind == MobKind::Latchback {
        list.push(json!({"item_id":"cloak_rune_pack","percent":100,"condition":"Silent Crypt first clear"}));
    }
    list
}

fn monster(k: MobKind, champion: u8, name: &str, packs: &[Value]) -> Value {
    let id = k as usize;
    let family = server_db::FAMILY_BY_KIND[id];
    let (key, _, zone, _, lore) = FAMILIES[family];
    let zone = match id {
        5 | 6 => "dawnbreak",
        12..=16 => "valdoria",
        _ => zone,
    };
    let band = match id {
        0 => [15, 25],
        12..=16 => [20, 25],
        1 => [25, 35],
        2 => [35, 45],
        5 | 6 => [4, 12],
        7..=9 => [1, 6],
        _ => [6, 14],
    };
    let audio = match id {
        0 | 7 | 8 => "bell_hound",
        1 | 14 => "tide_lurker",
        2 | 5 | 6 | 15 => "briar_thorn",
        3 | 4 | 16 => "hollow_echo",
        12 => "bell_archon_boss",
        _ => "bronze_sentinel",
    };
    // The exported audio index predates three appended combat codes.
    let audio_kind = match k {
        MobKind::BellArchon => 16,
        MobKind::BronzeSentinel => 12,
        MobKind::BelfryEcho => 13,
        _ => id,
    };
    let [solar, tide, gale, root] = k.resistances();
    let (blurb, habit) = field_book::notes(k, champion);
    json!({"id":if champion==0{id}else{16+usize::from(champion)},"kind":id,"family_id":key,
        "is_archmonster":champion!=0,"archmonster":champion,"name":name,"name_key":k.name_key(255,true),
        "level_range":band,"zone_id":zone,"hp":k.stats(true).0,"follower_hp":k.stats(false).0,
        "resists":{"solar":solar,"tide":tide,"gale":gale,"root":root},"ai_archetype":format!("{:?}",k.archetype()),
        "spells":tactics::kit(k),"audio_kind_id":audio_kind,"audio_family":audio,"lore":lore,
        "is_boss":field_book::is_boss(k),"lore_blurb":blurb,"behavior_note":habit,"drops":drops(k,champion!=0,packs)})
}

fn patrol_profile(m: sim_core::MobSnapshot) -> Option<Value> {
    let p = m.pack;
    let zone = match m.id {
        0 | 1 => "valdoria",
        2 | 3 => "solmere",
        4 | 5 => "aethelwood",
        sim_core::SILENT_CRYPT => return None,
        _ => "dawnbreak",
    };
    let grant = sim_core::ROAMING_MOBS
        .get(usize::from(m.id))
        .map(|spec| spec.loot())
        .or_else(|| sim_core::sanctuary_loot(m.id))?;
    let members = p
        .members
        .iter()
        .take(usize::from(p.count))
        .enumerate()
        .map(|(i, u)| {
            let kind = MobKind::ALL[usize::from(u.kind)];
            json!({"kind":u.kind,"level":u.level,"leader":i==0,"name_key":kind.name_key(m.id,i==0)})
        })
        .collect::<Vec<_>>();
    Some(
        json!({"id":m.id,"zone_id":zone,"x_mm":m.pos.x_mm,"z_mm":m.pos.z_mm,"level":p.level,
        "members":members,
        // Zero means a varied arena, drawn at reservation (ADR-0034).
        "board_id":if m.id==sim_core::HOLLOW_ECHO.id{p.board_id.0}else{0},"recommended_seats":p.count,
        "base_xp":grant.xp_gained,"sunmarks":grant.kamas_gained,
        "one_time":m.id>=6,"max_stars":if m.id<6{3}else{0}}),
    )
}

// Instanced enemies have no outdoor patrol. Locate their entrance and show the
// actual room roster from sanctuary::open_room and belfry::belfry_room.
fn gate_profile(id: u8, waves: &[&[MobKind]]) -> Value {
    let (zone, gate, board) = if id == sim_core::BELFRY_DUNGEON {
        ("valdoria", sim_core::WAYSTONES[0].1, 7)
    } else {
        ("dawnbreak", sim_core::dawnbreak_map::CRYPT_GATE, 3)
    };
    let mut members = vec![];
    for (room, wave) in waves.iter().enumerate() {
        for (i, &k) in wave.iter().enumerate() {
            members.push(json!({"kind":k as u8,"room":room+1,"leader":i==0,"level":1,
                "name_key":k.name_key(id,i==0),"pack_level":wave.len()}));
        }
    }
    let loot = sim_core::sanctuary_loot(id);
    json!({"id":id,"zone_id":zone,"level":waves[0].len(),"members":members,"dungeon":true,
        "board_id":board,"max_stars":0,"recommended_seats":1,"x_mm":gate.x_mm,"z_mm":gate.z_mm,
        "base_xp":loot.as_ref().map_or(0,|l|l.xp_gained),"sunmarks":loot.map_or(0,|l|l.kamas_gained),"one_time":true})
}

fn profiles(patrols: &[sim_core::MobSnapshot]) -> Vec<Value> {
    use MobKind::{
        BelfryEcho, BellArchon, BronzeSentinel, ChalkBeetle, CloisterSentinel, EchoWisp, Latchback,
        ThornStalker, TideLurker,
    };
    let mut list = patrols
        .iter()
        .copied()
        .filter_map(patrol_profile)
        .collect::<Vec<_>>();
    list.push(gate_profile(
        sim_core::SILENT_CRYPT,
        &[&[EchoWisp], &[CloisterSentinel, ChalkBeetle], &[Latchback]],
    ));
    list.push(gate_profile(sim_core::CRYPT_REHEARSAL, &[&[Latchback]]));
    list.push(gate_profile(
        sim_core::BELFRY_DUNGEON,
        &[
            &[BronzeSentinel, BelfryEcho],
            &[TideLurker, ThornStalker],
            &[BellArchon],
        ],
    ));
    list.sort_by_key(|row| row["id"].as_u64());
    list
}

pub(super) async fn encyclopedia(
    State(auth): State<Arc<Auth>>,
) -> impl axum::response::IntoResponse {
    auth.accounts.content.current().encyclopedia()
}

pub(crate) fn base_guide() -> (Value, Value) {
    let catalog = workshop::catalog_view();
    let mut guide = catalog.clone();
    guide["equipment_sources"] = json!(super::equipment::sources());
    guide["zones"] = json!(zones());
    let room = sim_core::CombatRoom::default();
    let mut patrols = room.mobs();
    patrols.extend(room.mobs_for(CharId(0), kernel::SpaceId::Dawnbreak));
    atlas::add_layers(&mut guide, &patrols);
    let packs = profiles(&patrols);
    guide["districts"] = json!(
        [
            ("A", "Sun-Bell Citadel & Awakening Dais", [1, 5]),
            ("B", "Windmill Terraces & Sun-Dew Brook", [1, 5]),
            ("C", "Whispering Blossom Grove", [5, 9]),
            ("D", "Limestone Quarry & Forge Terrace", [5, 9]),
            ("E", "Resonance Amphitheater & Training Yard", [5, 9]),
            ("F", "Sunken Cloister & Silent Crypt Courtyard", [8, 12]),
            ("G", "Sky-Harbor Village, Inn & Dawn-Skiff Docks", [12, 15])
        ]
        .map(|(id, name, band)| {
            json!({"zone_id":"dawnbreak","id":id,"name":name,"level_range":band})
        })
    );
    guide["families"] = json!(FAMILIES.map(|(id, name, zone, panoply, lore)| {
        let live = server_db::PANOPLIES.iter().any(|set| set.id == panoply);
        let success = server_db::ACHIEVEMENTS
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.id);
        json!({"id":id,"name":name,"zone_id":zone,"panoply_id":live.then_some(panoply),
            "panoply_ids":server_db::PANOPLIES.iter().zip(["sun_meadow","hollow","clockwork","clockwork","sun_meadow","hollow","salt_reef","briar_thorn"]).filter_map(|(p,f)|(id==f).then_some(p.id)).collect::<Vec<_>>(),
            "planned_panoply":(!live && !panoply.is_empty()).then_some(panoply),
            "achievement_id":success,"lore":lore})
    }));
    let mut monsters = MobKind::ALL
        .map(|k| {
            monster(
                k,
                0,
                i18n::translate(Locale::En, k.name_key(255, true)),
                &packs,
            )
        })
        .to_vec();
    for (n, (name, k)) in (1..).zip(CHAMPIONS) {
        monsters.push(monster(k, n, name, &packs));
    }
    guide["monsters"] = Value::Array(monsters);
    guide["packs"] = Value::Array(packs);
    (guide, catalog)
}
