use super::*;
use crate::{dawnbreak_map as isle, travel_dawnbreak};

#[test]
fn crypt_entrance_and_three_unmanaged_waves_preserve_the_same_owner() -> Result<(), &'static str> {
    let starters: Vec<_> = MobKind::ALL
        .into_iter()
        .filter(|kind| kind.starter())
        .collect();
    assert_eq!(
        starters,
        [
            MobKind::HollowEcho,
            MobKind::ThornSprout,
            MobKind::CloisterSentinel,
            MobKind::Latchback
        ]
    );
    let mut hero = crate::FreePlayer::predicted("Mira".into(), [0; 12], [0; 4])?;
    hero.space = crate::zone_registry::starting_zone(true).space;
    hero.pos = isle::JETTY;
    let mut entrance = HOLLOW_ECHO;
    entrance.id = SILENT_CRYPT;
    assert!(!entrance.in_reach(hero.pos));
    assert_eq!(
        ActiveBattle::sanctuary(&hero, 7, 5, 0),
        Err("combat_too_far")
    );
    hero.pos = isle::CRYPT_GATE;
    assert!(entrance.in_reach(hero.pos));
    let mut b = ActiveBattle::sanctuary(&hero, SILENT_CRYPT, 5, 0)?;
    let owner = b.units[0].owner;
    assert_eq!(
        crypt_room(SILENT_CRYPT, &fight(ClassId::RIFTWEAVER)?.units),
        None
    );
    for room in 1..=3 {
        assert_eq!(crypt_room(SILENT_CRYPT, &b.units), Some(room));
        assert_eq!(b.units[0].owner, owner);
        for u in &mut b.units[1..] {
            u.hp = 0;
        }
        b.advance_crypt();
    }
    assert_eq!(crypt_room(SILENT_CRYPT, &b.units), Some(3));
    assert!(matches!(b.status(), BattleStatus::Victory(_)));
    Ok(())
}

#[test]
fn all_species_are_grounded_and_private_only_at_gates() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    add_free_player(&mut world, HERO, "Chime".into(), ClassId::AEGISWARDEN);
    travel_dawnbreak(&mut world, HERO, false)?;
    let space = crate::zone_registry::starting_zone(true).space;
    let initial = world.resource::<CombatRoom>().mobs_for(HERO, space);
    assert_eq!(initial.len(), 11);
    assert_eq!(
        initial
            .iter()
            .map(|m| m.kind)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        9
    );
    for tick in 0..120 {
        let poses = world.resource::<CombatRoom>().mobs_for(HERO, space);
        for (i, mob) in poses.into_iter().enumerate() {
            if i < 9 {
                let stand = isle::MONSTER_PATROL_ANCHORS[i];
                assert_eq!(initial[i].pos, stand.pos);
                assert!(stand.contains(mob.pos));
            }
            let WorldPos { x_mm, y_mm, z_mm } = mob.pos;
            assert!(Map::surface_at_mm(space, x_mm, z_mm).is_walkable());
            assert_eq!(Map::sample_height_mm(space, x_mm, z_mm), y_mm);
            if tick == 0 {
                let position = if mob.id == SILENT_CRYPT {
                    isle::CRYPT_GATE
                } else {
                    mob.pos
                };
                player_mut(&mut world, HERO).ok_or("player")?.pose.pos = position;
                assert!(join_battle(&mut world, HERO, mob.id, 4).is_err());
                challenge_mob(&mut world, HERO, mob.id, 4)?;
                let room = world.resource_mut::<CombatRoom>().into_inner();
                let battle = room.battle(HERO).ok_or("battle")?;
                assert_eq!(battle.arena.space, space);
                assert!(room.mobs_for(HERO, space)[i].in_combat);
                assert_eq!(
                    room.mobs_for(CharId(2), space)[i].in_combat,
                    matches!(mob.id, 7..=13 | 17 | 18)
                );
                if mob.id != SILENT_CRYPT {
                    assert_eq!(
                        battle.units[1].kind,
                        Some(MobKind::ALL[usize::from(mob.kind)])
                    );
                    assert!(battle.arena.walkable(battle.units[0].pos));
                }
                room.commit(battle.after(CombatRetreat)?);
            }
        }
        step_free_world(&mut world, 100);
    }
    assert_eq!(
        initial,
        world.resource::<CombatRoom>().mobs_for(HERO, space)
    );
    Ok(())
}

#[test]
fn crypt_retreat_and_loss_restore_courtyard_and_do_not_gate_descent() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    add_free_player(&mut world, HERO, "Keeper".into(), ClassId::AEGISWARDEN);
    travel_dawnbreak(&mut world, HERO, false)?;
    assert_eq!(
        challenge_mob(&mut world, HERO, SILENT_CRYPT, 4),
        Err("combat_too_far")
    );
    player_mut(&mut world, HERO).ok_or("player")?.pose.pos = isle::CRYPT_GATE;
    assert_eq!(
        challenge_mob(&mut world, HERO, SILENT_CRYPT, 3),
        Err("combat_unavailable")
    );
    for retreat in [true, false] {
        challenge_mob(&mut world, HERO, SILENT_CRYPT, 4)?;
        let room = world.resource_mut::<CombatRoom>().into_inner();
        let mut b = room.battle(HERO).ok_or("missing")?.after(CombatReady)?;
        if retreat {
            b = b.after(CombatRetreat)?;
            assert_eq!(b.status(), BattleStatus::Retreat);
        } else {
            for _ in 0..20 {
                if b.status() != BattleStatus::Active {
                    break;
                }
                b = b.after(CombatEndTurn)?;
            }
            assert_eq!(b.status(), BattleStatus::Defeat);
        }
        room.commit(b);
        step_free_world(&mut world, 100);
        assert_eq!(crate::tick_peers(&world)[0].pos, isle::CRYPT_GATE);
        assert!(world.resource::<CombatRoom>().battle(HERO).is_none());
        assert!(
            world
                .query::<&crate::CombatLease>()
                .iter(&world)
                .all(|l| l.battle_id.is_none())
        );
    }
    player_mut(&mut world, HERO).ok_or("hero")?.pose.pos = isle::JETTY;
    travel_dawnbreak(&mut world, HERO, true)?;
    Ok(())
}
