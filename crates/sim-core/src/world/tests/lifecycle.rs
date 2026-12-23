//! Projection, authority and restore boundaries around a partial world.
use super::*;

#[test]
fn invalid_roster_ids_and_missing_entities_are_never_admitted() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    let bot = CharId(BOT_ID_START);
    let p = add_free_player(&mut world, ID, "Hero".into(), ClassId(255));
    assert_eq!(p.class, ClassId::AEGISWARDEN);
    assert_eq!(
        add_roster_player(&mut world, bot, "Other".into(), p.appearance, None, false),
        Err("invalid_char_id")
    );
    assert!(human_entity(&mut world, bot).is_none());
    assert_eq!(
        trigger_emote(&mut world, bot, EmoteKind::Wave),
        Err("world_join_first")
    );
    let mut bad = p.pos;
    bad.x_mm = i32::MIN;
    bad.z_mm = i32::MAX;
    assert!(!Map::can_slide(
        Exterior,
        (p.pos.x_mm, p.pos.z_mm),
        (bad.x_mm, bad.z_mm)
    ));
    assert!(restore_position(&mut world, ID, p.space, bad, 0, 1).is_none());
    assert_eq!(player_state(&mut world, ID), Some(p.clone()));
    let entity = human_entity(&mut world, ID).ok_or("hero")?;
    world.entity_mut(entity).remove::<HeroVisual>();
    let save = set_player_appearance(
        &mut world,
        ID,
        p.appearance,
        p.equipment,
        Some("Other".into()),
    );
    assert_eq!(save, Err("world_join_first"));
    assert_eq!(
        world.get::<ActorIdentity>(entity).ok_or("left")?.name,
        p.name
    );
    assert_eq!(
        crate::dawnbreak_map::npc_name("guest_merchant"),
        "guest_merchant"
    );
    Ok(())
}

#[test]
fn incomplete_simulation_cannot_emit_success_or_allocate_a_reservation() -> Result<(), &'static str>
{
    let mut empty = World::new();
    assert_eq!(
        trigger_emote(&mut empty, ID, EmoteKind::Bow),
        Err("world_join_first")
    );
    assert_eq!(toggle_shrine_door(&mut empty, ID), Err("world_join_first"));
    assert!(matches!(
        stage_harvest(&mut empty, ID, 0),
        Err("world_join_first")
    ));
    let mut world = populated();
    let pos = world.resource::<CombatRoom>().mobs()[0].pos;
    player_mut(&mut world, ID).ok_or("hero")?.pose.pos = pos;
    let staged = stage_battle(&mut world, ID, 0, 3.into(), false)?;
    let entity = human_entity(&mut world, ID).ok_or("hero")?;
    let gait = world
        .entity_mut(entity)
        .take::<Locomotion>()
        .ok_or("gait")?;
    assert_eq!(
        commit_placement(&mut world, ID, staged.clone()),
        Err("world_join_first")
    );
    assert!(world.resource::<CombatRoom>().battle(ID).is_none());
    assert_eq!(
        world.get::<CombatLease>(entity).ok_or("lease")?.battle_id,
        None
    );
    world.entity_mut(entity).insert(gait);
    commit_placement(&mut world, ID, staged)?;
    assert_eq!(workshop_in_reach(&mut world, ID, 7), Err("combat_busy"));
    Ok(())
}

#[test]
fn regalia_belong_to_a_live_human_and_survive_a_new_look() -> Result<(), &'static str> {
    use kernel::regalia::Regalia;
    let mut world = populated();
    let worn = Regalia {
        ornament: 3,
        title: 30,
    };
    assert!(
        player_state(&mut world, ID)
            .ok_or("hero")?
            .regalia
            .is_empty()
    );
    assert!(!set_regalia(&mut world, CharId(2), worn));
    assert!(set_regalia(&mut world, ID, worn));
    let before = player_state(&mut world, ID).ok_or("hero")?;
    set_player_appearance(&mut world, ID, before.appearance, [0; 4], None)?;
    assert_eq!(snapshot_free_world(&mut world)[0].regalia, worn);
    assert!(set_regalia(&mut world, ID, Regalia::default()));
    assert_eq!(
        snapshot_free_world(&mut world)[0].regalia,
        Regalia::default()
    );
    Ok(())
}
