use super::*;
use BattleAction::FaceDirection;
use ChallengeStatus::{Active, Completed, Failed};

#[test]
fn free_facing_is_turn_scoped_and_all_angles_match_preview() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    b.units[0].ap = 0;
    let turned = b.after(FaceDirection(Facing::North))?;
    assert_eq!(turned.units[0].facing, Facing::North);
    assert_eq!((turned.units[0].ap, turned.units[0].mp), (0, 3));
    assert_eq!(
        turned.after_for(CharId(777), FaceDirection(Facing::West)),
        Err("not_your_turn")
    );
    b.turn = 0;
    assert_eq!(b.after(FaceDirection(Facing::East)), Err("not_your_turn"));
    b.turn = 1;
    b.units[0].ap = 6;
    let spell = class_spells(ClassId::AEGISWARDEN).ok_or("kit")?[0];
    for (dir, percent, damage) in [
        (Facing::West, 100, 28),
        (Facing::North, 110, 30),
        (Facing::South, 110, 30),
        (Facing::East, 125, 35),
    ] {
        b.units[1].facing = dir;
        let hit = preview_hit(&b, spell, CENTER)[0];
        let resolved = b.after(cast(0, CENTER))?;
        assert_eq!((hit.facing_multiplier, hit.damage), (percent, damage));
        assert_eq!(resolved.units[1].hp, 72 - damage);
        assert_eq!(resolved.units[0].facing, Facing::East);
    }
    Ok(())
}

#[test]
fn conductive_and_flare_consume_only_their_own_states() -> Result<(), &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    b.units[1].hp = 200;
    b.units[1].max_hp = 200;
    let bolt = b.after(cast(0, CENTER))?;
    assert!(bolt.units[1].status.has(StateFlag::Wet));
    let nova = class_spells(ClassId::RIFTWEAVER).ok_or("kit")?[3];
    let hit = preview_hit(&bolt, nova, CENTER)[0];
    assert_eq!(hit.damage, 47);
    let storm = bolt.after(cast(3, CENTER))?;
    assert_eq!(storm.units[1].hp, hit.hp_after);
    assert!(!storm.units[1].status.has(StateFlag::Wet));
    assert!(storm.units[1].status.has(StateFlag::Shocked));
    assert_eq!(storm, bolt.after(cast(3, CENTER))?);
    b.units[0].class = Some(ClassId::HEARTHDRUID);
    let mut fire = b.after(cast(0, CENTER))?;
    fire.units[0].class = Some(ClassId::GALEBLADE);
    fire.units[1].status.apply(StateFlag::Wet);
    let gale = class_spells(ClassId::GALEBLADE).ok_or("kit")?[2];
    let hit = preview_hit(&fire, gale, CENTER)[0];
    assert_eq!(hit.damage, 25);
    let flare = fire.after(cast(2, CENTER))?;
    assert_eq!(flare.units[1].hp, hit.hp_after);
    assert_eq!(flare.units[1].status.burning, 0);
    assert!(flare.units[1].status.has(StateFlag::Wet));
    assert!(!flare.units[1].status.has(StateFlag::Burned));
    Ok(())
}

#[test]
fn guarded_absorption_root_haste_and_refill_are_independent() -> Result<(), &'static str> {
    let b = fight(ClassId::AEGISWARDEN)?;
    let mut b = b.after(cast(1, b.units[0].pos))?;
    b.damage(0, 20, 1000, None);
    assert_eq!((b.units[0].hp, b.units[0].shield), (140, 6));
    assert!(b.units[0].status.has(StateFlag::Guarded));
    b.damage(0, 10, 1000, None);
    assert_eq!(b.units[0].hp, 136);
    assert!(!b.units[0].status.has(StateFlag::Guarded));
    b.units[0].points = [1, 1];
    b.units[0].status.apply(StateFlag::Hasted);
    b.units[0].status.apply(StateFlag::Rooted);
    b.start_turn(0);
    assert_eq!((b.units[0].ap, b.units[0].mp), (7, 0));
    assert_eq!(b.after(CombatMove(Cell::new(2, 4))), Err("no_points"));
    b.start_turn(0);
    assert_eq!((b.units[0].ap, b.units[0].mp), (7, 4));
    Ok(())
}

// Every policy sees the same open floor, exposed back and wounded companion.
fn decision(kind: MobKind) -> Result<ActiveBattle, &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    b.units[0].facing = Facing::West;
    b.units[2].kind = Some(MobKind::BellPup);
    b.arena = Arena::from_mask(crate::dawnbreak_map::RING_ORIGIN, [511; 13], &b.units);
    b.units[1] = BattleUnitSnapshot::monster(1, CENTER, b.units[0].pos, kind, true);
    b.units[2].hp = 12;
    b.units[2].pos = Cell::new(5, 5);
    let mut replay = b.clone();
    b.attack_hero(1);
    replay.attack_hero(1);
    assert_eq!(b, replay);
    Ok(b)
}

#[test]
fn pursuer_punishes_rear_and_covers_its_own_back() -> Result<(), &'static str> {
    let b = decision(MobKind::BellHound)?;
    assert_eq!(b.units[1].facing, Facing::West);
    assert!(matches!(
        b.events(),
        [
            CombatLogEvent::CastStarted {
                unit: 1,
                spell_id: 0,
                ..
            },
            CombatLogEvent::Damaged {
                unit: 0,
                backstab: true,
                ..
            }
        ]
    ));
    Ok(())
}

#[test]
fn skirmisher_fires_then_kites_to_max_range() -> Result<(), &'static str> {
    let b = decision(MobKind::EchoWisp)?;
    assert!(matches!(
        b.events()[..2],
        [
            CombatLogEvent::CastStarted {
                unit: 1,
                spell_id: 0,
                ..
            },
            CombatLogEvent::Damaged { unit: 0, .. }
        ]
    ));
    assert_eq!(distance(b.units[0].pos, b.units[1].pos), 4);
    assert_eq!(b.units[1].mp, 0);
    Ok(())
}

#[test]
fn protector_interposes_and_guards_wounded_ally() -> Result<(), &'static str> {
    let b = decision(MobKind::ChalkBeetle)?;
    assert!(b.units[2].status.has(StateFlag::Guarded));
    assert_eq!(b.units[2].shield, 18);
    assert_eq!(distance(b.units[1].pos, b.units[2].pos), 1);
    assert_eq!(b.units[0].hp, 140);
    Ok(())
}

#[test]
fn controller_displaces_and_alternates_root_with_weakness() -> Result<(), &'static str> {
    let mut b = decision(MobKind::ThornWisp)?;
    assert_ne!(b.units[0].pos, Cell::new(3, 4), "{:?}", b.events());
    assert!(b.units[0].status.has(StateFlag::Rooted));
    assert!(b.units[0].status.has(StateFlag::Wet));
    b.start_turn(0);
    assert_eq!(b.units[0].mp, 0);
    b.start_turn(1);
    b.attack_hero(1);
    assert!(b.units[0].status.has(StateFlag::Weakened));
    assert!(!b.units[0].status.has(StateFlag::Rooted));
    Ok(())
}

fn objective(seed: u64) -> Result<ActiveBattle, &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    b.challenge = challenge::Objective::new(seed);
    b.units[2].hp = 0;
    b.units[1].hp = 1;
    Ok(b)
}

#[test]
fn six_winning_challenges_pay_a_single_truncated_quarter() -> Result<(), &'static str> {
    for seed in 0..6 {
        let mut b = objective(seed)?;
        assert_eq!(u64::from(b.challenge() as u8), seed);
        b.units[1].facing = Facing::East;
        if seed == 5 {
            b = b.after(CombatEndTurn)?;
        }
        assert_eq!(b.challenge_status(), Active);
        let won = b.after(cast(0, b.units[1].pos))?;
        assert_eq!(won.challenge_status(), Completed);
        let expected = BattleStatus::Victory(BattleLoot {
            xp_gained: 56,
            kamas_gained: 25,
            region_seal: RegionId::Valdoria,
        });
        assert_eq!(won.status(), expected);
        assert_eq!(won.status(), expected);
        assert!(won.after(CombatEndTurn).is_err());
    }
    Ok(())
}

#[test]
fn six_violations_are_sticky_and_never_award_bonus() -> Result<(), &'static str> {
    for seed in 0..6 {
        let mut b = objective(seed)?;
        let failed = match b.challenge() {
            Challenge::Untouchable | Challenge::FirstBlood => b.after(CombatEndTurn)?,
            Challenge::Backstabber => b.after(cast(0, CENTER))?,
            Challenge::Blitz => {
                b.turn = 3;
                b.after(CombatEndTurn)?
            }
            Challenge::ElementalFinisher => {
                b.units[1].status.apply(StateFlag::Burned);
                b.after(CombatEndTurn)?
            }
            Challenge::Vanguard => {
                b.turn = 2;
                b.units[0].pos = Cell::new(1, 4);
                b.after(CombatEndTurn)?
            }
        };
        assert_eq!(failed.challenge_status(), Failed, "{:?}", b.challenge());
        let won = if failed.phase() == BattlePhase::Finished {
            failed
        } else {
            failed.after(cast(0, failed.units[1].pos))?
        };
        assert_eq!(won.challenge_status(), Failed);
        assert_eq!(won.status(), BattleStatus::Victory(ROAMING_MOBS[0].loot()));
    }
    Ok(())
}

#[test]
fn a_lethal_cairn_stops_the_pursuer_before_its_planned_strike() -> Result<(), &'static str> {
    let mut b = decision(MobKind::BellHound)?;
    b.events.clear();
    b.units[0].facing = Facing::North;
    b.units[0].book.cairn = [3 + 13 * 5, 2];
    b.units[1].hp = 1;
    b.start_turn(1);
    let before = b.units[0].hp;
    b.attack_hero(1);
    assert_eq!(b.units[1].pos, Cell::new(3, 5));
    assert_eq!(b.units[1].hp, 0);
    assert_eq!(b.units[0].hp, before);
    assert!(b.units[0].field().is_none());
    Ok(())
}

#[test]
fn pursuer_spends_mp_to_upgrade_a_flank_to_a_backstab() -> Result<(), &'static str> {
    let mut b = decision(MobKind::BellHound)?;
    b.events.clear();
    b.units[0].facing = Facing::North;
    b.start_turn(1);
    b.attack_hero(1);
    assert_eq!(b.units[1].pos, Cell::new(3, 5));
    assert!(matches!(
        b.events.last(),
        Some(CombatLogEvent::Damaged { backstab: true, .. })
    ));
    Ok(())
}

#[test]
fn controller_pulls_onto_next_crypt_stripe_instead_of_pushing_away() -> Result<(), &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    b.mob_id = SILENT_CRYPT;
    b.turn = 2;
    b.units.truncate(2);
    b.units[0].pos = Cell::new(7, 4);
    b.units[1] =
        BattleUnitSnapshot::monster(1, Cell::new(9, 4), b.units[0].pos, MobKind::Latchback, true);
    b.arena = Arena::from_mask(crate::dawnbreak_map::RING_ORIGIN, [8191; 13], &b.units);
    b.attack_hero(1);
    assert_eq!(b.units[0].pos, Cell::new(8, 4));
    let hp = b.units[0].hp;
    b.turn += 1;
    b.resolve_stripes();
    assert_eq!(b.units[0].hp, hp - 24);
    Ok(())
}
