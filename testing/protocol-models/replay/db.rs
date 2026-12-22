//! SQLite writer replay. Run with just replay-formal.
#![forbid(unsafe_code)]
use kernel::{
    AccountId, CharId, MatchId, RegionId,
    dungeon::SILENT_CRYPT,
    mount::Mount,
    paperdoll::{Rarity, Slot},
};
use server_db::{
    BattleKey, BattleWrite, CombatCredit, DbReactor, DropTerms, DungeonWrite, EncounterGrant, GEAR,
    RunEvent,
};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

async fn guest(db: &DbReactor, name: &str) -> Result<(AccountId, CharId)> {
    let (a, c) = db
        .create_guest(1, name.to_owned(), [0; 12], Some([0; 4]))
        .await?;
    db.story_action(a, c, |h| {
        h.level = 45;
        h.kamas = 40;
        h.seals[RegionId::Valdoria as usize] = 2;
        for g in GEAR {
            h.inventory.insert(g.id.into(), 2);
        }
        h.inventory.insert("mat_ley_herb".into(), 6);
        h.inventory.insert("mat_tide_pearl".into(), 2);
        Ok(())
    })
    .await?;
    Ok((a, c))
}

#[tokio::test]
async fn caps_rings_hands_and_stale_version() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = guest(&db, "Nia").await?;
    let wear = |slot: Slot, key: &str| db.equip(a, c, slot as usize, Some(key.into()), None);
    let amulet = wear(Slot::Amulet, "amulet_unrung_heart").await?;
    assert!(wear(Slot::Charm, "charm_tideglass").await.is_err());
    let board = wear(Slot::Offhand, "offhand_pier_board").await?;
    let hammer = wear(Slot::MainHand, "weapon_bell_hammer").await?;
    assert_eq!(hammer.slots[Slot::Offhand as usize], None);
    assert!(wear(Slot::Offhand, "offhand_pier_board").await.is_err());
    assert!(
        db.equip(a, c, Slot::MainHand as usize, None, Some(board.version))
            .await
            .is_err()
    );
    assert_eq!(db.build(a, c).await?.version, hammer.version);
    wear(Slot::MainHand, "weapon_reed_rod").await?;
    wear(Slot::Ring1, "ring_echo").await?;
    assert!(wear(Slot::Ring2, "ring_echo").await.is_err());
    let rings = wear(Slot::Ring2, "ring_stillness").await?;
    assert!(wear(Slot::Offhand, "offhand_bark_sun").await.is_err());
    let saved = db.build(a, c).await?;
    assert_eq!(saved.slots, rings.slots);
    assert_eq!(saved.sheet.inventory, amulet.sheet.inventory);
    for grade in [Rarity::Epic, Rarity::Relic] {
        assert_eq!(
            GEAR.iter()
                .filter(|g| g.rarity_id == grade as u8 && saved.slots.contains(&Some(g.id)))
                .count(),
            1
        );
    }
    Ok(())
}

// Stall, claim and stale-write steps of the slot 11 model. The saddle and its
// battle exit are replayed on the ECS in tests/replay.rs.
#[tokio::test]
async fn a_locked_stall_opens_once_and_claims_one_mount() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db
        .create_guest(1, "Wren".into(), [0; 12], Some([0; 4]))
        .await?;
    let saddle = Slot::Mount as usize;
    let wear = |key: Option<&str>, version| db.equip(a, c, saddle, key.map(Into::into), version);
    let strider = wear(Some("sun_strider"), None).await?;
    assert_eq!(strider.mount(), Some(Mount::SunStrider));
    assert_eq!(strider.stalls(), [true, false, false]);
    assert!(wear(Some("reef_skimmer"), None).await.is_err());
    assert_eq!(db.build(a, c).await?.version, strider.version);
    db.story_action(a, c, |h| {
        h.milestones.insert("quest_done:Q2.1".into(), 1);
        Ok(())
    })
    .await?;
    assert!(wear(None, Some(strider.version - 1)).await.is_err());
    let skimmer = wear(Some("reef_skimmer"), None).await?;
    assert_eq!(db.mount(a, c).await?, Some(Mount::ReefSkimmer));
    assert_eq!(skimmer.sheet.inventory["reef_skimmer"], 1);
    wear(None, None).await?;
    let again = wear(Some("reef_skimmer"), None).await?;
    assert_eq!(again.sheet.inventory["reef_skimmer"], 1);
    assert!(wear(Some("sky_drake"), None).await.is_err());
    Ok(())
}

#[tokio::test]
async fn craft_retries_and_second_ingredient_failure() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = guest(&db, "Mira").await?;
    let order = |tx| db.craft_order(a, c, "tonic_sundew".into(), 0, Some(tx));
    let first = order(1).await?;
    order(2).await?;
    assert_eq!(order(1).await?, first);
    let before = db.character_sheet(a, c).await?;
    let jobs = db.professions(a, c).await?;
    assert_eq!(before.inventory["tonic_sundew"], 2);
    assert_eq!(before.inventory["mat_ley_herb"], 2);
    assert!(order(3).await.is_err());
    assert_eq!(db.professions(a, c).await?, jobs);
    assert_eq!(db.character_sheet(a, c).await?, before);
    let forge = || db.craft_charm(a, c, "sun_charm".into(), "altar-1".into());
    let paid = forge().await?;
    assert_eq!(forge().await?, paid);
    let after = db.character_sheet(a, c).await?;
    assert_eq!(after.kamas + 20, before.kamas);
    assert_eq!(after.seals[RegionId::Valdoria as usize], 1);
    assert_eq!(after.unlocked_charms, ["sun_charm"]);
    Ok(())
}

#[tokio::test]
async fn victory_retry_preserves_party_balances() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = guest(&db, "Rin").await?;
    let (b, d) = guest(&db, "Elm").await?;
    let grant = EncounterGrant {
        room_id: db.reserve_room().await?,
        battle_id: MatchId(1),
        challenge_id: 0,
        challenge_status: 1,
        xp: 25,
        sunmarks: 25,
        region: RegionId::Valdoria,
        mob: 1,
    };
    let key = BattleKey {
        room_id: grant.room_id,
        battle_id: grant.battle_id,
    };
    let credit = CombatCredit {
        group: true,
        challenge: true,
        ..Default::default()
    };
    let pay = || db.settle_reserved_party(vec![(c, a, credit), (d, b, credit)], grant, None);
    assert!(pay().await.is_err());
    let row = BattleWrite {
        key,
        seats: vec![(c, a), (d, b)],
        checkpoint: "placement".into(),
    };
    let terms = DropTerms {
        mob: grant.mob,
        version: 1,
        digest: [1; 32],
        rates: [10_000; server_db::SOURCES.len()],
    };
    db.admit_battle(row, terms).await?;
    let before = db.build(a, c).await?;
    let wear = || {
        db.equip(
            a,
            c,
            Slot::Amulet as usize,
            Some("amulet_unrung_heart".into()),
            None,
        )
    };
    let craft = || db.craft_order(a, c, "tonic_sundew".into(), 0, Some(99));
    assert!(wear().await.is_err());
    assert!(craft().await.is_err());
    assert_eq!(db.build(a, c).await?.version, before.version);
    assert_eq!(db.battle_terms(key).await?, Some(terms));
    let paid = pay().await?;
    assert_eq!(pay().await?, paid);
    assert!(db.active_battles().await?.is_empty());
    assert_eq!(db.battle_terms(key).await?, None);
    wear().await?;
    craft().await?;
    for (owner, id) in [(a, c), (b, d)] {
        assert_eq!(db.character_sheet(owner, id).await?.kamas, 65);
    }
    Ok(())
}

#[tokio::test]
async fn chest_first_is_personal_and_presentation_only() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = guest(&db, "Pia").await?;
    let (b, d) = guest(&db, "Oak").await?;
    // The writer reads just the chest object to distinguish walkable ceremonies.
    let write = |revision, room, event| DungeonWrite {
        run: 1,
        revision,
        room,
        mob: SILENT_CRYPT,
        tier: 0,
        event,
        checkpoint: if room == 3 {
            r#"[1,{"walk":{"chest":{"cell":31,"opened":0}}}]"#.into()
        } else {
            "entry".into()
        },
    };
    db.save_dungeon(write(1, 1, RunEvent::Enter(vec![(c, a), (d, b)])))
        .await?;
    let clear = || {
        write(
            2,
            3,
            RunEvent::Clear {
                rear: vec![],
                challenge: false,
                loot: false,
            },
        )
    };
    db.save_dungeon(clear()).await?;
    db.save_dungeon(clear()).await?;
    for (owner, id) in [(a, c), (b, d)] {
        let paid = db.character_sheet(owner, id).await?;
        let open = || db.visit_chest(owner, id, 1, false);
        let (chest, first) = open().await?;
        assert!(first);
        assert!(
            db.visit(owner, id)
                .await?
                .ok_or("lost seat")?
                .1
                .contains(&(id, true))
        );
        let recovered = db.saved_descent(owner, id).await?.ok_or("lost ceremony")?;
        assert!(recovered.settled);
        assert_eq!(recovered.seats.get(&id), Some(&(owner, true)));
        assert_eq!(open().await?, (chest, false));
        assert_eq!(db.character_sheet(owner, id).await?, paid);
    }
    Ok(())
}
