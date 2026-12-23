use super::*;
use crate::world::*;
use std::hash::{DefaultHasher, Hash, Hasher};

const HERO: CharId = CharId(7);

fn replay(ids: [CharId; 3]) -> World {
    let mut world = spawn_valdoria_world();
    for id in ids {
        add_free_player(&mut world, id, format!("Hero{}", id.0), ClassId::BRIARHEX);
    }
    world.set_bot_count(16);
    for id in [HERO, CharId(2), CharId(1)] {
        set_player_destination(&mut world, id, 5250, -250);
    }
    set_player_steering(&mut world, HERO, -1, 0);
    world
}

#[test]
fn scheduled_replay_hashes_and_interest_are_independent_of_insertion_order() {
    let mut a = replay([HERO, CharId(2), CharId(1)]);
    let mut b = replay([CharId(1), CharId(2), HERO]);
    let (mut left, mut right) = (DefaultHasher::new(), DefaultHasher::new());
    let mut greeted = false;
    for tick in 1..=240 {
        for (world, hasher) in [(&mut a, &mut left), (&mut b, &mut right)] {
            if tick == 30 {
                set_player_steering(world, HERO, 0, 1);
                set_player_destination(world, HERO, -1750, -4680);
            }
            step_free_world(world, 100);
            let current = snapshot_free_world(world);
            assert_eq!(current, tick_peers(world));
            current.hash(hasher);
            let events = drain_world_events(world);
            greeted |= !events.is_empty();
            events.hash(hasher);
            world.resource::<EmoteLedger>().hash(hasher);
            world.resource::<FreeWorldClock>().tick.hash(hasher);
            assert_eq!(world.resource::<FreeWorldClock>().tick, tick);
        }
        assert_eq!(tick_peers(&a), tick_peers(&b));
        assert_eq!(left.finish(), right.finish());
    }
    assert!(greeted);
    for (actor, brain) in a
        .query::<(&ActorIdentity, Option<&bots::BotBrain>)>()
        .iter(&a)
    {
        assert_eq!(brain.is_some(), is_bot_id(actor.char_id));
    }
}

#[test]
fn accepted_actions_emit_once_and_failed_commands_are_silent() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    add_free_player(&mut world, HERO, "Dawn".into(), ClassId::RIFTWEAVER);
    trigger_emote(&mut world, HERO, EmoteKind::Bow)?;
    assert_eq!(
        trigger_emote(&mut world, HERO, EmoteKind::Wave),
        Err("emote_cooldown")
    );
    let site = HARVEST_NODES[5];
    player_mut(&mut world, HERO).ok_or("hero")?.pose.pos = site.pos;
    harvest_node(&mut world, HERO, site.id)?;
    assert_eq!(
        harvest_node(&mut world, HERO, site.id),
        Err("harvest_cooldown")
    );
    travel_dawnbreak(&mut world, HERO, false)?;
    assert!(travel_dawnbreak(&mut world, HERO, false).is_err());
    step_free_world(&mut world, 100);
    assert_eq!(
        drain_world_events(&mut world),
        [
            WorldEvent::EmoteTriggered {
                char_id: HERO,
                emote: EmoteKind::Bow as u8
            },
            WorldEvent::NodeHarvested {
                char_id: HERO,
                space: SpaceId::Exterior,
                region: site.region,
                node_id: u16::from(site.id)
            },
            WorldEvent::ZoneChanged {
                char_id: HERO,
                from: SpaceId::Exterior,
                to: SpaceId::Dawnbreak
            }
        ]
    );
    assert_eq!(drain_world_events(&mut world), []);
    step_free_world(&mut world, 100);
    assert_eq!(drain_world_events(&mut world), []);
    Ok(())
}

#[test]
fn party_shares_one_reservation_and_expiry_releases_the_connected_ally() -> Result<(), &'static str>
{
    let mut world = spawn_valdoria_world();
    let ally = CharId(2);
    let pos = world.resource::<CombatRoom>().mobs()[0].pos;
    for id in [HERO, ally] {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
        player_mut(&mut world, id).ok_or("hero")?.pose.pos = pos;
    }
    challenge_mob(&mut world, HERO, 0, 1)?;
    join_battle(&mut world, ally, 0, 1)?;
    step_free_world(&mut world, 100);
    let battle_id = world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("battle")?
        .battle_id();
    for lease in world.query::<&CombatLease>().iter(&world) {
        assert_eq!(lease.battle_id, Some(battle_id));
    }
    let space = SpaceId::Exterior;
    assert_eq!(
        drain_world_events(&mut world),
        [WorldEvent::BattleStarted { battle_id, space }]
    );
    remove_free_player(&mut world, HERO);
    step_free_world(&mut world, 30_000);
    assert_eq!(
        drain_world_events(&mut world),
        [WorldEvent::BattleEnded {
            battle_id,
            space,
            victory: false
        }]
    );
    assert!(
        world
            .query::<&CombatLease>()
            .iter(&world)
            .all(|lease| lease.battle_id.is_none())
    );
    Ok(())
}

#[test]
fn victory_frees_the_first_post_battle_step_and_publishes_once() -> Result<(), &'static str> {
    use BattleAction::{CombatCast, CombatEndTurn, CombatMove, CombatReady};
    use kernel::CellCoord;
    let mut world = spawn_valdoria_world();
    add_free_player(&mut world, HERO, "Mage".into(), ClassId::RIFTWEAVER);
    travel_dawnbreak(&mut world, HERO, false)?;
    let mut pos = HOLLOW_ECHO.pos;
    pos.x_mm -= 2000;
    player_mut(&mut world, HERO).ok_or("hero")?.pose.pos = pos;
    challenge_mob(&mut world, HERO, HOLLOW_ECHO.id, 1)?;
    step_free_world(&mut world, 100);
    let room = world.resource_mut::<CombatRoom>().into_inner();
    let battle = room.battle(HERO).ok_or("battle")?;
    let battle_id = battle.battle_id();
    let cast = CombatCast {
        spell_slot: 0,
        target: CellCoord::new(9, 6),
    };
    let won = battle
        .after(CombatReady)?
        .after(CombatMove(CellCoord::new(5, 6)))?
        .after(cast)?
        .after(CombatEndTurn)?
        .after(cast)?;
    assert!(matches!(won.status(), BattleStatus::Victory(_)));
    room.commit(won);
    let _ = drain_world_events(&mut world);
    set_player_destination(&mut world, HERO, 17_250, -10_250);
    step_free_world(&mut world, 100);
    assert!(tick_peers(&world)[0].moving);
    assert_eq!(
        drain_world_events(&mut world),
        [WorldEvent::BattleEnded {
            battle_id,
            space: SpaceId::Dawnbreak,
            victory: true
        }]
    );
    step_free_world(&mut world, 100);
    assert_eq!(drain_world_events(&mut world), []);
    Ok(())
}

#[test]
fn all_32_sites_have_independent_high_bits_and_keep_legacy_receipts() -> Result<(), &'static str> {
    let mut world = spawn_valdoria_world();
    add_free_player(&mut world, HERO, "Walker".into(), ClassId::AEGISWARDEN);
    travel_dawnbreak(&mut world, HERO, false)?;
    let _ = drain_world_events(&mut world);
    let island = crate::zone_registry::starting_zone(true).space;
    let mut mask = (1_u64 << 44) - (1 << 12);
    let mainland = HARVEST_NODES.iter().fold(0, |mask, n| mask | 1 << n.id);
    for site in DAWNBREAK_NODES {
        let ledger = world.resource::<HarvestLedger>();
        assert_eq!(ledger.ready_mask_in(HERO, 0, island), mask);
        assert_eq!(ledger.ready_mask(HERO, 0), mainland);
        player_mut(&mut world, HERO).ok_or("hero")?.pose.pos = site.pos;
        let reward = harvest_node(&mut world, HERO, site.id)?;
        assert_eq!(reward.kind, site.kind);
        assert_eq!(
            harvest_node(&mut world, HERO, site.id),
            Err("harvest_cooldown")
        );
        assert_eq!(
            drain_world_events(&mut world),
            [WorldEvent::NodeHarvested {
                char_id: HERO,
                space: island,
                region: site.region,
                node_id: u16::from(site.id)
            }]
        );
        mask &= !(1 << site.id);
    }
    let ledger = world.resource::<HarvestLedger>();
    assert_eq!(ledger.ready_mask_in(HERO, 0, island), 0);
    let renewable = (1_u64 << 44) - (1 << 15);
    assert_eq!(ledger.ready_mask_in(HERO, 1800, island), renewable);
    let mut restored = HarvestLedger::default();
    restored.restore(HERO, ledger.satchel(HERO), 7);
    assert_eq!(restored.ready_mask_in(HERO, 0, island), renewable);
    assert_eq!(restored.ready_mask(HERO, 0), mainland);
    assert_eq!(
        harvest_node(&mut world, HERO, 44),
        Err("harvest_unknown_node")
    );
    Ok(())
}

#[test]
fn a_staged_harvest_is_invisible_until_commit_and_then_equals_a_direct_one()
-> Result<(), &'static str> {
    for site in [HARVEST_NODES[5], DAWNBREAK_NODES[0], DAWNBREAK_NODES[9]] {
        let mut world = spawn_valdoria_world();
        add_free_player(&mut world, HERO, "Dawn".into(), ClassId::RIFTWEAVER);
        if site.id >= DAWNBREAK_NODES[0].id {
            travel_dawnbreak(&mut world, HERO, false)?;
        }
        player_mut(&mut world, HERO).ok_or("hero")?.pose.pos = site.pos;
        step_free_world(&mut world, 100);
        player_mut(&mut world, HERO).ok_or("hero")?.pose.pos = site.pos;
        let _ = drain_world_events(&mut world);
        let before = world.resource::<HarvestLedger>().clone();
        let staged = stage_harvest(&mut world, HERO, site.id)?;
        assert_eq!(stage_harvest(&mut world, HERO, site.id), Ok(staged));
        // The clock moves while a writer works. Cooldown starts at acceptance.
        step_free_world(&mut world, 100);
        assert_eq!(*world.resource::<HarvestLedger>(), before);
        assert_eq!(drain_world_events(&mut world), []);
        commit_harvest(&mut world, &staged);
        let mut direct = before;
        let pos = site.pos;
        let outcome = direct.try_harvest(HERO, pos, staged.space, site.id, staged.tick)?;
        assert_eq!(outcome, staged.outcome);
        assert_eq!(*world.resource::<HarvestLedger>(), direct);
        assert_eq!(drain_world_events(&mut world).len(), 1);
        assert_eq!(
            stage_harvest(&mut world, HERO, site.id),
            Err("harvest_cooldown")
        );
    }
    Ok(())
}
