use super::*;
use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
const EQUIP: &str = "POST /api/character/equip";

#[tokio::test]
async fn preview_displacement_and_receipt_replay_survive_reopen() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let auth = guest.authorization()?;
    for (slot, item) in [(2, "weapon_reed_rod"), (3, "offhand_pier_board")] {
        request(
            &app,
            EQUIP,
            &auth,
            &json!({"character_id":1,"slot":slot,"item_id":item}),
            200,
        )
        .await?;
    }
    let mut order = json!({"char_id":"1","expected_version":"3","catalog_rev":"act1.29.1","slot":2,"item_id":"weapon_practice_mallet"});
    let view = request(
        &app,
        "POST /api/character/equip/preview",
        &auth,
        &order,
        200,
    )
    .await?
    .body;
    assert_eq!(view["character"]["version"], 3);
    assert_eq!(view["character"]["offhand_locked"], true);
    assert_eq!(view["auto_removed"], "offhand_pier_board");
    order["request_id"] = json!("9001");
    let result = request(&app, EQUIP, &auth, &order, 200).await?.body;
    assert_eq!(result["character"]["version"], 4);
    assert!(result["character"]["slots"][3].is_null());
    assert_eq!(result["auto_removed"], "offhand_pier_board");
    let empty = json!({"character_id":1,"slot":"main_hand","item_id":null});
    request(&app, EQUIP, &auth, &empty, 200).await?;
    drop(app);
    let next = dir.app()?;
    assert_eq!(
        request(&next, EQUIP, &auth, &order, 200).await?.body,
        result
    );
    order["item_id"] = json!("weapon_reed_rod");
    request(&next, EQUIP, &auth, &order, 409).await?;
    let current = request(&next, SESSION, &auth, &Value::Null, 200)
        .await?
        .body;
    assert_eq!(current["characters"][0]["version"], 5);
    assert!(current["characters"][0]["slots"][2].is_null());
    Ok(())
}

#[tokio::test]
async fn tenth_slot_on_the_wire_uses_frozen_character_deck() -> TestResult {
    const POST: &str = "POST /api/character/deck";
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let owner = guest.authorization()?;
    let deck =
        json!({"character_id":1,"slots":[33,34,255,255,255,255,255,255,255,32],"passive_id":0});
    request(&app, POST, &owner, &deck, 200).await?;
    dir.db()?
        .record_milestone(AccountId(1), CharId(1), crate::quests::BOARD.into(), 1)
        .await?;
    let (mut client, listener) = bound_socket(app.clone(), &guest).await?;
    verify_saved_join(&mut client, "Guest", [1, 1, 0, 0]).await?;
    tokio::time::pause();
    combat::walk_to_patrol(&mut client, 2).await?;
    let Frame::BattleUpdate(Some(placement)) =
        combat::action(&mut client, 3, Intent::ChallengeMob(0)).await?
    else {
        return Err("no placement".into());
    };
    assert_eq!(placement.units[0].book.slots[9], 32);
    request(&app, POST, &owner, &deck, 409).await?;
    let mut frame = combat::action(&mut client, 4, Intent::CombatReady).await?;
    for seq in 5..10 {
        let Frame::BattleUpdate(Some(b)) = frame else {
            return Err("missing battle".into());
        };
        let action = crate::tests::choose(&b);
        let cast = matches!(action, Intent::CombatCast { spell_slot: 9, .. });
        frame = combat::action(&mut client, seq, action).await?;
        if cast {
            let Frame::BattleUpdate(Some(hit)) = frame else {
                return Err("missing cast".into());
            };
            assert!(matches!(
                hit.events.first(),
                Some(proto::CombatLogEvent::CastStarted { spell_id: 32, .. })
            ));
            listener.abort();
            return Ok(());
        }
    }
    Err("tenth slot never cast".into())
}
