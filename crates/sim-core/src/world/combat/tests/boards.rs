use super::*;
use kernel::BoardId;

#[test]
fn seven_shaped_templates_and_rotations_preserve_all_deployments() -> Result<(), &'static str> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let b = Layout::new(BoardId(7), 0).ok_or("belfry")?;
        assert_eq!(b.chamber(0), b);
    }
    for (id, counts) in (1..=7).zip([
        (132, 5, 6),
        (123, 6, 15),
        (126, 8, 6),
        (139, 8, 5),
        (112, 5, 19),
        (127, 10, 7),
        (129, 6, 6),
    ]) {
        for r in 0..4 {
            let l = Layout::new(BoardId(id), r).ok_or("template")?;
            let n = |rows: [u16; 13]| rows.into_iter().map(u16::count_ones).sum::<u32>();
            assert_eq!((n(l.floor), n(l.pillars), n(l.pits)), counts);
            let a = Arena::instance(SPAWN_POS, Exterior, l);
            assert_eq!(l.blue[0], templates::rotate(Cell::new(2, 6), r));
            assert_eq!(l.red[0], templates::rotate(Cell::new(9, 6), r));
            for blue in l.blue {
                for red in l.red {
                    assert!(a.walkable(blue) && a.walkable(red) && distance(blue, red) >= 7);
                    assert!(a.path(blue, &[], |p| p == red).is_some());
                }
            }
            for p in arena::cells().filter(|&p| a.walkable(p)) {
                assert!(a.path(l.blue[0], &[], |q| p == q).is_some());
                for q in arena::cells().filter(|&q| a.walkable(q)) {
                    assert_eq!(
                        a.has_line_of_sight(&[], 0, p, q),
                        a.has_line_of_sight(&[], 0, q, p)
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn pit_is_transparent_but_displacement_stops_and_roots_after_shield() -> Result<(), &'static str> {
    let layout = Layout::new(BoardId(1), 0).ok_or("layout")?;
    let mut b = fight(ClassId::AEGISWARDEN)?;
    b.arena = Arena::instance(SPAWN_POS, Exterior, layout);
    let at = |x| Cell::new(x, 6);
    assert!(!b.arena.can_step(at(5), at(6)));
    assert!(b.arena.has_line_of_sight(&[], 0, at(5), at(9)));
    assert!(
        !b.arena
            .has_line_of_sight(&[], 0, Cell::new(3, 3), Cell::new(5, 3))
    );
    b.units[0].pos = at(5);
    b.units[1].pos = at(9);
    assert!(b.after(cast(0, at(9))).is_ok());
    assert_eq!(b.after(cast(0, at(6))), Err("invalid_cell"));
    b.units[0].pos = at(4);
    b.units[1].pos = at(5);
    b.units[1].shield = 5;
    let spell = class_spells(ClassId::AEGISWARDEN).ok_or("kit")?[2];
    let hit = preview_hit(&b, spell, at(5))[0];
    assert_eq!(hit.collision, 12);
    let next = b.after(cast(2, at(5)))?;
    assert_eq!(next.units[1].hp, hit.hp_after);
    assert_eq!(next.units[1].pos, at(5));
    assert!(next.units[1].status.has(StateFlag::Rooted));
    Ok(())
}

#[test]
fn every_team_size_interleaves_then_appends_the_longer_queue() -> Result<(), &'static str> {
    for (mob, n) in [(17, 1), (18, 2), (0, 3), (4, 4)] {
        for humans in 1..=4 {
            let mut world = spawn_valdoria_world();
            world.resource_mut::<CombatRoom>().independent_seats();
            let space = if mob >= 17 {
                SpaceId::Dawnbreak
            } else {
                Exterior
            };
            let pose = world
                .resource::<CombatRoom>()
                .mobs_for(HERO, space)
                .into_iter()
                .find(|m| m.id == mob)
                .ok_or("pose")?;
            assert_eq!(pose.pack.count, n);
            assert_eq!(
                pose.pack.level,
                pose.pack
                    .members
                    .iter()
                    .map(|m| u16::from(m.level))
                    .sum::<u16>()
            );
            for id in (1..=humans + 1).map(CharId) {
                add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
                let mut p = player_mut(&mut world, id).ok_or("hero")?;
                p.arrive(space, pose.pos);
                if id == HERO {
                    challenge_mob(&mut world, id, mob, 1)?;
                } else if id.0 <= humans {
                    join_battle(&mut world, id, mob, 1)?;
                } else if humans == 4 {
                    assert!(join_battle(&mut world, id, mob, 1).is_err());
                }
            }
            let mut b = world
                .resource::<CombatRoom>()
                .battle(HERO)
                .ok_or("battle")?
                .clone();
            for id in (1..=humans).map(CharId) {
                assert_eq!(b.phase(), BattlePhase::Placement);
                b = b.after_for(id, CombatReady)?;
            }
            assert_eq!(b.phase(), BattlePhase::Active);
            let order = b.timeline();
            assert_eq!(order.len(), b.units.len());
            for (i, &slot) in order
                .iter()
                .take(2 * usize::from(n).min(b.anchors.len()))
                .enumerate()
            {
                assert_eq!(
                    b.units[usize::from(slot)].team,
                    if i % 2 == 0 { Team::Ally } else { Team::Enemy }
                );
            }
            for (u, m) in b.units[b.anchors.len()..].iter().zip(pose.pack.members) {
                assert_eq!(u.kind.map(|k| k as u8), Some(m.kind));
                assert_eq!(u.level, u16::from(m.level));
            }
        }
    }
    Ok(())
}

#[test]
fn golden_packs_keep_the_registered_species_and_stars_freeze_until_victory()
-> Result<(), &'static str> {
    for (id, kind, champion) in [
        (0, MobKind::BellHound, 4),
        (2, MobKind::TideSentinel, 5),
        (4, MobKind::ThornWisp, 2),
        (17, MobKind::BellPup, 1),
        (18, MobKind::EchoWisp, 3),
    ] {
        let mut named = 0;
        for generation in 1..=100 {
            let pack = Pack::profile(id, kind, generation);
            let first = pack.members[0];
            assert_eq!(first.kind, kind as u8);
            if first.archmonster != 0 {
                assert_eq!(first.archmonster, champion);
                named += 1;
            }
        }
        assert_eq!(named, 5);
    }
    let mut world = spawn_valdoria_world();
    for _ in 0..30 {
        world.resource_mut::<CombatRoom>().advance(60_000);
    }
    let pose = world.resource::<CombatRoom>().mobs()[0];
    assert_eq!(pose.pack.stars, 3);
    add_free_player(&mut world, HERO, "Nia".into(), ClassId::RIFTWEAVER);
    player_mut(&mut world, HERO)
        .ok_or("hero")?
        .arrive(Exterior, pose.pos);
    challenge_mob(&mut world, HERO, 0, 1)?;
    let mut room = world.resource_mut::<CombatRoom>();
    let mut b = room.battle(HERO).ok_or("battle")?.clone();
    assert_eq!(b.pack().stars, 3);
    for u in &mut b.units[1..] {
        u.hp = 0;
    }
    room.commit(b);
    room.advance(24999);
    assert!(!room.mobs()[0].alive);
    room.advance(1);
    let next = room.mobs()[0];
    assert!(next.alive);
    assert_eq!((next.pack.generation, next.pack.stars), (1, 0));
    Ok(())
}
