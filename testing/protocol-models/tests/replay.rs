//! Run real ECS commands through a fresh two-seat patrol and a managed visit.
use kernel::{
    CellCoord, CharId, ClassId, Team,
    mount::{Mount, Ride},
};
use sim_core::{
    ActiveBattle, ActorIdentity,
    BattleAction::{self, *},
    BattlePhase, BattlePreview, BattleStatus, CombatLease, CombatRoom, EncounterCheckpoint, Facing,
    HeroStats, SILENT_CRYPT, SpaceMembership, TileMark, WorldTransform, add_free_player,
    challenge_mob, commit_encounter, descend, equip_mount, join_battle, player_state,
    remove_free_player, snapshot_free_world, spawn_valdoria_world, step_free_world, toggle_mount,
    turn_ticks,
};

const A: CharId = CharId(101);
const B: CharId = CharId(102);
type Replay<T = ()> = Result<T, &'static str>;

fn ready(b: &ActiveBattle) -> Replay<ActiveBattle> {
    let b = b.after_for(A, CombatReady)?;
    assert_eq!(b.dungeon().ready, 1);
    assert_eq!(b.phase(), BattlePhase::Placement);
    assert!(b.after_for(A, CombatReady).is_err());
    let b = b.after_for(A, CombatUnready)?;
    assert_eq!(b.dungeon().ready, 0);
    let b = b.after_for(B, CombatReady)?.after_for(A, CombatReady)?;
    assert_eq!(b.phase(), BattlePhase::Active);
    Ok(b)
}

fn next(b: &ActiveBattle) -> Replay<BattleAction> {
    let actor = b.units()[usize::from(b.active_unit())];
    let spell = actor.equipped_spell(0).ok_or("missing bolt")?;
    if actor.ap < spell.ap_cost {
        return Ok(CombatEndTurn);
    }
    let enemies = b
        .units()
        .iter()
        .filter(|u| u.team == Team::Enemy && u.hp > 0);
    let shot = BattlePreview::for_view(b, Some(spell));
    if let Some(target) = enemies
        .clone()
        .find(|u| shot.mark(u.pos) == TileMark::SpellValidTarget)
    {
        return Ok(CombatCast {
            spell_slot: 0,
            target: target.pos,
        });
    }
    let moves = BattlePreview::for_view(b, None);
    let candidate = (0..169)
        .map(|p| CellCoord::new(p % 13, p / 13))
        .filter(|&p| moves.mark(p) == TileMark::MoveReachable)
        .min_by_key(|p| {
            enemies
                .clone()
                .map(|u| u.pos.x.abs_diff(p.x) + u.pos.y.abs_diff(p.y))
                .min()
        });
    Ok(candidate.map_or(CombatEndTurn, CombatMove))
}

fn win(mut b: ActiveBattle) -> Replay<ActiveBattle> {
    for _ in 0..180 {
        match b.status() {
            BattleStatus::Victory(_) => return Ok(b),
            BattleStatus::Active => b = b.after(next(&b)?)?,
            _ => return Err("unexpected loss"),
        }
    }
    Err("battle did not terminate")
}

fn stats() -> HeroStats {
    HeroStats {
        level: 25,
        damage_pct: 50,
        mastery: [100; 4],
        ..Default::default()
    }
}

#[test]
fn patrol_reconnect_turn_authority_and_release() -> Replay {
    let mut world = spawn_valdoria_world();
    world.resource_mut::<CombatRoom>().independent_seats();
    let mob = world.resource::<CombatRoom>().mobs()[1];
    for id in [A, B] {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
    }
    for (actor, mut pose) in world
        .query::<(&ActorIdentity, &mut WorldTransform)>()
        .iter_mut(&mut world)
    {
        if [A, B].contains(&actor.char_id) {
            pose.pos = mob.pos;
        }
    }
    challenge_mob(&mut world, A, mob.id, stats())?;
    let old = world
        .resource::<CombatRoom>()
        .battle(A)
        .ok_or("host")?
        .pack()
        .revision;
    join_battle(&mut world, B, mob.id, stats())?;
    let b = world.resource::<CombatRoom>().battle(A).ok_or("join")?;
    assert_ne!(b.pack().revision, old);
    assert_eq!(b.units().len(), 4);
    let slot = b
        .placement_slots()
        .into_iter()
        .find(|&p| b.units().iter().all(|u| u.pos != p))
        .ok_or("empty cell")?;
    let b = ready(&b.after_for(A, CombatPlace(slot))?)?;
    let actor = b.units()[usize::from(b.active_unit())]
        .owner
        .ok_or("hero")?;
    let other = if actor == A { B } else { A };
    assert!(b.after_for(other, CombatEndTurn).is_err());
    let b = b.after_for(actor, FaceDirection(Facing::East))?;
    world.resource_mut::<CombatRoom>().commit(b.clone());
    remove_free_player(&mut world, actor);
    step_free_world(&mut world, 1000);
    add_free_player(&mut world, actor, "Mage".into(), ClassId::RIFTWEAVER);
    let restored = world
        .resource::<CombatRoom>()
        .battle(actor)
        .ok_or("resume")?;
    assert_eq!(restored.battle_id(), b.battle_id());
    assert_eq!(restored.units(), b.units());
    let victory = win(restored.clone())?;
    assert!(victory.after_for(actor, CombatEndTurn).is_err());
    world.resource_mut::<CombatRoom>().commit(victory);
    step_free_world(&mut world, 100);
    for id in [A, B] {
        assert!(world.resource::<CombatRoom>().battle(id).is_none());
    }
    assert!(
        world
            .query::<&CombatLease>()
            .iter(&world)
            .all(|l| l.battle_id.is_none())
    );
    Ok(())
}

fn walk(b: &mut ActiveBattle, id: CharId, cell: u8) -> Replay {
    let view = b.room_view(id).ok_or("room")?;
    let point = view.point(cell);
    for step in view.path(id, point.x_mm, point.z_mm)? {
        assert!(!b.step_room(id, step)?);
    }
    Ok(())
}

fn chamber(b: &mut ActiveBattle, room: u8) -> Replay {
    let v = b.room_view(A).ok_or("landing")?;
    assert_eq!(v.flags & 7, room);
    let door = v.point(v.door.cell);
    assert_eq!(v.path(A, door.x_mm, door.z_mm), Err("door_locked"));
    walk(b, A, v.pack[0].1)?;
    b.engage_pack(A)?;
    assert!(b.engage_pack(B).is_err());
    b.checkpoint(v.run)?;
    *b = win(ready(b)?)?;
    b.explore(true);
    b.checkpoint(v.run)?;
    if room < 3 {
        walk(b, A, v.door.cell)?;
        b.checkpoint(v.run)?;
        let waiting = b.room_view(A).ok_or("next")?;
        assert_eq!(waiting.flags & 0b1011, (room + 1) | 8);
        assert_eq!(b.room_view(B).ok_or("previous")?.flags & 3, room);
        assert!(b.engage_pack(A).is_err());
        walk(b, B, v.door.cell)?;
        b.checkpoint(v.run)?;
        assert_eq!(b.room_view(B).ok_or("together")?.players.len(), 2);
    }
    Ok(())
}

#[test]
fn walk_all_three_chambers_and_reveal_per_seat() -> Replay {
    let mut world = spawn_valdoria_world();
    for id in [A, B] {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
    }
    for (actor, mut pose, mut zone) in world
        .query::<(&ActorIdentity, &mut WorldTransform, &mut SpaceMembership)>()
        .iter_mut(&mut world)
    {
        if [A, B].contains(&actor.char_id) {
            pose.pos = sim_core::dawnbreak_map::CRYPT_GATE;
            zone.space = kernel::SpaceId::Dawnbreak;
        }
    }
    descend(&mut world, A, SILENT_CRYPT, 0, None, stats())?;
    descend(&mut world, B, SILENT_CRYPT, 0, Some(A), stats())?;
    let mut b = ready(world.resource::<CombatRoom>().battle(A).ok_or("descent")?)?;
    b.start_visit();
    b.checkpoint(9)?;
    for room in 1..=3 {
        chamber(&mut b, room)?;
    }
    for id in [A, B] {
        let v = b.room_view(id).ok_or("boss")?;
        assert_eq!(v.flags & 32, 0);
        walk(&mut b, id, v.chest.ok_or("chest")?)?;
        b.reveal(id)?;
        let opened = b.clone();
        b.reveal(id)?;
        assert_eq!(b, opened);
    }
    assert_eq!(
        b.progress().ok_or("progress")?.1.ok_or("revealed")?.opened,
        3
    );
    Ok(())
}

fn terminal_patrol(expire: bool) -> Replay {
    let mut world = spawn_valdoria_world();
    world.resource_mut::<CombatRoom>().independent_seats();
    let mob = world.resource::<CombatRoom>().mobs()[1];
    for id in [A, B] {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
    }
    for (actor, mut pose) in world
        .query::<(&ActorIdentity, &mut WorldTransform)>()
        .iter_mut(&mut world)
    {
        if [A, B].contains(&actor.char_id) {
            pose.pos = mob.pos;
        }
    }
    challenge_mob(&mut world, A, mob.id, 1)?;
    join_battle(&mut world, B, mob.id, 1)?;
    let mut battle = ready(world.resource::<CombatRoom>().battle(A).ok_or("party")?)?;
    if expire {
        let offline = battle.units()[usize::from(battle.active_unit())]
            .owner
            .ok_or("owner")?;
        let survivor = if offline == A { B } else { A };
        world.resource_mut::<CombatRoom>().commit(battle);
        remove_free_player(&mut world, offline);
        step_free_world(&mut world, 19_999);
        assert_eq!(world.resource::<CombatRoom>().due(), []);
        step_free_world(&mut world, 1);
        let room = world.resource_mut::<CombatRoom>().into_inner();
        assert_eq!(room.due(), [(offline, CombatEndTurn)]);
        room.commit(
            room.battle(offline)
                .ok_or("turn")?
                .after_for(offline, CombatEndTurn)?,
        );
        step_free_world(&mut world, 10_000);
        let room = world.resource_mut::<CombatRoom>().into_inner();
        assert_eq!(room.due(), [(offline, CombatRetreat)]);
        room.commit(
            room.battle(offline)
                .ok_or("grace")?
                .after_for(offline, CombatRetreat)?,
        );
        assert!(room.battle(offline).is_none());
        battle = room
            .battle(survivor)
            .ok_or("survivor")?
            .after_for(survivor, CombatRetreat)?;
        assert_eq!(battle.status(), BattleStatus::Retreat);
    } else {
        for _ in 0..100 {
            if battle.status() != BattleStatus::Active {
                break;
            }
            battle = battle.after(CombatEndTurn)?;
        }
        assert_eq!(battle.status(), BattleStatus::Defeat);
    }
    world.resource_mut::<CombatRoom>().commit(battle);
    step_free_world(&mut world, 100);
    assert!(world.resource::<CombatRoom>().reservation(mob.id).is_none());
    assert!(
        world
            .query::<&CombatLease>()
            .iter(&world)
            .all(|l| l.battle_id.is_none())
    );
    Ok(())
}

#[test]
fn offline_pass_then_personal_expiry_and_last_retreat() -> Replay {
    terminal_patrol(true)
}

#[test]
fn defeat_by_enemy_turns_releases_both_heroes() -> Replay {
    terminal_patrol(false)
}

// The saddle steps of paperdoll_craft_economy on the live schedule.
#[test]
fn a_battle_empties_the_saddle_and_refuses_it_until_release() -> Replay {
    let mut world = spawn_valdoria_world();
    let mob = world.resource::<CombatRoom>().mobs()[1];
    add_free_player(&mut world, A, "Mage".into(), ClassId::RIFTWEAVER);
    for mut pose in world.query::<&mut WorldTransform>().iter_mut(&mut world) {
        pose.pos = mob.pos;
    }
    assert_eq!(toggle_mount(&mut world, A), Err("mount_unequipped"));
    equip_mount(&mut world, A, Some(Mount::ReefSkimmer));
    assert!(toggle_mount(&mut world, A)?.mounted);
    challenge_mob(&mut world, A, mob.id, stats())?;
    let saddle = |world: &mut _| player_state(world, A).map(|p| p.ride);
    let idle = Ride {
        mount: Some(Mount::ReefSkimmer),
        mounted: false,
    };
    assert_eq!(saddle(&mut world), Some(idle));
    assert_eq!(toggle_mount(&mut world, A), Err("combat_busy"));
    let b = world.resource::<CombatRoom>().battle(A).ok_or("battle")?;
    let b = win(b.after_for(A, CombatReady)?)?;
    world.resource_mut::<CombatRoom>().commit(b);
    step_free_world(&mut world, 100);
    assert_eq!(saddle(&mut world), Some(idle), "nobody remounts by itself");
    assert!(toggle_mount(&mut world, A)?.mounted);
    equip_mount(&mut world, A, None);
    assert_eq!(saddle(&mut world), Some(Ride::default()));
    Ok(())
}

fn at_patrol(ids: &[CharId]) -> Replay<(bevy_ecs::world::World, u8)> {
    let mut world = spawn_valdoria_world();
    world.resource_mut::<CombatRoom>().independent_seats();
    let mob = world.resource::<CombatRoom>().mobs()[1];
    for &id in ids {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
    }
    for (actor, mut pose) in world
        .query::<(&ActorIdentity, &mut WorldTransform)>()
        .iter_mut(&mut world)
    {
        if ids.contains(&actor.char_id) {
            pose.pos = mob.pos;
        }
    }
    challenge_mob(&mut world, ids[0], mob.id, stats())?;
    for &id in &ids[1..] {
        join_battle(&mut world, id, mob.id, stats())?;
    }
    Ok((world, mob.id))
}

/// The complete terrain and both deployments.
fn digest(b: &ActiveBattle) -> impl PartialEq + std::fmt::Debug + use<> {
    let s = proto::BattleSnapshot::from(b);
    (
        (s.board_id, s.rotation, s.walkable_mask),
        (s.pillar_mask, s.pit_mask),
        (s.placement_slots, s.red_slots),
    )
}

/// Reserve, disconnect, Recover: the board and its pads never change.
#[test]
fn recovery_rebuilds_the_reserved_board() -> Replay {
    let (world, _) = at_patrol(&[A, B])?;
    let b = world.resource::<CombatRoom>().battle(A).ok_or("host")?;
    assert!(b.board().0.0 > 7, "a public patrol owns a generated arena");
    let active = ready(b)?;
    for saved in [b, &active] {
        let mut fresh = spawn_valdoria_world();
        EncounterCheckpoint::capture(&world, saved).restore(&mut fresh)?;
        let room = fresh.resource::<CombatRoom>();
        for id in [A, B] {
            let restored = room.battle(id).ok_or("recover")?;
            assert_eq!(digest(restored), digest(b));
            assert_eq!(restored.battle_id(), b.battle_id());
        }
    }
    Ok(())
}

/// Victory, Release, Rematch: a new reservation draws a new board.
#[test]
fn a_rematch_after_release_changes_the_board() -> Replay {
    let (mut world, mob) = at_patrol(&[A])?;
    let b = world.resource::<CombatRoom>().battle(A).ok_or("host")?;
    let first = digest(b);
    let won = win(b.after_for(A, CombatReady)?)?;
    world.resource_mut::<CombatRoom>().commit(won);
    assert!(challenge_mob(&mut world, A, mob, stats()).is_err());
    step_free_world(&mut world, 24_900);
    step_free_world(&mut world, 100);
    challenge_mob(&mut world, A, mob, stats())?;
    let again = world.resource::<CombatRoom>().battle(A).ok_or("rematch")?;
    assert_ne!(digest(again), first);
    Ok(())
}

/// Place on the companion's tile, Ready, then a rejected second swap.
#[test]
fn a_companion_swap_is_exact_and_ends_with_consent() -> Replay {
    let (mut world, _) = at_patrol(&[A])?;
    let host = world
        .query::<&ActorIdentity>()
        .iter(&world)
        .any(|a| a.char_id == A);
    assert!(host);
    let peer = snapshot_free_world(&mut world)
        .into_iter()
        .find(|p| p.char_id == A)
        .ok_or("peer")?;
    let mut b = world
        .resource::<CombatRoom>()
        .battle(A)
        .ok_or("host")?
        .clone();
    b.companion(&peer, Some(ClassId::AEGISWARDEN))?;
    let (mine, theirs) = (b.units()[0].pos, b.units()[1].pos);
    let swapped = b.after_for(A, CombatPlace(theirs))?;
    assert_eq!(
        (swapped.units()[0].pos, swapped.units()[1].pos),
        (theirs, mine)
    );
    let ready = swapped.after_for(A, CombatReady)?;
    assert!(ready.after_for(A, CombatPlace(mine)).is_err());
    Ok(())
}

/// Two seats share a 45 second clock. It passes only the active one.
#[test]
fn the_shared_deadline_passes_only_the_active_seat() -> Replay {
    let (mut world, _) = at_patrol(&[A, B])?;
    let b = ready(world.resource::<CombatRoom>().battle(A).ok_or("host")?)?;
    let actor = b.units()[usize::from(b.active_unit())]
        .owner
        .ok_or("hero")?;
    commit_encounter(&mut world, b.clone());
    assert_eq!(turn_ticks(&world, &b), 450);
    for _ in 0..449 {
        step_free_world(&mut world, 100);
    }
    let room = world.resource::<CombatRoom>();
    assert_eq!(room.due(), []);
    // An accepted action does not refill the clock.
    let turned = b.after_for(actor, FaceDirection(Facing::North))?;
    commit_encounter(&mut world, turned.clone());
    assert_eq!(turn_ticks(&world, &turned), 1);
    step_free_world(&mut world, 100);
    let due = world.resource::<CombatRoom>().due();
    assert_eq!(due, [(actor, CombatEndTurn)]);
    let next = turned.after_for(actor, CombatEndTurn)?;
    commit_encounter(&mut world, next.clone());
    if next.status() == BattleStatus::Active {
        assert_eq!(turn_ticks(&world, &next), 450);
    }

    // A solo fight stays untimed.
    let (mut world, _) = at_patrol(&[A])?;
    let b = world
        .resource::<CombatRoom>()
        .battle(A)
        .ok_or("solo")?
        .after_for(A, CombatReady)?;
    commit_encounter(&mut world, b.clone());
    for _ in 0..1000 {
        step_free_world(&mut world, 100);
    }
    assert_eq!(turn_ticks(&world, &b), 0);
    assert_eq!(world.resource::<CombatRoom>().due(), []);
    Ok(())
}
