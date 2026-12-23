use super::*;
use crate::world::combat::generator::{FIRST_GENERATED, GENERATOR, Genesis, check};
use kernel::BoardId;
use std::collections::BTreeSet;

/// Part of the seed, so the golden digest needs the same spot on every map.
const PLAZA: WorldPos = WorldPos {
    x_mm: -3750,
    y_mm: 69,
    z_mm: 750,
};

fn genesis(fight: u64) -> Genesis {
    Genesis::of(0, u8::try_from(fight % 4).unwrap(), 3, fight, PLAZA)
}

fn digest(b: &Layout) -> u64 {
    let pads = b
        .blue
        .iter()
        .chain(&b.red)
        .map(|p| u64::from((p.x * 13 + p.y).unsigned_abs()));
    let rows = b.floor.iter().chain(&b.pillars).chain(&b.pits);
    [u64::from(b.board_id.0), u64::from(b.rotation)]
        .into_iter()
        .chain(rows.map(|&r| u64::from(r)))
        .chain(pads)
        .fold(0, |h, v| sim_math::mix_seed(h ^ v))
}

/// A separate reading of ADR-0034 through the public arena rules. It shares no
/// flood, symmetry or sight code with the generator.
fn audit(b: &Layout) -> Result<(), &'static str> {
    let a = Arena::instance(PLAZA, Exterior, *b);
    let turned = |p: Cell| Cell::new(12 - p.x, 12 - p.y);
    let mut kinds = [0; 4];
    for p in arena::cells() {
        kinds[a.kind(p) as usize] += 1;
        if a.kind(p) != a.kind(turned(p)) {
            return Err("asymmetric");
        }
    }
    let [floor, _, pillars, pits] = kinds;
    if !(96..=150).contains(&floor) || pillars == 0 || pits == 0 {
        return Err("terrain");
    }
    let walk = |from: Cell, plug: Option<Cell>| {
        let mut seen = BTreeSet::from([(from.x, from.y)]);
        let mut todo = vec![from];
        while let Some(p) = todo.pop() {
            for step in STEPS {
                let q = offset(p, step);
                if a.walkable(q) && Some(q) != plug && seen.insert((q.x, q.y)) {
                    todo.push(q);
                }
            }
        }
        seen
    };
    if walk(b.blue[0], None).len() != floor {
        return Err("split");
    }
    let pads: BTreeSet<_> = b.blue.iter().chain(&b.red).map(|p| (p.x, p.y)).collect();
    if pads.len() != 12 {
        return Err("shared pad");
    }
    for blue in b.blue {
        if !a.walkable(blue) || !b.red.contains(&turned(blue)) {
            return Err("pad");
        }
        if STEPS
            .iter()
            .filter(|&&s| a.walkable(offset(blue, s)))
            .count()
            < 2
        {
            return Err("trapped");
        }
        if b.red.iter().any(|&red| distance(blue, red) < 7) {
            return Err("too close");
        }
    }
    // Every single body leaves a way across from some pad to some pad.
    for plug in arena::cells().filter(|&p| a.walkable(p)) {
        let crosses = b.blue.iter().filter(|&&p| p != plug).any(|&p| {
            let seen = walk(p, Some(plug));
            b.red
                .iter()
                .any(|r| *r != plug && seen.contains(&(r.x, r.y)))
        });
        if !crosses {
            return Err("plugged");
        }
    }
    Ok(())
}

#[test]
fn canonical_layouts_are_unchanged() {
    let mut all = vec![];
    for id in 1..=7 {
        all.extend((0..4).filter_map(|r| Layout::new(BoardId(id), r)));
    }
    for bell in [false, true] {
        all.extend((1..=3).map(|stage| spine::board(stage, bell)));
    }
    assert_eq!(all.len(), 34);
    let golden = all.iter().fold(0, |h, b| sim_math::mix_seed(h ^ digest(b)));
    assert_eq!(
        golden, 3_737_502_738_090_276_019,
        "authored boards are a saved contract"
    );
}

#[test]
fn generated_boards_hold_every_rule() {
    // Independent audits are the slow part. Each worker owns a seed range.
    std::thread::scope(|s| {
        for worker in 0..8 {
            s.spawn(move || {
                for n in (worker * 2500)..(worker + 1) * 2500 {
                    let b = genesis(n).layout().expect("no fallback in this range");
                    assert_eq!(audit(&b), Ok(()), "{n} {b:?}");
                }
            });
        }
    });
}

#[test]
fn generator_is_deterministic_and_rematches_vary() {
    let golden = (0..64)
        .filter_map(|n| genesis(n).layout())
        .fold(0, |h, b| sim_math::mix_seed(h ^ digest(&b)));
    assert_eq!(
        golden, 5_519_878_036_260_741_503,
        "raise GENERATOR when the algorithm changes"
    );
    let boards: Vec<_> = (0..200)
        .filter_map(|n| Genesis::of(0, 0, 3, n, PLAZA).layout())
        .collect();
    assert_eq!(boards.len(), 200);
    let distinct: BTreeSet<_> = boards.iter().map(digest).collect();
    let kinds: BTreeSet<_> = boards.iter().map(|b| b.board_id.0).collect();
    assert_eq!(distinct.len(), 200);
    assert_eq!(kinds, (FIRST_GENERATED..FIRST_GENERATED + 6).collect());
    // Each input to the seed changes the fight.
    let mut moved = PLAZA;
    moved.z_mm += 1;
    let base = Genesis::of(0, 0, 3, 1, PLAZA);
    for other in [
        Genesis::of(2, 0, 3, 1, PLAZA),
        Genesis::of(0, 0, 4, 1, PLAZA),
        Genesis::of(0, 0, 3, 2, PLAZA),
        Genesis::of(0, 0, 3, 1, moved),
    ] {
        assert_ne!(base.seed, other.seed);
    }
}

#[test]
fn acceptance_rejects_every_kind_of_damage() {
    for n in 0..200 {
        let good = genesis(n).layout().unwrap();
        assert!(check(&good));
        let row = good.pits.iter().position(|&r| r != 0).unwrap();
        let bit = good.pits[row] & good.pits[row].wrapping_neg();
        for case in 0..10 {
            let mut b = good;
            match case {
                0 => b.red.swap(0, 1),
                1 => b.blue[1] = b.blue[0],
                2 => b.blue[0] = Cell::new(-1, 6),
                3 => b.pits = [0; 13],
                4 => b.pillars[row] |= bit,
                5 => b.pits[row] &= !bit,
                6 => b.pillars = [0; 13],
                7 => b.floor[12] |= 1 << 13,
                8 => b.board_id = BoardId(7),
                _ => {
                    // Cut the arena in two between the teams.
                    for row in &mut b.floor {
                        *row &= !(1 << 6);
                    }
                }
            }
            assert!(!check(&b), "{n} {case}");
        }
    }
}

fn reserved(mob: u8) -> Result<bevy_ecs::world::World, &'static str> {
    let mut world = spawn_valdoria_world();
    world.resource_mut::<CombatRoom>().independent_seats();
    let space = if mob < 6 {
        Exterior
    } else {
        SpaceId::Dawnbreak
    };
    add_free_player(&mut world, HERO, "Mira".into(), ClassId::RIFTWEAVER);
    let pose = world
        .resource::<CombatRoom>()
        .mobs_for(HERO, space)
        .into_iter()
        .find(|m| m.id == mob)
        .ok_or("pose")?;
    player_mut(&mut world, HERO)
        .ok_or("hero")?
        .arrive(space, pose.pos);
    challenge_mob(&mut world, HERO, mob, 9)?;
    Ok(world)
}

#[test]
fn only_public_patrols_generate_and_a_rematch_moves_everyone() -> Result<(), &'static str> {
    for mob in (0..=14).chain([17, 18]) {
        let mut world = reserved(mob)?;
        let room = world.resource_mut::<CombatRoom>().into_inner();
        let b = room.battle(HERO).ok_or("battle")?.clone();
        let public = !matches!(mob, 6 | 14);
        assert_eq!(b.arena.genesis.is_some(), public, "{mob}");
        assert_eq!(
            (FIRST_GENERATED..FIRST_GENERATED + 6).contains(&b.board().0.0),
            public,
            "{mob}"
        );
        assert_eq!(b.pack.board_id, b.board().0);
        b.validate_checkpoint()?;
        for (u, p) in b.units[1..].iter().zip(b.red_slots) {
            assert_eq!(u.pos, p);
        }
        assert_eq!(b.units[0].pos, b.placement_slots[0]);
        if mob == 0 {
            let first = b.walkable_mask();
            room.commit(b.after(CombatRetreat)?);
            challenge_mob(&mut world, HERO, mob, 9)?;
            let again = world.resource::<CombatRoom>().battle(HERO).ok_or("again")?;
            assert_ne!(again.walkable_mask(), first);
        }
    }
    Ok(())
}

#[test]
fn generated_checkpoints_recover_and_reject_every_edit() -> Result<(), &'static str> {
    let mut world = reserved(2)?;
    let b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .after_for(HERO, CombatReady)?;
    commit_encounter(&mut world, b.clone());
    let mut fresh = spawn_valdoria_world();
    EncounterCheckpoint::capture(&world, &b).restore(&mut fresh)?;
    assert_eq!(fresh.resource::<CombatRoom>().battle(HERO), Some(&b));

    let row = b.arena.pits.iter().position(|&r| r != 0).ok_or("pit")?;
    for case in 0..10 {
        let mut bad = b.clone();
        let g = bad.arena.genesis.as_mut().ok_or("genesis")?;
        match case {
            0 => g.seed ^= 1,
            1 => g.version = GENERATOR + 1,
            2 => bad.arena.mask[6] ^= 1 << 6,
            3 => bad.arena.pits[row] = 0,
            4 => drop(bad.arena.board.pillars.pop()),
            5 => bad.placement_slots.swap(0, 1),
            6 => bad.red_slots[0] = bad.red_slots[1],
            7 => bad.arena.genesis = None,
            8 => bad.mob_id = 6,
            _ => bad.arena.board_id = BoardId(1),
        }
        assert!(bad.validate_checkpoint().is_err(), "{case}");
    }

    // A board of an older generator recovers by rule, not by regeneration.
    let mut old = b.clone();
    let g = old.arena.genesis.as_mut().ok_or("genesis")?;
    (g.version, g.seed) = (0, 77);
    old.validate_checkpoint()?;
    old.arena.pits[row] = 0;
    assert!(old.validate_checkpoint().is_err());

    // A save from before Wave 32 has an authored board and no seed.
    let hero = crate::world::player_state(&mut fresh, HERO);
    assert!(hero.is_none(), "recovery waits for the owner to reconnect");
    let hero = crate::world::player_state(&mut world, HERO).ok_or("hero")?;
    let mut before = ActiveBattle::from_pack(&hero, 9, 2, PLAZA, ROAMING_MOBS[2].roster())?;
    before.battle_id = kernel::MatchId(5);
    assert_eq!(before.arena.genesis, None);
    before.validate_checkpoint()
}

#[test]
fn a_placement_swap_moves_only_an_unowned_companion() -> Result<(), &'static str> {
    let mut world = reserved(0)?;
    let ally = CharId(2);
    let pos = world.resource::<CombatRoom>().mobs()[0].pos;
    add_free_player(&mut world, ally, "Ally".into(), ClassId::AEGISWARDEN);
    player_mut(&mut world, ally).ok_or("ally")?.pose.pos = pos;
    join_battle(&mut world, ally, 0, 9)?;
    let mut b = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .clone();
    let (mine, theirs) = (b.units[0].pos, b.units[1].pos);
    assert_eq!(b.after_for(HERO, CombatPlace(theirs)), Err("invalid_cell"));
    b.units[1].owner = None;
    b.reset_consent();
    let swapped = b.after_for(HERO, CombatPlace(theirs))?;
    assert_eq!((swapped.units[0].pos, swapped.units[1].pos), (theirs, mine));
    assert!(b.after_for(HERO, CombatPlace(mine)).is_err());
    let ready = b.after_for(HERO, CombatReady)?;
    assert!(ready.after_for(HERO, CombatPlace(theirs)).is_err());
    Ok(())
}
