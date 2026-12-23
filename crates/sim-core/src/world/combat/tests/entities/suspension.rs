use super::*;

#[test]
fn relationship_cascades_and_the_schedule_rebuilds_an_incomplete_encounter()
-> Result<(), &'static str> {
    let mut world = party()?;
    let before = linked(&mut world);
    let parent = world.get::<InBattle>(before[0].1).ok_or("link")?.0;
    let battle = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .clone();
    assert!(world.get::<EncounterRoster>(parent).is_some());
    world.entity_mut(parent).remove::<ActiveEncounter>();
    step_free_world(&mut world, 100);
    assert_eq!(
        world.get::<ActiveEncounter>(parent).ok_or("body")?.battle(),
        &battle
    );
    assert_eq!(linked(&mut world), before);

    assert!(world.despawn(parent));
    for (_, fighter, _) in &before {
        assert!(world.get_entity(*fighter).is_err());
    }
    step_free_world(&mut world, 100);
    let after = linked(&mut world);
    assert_eq!(after.len(), before.len());
    let replacement = world.get::<InBattle>(after[0].1).ok_or("missing link")?.0;
    assert_ne!(replacement, parent);
    assert_eq!(
        world
            .get::<ActiveEncounter>(replacement)
            .ok_or("lost body")?
            .battle(),
        &battle
    );
    step_free_world(&mut world, 100);
    let resumed = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("lost battle")?;
    assert_eq!(resumed.placement_ms, battle.placement_ms - 100);
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_party_of_only_unowned_helpers_cannot_reserve_a_patrol() -> Result<(), &'static str> {
    let world = party()?;
    let mut battle = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .clone();
    battle.validate_checkpoint()?;
    for u in &mut battle.units {
        u.owner = None;
    }
    assert!(battle.validate_checkpoint().is_err());
    Ok(())
}

#[test]
fn paid_clock_needs_an_online_ally_and_never_awards_a_free_retreat() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    let ally = CharId(2);
    for id in [HERO, ally] {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
        player_mut(&mut world, id).ok_or("hero")?.pose.pos = crate::BELFRY_GATE_POS;
        descend(
            &mut world,
            id,
            BELFRY_DUNGEON,
            2,
            (id != HERO).then_some(HERO),
            9.into(),
        )?;
        assert!(descend(&mut world, id, BELFRY_DUNGEON, 2, None, 9.into()).is_err());
    }
    let mut b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .after_for(HERO, CombatReady)?
        .after_for(ally, CombatReady)?;
    assert_eq!(b.checkpoint(0), Err("combat_unavailable"));
    b.checkpoint(8)?;
    assert_eq!(b.checkpoint(7), Err("combat_unavailable"));
    let leader = b.units[usize::from(b.active_unit)].owner.ok_or("owner")?;
    let peer = if leader == HERO { ally } else { HERO };
    let hero = crate::player_state(&mut world, leader).ok_or("missing")?;
    assert!(!at_gate(&hero, 0));
    assert!(b.freeze_hero(&hero, 5.into()).is_err());
    b.retry_wipe();
    assert_eq!(b.dungeon.attempt, 1);
    commit_encounter(&mut world, b.clone());
    assert!(restore_descent(&mut world, b.clone()).is_err());
    remove_free_player(&mut world, leader);
    remove_free_player(&mut world, peer);
    step_free_world(&mut world, 60_000);
    assert_eq!(world.resource::<CombatRoom>().battle(leader), Some(&b));
    assert_eq!(world.resource::<CombatRoom>().due(), []);
    add_free_player(&mut world, peer, "Mage".into(), ClassId::RIFTWEAVER);
    step_free_world(&mut world, 19_999);
    assert_eq!(world.resource::<CombatRoom>().due(), []);
    let saved = DescentProgress::capture(&world, &b)?;
    let mut restarted = spawn_valdoria_world();
    assert!(DescentProgress::capture(&restarted, &b).is_err());
    let mut wrong = b.clone();
    wrong.checkpoint(8)?;
    assert!(saved.restore(&mut restarted, wrong.clone()).is_err());
    assert!(DescentProgress::capture(&world, &wrong).is_err());
    saved.restore(&mut restarted, b.clone())?;
    step_free_world(&mut restarted, 50_000);
    assert_eq!(restarted.resource::<CombatRoom>().due(), []);
    add_free_player(&mut restarted, peer, "Mage".into(), ClassId::RIFTWEAVER);
    step_free_world(&mut restarted, 1);
    assert_eq!(
        restarted.resource::<CombatRoom>().due(),
        [(leader, CombatEndTurn)]
    );
    step_free_world(&mut world, 1);
    assert_eq!(
        world.resource::<CombatRoom>().due(),
        [(leader, CombatEndTurn)]
    );
    add_free_player(&mut world, leader, "Mage".into(), ClassId::RIFTWEAVER);
    step_free_world(&mut world, 1);
    assert_eq!(world.resource::<CombatRoom>().due(), []);
    assert_eq!(world.resource::<CombatRoom>().battle(leader), Some(&b));
    Ok(())
}

#[test]
fn corrupt_invitation_lists_and_consumed_tonic_cannot_survive_as_fresh_permissions()
-> Result<(), &'static str> {
    let world = party()?;
    let mut board = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("no encounter")?
        .clone();
    assert!(board.invite(CharId(2), CharId(3)).is_err());
    for ids in [
        vec![4, 3],
        vec![3, 3],
        vec![0],
        vec![crate::BOT_ID_START],
        (3..12).collect(),
    ] {
        board.invitations = ids.into_iter().map(CharId).collect();
        assert_eq!(board.validate_checkpoint(), Err("combat_unavailable"));
    }
    board.invitations.clear();
    board.mob_id = SILENT_CRYPT;
    board.dungeon.managed = true;
    board.dungeon.tier = 1;
    board.checkpoint(7)?;
    board.open_room(2);
    board.units[0].hp = 1;
    board.units[0].ap = 1;
    let code = kernel::dungeon::TONICS[0].0;
    assert_eq!(board.drink(0, code), Err("no_points"));
    board.units[0].ap = 2;
    board.drink(0, code)?;
    board.units[0].hp = 0;
    board.units[1].hp = 0;
    board.retry_wipe();
    assert_eq!(
        (
            board.dungeon.room,
            board.dungeon.attempt,
            board.dungeon.drank
        ),
        (2, 2, 1)
    );
    board.units[0].hp = 1;
    assert!(board.drink(0, code).is_err());
    Ok(())
}
