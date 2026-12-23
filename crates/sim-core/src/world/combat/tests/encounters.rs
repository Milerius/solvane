use super::*;

fn near_patrol(class: ClassId) -> Result<bevy_ecs::world::World, &'static str> {
    let mut world = spawn_valdoria_world();
    let center = world.resource::<CombatRoom>().mobs()[0].pos;
    add_free_player(&mut world, HERO, "Mira".into(), class);
    player_mut(&mut world, HERO).ok_or("hero")?.pose.pos = center;
    challenge_mob(&mut world, HERO, 0, 1)?;
    Ok(world)
}

#[test]
fn placement_escape_tide_weakness_and_poison_win_a_solo_fight() -> Result<(), &'static str> {
    let mut world = near_patrol(ClassId::BRIARHEX)?;
    let room = world.resource_mut::<CombatRoom>().into_inner();
    let b = room.battle(HERO).ok_or("battle")?;
    assert_eq!((b.phase(), b.turn()), (BattlePhase::Placement, 0));
    assert_eq!(b.after(cast(0, CENTER)), Err("not_your_turn"));
    assert_eq!(b.after(CombatEndTurn), Err("not_your_turn"));
    assert_eq!(b.after(CombatPlace(CENTER)), Err("invalid_cell"));
    let [start, other, ..] = b.placement_slots();
    let b = b
        .after(CombatPlace(other))?
        .after(CombatPlace(start))?
        .after(CombatReady)?;
    assert_eq!((b.phase(), b.turn()), (BattlePhase::Active, 1));
    assert!(b.after(CombatPlace(other)).is_err());
    assert!(b.after(CombatReady).is_err());
    // Set up a second, close-range clash after validating the opening.
    let mut b = fight(ClassId::BRIARHEX)?;
    let start = Cell::new(2, 4);
    b.units[0].pos = start;
    let near = b
        .arena
        .path(start, &b.occupied(), |p| distance(p, CENTER) == 1)
        .and_then(|path| path.last().copied())
        .ok_or("no approach")?;
    let b = b.after(CombatMove(near))?.after(CombatMove(start))?;
    assert_eq!(b.units[0].mp, 0);
    assert_eq!(
        b.events[0],
        CombatLogEvent::Tackled {
            unit: 0,
            ap_lost: 0,
            mp_lost: 1
        }
    );
    let siphon = class_spells(ClassId::BRIARHEX).ok_or("kit")?[2];
    let hit = preview_hit(&b, siphon, CENTER)[0];
    assert_eq!(hit.damage, 25);
    let b = b.after(cast(2, CENTER))?.after(cast(2, CENTER))?;
    assert_eq!(b.units[1].hp, 72 - 2 * hit.damage);
    assert_eq!(b.units[1].status.poisoned, 2);
    let mut b = b.after(CombatEndTurn)?;
    assert_eq!(b.units[1].status.poisoned, 1);
    assert_eq!(
        b.events[0],
        CombatLogEvent::StatusTick {
            unit: 1,
            status: StatusKind::Poisoned as u8,
            amount: 7,
        }
    );
    for _ in 0..3 {
        let target = b
            .units
            .iter()
            .find(|u| u.team == Team::Enemy && u.hp > 0)
            .ok_or("target")?
            .pos;
        b = b.after(cast(0, target))?;
    }
    assert_eq!(b.phase(), BattlePhase::Finished);
    assert!(matches!(b.status(), BattleStatus::Victory(_)));
    room.commit(b);
    assert!(room.battle(HERO).is_none());
    assert!(!room.mobs()[0].alive);
    Ok(())
}

#[test]
fn tackle_uses_the_strongest_live_adjacent_opponent_once() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    b.units[2].pos = Cell::new(3, 5);
    b.units[2].lock = 50;
    b.units[0].mp = 4;
    let to = Cell::new(1, 4);
    let moved = b.after(CombatMove(to))?;
    assert_eq!(
        moved.events[0],
        CombatLogEvent::Tackled {
            unit: 0,
            ap_lost: 1,
            mp_lost: 2
        }
    );
    assert_eq!(moved.events.len(), 3);
    assert_eq!((moved.units[0].mp, moved.units[0].ap), (0, 5));
    b.units[0].mp = 3;
    assert_eq!(b.after(CombatMove(to)), Err("no_points"));
    assert_eq!((b.units[0].mp, b.units[0].ap), (3, 6));
    b.units[2].hp = 0;
    b.units[0].dodge = 35;
    assert_eq!(b.after(CombatMove(to))?.events.len(), 2);
    for class in [ClassId::GALEBLADE, ClassId::RIFTWEAVER] {
        let mut blink = fight(class)?;
        blink.units[1].lock = u16::MAX;
        let jumped = blink.after(cast(1, to))?;
        assert_eq!((jumped.units[0].mp, jumped.units[0].ap), (3, 4));
        assert!(matches!(
            jumped.events(),
            [CombatLogEvent::Teleported { .. }]
        ));
    }
    Ok(())
}

#[test]
fn signatures_refresh_expire_and_resolve_before_enemy_actions() -> Result<(), &'static str> {
    for (class, slot) in [(ClassId::HEARTHDRUID, 0), (ClassId::GOLEMSMITH, 0)] {
        let b = fight(class)?.after(cast(slot, CENTER))?;
        assert_eq!(b.units[1].status.burning, 2);
        let b = b.after(CombatEndTurn)?;
        assert_eq!(b.units[1].status.burning, 1);
        assert_eq!(
            b.events[0],
            CombatLogEvent::StatusTick {
                unit: 1,
                status: StatusKind::Burning as u8,
                amount: 6,
            }
        );
        let b = b.after(CombatEndTurn)?;
        assert_eq!(b.units[1].status.burning, 0);
        assert!(
            !b.after(CombatEndTurn)?
                .events
                .iter()
                .any(|e| matches!(e, CombatLogEvent::StatusTick { .. }))
        );
    }
    for (class, slot) in [(ClassId::HEARTHDRUID, 3), (ClassId::BRIARHEX, 1)] {
        let b = fight(class)?.after(cast(slot, CENTER))?;
        assert_eq!(b.units[1].status.rooted, 1);
        let b = b.after(CombatEndTurn)?;
        assert_eq!(b.units[1].status.rooted, 0);
        assert_eq!(
            b.events[0],
            CombatLogEvent::StatusTick {
                unit: 1,
                status: StatusKind::Rooted as u8,
                amount: 3,
            }
        );
        assert_eq!(b.units[1].mp, 0);
    }
    let mut b = fight(ClassId::BRIARHEX)?;
    b.units[1].hp = 29;
    b.units[2].hp = 0;
    let won = b.after(cast(0, CENTER))?.after(CombatEndTurn)?;
    assert!(matches!(won.status(), BattleStatus::Victory(_)));
    assert!(matches!(
        won.events(),
        [
            CombatLogEvent::StatusTick {
                unit: 1,
                amount: 4,
                ..
            },
            CombatLogEvent::Defeated(1)
        ]
    ));
    Ok(())
}

const ALLY: CharId = CharId(2);

fn shared_fight() -> Result<bevy_ecs::world::World, &'static str> {
    let mut world = near_patrol(ClassId::RIFTWEAVER)?;
    let center = world.resource::<CombatRoom>().mobs()[0].pos;
    for id in [ALLY, CharId(3)] {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
        player_mut(&mut world, id).ok_or("ally")?.pose.pos = center;
    }
    join_battle(&mut world, ALLY, 0, 3)?;
    Ok(world)
}

#[test]
fn shared_placement_checks_reach_occupancy_and_initiative() -> Result<(), &'static str> {
    let mut world = near_patrol(ClassId::RIFTWEAVER)?;
    add_free_player(&mut world, ALLY, "Mage".into(), ClassId::RIFTWEAVER);
    assert_eq!(join_battle(&mut world, ALLY, 0, 1), Err("combat_too_far"));
    assert_eq!(
        join_battle(&mut world, HERO, 0, 1),
        Err("combat_unavailable")
    );
    let room = world.resource_mut::<CombatRoom>().into_inner();
    let b = room.battle(HERO).ok_or("battle")?.after(CombatReady)?;
    room.commit(b);
    let center = room.mobs()[0].pos;
    player_mut(&mut world, ALLY).ok_or("ally")?.pose.pos = center;
    assert!(join_battle(&mut world, ALLY, 0, 1).is_err());

    let mut world = shared_fight()?;
    assert!(join_battle(&mut world, ALLY, 0, 1).is_err());
    let room = world.resource::<CombatRoom>();
    let b = room.battle(ALLY).ok_or("battle")?;
    assert_eq!(Some(b), room.battle(HERO));
    assert_eq!(b.units[1].hp, 164);
    assert_eq!(b.units[2].mob_name_key(0), Some("mob_bell_hound_alpha"));
    for (i, unit) in b.units.iter().enumerate() {
        assert_eq!(usize::from(unit.id), i);
    }
    assert!(b.after_for(ALLY, CombatPlace(b.units[0].pos)).is_err());
    assert!(b.after_for(ALLY, CombatReady).is_ok());
    // Next to the leader on any board, so the ally is always within range.
    let hero = b.units[0].pos;
    let beside = b
        .placement_slots()
        .into_iter()
        .filter(|&slot| slot != hero && slot != b.units[1].pos)
        .min_by_key(|slot| slot.x.abs_diff(hero.x) + slot.y.abs_diff(hero.y))
        .ok_or("slot")?;
    let b = b.after_for(ALLY, CombatPlace(beside))?.after(CombatReady)?;
    assert!(b.after_for(ALLY, CombatEndTurn).is_err());
    assert!(b.after_for(CharId(3), CombatRetreat).is_err());
    assert_eq!(b.after(cast(0, b.units[1].pos)), Err("combat_need_enemy"));
    assert_eq!(b.after(cast(1, b.units[1].pos)), Err("invalid_cell"));
    let b = b.after_for(HERO, CombatEndTurn)?;
    assert_eq!((b.active_unit(), b.turn()), (1, 1));
    assert!(b.after_for(HERO, CombatEndTurn).is_err());
    let b = b.after_for(ALLY, CombatEndTurn)?;
    assert_eq!((b.active_unit(), b.turn()), (0, 2));
    assert!(
        b.events
            .iter()
            .any(|e| matches!(e, CombatLogEvent::Moved { unit: 2.., .. }))
    );
    Ok(())
}

#[test]
fn two_players_share_one_victory_and_both_release_the_patrol() -> Result<(), &'static str> {
    let mut world = shared_fight()?;
    let room = world.resource_mut::<CombatRoom>().into_inner();
    let b = room.battle(HERO).ok_or("battle")?;
    let mut b = b
        .after_for(ALLY, CombatPlace(b.placement_slots()[3]))?
        .after(CombatReady)?;
    assert_eq!(b.units[2].hp, 108);
    assert_eq!(b.units[3].hp, 69);
    // Stage the clash on authored ground. Each generated board differs here.
    let layout = Layout::new(kernel::BoardId(4), 0).ok_or("layout")?;
    b.arena = Arena::instance(b.arena.origin, Exterior, layout);
    b.units[2].pos = layout.red[0];
    b.units[0].pos = Cell::new(6, 6);
    b.units[1].pos = Cell::new(6, 7);
    b.units[2].hp = 1;
    b.units[3].hp = 30;
    b.units[3].pos = Cell::new(6, 8);
    b.units[4].hp = 0;
    b = b.after_for(HERO, cast(0, b.units[2].pos))?;
    assert_eq!(b.units[2].hp, 0);
    room.commit(b.after_for(HERO, CombatEndTurn)?);
    let b = room.battle(ALLY).ok_or("ally")?;
    let target = b.units[3].pos;
    let bolt = class_spells(ClassId::RIFTWEAVER).ok_or("kit")?[0];
    let hit = preview_hit(b, bolt, target)[0];
    let first = b.after_for(ALLY, cast(0, target))?;
    assert_eq!(first.units[3].hp, 30 - hit.damage);
    let won = if first.units[3].hp == 0 {
        first
    } else {
        first.after_for(ALLY, cast(0, target))?
    };
    assert_eq!(won.participants().collect::<Vec<_>>(), [HERO, ALLY]);
    assert!(matches!(won.status(), BattleStatus::Victory(_)));
    room.commit(won);
    assert!(room.battle(HERO).is_none() && room.battle(ALLY).is_none());
    assert!(!room.mobs()[0].alive);
    Ok(())
}

#[test]
fn reconnecting_one_ally_does_not_extend_the_others_lease() -> Result<(), &'static str> {
    let mut world = shared_fight()?;
    remove_free_player(&mut world, HERO);
    step_free_world(&mut world, 1000);
    remove_free_player(&mut world, ALLY);
    let restored = add_free_player(&mut world, ALLY, "Mage".into(), ClassId::HEARTHDRUID);
    assert_eq!(restored.class, ClassId::RIFTWEAVER);
    step_free_world(&mut world, 28_999);
    assert!(world.resource::<CombatRoom>().battle(ALLY).is_some());
    step_free_world(&mut world, 1);
    assert!(world.resource::<CombatRoom>().battle(ALLY).is_none());
    Ok(())
}

#[test]
fn every_monster_affinity_matches_the_preview() -> Result<(), &'static str> {
    use MobKind::{BellHound, ThornWisp, TideSentinel};
    for (kind, class, slot, expected) in [
        (BellHound, ClassId::HEARTHDRUID, 0, 20),
        (BellHound, ClassId::RIFTWEAVER, 0, 27),
        (TideSentinel, ClassId::RIFTWEAVER, 0, 19),
        (TideSentinel, ClassId::BRIARHEX, 0, 30),
        (ThornWisp, ClassId::HEARTHDRUID, 0, 28),
        (ThornWisp, ClassId::BRIARHEX, 0, 20),
        (ThornWisp, ClassId::GALEBLADE, 3, 43),
        (TideSentinel, ClassId::GALEBLADE, 3, 52),
    ] {
        let mut b = fight(class)?;
        b.units[1].kind = Some(kind);
        let spell = class_spells(class).ok_or("kit")?[usize::from(slot)];
        let hit = preview_hit(&b, spell, CENTER)[0];
        let resolved = b.after(cast(slot, CENTER))?;
        assert_eq!(hit.damage, expected);
        assert_eq!(b.units[1].hp - resolved.units[1].hp, expected);
    }
    Ok(())
}

#[test]
fn defeated_allies_are_skipped_and_do_not_end_the_fight() -> Result<(), &'static str> {
    let world = shared_fight()?;
    let b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?;
    let mut b = b.after(CombatReady)?.after(CombatEndTurn)?;
    b.units[0].hp = 0;
    let mut next = b.after_for(ALLY, CombatEndTurn)?;
    assert_eq!((next.active_unit(), next.turn()), (1, 2));
    assert_eq!(next.status(), BattleStatus::Active);
    assert!(next.after_for(HERO, CombatEndTurn).is_err());
    next.units[1].hp = 0;
    assert_eq!(next.status(), BattleStatus::Defeat);
    Ok(())
}

#[test]
fn every_order_can_step_and_win_the_ring_in_two_turns() -> Result<(), &'static str> {
    for class in ClassId::PLAYABLE {
        let mut world = spawn_valdoria_world();
        add_free_player(&mut world, HERO, "Hero".into(), class);
        let hero = player_mut(&mut world, HERO).ok_or("hero")?;
        hero.pose.pos = HOLLOW_ECHO.pos;
        assert!(challenge_mob(&mut world, HERO, HOLLOW_ECHO.id, 1).is_err());
        let hero = player_mut(&mut world, HERO).ok_or("hero")?;
        hero.zone.space = SpaceId::Dawnbreak;
        hero.pose.pos.x_mm -= 2000;
        assert!(challenge_mob(&mut world, HERO, 1, 1).is_err());
        challenge_mob(&mut world, HERO, HOLLOW_ECHO.id, 1)?;
        let battle = world
            .resource::<CombatRoom>()
            .battle(HERO)
            .ok_or("battle")?;
        assert_eq!(battle.units().len(), 2);
        assert_eq!(battle.units()[1].kind, Some(MobKind::HollowEcho));
        assert_eq!(battle.units()[1].hp, 42);
        assert_eq!(
            battle.walkable_mask(),
            Layout::new(kernel::BoardId(1), 0).ok_or("layout")?.floor
        );
        let step = Cell::new(5, 6);
        let b = battle.after(CombatReady)?;
        assert_eq!(
            find_battle_path(
                b.origin(),
                b.walkable_mask(),
                b.units(),
                b.units()[0].pos,
                step
            ),
            [Cell::new(3, 6), Cell::new(4, 6), step]
        );
        let cast = CombatCast {
            spell_slot: 0,
            target: battle.units()[1].pos,
        };
        let b = b
            .after(CombatMove(step))?
            .after(cast)?
            .after(CombatEndTurn)?;
        assert_eq!(b.turn(), 2);
        assert_eq!(b.units()[0].max_hp - b.units()[0].hp, 0);
        assert!(matches!(
            b.after(cast)?.status(),
            BattleStatus::Victory(BattleLoot {
                xp_gained: 0,
                kamas_gained: 0,
                ..
            })
        ));
    }
    Ok(())
}

#[test]
fn practice_is_private_and_reconnect_restores_the_island() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    for id in [HERO, CharId(2)] {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
        let hero = player_mut(&mut world, id).ok_or("hero")?;
        hero.zone.space = SpaceId::Dawnbreak;
        hero.pose.pos = HOLLOW_ECHO.pos;
        assert!(join_battle(&mut world, id, HOLLOW_ECHO.id, 1).is_err());
        challenge_mob(&mut world, id, HOLLOW_ECHO.id, 1)?;
    }
    remove_free_player(&mut world, HERO);
    step_free_world(&mut world, 1000);
    let joined = add_free_player(&mut world, HERO, "Mage".into(), ClassId::RIFTWEAVER);
    assert_eq!(joined.space, SpaceId::Dawnbreak);
    assert_eq!(joined.pos, HOLLOW_ECHO.pos);
    let room = world.resource::<CombatRoom>();
    for id in [HERO, CharId(2)] {
        assert_eq!(
            room.battle(id)
                .ok_or("missing")?
                .participants()
                .collect::<Vec<_>>(),
            [id]
        );
    }
    Ok(())
}
