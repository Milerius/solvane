use super::*;

fn chamber(room: u8, tier: u8) -> Result<ActiveBattle, &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    b.mob_id = BELFRY_DUNGEON;
    b.dungeon.tier = tier;
    b.dungeon.run = 4;
    b.belfry_room(room);
    b.after(CombatReady)
}

#[test]
fn exact_hatch_reach_duo_ready_and_resume() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    let mut pos = crate::WAYSTONES[0].1;
    pos.x_mm += 1501;
    for id in [HERO, CharId(2)] {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
        let join = (id != HERO).then_some(HERO);
        player_mut(&mut world, id).ok_or("hero")?.pose.pos = pos;
        assert!(descend(&mut world, id, BELFRY_DUNGEON, 2, join, 9.into()).is_err());
        let mut inside = pos;
        inside.x_mm -= 1;
        player_mut(&mut world, id).ok_or("hero")?.pose.pos = inside;
        descend(&mut world, id, BELFRY_DUNGEON, 2, join, 9.into())?;
    }
    let room = world.resource::<CombatRoom>();
    let b = room.battle(CharId(2)).ok_or("join")?;
    assert_eq!(b, room.battle(HERO).ok_or("host")?);
    let b = b.after_for(CharId(2), CombatReady)?;
    assert_eq!(b.phase(), BattlePhase::Placement);
    assert!(b.after_for(CharId(2), CombatReady).is_err());
    assert!(
        b.after_for(CharId(2), CombatPlace(b.placement_slots[2]))
            .is_err()
    );
    let mut b = b.after_for(HERO, CombatReady)?;
    b.checkpoint(9)?;
    assert_eq!(b.turn(), 1);
    let hp = b.units[0].hp;
    b = b.after(CombatEndTurn)?;
    assert_eq!(b.units[0].hp, hp);
    b = b.after(CombatEndTurn)?;
    assert!(b.units[0].hp < hp);
    b.belfry_room(3);
    assert_eq!(b.units[2].hp, 756);
    world.resource_mut::<CombatRoom>().commit(b.clone());
    remove_free_player(&mut world, CharId(2));
    step_free_world(&mut world, 32_000);
    add_free_player(&mut world, CharId(2), "Mage".into(), ClassId::RIFTWEAVER);
    b.placement_ms = 0;
    assert_eq!(world.resource::<CombatRoom>().battle(CharId(2)), Some(&b));
    Ok(())
}

#[test]
fn nave_gallery_and_crown_advance_only_on_final_kill() -> Result<(), &'static str> {
    let mut b = chamber(1, 0)?;
    assert!(
        [Cell::new(4, 5), Cell::new(8, 5)]
            .iter()
            .all(|p| b.arena.board.is_pillar(*p))
    );
    assert_ne!(b.dungeon.warning[6] & 4, 0);
    assert_eq!(b.units[1].kind, Some(MobKind::BronzeSentinel));
    assert_eq!(b.units[2].kind, Some(MobKind::BelfryEcho));
    for room in 1..=2 {
        for i in [1, 2] {
            assert_eq!(b.dungeon.room, room);
            let target = b.units[i].pos;
            b.units[0].pos = STEPS
                .map(|step| offset(target, step))
                .into_iter()
                .find(|&p| b.arena.walkable(p) && !b.occupied().contains(&p))
                .ok_or("no stance")?;
            b.units[i].hp = 1;
            b = b.after(cast(0, b.units[i].pos))?;
        }
        assert_eq!(b.phase(), BattlePhase::Placement);
        assert_eq!(b.units[0].hp, b.units[0].max_hp);
        b = b.after(CombatReady)?;
        if room == 1 {
            assert!(b.arena.board.is_pillar(Cell::new(6, 6)));
            assert_eq!(b.units[1].kind, Some(MobKind::TideLurker));
            assert_eq!(b.units[2].kind, Some(MobKind::ThornStalker));
            assert_ne!(b.dungeon.warning[4], 0);
            let next = b.after(CombatEndTurn)?;
            assert_ne!(next.dungeon.warning[11] & 8, 0);
        }
    }
    assert!(
        [Cell::new(4, 6), Cell::new(8, 6)]
            .iter()
            .all(|p| b.arena.board.is_pillar(*p))
    );
    assert_eq!(b.units[1].kind, Some(MobKind::BellArchon));
    assert_eq!(b.dungeon.phase, 1);
    Ok(())
}

#[test]
fn choir_shield_exposure_cross_and_final_blow() -> Result<(), &'static str> {
    let mut b = chamber(3, 0)?;
    assert_eq!(b.dungeon.power, 28);

    b = b.after(CombatEndTurn)?;
    assert_eq!(b.units[1].shield, 12);
    b.units[0].pos = Cell::new(5, 8);
    let boss = Cell::new(6, 8);
    b.units[1].pos = boss;
    b.units[1].hp = 234;
    b.update_phase();
    assert_eq!(b.dungeon.phase, 1);
    b = b.after(cast(0, boss))?;
    assert_eq!(b.dungeon.phase, 2);
    let hp = b.units[1].hp;
    let spell = class_spells(ClassId::RIFTWEAVER).ok_or("no spells")?[0];
    assert_eq!(preview_hit(&b, spell, boss)[0].damage, 0);
    b = b.after(cast(0, boss))?;
    assert_eq!(b.units[1].hp, hp);
    b.units[1].status.apply(StateFlag::Poisoned);
    b = b.after(CombatEndTurn)?;
    assert_eq!(b.units[1].hp, hp);
    let bell = b.dungeon.pillar.ok_or("missing bell")?;
    b = b.after(cast(0, bell))?;
    assert_eq!((b.dungeon.exposed, b.dungeon.pillar), (2, None));
    assert_eq!(preview_hit(&b, spell, boss)[0].damage, 30);
    b = b.after(cast(0, boss))?;
    assert_eq!(hp - b.units[1].hp, 30);
    b = b.after(CombatEndTurn)?;
    assert_eq!(b.dungeon.exposed, 1);
    b.units[1].hp = 108;
    b.update_phase();
    assert_eq!(b.dungeon.phase, 2);
    b = b.after(cast(0, boss))?;
    assert_eq!(b.dungeon.phase, 3);
    assert_eq!(b.dungeon.pillar, None);
    b = b.after(CombatEndTurn)?;
    assert_eq!(b.dungeon.exposed, 0);
    assert_eq!(b.dungeon.power, 44);
    assert_ne!(b.dungeon.warning[8] & 32, 0);
    let before = b.units[0].hp;
    b = b.after(CombatEndTurn)?;
    assert_eq!(before - b.units[0].hp, 44);
    for _ in 0..4 {
        if matches!(b.status(), BattleStatus::Victory(_)) {
            break;
        }
        if b.units[0].ap < 2 {
            b = b.after(CombatEndTurn)?;
        }
        b = b.after(cast(0, boss))?;
    }
    assert!(matches!(b.status(), BattleStatus::Victory(_)));
    assert_eq!(b.dungeon.warning, [0; 13]);
    Ok(())
}

#[test]
fn every_bell_has_a_reachable_melee_and_walk_solution() -> Result<(), &'static str> {
    for (run, (x, y)) in [(4, (4, 6)), (5, (8, 6)), (6, (6, 1)), (7, (6, 11))] {
        let mut b = chamber(3, 3)?;
        b.dungeon.run = run;
        b.units[1].hp = 300;
        b.update_phase();
        let p = Cell::new(x, y);
        assert_eq!(b.dungeon.pillar, Some(p));
        let pad = kernel::dungeon::bell_pad(p);
        assert!(b.arena.walkable(pad));
        for _ in 0..6 {
            let path = b
                .arena
                .path(b.units[0].pos, &b.occupied(), |q| q == pad)
                .ok_or("blocked")?;
            if path.is_empty() {
                break;
            }
            b = b.after(CombatMove(path[path.len().min(3) - 1]))?;
            if b.dungeon.pillar.is_none() {
                break;
            }
            b = b.after(CombatEndTurn)?;
        }
        assert_eq!(b.dungeon.pillar, None);
        assert_eq!(b.dungeon.exposed, 2);
        b.dungeon.pillar = Some(p);
        b.units[0].pos = STEPS
            .map(|step| offset(pad, step))
            .into_iter()
            .find(|&q| b.arena.walkable(q) && !b.occupied().contains(&q))
            .ok_or("no stance")?;
        for class in ClassId::PLAYABLE {
            b.units[0].class = Some(class);
            assert!(b.after(cast(0, p))?.dungeon.pillar.is_none());
        }
    }
    Ok(())
}

#[test]
fn tiers_and_single_tonic_survive_wipe_and_chamber_reset() -> Result<(), &'static str> {
    for (tier, hp, power) in [(1, 432, 33), (2, 522, 40), (3, 630, 49)] {
        for (code, heal) in [(1, 36), (16, 60)] {
            let mut b = chamber(3, tier)?;
            assert_eq!((b.units[1].max_hp, b.dungeon.power), (hp, power));
            let drink = BattleAction::UseTonic(code);
            assert!(b.after(drink).is_err());
            b.units[0].hp -= 7;
            assert_eq!(b.after(drink)?.units[0].hp, b.units[0].max_hp);
            b.units[0].hp = 1;
            b = b.after(drink)?;
            assert_eq!((b.units[0].hp, b.units[0].ap), (heal + 1, 4));
            assert!(b.after(drink).is_err());
            b.units[0].hp = 0;
            b.retry_wipe();
            assert_eq!(b.dungeon.attempt, 2);
            b = b.after(CombatReady)?;
            b.units[0].hp -= 1;
            assert!(b.after(BattleAction::UseTonic(1)).is_err());
        }
    }
    Ok(())
}

#[test]
fn split_sets_count_distinct_slots_and_reject_bad_gear() {
    let split = equipped_sets([10, 9, 5, 13].map(|n| Some(GearId(n)))).unwrap();
    assert_eq!(split.pieces, [2, 0, 0, 2]);
    assert_eq!(
        split.bonus,
        SetBonus {
            max_hp: 15,
            mastery: 8,
            dodge: 4,
            lock: 6,
            ..SetBonus::default()
        }
    );
    for (slots, error) in [
        ([1, 9, 5, 13], GearError::Unknown),
        ([9, 10, 5, 13], GearError::WrongSocket),
        ([10, 10, 5, 13], GearError::Duplicate),
    ] {
        assert_eq!(equipped_sets(slots.map(|n| Some(GearId(n)))), Err(error));
    }
}

#[test]
fn four_dungeon_seats_keep_placements_deadline_identity_and_consent_across_rooms()
-> Result<(), &'static str> {
    for mob in [SILENT_CRYPT, BELFRY_DUNGEON] {
        let mut world = spawn_valdoria_world();
        let (space, gate) = if mob == SILENT_CRYPT {
            (SpaceId::Dawnbreak, crate::dawnbreak_map::FIXTURES[1].pos)
        } else {
            (Exterior, crate::WAYSTONES[0].1)
        };
        let party = [HERO, CharId(2), CharId(3), CharId(4)];
        let mut chosen = None;
        for id in party {
            add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
            player_mut(&mut world, id)
                .ok_or("hero")?
                .arrive(space, gate);
            descend(
                &mut world,
                id,
                mob,
                1,
                (id != HERO).then_some(HERO),
                10.into(),
            )?;
            if id == HERO {
                let mut room = world.resource_mut::<CombatRoom>();
                let b = room.battle(id).ok_or("battle")?;
                let p = b.placement_slots()[5];
                let staged = b.after_for(id, CombatPlace(p))?;
                room.commit(staged);
                crate::step_free_world(&mut world, 1700);
                chosen = Some(p);
            }
        }
        let mut b = world
            .resource::<CombatRoom>()
            .battle(HERO)
            .ok_or("battle")?
            .clone();
        assert_eq!(b.placement_ms(), 28300);
        assert_eq!(Some(b.units[0].pos), chosen);
        for room in 1..=3 {
            assert_eq!(b.phase(), BattlePhase::Placement);
            assert_eq!(b.dungeon.room, room);
            assert_eq!(b.dungeon.ready, 0);
            assert_eq!(b.participants().collect::<Vec<_>>(), party);
            for id in party {
                assert_eq!(b.phase(), BattlePhase::Placement);
                b = b.after_for(id, CombatReady)?;
            }
            if room == 1 {
                b.checkpoint(321)?;
            }
            assert_eq!(b.dungeon.ready, 15);
            assert_eq!(b.phase(), BattlePhase::Active);
            assert!(b.units[..4].iter().all(|u| u.hp >= u.max_hp.div_ceil(2)));
            if room > 1 {
                assert_eq!(b.units[2].hp, b.units[2].max_hp.div_ceil(2));
            }
            if room < 3 {
                b.units[2].hp = 0;
                let before = b.clone();
                for foe in &mut b.units[4..] {
                    foe.hp = 0;
                }
                b.advance_crypt();
                b.advance_belfry(&before, CombatEndTurn, 0);
                assert!(matches!(b.status(), BattleStatus::Victory(_)));
                b.explore(true);
                b = cross_party(b, party)?;
            }
        }
        for id in party {
            b = b.after_for(id, CombatRetreat)?;
            assert_eq!(b.retreated, id == CharId(4));
        }
    }
    Ok(())
}

fn cross_party(mut b: ActiveBattle, party: [CharId; 4]) -> Result<ActiveBattle, &'static str> {
    for (n, id) in party.into_iter().enumerate() {
        let view = b.room_view(id).ok_or("missing floor")?;
        assert_eq!(view.flags & 4, 4);
        let dest = view.point(view.door.cell);
        for cell in view.path(id, dest.x_mm, dest.z_mm)? {
            assert!(!b.step_room(id, cell)?);
        }
        let next = b.room_view(id).ok_or("split")?;
        assert_eq!(next.flags & 3, (view.flags & 3) + 1);
        assert!(b.engage_pack(id).is_err());
        assert_eq!(next.players.len(), n + 1);
        assert_eq!(next.crossed, if n == 3 { 0 } else { (1 << (n + 1)) - 1 });
    }
    let v = b.room_view(HERO).ok_or("next")?;
    let dest = v.point(v.pack[0].1);
    for cell in v.path(HERO, dest.x_mm, dest.z_mm)? {
        b.step_room(HERO, cell)?;
    }
    b.engage_pack(HERO)?;
    Ok(b)
}

#[test]
fn sculpted_floors_reject_voids_side_entries_and_premature_walks() -> Result<(), &'static str> {
    for room in 1..=3 {
        let mut b = chamber(room, 1)?;
        b.explore(false);
        let id = b.units[0].owner.ok_or("missing owner")?;
        let sealed = b.room_view(id).ok_or("landing")?;
        assert_eq!(sealed.origin.x_mm, -22000 + 18000 * i32::from(room - 1));
        assert_eq!(sealed.origin.z_mm, -4000);
        assert!(sealed.floor[9..].iter().all(|n| *n == 0));
        assert!(sealed.floor.iter().all(|n| *n < 512));
        let p = sealed.point(sealed.door.cell);
        assert_eq!(sealed.path(id, p.x_mm, p.z_mm), Err("door_locked"));
        assert!(sealed.path(id, i32::MIN, i32::MAX).is_err());
        assert!(b.engage_pack(id).is_err());
        assert!(b.reveal(id).is_err());
        assert!(b.rest(id, 1).is_err());
        b.units[0].hp = 1;
        b.explore(true);
        let v = b.room_view(id).ok_or("floor")?;
        assert_eq!(v.players[0].2, v.players[0].3.div_ceil(2));
        if room != 3 {
            let ap = b.units[0].ap;
            b.rest(id, 1)?;
            assert_eq!(b.units[0].ap, ap);
            assert!(b.rest(id, 1).is_err());
        }
        let paths = v.floor.iter().map(|n| n.count_ones()).sum::<u32>();
        assert_eq!(paths, if room == 2 { 80 } else { 79 });
        for cell in 0u8..169 {
            let p = v.point(cell);
            let path = v.path(id, p.x_mm, p.z_mm);
            assert_eq!(
                path.is_ok(),
                v.floor[usize::from(cell / 13)] & (1 << (cell % 13)) != 0
            );
            if cell == v.door.cell {
                let path = path?;
                assert_eq!(path.last(), Some(&cell));
                assert_eq!(path[path.len() - 2], cell + 13);
            }
        }
        let side = v.point(v.door.cell - 1);
        for cell in v.path(id, side.x_mm, side.z_mm)? {
            b.step_room(id, cell)?;
        }
        assert_eq!(b.step_room(id, v.door.cell), Err("door_locked"));
    }
    Ok(())
}
