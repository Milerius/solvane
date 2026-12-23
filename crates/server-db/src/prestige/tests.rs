use super::*;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// Evidence for 125 points: five rows, then the 50 and 100 rungs.
const EVIDENCE: [&str; 5] = [
    "dawnbreak_board_skiff", // skiff 10
    "quest_done:Q0.5",       // prologue 15
    "_success:backstab",     // backstab 15
    "dawnbreak_crypt_clear", // crypt 20
    "belfry_cleared",        // belfry 35
];
const KEYS: [&str; 5] = ["skiff", "prologue", "backstab", "crypt", "belfry"];

async fn hero(evidence: &[&str]) -> TestResult<(DbReactor, AccountId, CharId)> {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    for key in evidence {
        db.record_milestone(a, c, (*key).into(), 1).await?;
    }
    Ok((db, a, c))
}

fn one(id: &str) -> ClaimOrder {
    ClaimOrder::One(id.into())
}

fn ids(list: &[CosmeticState]) -> Vec<&'static str> {
    list.iter().filter(|t| t.unlocked).map(|t| t.id).collect()
}

#[tokio::test]
async fn claim_all_matches_the_sum_of_individual_claims_in_any_order() -> TestResult {
    let mut sheets = vec![];
    for order in [[0, 1, 2, 3, 4], [4, 2, 0, 3, 1]] {
        let (db, a, c) = hero(&EVIDENCE).await?;
        let mut total = Granted::default();
        for i in order {
            let r = db.claim_successes(a, c, one(KEYS[i])).await?;
            assert_eq!(r.newly_claimed, [KEYS[i]]);
            assert_eq!(r.sheet, db.character_sheet(a, c).await?);
            total.points += r.granted.points;
            total.xp += r.granted.xp;
            total.sunmarks += r.granted.sunmarks;
        }
        assert_eq!(db.prestige(a, c).await?.unclaimed, ["ladder_50"]);
        total.sunmarks += db
            .claim_successes(a, c, one("ladder_50"))
            .await?
            .granted
            .sunmarks;
        assert_eq!((total.points, total.xp, total.sunmarks), (95, 190, 245));
        sheets.push((db.character_sheet(a, c).await?, db.prestige(a, c).await?));
    }
    let (db, a, c) = hero(&EVIDENCE).await?;
    let all = db.claim_successes(a, c, ClaimOrder::All).await?;
    assert_eq!(all.granted.sunmarks, 245);
    assert_eq!(all.newly_claimed.len(), 6);
    assert_eq!(all.newly_claimed.last(), Some(&"ladder_50"));
    for (sheet, state) in sheets {
        assert_eq!(all.sheet, sheet);
        assert_eq!(all.prestige.points, state.points);
        assert_eq!(all.prestige.ladder, state.ladder);
        assert_eq!(all.prestige.titles, state.titles);
        assert_eq!(all.prestige.claimed_success_ids, state.claimed_success_ids);
    }
    Ok(())
}

#[tokio::test]
async fn a_second_claim_pays_nothing_through_either_api() -> TestResult {
    let (db, a, c) = hero(&EVIDENCE).await?;
    // The first API and the chest share one receipt.
    assert!(db.claim_achievement(a, c, "skiff".into()).await?.1);
    let old = db.claim_successes(a, c, one("skiff")).await?;
    assert_eq!(
        (old.granted, old.newly_claimed.len()),
        (Granted::default(), 0)
    );
    let first = db.claim_successes(a, c, ClaimOrder::All).await?;
    assert_eq!(first.granted.points, 85);
    for order in [ClaimOrder::All, one("belfry"), one("ladder_50")] {
        let again = db.claim_successes(a, c, order).await?;
        assert_eq!(again.newly_claimed, [] as [&str; 0]);
        assert_eq!(again.granted, Granted::default());
        assert_eq!(again.sheet, first.sheet);
        assert_eq!(again.prestige, first.prestige);
    }
    assert!(!db.claim_achievement(a, c, "belfry".into()).await?.1);
    assert_eq!(db.character_sheet(a, c).await?, first.sheet);
    Ok(())
}

#[tokio::test]
async fn simultaneous_claims_share_one_payment() -> TestResult {
    let (db, a, c) = hero(&EVIDENCE).await?;
    let (all, single, again) = tokio::join!(
        db.claim_successes(a, c, ClaimOrder::All),
        db.claim_successes(a, c, one("belfry")),
        db.claim_successes(a, c, ClaimOrder::All)
    );
    let paid: u64 = [all?, single?, again?]
        .iter()
        .map(|r| r.granted.sunmarks)
        .sum();
    assert_eq!(paid, 245);
    assert_eq!(db.character_sheet(a, c).await?.kamas, 245);
    Ok(())
}

#[tokio::test]
async fn unknown_locked_and_foreign_claims_change_nothing() -> TestResult {
    let (db, a, c) = hero(&EVIDENCE).await?;
    let (b, _) = db.create_guest(1, "Orra".into(), [0; 12], None).await?;
    let before = db.character_sheet(a, c).await?;
    for (id, error) in [
        ("made_up", UNKNOWN),
        ("", UNKNOWN),
        ("act1", LOCKED),
        ("ladder_100", LOCKED),
        ("meta_seven_tolls", LOCKED),
    ] {
        let refused = db.claim_successes(a, c, one(id)).await;
        assert_eq!(refused.err(), Some(error), "{id}");
    }
    let foreign = Some(StoreError::UnknownCharacter);
    assert_eq!(
        db.claim_successes(b, c, ClaimOrder::All).await.err(),
        foreign
    );
    assert_eq!(db.prestige(b, c).await.err(), foreign);
    assert_eq!(db.discover_lore(b, c, "era_1".into()).await.err(), foreign);
    let theft = db.equip_prestige(b, c, PrestigeSlot::Title, None).await;
    assert_eq!(theft.err(), foreign);
    assert_eq!(db.character_sheet(a, c).await?, before);
    Ok(())
}

#[tokio::test]
async fn only_paid_cosmetics_can_be_worn_and_each_socket_is_independent() -> TestResult {
    use PrestigeSlot::{Ornament, Title, TrivetHat};
    let (db, a, c) = hero(&EVIDENCE).await?;
    db.record_milestone(a, c, "quest_done:Q3.1".into(), 1)
        .await?;
    let wear = |slot, id: Option<&str>| db.equip_prestige(a, c, slot, id.map(Into::into));
    for (slot, id, error) in [
        (Title, "skyfarer", LOCKED), // earned but not claimed
        (Title, "road_sleeper", LOCKED),
        (Title, "Skyfarer", UNKNOWN),
        (Ornament, "second_leaf", LOCKED),
        (Ornament, "thimble", UNKNOWN), // wrong socket
        (TrivetHat, "thimble", LOCKED),
        (TrivetHat, "crown", UNKNOWN),
    ] {
        assert_eq!(wear(slot, Some(id)).await.err(), Some(error), "{id}");
    }
    db.claim_successes(a, c, ClaimOrder::All).await?;
    let state = wear(Ornament, Some("second_leaf")).await?;
    assert_eq!(state.points, 135);
    assert!(ids(&state.titles).contains(&"road_sleeper"));
    assert_eq!(ids(&state.ornaments), ["second_leaf"]);
    let state = wear(Title, Some("skyfarer")).await?;
    assert_eq!(state.active_title_id, Some("skyfarer"));
    assert_eq!(state.active_ornament_id.as_deref(), Some("second_leaf"));
    let build = db.build(a, c).await?;
    assert_eq!(build.active_title.as_deref(), Some("Skyfarer"));
    assert_eq!(build.active_ornament_id.as_deref(), Some("second_leaf"));
    assert_eq!(wear(TrivetHat, Some("thimble")).await.err(), Some(LOCKED));
    let state = wear(Ornament, None).await?;
    assert_eq!(state.active_ornament_id, None);
    assert_eq!(state.active_title_id, Some("skyfarer"));
    Ok(())
}

#[tokio::test]
async fn a_page_needs_its_evidence_and_is_filed_once() -> TestResult {
    let (db, a, c) = hero(&[]).await?;
    for (id, error) in [("L16", UNKNOWN), ("L01", LOCKED), ("L04", LOCKED)] {
        let refused = db.discover_lore(a, c, id.into()).await;
        assert_eq!(refused.err(), Some(error), "{id}");
    }
    let unread = db.prestige(a, c).await?.discovered_lore_ids;
    assert_eq!(unread, [] as [String; 0]);
    db.record_milestone(a, c, "quest_done:Q0.3".into(), 1)
        .await?;
    assert!(db.discover_lore(a, c, "L01".into()).await?.1);
    let (state, fresh) = db.discover_lore(a, c, "L01".into()).await?;
    assert!(!fresh);
    assert_eq!(state.discovered_lore_ids, ["L01"]);
    for doc in LORE.iter().filter(|d| d.0.starts_with("codex_")) {
        assert!(
            !db.prestige(a, c)
                .await?
                .unclaimed
                .contains(&"meta_order_codices")
        );
        db.discover_lore(a, c, doc.0.into()).await?;
    }
    let ready = db.prestige(a, c).await?;
    assert_eq!(ready.unclaimed, ["meta_order_codices"]);
    Ok(())
}

#[tokio::test]
async fn an_errand_title_and_the_thimble_follow_their_own_receipts() -> TestResult {
    let (db, a, c) = hero(&["quest_done:Q1.S1"]).await?;
    let state = db
        .equip_prestige(
            a,
            c,
            PrestigeSlot::Title,
            Some("found_the_other_glove".into()),
        )
        .await?;
    assert_eq!(state.active_title_id, Some("found_the_other_glove"));
    for (key, n) in [
        ("_success:visits", 1023),
        ("_success:species", 0x1_ffff),
        ("dawnbreak_board_skiff", 1),
        ("quest_done:Q0.5", 1),
        ("quest_done:Q3.1", 1),
        ("belfry_cleared", 1),
        ("belfry_tier", 3),
        ("dawnbreak_crypt_clear", 1),
        ("_success:archmonster", 1),
    ] {
        db.record_milestone(a, c, key.into(), n).await?;
    }
    let all = db.claim_successes(a, c, ClaimOrder::All).await?;
    assert_eq!(all.prestige.points, 360);
    let rungs = ["ladder_50", "ladder_100", "ladder_200", "ladder_350"];
    assert!(all.newly_claimed.ends_with(&rungs));
    let worn = db
        .equip_prestige(a, c, PrestigeSlot::TrivetHat, Some("thimble".into()))
        .await?;
    assert_eq!(worn.active_trivet_hat_id.as_deref(), Some("thimble"));
    assert_eq!(worn.ladder.next, Some(500));
    Ok(())
}

#[tokio::test]
async fn regalia_are_catalog_positions_of_what_the_owner_wears() -> TestResult {
    use PrestigeSlot::{Ornament, Title};
    let (db, a, c) = hero(&EVIDENCE).await?;
    assert!(db.regalia(a, c).await?.is_empty());
    db.record_milestone(a, c, "quest_done:Q3.1".into(), 1)
        .await?;
    db.claim_successes(a, c, ClaimOrder::All).await?;
    let wear = |slot, id: Option<&str>| db.equip_prestige(a, c, slot, id.map(Into::into));
    wear(Title, Some("skyfarer")).await?;
    let worn = db.regalia(a, c).await?;
    assert_eq!(worn.ornament, 0);
    assert_eq!(TITLES[usize::from(worn.title) - 1].0, "skyfarer");
    wear(Ornament, Some("second_leaf")).await?;
    wear(Title, None).await?;
    let worn = db.regalia(a, c).await?;
    assert_eq!(ORNAMENTS[usize::from(worn.ornament) - 1].0, "second_leaf");
    assert_eq!(worn.title, 0);
    let stranger = db.regalia(AccountId(a.0 + 1), c).await;
    assert_eq!(stranger, Err(StoreError::UnknownCharacter));
    // Every catalog row has its own code, and the title text decides alone.
    let names: BTreeSet<_> = TITLES.iter().map(|t| t.1).collect();
    assert_eq!(names.len(), TITLES.len());
    assert!(u8::try_from(TITLES.len().max(ORNAMENTS.len())).is_ok());
    Ok(())
}
