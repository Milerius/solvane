mod suspension;
use super::*;
use bevy_ecs::prelude::{Entity, World};

fn linked(world: &mut World) -> Vec<(u8, Entity, u8)> {
    let mut actors = world.query::<(
        Entity,
        &InBattle,
        &CombatantIdentity,
        &CombatantVitals,
        &CombatantCell,
        &CombatantFacing,
        &CombatantStates,
        &CombatantDeck,
    )>();
    let mut out = vec![];
    for (actor, parent, identity, vitals, cell, facing, states, deck) in actors.iter(world) {
        let encounter = world
            .get::<ActiveEncounter>(parent.0)
            .expect("live encounter");
        let u = &encounter.battle().units()[usize::from(identity.slot)];
        assert_eq!(
            (identity.owner, identity.team, identity.class, identity.kind),
            (u.owner, u.team, u.class, u.kind)
        );
        assert_eq!(
            (
                vitals.hp,
                vitals.ap,
                vitals.mp,
                vitals.lp,
                vitals.shield,
                vitals.max_hp
            ),
            (u.hp, u.ap, u.mp, u.lp, u.shield, u.max_hp)
        );
        assert_eq!(
            (cell.0, facing.0, states.0, deck.0),
            (u.pos, u.facing, u.status, u.book)
        );
        out.push((identity.actor_id, actor, identity.slot));
    }
    out.sort();
    out
}

fn party() -> Result<World, &'static str> {
    let mut world = spawn_valdoria_world();
    world.resource_mut::<CombatRoom>().independent_seats();
    let pos = world.resource::<CombatRoom>().mobs()[0].pos;
    for id in [HERO, CharId(2)] {
        add_free_player(&mut world, id, "Hero".into(), ClassId::AEGISWARDEN);
        player_mut(&mut world, id).ok_or("hero")?.pose.pos = pos;
    }
    challenge_mob(&mut world, HERO, 0, 3)?;
    let first = linked(&mut world);
    join_battle(&mut world, CharId(2), 0, 3)?;
    let joined = linked(&mut world);
    assert_eq!(joined.len(), first.len() + 1);
    for &(id, entity, slot) in first.iter().skip(1) {
        assert!(joined.contains(&(id, entity, slot + 1)));
    }
    Ok(world)
}

#[test]
fn roster_changes_keep_stable_entities_and_retire_all_components() -> Result<(), &'static str> {
    let mut world = party()?;
    let ally = CharId(2);
    let joined = linked(&mut world);
    let mut q = world.query::<(
        Entity,
        &ActiveEncounter,
        &BattleMeta,
        &BattleTimeline,
        &BattleGrid,
    )>();
    let (parent, encounter, meta, timeline, grid) = q.single(&world).map_err(|_| "parent")?;
    let b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?;
    assert!(std::ptr::eq(b, encounter.battle()));
    assert_eq!(
        (
            meta.id,
            meta.phase,
            meta.turn,
            meta.challenge,
            meta.board_id
        ),
        (
            b.battle_id(),
            b.phase(),
            b.turn(),
            b.challenge(),
            b.board().0
        )
    );
    assert_eq!(
        (timeline.order.clone(), timeline.active, grid.0),
        (b.timeline(), b.active_unit(), b.walkable_mask())
    );
    let left = b.after_for(HERO, CombatRetreat)?;
    commit_encounter(&mut world, left);
    assert!(world.resource::<CombatRoom>().battle(HERO).is_none());
    let remaining = linked(&mut world);
    assert_eq!(remaining[0], (joined[1].0, joined[1].1, 0));
    assert!(world.get_entity(joined[0].1).is_err());
    let ready = world
        .resource::<CombatRoom>()
        .battle(ally)
        .ok_or("ally")?
        .after(CombatReady)?;
    commit_encounter(&mut world, ready);
    assert_eq!(world.get::<BattleMeta>(parent).ok_or("meta")?.turn, 1);
    assert_eq!(linked(&mut world), remaining);
    let end = world
        .resource::<CombatRoom>()
        .battle(ally)
        .ok_or("ally")?
        .after_for(ally, CombatRetreat)?;
    commit_encounter(&mut world, end);
    assert!(world.get_entity(parent).is_err());
    assert_eq!(linked(&mut world), []);
    assert_eq!(world.resource::<CombatRoom>().battles().count(), 0);
    Ok(())
}

#[test]
fn removing_a_companion_keeps_human_and_enemy_links_and_clears_consent() -> Result<(), &'static str>
{
    let mut world = party()?;
    let host = crate::player_state(&mut world, HERO).ok_or("host")?;
    let ally = crate::player_state(&mut world, CharId(2)).ok_or("ally")?;
    let first = linked(&mut world);
    let mut b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .clone();
    assert!(b.policy(4, true).is_err());
    assert!(b.companion(&ally, Some(ClassId::RIFTWEAVER)).is_err());
    assert!(b.companion(&host, None).is_err());
    b.companion(&host, Some(ClassId::RIFTWEAVER))?;
    assert!(b.companion(&host, Some(ClassId::GALEBLADE)).is_err());
    let b = b.after_for(HERO, CombatReady)?;
    let revision = b.pack().revision;
    commit_encounter(&mut world, b.clone());
    let with_helper = linked(&mut world);
    let removed = with_helper.iter().find(|f| f.2 == 2).ok_or("companion")?.1;
    assert_eq!(with_helper.len(), first.len() + 1);
    let mut b = b;
    b.companion(&host, None)?;
    assert_eq!(b.pack().revision, revision + 1);
    assert_eq!(b.dungeon().ready, 0);
    commit_encounter(&mut world, b);
    assert!(world.get_entity(removed).is_err());
    assert_eq!(linked(&mut world), first);
    let active = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("lost host")?
        .after_for(HERO, CombatReady)?
        .after_for(CharId(2), CombatReady)?;
    let leader = active.units()[usize::from(active.active_unit())]
        .owner
        .ok_or("owner")?;
    let left = active.after_for(leader, CombatRetreat)?;
    assert_ne!(left.active_unit(), active.active_unit());
    commit_encounter(&mut world, left);
    assert!(world.resource::<CombatRoom>().battle(leader).is_none());
    assert_eq!(linked(&mut world), first);
    Ok(())
}

#[test]
fn private_visit_restarts_at_entry_hp_and_requires_distinct_abandonment_votes()
-> Result<(), &'static str> {
    let world = party()?;
    let mut b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .clone();
    assert!(b.abandon_walk(HERO).is_err());
    b.mob_id = BELFRY_DUNGEON;
    b.dungeon.managed = true;
    b.dungeon.run = 77;
    b.start_visit();
    let start = b.units[0].hp;
    b.units[0].hp = 1;
    b.explore(false);
    assert_eq!(b.units[0].hp, start);
    assert!(b.abandon_walk(CharId(1234)).is_err());
    b.abandon_walk(HERO)?;
    assert!(b.abandon_walk(HERO).is_err());
    assert!(b.walking());
    b.abandon_walk(CharId(2))?;
    assert!(!b.walking());
    assert!(b.retreated);
    Ok(())
}

#[test]
fn binding_tracks_seat_changes_reconnect_and_finite_expiry() -> Result<(), &'static str> {
    let mut world = party()?;
    let ally = CharId(2);
    remove_free_player(&mut world, ally);
    step_free_world(&mut world, 300);
    let mut bindings = world.query::<&EncounterBinding>();
    let mut remaining =
        |world: &World, i| bindings.single(world).ok().and_then(|b| b.remaining_ms(i));
    assert_eq!(remaining(&world, 1), Some(29_700));
    let b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .after_for(HERO, CombatRetreat)?;
    commit_encounter(&mut world, b);
    assert_eq!(remaining(&world, 0), Some(29_700));
    add_free_player(&mut world, ally, "Hero".into(), ClassId::AEGISWARDEN);
    step_free_world(&mut world, 300);
    assert_eq!(remaining(&world, 0), None);
    remove_free_player(&mut world, ally);
    step_free_world(&mut world, 30_000);
    assert!(bindings.single(&world).is_err());
    assert_eq!(linked(&mut world), []);
    Ok(())
}

#[test]
fn corrupt_checkpoint_never_installs_a_reservation_entity_or_actor() -> Result<(), &'static str> {
    let world = party()?;
    let battle = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .after_for(HERO, CombatReady)?
        .after_for(CharId(2), CombatReady)?;
    let mut target = spawn_valdoria_world();
    for case in 0..35 {
        let mut bad = battle.clone();
        match case {
            0 => bad.battle_id.0 = 0,
            1 => bad.mob_id = 255,
            2 => bad.anchors.clear(),
            3 => bad.units.clear(),
            4 => bad.pack.count = 6,
            5 => bad.active_unit = 255,
            6 => bad.arena.board.width = 100,
            7 => bad.timeline[1] = bad.timeline[0],
            8 => bad.timeline.clear(),
            9 => bad.units[0].owner = bad.units[1].owner,
            10 => bad.units[0].pos.x = i16::MIN,
            11 => bad.units[0].id = 4,
            12 => bad.units[2].actor_id = bad.units[3].actor_id,
            13 => bad.units[1].class = None,
            14 => bad.units[2].kind = None,
            15 => bad.units[2].owner = Some(CharId(9)),
            16 => bad.units[2].hp = u32::MAX,
            17 => bad.units[0].pos = bad.units[1].pos,
            18 => bad.units.iter_mut().for_each(|u| u.owner = None),
            19 => bad.pack.members[0].level = 0,
            20 => bad.placement_ms = 31_000,
            21 => bad.dungeon.run = 5,
            22 => bad.arena.board_id.0 = 0,
            23 => bad.arena.rotation = 4,
            24 => bad.units[0].team = Team::Enemy,
            25 => bad.units.iter_mut().for_each(|u| u.hp = 0),
            26 => bad.units[1].actor_id = 255,
            27 => bad.units[0].owner = Some(CharId(0)),
            28 => bad.units[0].owner = Some(CharId(crate::BOT_ID_START)),
            29 => bad.units[0].level = 0,
            30 => bad.units[0].lp = bad.units[0].max_lp + 1,
            31 => bad.human_count = 1,
            32 => bad.human_count = 4,
            33 => bad.abandon = 4,
            _ => bad.anchors.resize(5, bad.anchors[0]),
        }
        let state = EncounterCheckpoint::capture(&world, &bad);
        assert_eq!(
            state.restore(&mut target),
            Err("combat_unavailable"),
            "{case}"
        );
        assert_eq!(linked(&mut target), []);
        assert_eq!(target.resource::<CombatRoom>().battles().count(), 0);
    }
    let state = EncounterCheckpoint::capture(&world, &battle);
    state.clone().restore(&mut target)?;
    assert_eq!(state.restore(&mut target), Err("combat_unavailable"));
    assert_eq!(linked(&mut target).len(), battle.units().len());
    Ok(())
}

#[test]
fn reboot_freezes_clocks_until_a_reconnect_or_the_recovery_deadline() -> Result<(), &'static str> {
    let mut world = party()?;
    let ally = CharId(2);
    remove_free_player(&mut world, ally);
    step_free_world(&mut world, 900);
    let b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?;
    let state = EncounterCheckpoint::capture(&world, b);
    for resume in [true, false] {
        let mut fresh = spawn_valdoria_world();
        state.clone().restore(&mut fresh)?;
        step_free_world(&mut fresh, 60_000);
        let mut bindings = fresh.query::<&EncounterBinding>();
        let binding = bindings.single(&fresh).map_err(|_| "missing")?;
        assert_eq!(binding.remaining_ms(1), Some(29_100));
        assert_eq!(fresh.resource::<CombatRoom>().battle(HERO), Some(b));
        if resume {
            add_free_player(&mut fresh, HERO, "Hero".into(), ClassId::AEGISWARDEN);
            step_free_world(&mut fresh, 100);
            let binding = bindings.single(&fresh).map_err(|_| "missing")?;
            assert_eq!(binding.remaining_ms(0), None);
            assert_eq!(binding.remaining_ms(1), Some(29_000));
        } else {
            step_free_world(&mut fresh, 60_000);
            step_free_world(&mut fresh, 30_000);
            assert!(bindings.single(&fresh).is_err());
            assert_eq!(linked(&mut fresh), []);
        }
    }
    Ok(())
}

#[test]
fn both_dungeons_validate_their_rotated_chambers_exploration_and_chest_visits()
-> Result<(), &'static str> {
    let world = party()?;
    let b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?;
    for mob in [SILENT_CRYPT, BELFRY_DUNGEON] {
        for room in 1..=3 {
            let mut board = b.clone();
            board.mob_id = mob;
            board.dungeon.managed = true;
            board.dungeon.run = 77;
            if mob == SILENT_CRYPT {
                board.open_room(room);
            } else {
                board.belfry_room(room);
            }
            board.validate_checkpoint()?;
            board.explore(false);
            board.validate_checkpoint()?;
            let mut unowned = board.clone();
            for u in &mut unowned.units {
                u.owner = None;
            }
            assert!(unowned.validate_checkpoint().is_err());
            let mut unpaid = board.clone();
            unpaid.dungeon.managed = false;
            assert!(unpaid.validate_checkpoint().is_err());
            board.explore(true);
            if room == 3 {
                board.mark_open(HERO);
                board.leave_visit(CharId(2));
            }
            board.validate_checkpoint()?;
            let mut target = spawn_valdoria_world();
            restore_descent(&mut target, board.clone())?;
            assert!(target.resource::<CombatRoom>().battle(HERO).is_some());
            board.dungeon.room = 0;
            assert!(board.validate_checkpoint().is_err());
        }
    }
    Ok(())
}

#[test]
fn all_private_singletons_have_an_exact_leader_and_resolvable_board() {
    for kind in MobKind::ALL {
        let pack = Pack::single(kind);
        assert_eq!((pack.count, pack.level), (1, 1));
        assert_eq!(
            pack.members[0],
            PackMember {
                kind: kind as u8,
                level: 1,
                archmonster: 0
            }
        );
        assert!(pack.members[1..].iter().all(|member| member.level == 0));
        assert!(Layout::new(pack.board_id, 0).is_some());
    }
    assert_eq!(
        Pack::profile(BELFRY_DUNGEON, MobKind::BellArchon, 0)
            .board_id
            .0,
        7
    );
}
