use super::*;
mod arenas;
mod boards;
mod hover;
mod ways;
use crate::{
    FreeWorldMap as Map, SPAWN_POS, add_free_player, remove_free_player, spawn_valdoria_world,
    step_free_world, world::player_mut,
};
use BattleAction::{
    CombatCast, CombatEndTurn, CombatMove, CombatPlace, CombatReady, CombatRetreat,
};
use SpaceId::Exterior;
use kernel::SpaceId;

const HERO: CharId = CharId(1);

#[test]
fn patrols_and_deployments_stay_on_connected_exterior_ground() -> Result<(), &'static str> {
    let mut room = CombatRoom::default();
    let start = Map::world_to_cell(Exterior, SPAWN_POS.x_mm, SPAWN_POS.z_mm).ok_or("spawn")?;
    let initial = room.mobs();
    // Newcomers find a first pack in sight without standing in its way.
    let near = initial
        .iter()
        .map(|m| f64::from(m.pos.x_mm - SPAWN_POS.x_mm).hypot((m.pos.z_mm - SPAWN_POS.z_mm).into()))
        .fold(f64::INFINITY, f64::min);
    assert!((4000. ..=30_000.).contains(&near), "{near}");
    let mut last = initial.clone();
    for tick in 0..240 {
        for (i, mob) in room.mobs().into_iter().enumerate() {
            let spec = ROAMING_MOBS[i];
            let WorldPos {
                x_mm: x,
                y_mm: y,
                z_mm: z,
            } = mob.pos;
            assert_eq!(mob.id, spec.id);
            assert_eq!(Map::region_at_mm(x, z), spec.region);
            assert!(Map::surface_at_mm(Exterior, x, z).is_walkable(), "{mob:?}");
            assert_eq!(y, Map::sample_height_mm(Exterior, x, z));
            let prev = last[i].pos;
            assert!(
                Map::can_slide(Exterior, (prev.x_mm, prev.z_mm), (x, z)),
                "{mob:?}"
            );
            if tick == 0 {
                let goal = Map::world_to_cell(Exterior, x, z).ok_or("goal")?;
                assert_eq!(
                    Map::find_path(Exterior, start, goal).last(),
                    Some(&goal),
                    "{mob:?}"
                );
            }
            let layout = Layout::new(mob.pack.board_id, 0).ok_or("missing layout")?;
            let arena = Arena::instance(mob.pos, Exterior, layout);
            for slot in layout.blue {
                assert!(arena.walkable(slot));
                assert!(arena.path(slot, &[], |p| p == layout.red[0]).is_some());
            }
            last[i] = mob;
        }
        room.advance(100);
    }
    assert_eq!(room.mobs(), initial);
    Ok(())
}

#[test]
fn challenge_is_exclusive_and_disconnect_has_a_finite_grace_period() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    let other = CharId(2);
    let pos = world.resource::<CombatRoom>().mobs()[0].pos;
    for id in [HERO, other] {
        add_free_player(&mut world, id, "Hero".into(), ClassId::AEGISWARDEN);
        assert!(challenge_mob(&mut world, id, 0, 1).is_err());
        let p = player_mut(&mut world, id).ok_or("hero")?;
        p.pose.pos = pos;
        p.gait.steer(1, 0);
    }
    challenge_mob(&mut world, HERO, 0, 3)?;
    assert!(challenge_mob(&mut world, other, 0, 1).is_err());
    step_free_world(&mut world, 100);
    assert_eq!(player_mut(&mut world, HERO).ok_or("hero")?.pose.pos, pos);
    remove_free_player(&mut world, HERO);
    step_free_world(&mut world, 29_999);
    let room = world.resource::<CombatRoom>();
    assert_eq!(room.mobs()[0].pos, pos);
    assert!(room.mobs()[0].in_combat);
    let hero = add_free_player(&mut world, HERO, "Hero".into(), ClassId::AEGISWARDEN);
    assert_eq!(hero.pos, pos);
    step_free_world(&mut world, 1);
    let room = world.resource_mut::<CombatRoom>().into_inner();
    let battle = room.battle(HERO).ok_or("battle")?;
    assert_eq!(battle.units()[0].hp, 164);
    room.commit(battle.after(CombatRetreat)?);
    assert!(!room.mobs()[0].in_combat);
    challenge_mob(&mut world, HERO, 0, 3)?;
    remove_free_player(&mut world, HERO);
    step_free_world(&mut world, 30_000);
    assert!(!world.resource::<CombatRoom>().mobs()[0].in_combat);
    Ok(())
}

fn fight(class: ClassId) -> Result<ActiveBattle, &'static str> {
    let center = CombatRoom::default().mobs()[0].pos;
    let mut hero = crate::FreePlayer::predicted(
        "Mira".into(),
        kernel::dye_catalog::default_appearance(class).to_bytes(),
        [0; 4],
    )?;
    hero.pos = center;
    let mut b = ActiveBattle::new(&hero, 1, ROAMING_MOBS[0], center)?.after(CombatReady)?;
    // Isolate point-blank spell mechanics from deployment and pack scaling.
    b.units.truncate(3);
    b.timeline.clear();
    b.arena = Arena::from_mask(center, [511; 13], &b.units);
    b.units[1] = BattleUnitSnapshot::monster(1, CENTER, b.units[0].pos, MobKind::BellHound, true);
    b.units[0].pos = Cell::new(3, 4);
    b.units[0].facing = Facing::East;
    b.units[1].facing = Facing::West;
    b.units[2].pos = Cell::new(4, 5);
    b.units[2].facing = Facing::West;
    Ok(b)
}

fn cast(spell_slot: u8, target: Cell) -> BattleAction {
    CombatCast { spell_slot, target }
}

#[test]
fn every_playable_order_has_four_unique_and_castable_spells() -> Result<(), &'static str> {
    let mut keys = std::collections::BTreeSet::new();
    let mut ids = std::collections::BTreeSet::new();
    for class in ClassId::PLAYABLE {
        let b = fight(class)?;
        for (slot, spell) in (0..4).zip(class_spells(class).ok_or("kit")?) {
            assert!(keys.insert(spell.key));
            assert!(ids.insert(spell.id));
            let to = match spell.effect {
                SpellEffect::SelfShield | SpellEffect::SelfHeal => b.units[0].pos,
                SpellEffect::Teleport => Cell::new(3, 5),
                _ => CENTER,
            };
            let next = b.after(cast(slot, to))?;
            assert_eq!(next.units[0].ap, 6 - spell.ap_cost);
            assert_eq!(next.units[0].lp, 6 - spell.lp_cost);
            assert_ne!(next.events(), []);
        }
    }
    assert_eq!(keys.len(), 24);
    assert!(class_spells(ClassId(5)).is_none());
    assert!(class_spells(ClassId(7)).is_none());
    Ok(())
}

#[test]
fn movement_uses_shortest_unoccupied_path_and_last_step_facing() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    b.units[2].pos = Cell::new(7, 4);
    assert!(b.after(CombatMove(CENTER)).is_err());
    let goal = Cell::new(5, 4);
    assert_eq!(b.after(CombatMove(goal)), Err("no_points"));
    b.units[0].dodge = 35;
    b.units[0].mp = 4;
    let next = b.after(CombatMove(goal))?;
    assert_eq!(next.units[0].mp, 0);
    assert_eq!(next.events().len(), 4);
    assert_eq!(next.units[0].facing, Facing::North);
    assert_eq!(next.units[0].pos, goal);
    b.units[1].hp = 0;
    b.arena.board.pillars.push(CENTER);
    assert_eq!(b.after(CombatMove(goal))?.events.len(), 4);
    Ok(())
}

#[test]
fn invalid_casts_and_obstructed_sight_do_not_spend_resources() -> Result<(), &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    b.units[1].pos = Cell::new(6, 4);
    b.arena.board.pillars.push(CENTER);
    assert_eq!(b.after(cast(0, b.units[1].pos)), Err("combat_blocked"));
    assert_eq!(b.after(cast(0, Cell::new(2, 4))), Err("combat_need_enemy"));
    assert_eq!(
        b.after(cast(0, Cell::new(i16::MIN, 9))),
        Err("invalid_cell")
    );
    assert_eq!(b.after(cast(1, CENTER)), Err("invalid_cell"));
    assert_eq!(b.after(cast(2, b.units[1].pos)), Err("out_of_range"));
    assert_eq!(b.after(cast(255, CENTER)), Err("unknown_spell"));
    assert_eq!((b.units[0].ap, b.units[0].lp), (6, 6));
    b.units[0].lp = 0;
    assert_eq!(b.after(cast(1, Cell::new(2, 4))), Err("no_points"));
    b.units[0].ap = 1;
    assert_eq!(b.after(cast(2, b.units[0].pos)), Err("no_points"));
    Ok(())
}

#[test]
fn push_stops_at_terrain_and_adds_one_collision_hit() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    let free = b.after(cast(2, CENTER))?;
    assert_eq!((free.units[1].pos, free.units[1].hp), (Cell::new(6, 4), 50));
    b.arena.board.pillars.push(Cell::new(6, 4));
    let blocked = b.after(cast(2, CENTER))?;
    assert_eq!(
        (blocked.units[1].pos, blocked.units[1].hp),
        (Cell::new(5, 4), 42)
    );
    assert!(matches!(
        blocked.events(),
        [
            CombatLogEvent::Damaged { amount: 22, .. },
            CombatLogEvent::Pushed { unit: 1, .. },
            CombatLogEvent::Damaged { amount: 8, .. }
        ]
    ));
    Ok(())
}

#[test]
fn blink_to_backstab_and_flank_use_the_defenders_facing() -> Result<(), &'static str> {
    let b = fight(ClassId::RIFTWEAVER)?;
    assert_eq!(b.after(cast(1, CENTER)), Err("invalid_cell"));
    assert_eq!(b.after(cast(1, Cell::new(5, 4))), Err("combat_blocked"));
    let mut approach = b.clone();
    approach.units[0].pos = Cell::new(5, 5);
    let blink = approach.after(cast(1, Cell::new(5, 4)))?;
    assert_eq!((blink.units[0].mp, blink.units[0].lp), (3, 5));
    assert!(matches!(
        blink.events(),
        [CombatLogEvent::Teleported { .. }]
    ));
    let back = blink.after(cast(0, CENTER))?;
    assert_eq!(back.units[0].facing, Facing::West);
    assert!(matches!(
        back.events(),
        [CombatLogEvent::Damaged {
            amount: 34,
            backstab: true,
            ..
        }]
    ));
    let side = b.after(cast(1, Cell::new(4, 5)));
    assert_eq!(side, Err("invalid_cell"));
    let mut flank = b;
    flank.units[1].facing = Facing::South;
    assert!(matches!(
        flank.after(cast(0, CENTER))?.events(),
        [CombatLogEvent::Damaged {
            amount: 29,
            flank: true,
            ..
        }]
    ));
    Ok(())
}

#[test]
fn cross_aoe_hits_center_and_cardinals_but_not_diagonals() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    let next = b.after(cast(3, CENTER))?;
    assert_eq!((next.units[1].hp, next.units[2].hp), (38, 14));
    assert_eq!(next.units[0].facing, Facing::East);
    b.units[2].pos = Cell::new(5, 5);
    let next = b.after(cast(3, CENTER))?;
    assert_eq!((next.units[1].hp, next.units[2].hp), (38, 48));
    Ok(())
}

#[test]
fn ai_approaches_or_backs_away_and_refreshes_only_the_surviving_hero() -> Result<(), &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    b.units[1].kind = Some(MobKind::TideSentinel);
    b.units[0].hp = 130;
    let mut guarded = b.after(cast(2, b.units[0].pos))?;
    assert_eq!((guarded.units[0].shield, guarded.units[0].hp), (10, 140));
    guarded.units[0].lp = 4;
    guarded.units[0].mp = 0;
    let next = guarded.after(CombatEndTurn)?;
    assert_eq!(guarded.after(CombatEndTurn)?, next);
    let [hero, sentinel, pup] = next.units.as_slice() else {
        return Err("wrong roster");
    };
    assert_eq!((next.turn, hero.ap, hero.mp, hero.lp), (2, 6, 3, 5));
    assert_eq!((sentinel.ap, pup.ap, hero.shield), (0, 0, 0));
    assert!((2..=4).contains(&distance(sentinel.pos, hero.pos)));
    assert_eq!(distance(pup.pos, hero.pos), 1);
    assert!(hero.hp < 140);
    b.units[0].hp = 1;
    let dead = b.after(CombatEndTurn)?;
    assert_eq!(dead.status(), BattleStatus::Defeat);
    assert_eq!(dead.events.last(), Some(&CombatLogEvent::Defeated(0)));
    assert!(dead.after(CombatEndTurn).is_err());
    Ok(())
}

#[test]
fn victory_locks_the_result_and_respawns_exactly_at_25_seconds() -> Result<(), &'static str> {
    let mut b = fight(ClassId::BRIARHEX)?;
    b.units[0].hp = 100;
    let drained = b.after(cast(2, CENTER))?;
    assert_eq!(drained.units[0].hp, 116);
    b.units[1].hp = 42;
    b.units[2].hp = 42;
    let won = b.after(cast(3, CENTER))?;
    assert_eq!(
        won.status(),
        BattleStatus::Victory(BattleLoot {
            xp_gained: 45,
            kamas_gained: 25,
            region_seal: RegionId::Valdoria,
        })
    );
    assert!(won.after(cast(3, CENTER)).is_err());
    let mut room = CombatRoom::default();
    room.commit(won);
    let pos = room.mobs()[0].pos;
    room.advance(24_999);
    assert!(!room.mobs()[0].alive);
    room.advance(1);
    assert!(room.mobs()[0].alive);
    assert_eq!(room.mobs()[0].pos, pos);
    room.advance(100);
    assert_ne!(room.mobs()[0].pos, pos);
    Ok(())
}

mod encounters;
mod phase_b;
mod preview;
mod projection;

mod corridors;
mod dungeon;
mod entities;
mod sanctuary;
