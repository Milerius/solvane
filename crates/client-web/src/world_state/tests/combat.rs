use super::*;
#[test]
fn battle_updates_pause_prediction_and_reconcile_saved_totals() {
    let (mut client, p) = joined();
    let steer = Intent::Steer { dir_x: 1, dir_z: 0 };
    client.predict(2, steer.clone());
    let mut battle = proto::BattleSnapshot {
        origin: p.pos,
        units: vec![],
        ..encounter()
    };
    client.receive(Reply::BattleUpdate(Some(battle.clone())), 0);
    client.predict(3, steer.clone());
    client.frame(0.1);
    assert_eq!(client.state().motion.steer, (0, 0));
    assert_eq!(client.state().hero.local.pos, position(p.pos));
    let progression = proto::ProgressionSnapshot {
        level: 2,
        xp: 5,
        kamas: 80,
        seals: [2, 0, 0],
    };
    battle.hero_turn = false;
    battle.phase = proto::BattlePhase::Finished;
    battle.outcome = Some(proto::BattleReward {
        xp_gained: 45,
        kamas_gained: 25,
        region_seal: RegionId::Valdoria,
        progression,
    });
    client.receive(Reply::BattleUpdate(Some(battle)), 0);
    snapshot(&mut client, vec![p], 4);
    assert_eq!(client.state().hero.progression, progression);
    client.predict(5, steer);
    assert_eq!(client.state().motion.steer, (1, 0));
    client.receive(Reply::BattleUpdate(None), 0);
    assert_eq!(client.state().combat.battle, None);
}

#[test]
fn hover_forecasts_clear_blocked_and_legal_tiles_without_sending_invalid_intents() {
    use kernel::CellCoord as Cell;
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[2].pos = Cell::new(6, 4);
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    let mut s = client.state_mut();
    let near = Cell::new(3, 5);
    s.hover_cell(Some(near));
    assert_eq!(s.view().forecast(), [1, 1, 0, 0]);
    s.select_spell(Some(0));
    s.hover_cell(Some(near));
    assert_eq!(s.view().forecast(), [2]);
    assert!(s.combat.tactics.intent(near).is_none());
    let shadow = Cell::new(5, 4);
    s.hover_cell(Some(shadow));
    assert_eq!(s.view().forecast(), [3]);
    assert!(s.combat.tactics.intent(shadow).is_none());
    s.hover_cell(Some(b.units[1].pos));
    assert_eq!(s.view().forecast(), [6, 0, 1, 35, 25, 0, 0, 100, 37, 0]);
    s.select_spell(Some(2));
    s.hover_cell(Some(b.units[1].pos));
    assert_eq!(s.view().forecast(), [6, 0, 1, 27, 25, 1, 8, 100, 37, 0]);
    assert_eq!(s.combat.tactics.hits[0].landing, Some(shadow));
    s.hover_cell(None);
    assert_eq!(s.view().forecast(), []);
    assert_eq!(s.combat.tactics.hits, []);
    s.select_spell(Some(1));
    s.hover_cell(Some(b.units[0].pos));
    assert_eq!(s.view().forecast(), [5, 0, 26]);
    assert_eq!(
        s.combat.tactics.intent(b.units[0].pos),
        Some(Intent::CombatCast {
            spell_slot: 1,
            gx: 3,
            gz: 4
        })
    );
}

#[test]
fn joining_is_offered_only_for_an_open_placement_seat() {
    let (mut client, _) = joined();
    let mut s = client.state_mut();
    let mut mob = sim::CombatRoom::default().mobs()[0];
    mob.in_combat = true;
    mob.joinable = true;
    s.net.authoritative = mob.pos;
    s.hero.local.pos = position(mob.pos);
    s.combat.mobs = vec![mob];
    assert_eq!(s.view().interaction(), Some(Poi::Join(0)));
    s.combat.mobs[0].joinable = false;
    assert_ne!(s.view().interaction(), Some(Poi::Join(0)));
}

#[test]
fn second_hero_places_moves_and_casts_from_their_own_rig() -> Result<(), &'static str> {
    use kernel::CellCoord as Cell;
    let (mut client, peer) = joined();
    let mut b = encounter();
    let mut host = b.units[0];
    host.owner = Some(CharId(42));
    host.class = Some(ClassId::BRIARHEX);
    host.pos = Cell::new(2, 4);
    b.units.insert(0, host);
    for (id, u) in (0..).zip(&mut b.units) {
        u.id = id;
    }
    b.turn = 0;
    b.hero_turn = false;
    b.phase = proto::BattlePhase::Placement;
    b.placement_slots = [
        host.pos,
        b.units[1].pos,
        Cell::new(3, 5),
        Cell::new(2, 5),
        Cell::new(2, 3),
        Cell::new(2, 2),
    ];
    let mut partner = peer.clone();
    partner.char_id = CharId(42);
    partner.class = ClassId::BRIARHEX;
    partner.appearance[0] = partner.class.0;
    partner.appearance[5] = 17;
    snapshot(&mut client, vec![peer, partner], 2);
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.1);
    let s = client.state();
    assert_eq!(s.heroes().count(), 2);
    assert_eq!(
        s.peers
            .partners
            .first()
            .ok_or("missing partner")?
            .appearance[5],
        17
    );
    assert_eq!(s.tile_intent(host.pos), None);
    let to = b.placement_slots[2];
    let start = s.hero.local.pos;
    assert_eq!(
        s.tile_intent(to),
        Some(Intent::CombatPlace { gx: 3, gz: 5 })
    );
    b.units[1].pos = to;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.1);
    assert!(
        client
            .state()
            .hero
            .local
            .pos
            .abs_diff_eq(start.lerp(tile(&b, to), 0.5), 1e-5)
    );
    client.frame(0.1);
    assert_eq!(client.state().hero.local.pos, tile(&b, to));
    b.turn = 1;
    b.phase = proto::BattlePhase::Active;
    b.hero_turn = true;
    b.active_unit = 1;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.state_mut().select_spell(Some(0));
    assert!(client.state().tile_intent(b.units[2].pos).is_some());
    b.events = vec![strike(2)];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    until(&mut client, |t| t.projectiles().count() > 0);
    let t = &client.state().combat.tactics;
    assert!(t.visual[1].cast_age > 0. && t.visual[0].cast_age == 0.);
    assert_eq!(
        t.projectiles().next().ok_or("missing projectile")?.from,
        tile(&b, to) + Vec3::Y * 0.95
    );
    Ok(())
}

#[test]
fn status_and_tackle_impacts_preserve_kind_and_resource_losses() {
    use proto::CombatLogEvent::{StatusTick, Tackled};
    let (mut client, _) = joined();
    let mut b = encounter();
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.events = vec![
        StatusTick {
            unit: 1,
            status: 0,
            amount: 8,
        },
        StatusTick {
            unit: 1,
            status: 1,
            amount: 7,
        },
        StatusTick {
            unit: 1,
            status: 2,
            amount: 2,
        },
        Tackled {
            unit: 1,
            ap_lost: 1,
            mp_lost: 2,
        },
    ];
    b.units[1].hp -= 15;
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    client.frame(0.1);
    let t = &client.state().combat.tactics;
    assert_eq!(t.visual[1].hp, 57);
    assert_eq!(t.bursts.len(), 4);
    for (i, (kind, amount)) in [
        (Impact::Burn, 8),
        (Impact::Poison, 7),
        (Impact::Rooted, 2),
        (Impact::Tackled, 258),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(t.bursts[i].kind == kind && t.bursts[i].amount == amount);
    }
}

#[test]
fn placement_projects_allies_below_hostiles_from_each_approach() -> Result<(), &'static str> {
    use kernel::CellCoord as Cell;
    let host = CharId(3);
    let guest = CharId(4);
    for patrol in sim::CombatRoom::default().mobs() {
        for (dx, dz) in [
            (0, 2),
            (2, 2),
            (2, 0),
            (2, -2),
            (0, -2),
            (-2, -2),
            (-2, 0),
            (-2, 2),
        ] {
            let mut world = sim::spawn_valdoria_world();
            for id in [host, guest] {
                sim::add_free_player(&mut world, id, String::new(), ClassId::AEGISWARDEN);
            }
            for mut player in world.query::<&mut WorldTransform>().iter_mut(&mut world) {
                player.pos = patrol.pos;
                player.pos.x_mm += dx * 1000;
                player.pos.z_mm += dz * 1000;
            }
            sim::challenge_mob(&mut world, host, patrol.id, 1)?;
            sim::join_battle(&mut world, guest, patrol.id, 1)?;
            let battle = world
                .resource::<sim::CombatRoom>()
                .battle(host)
                .ok_or("battle")?;
            for id in [host, guest] {
                let b = proto::BattleSnapshot::for_viewer(battle, id);
                let center = tile(&b, Cell::new(6, 6));
                let mut camera = Camera::new(center);
                camera.battle(Some(crate::camera::battle_yaw(&b)));
                camera.board(
                    (0..169_i16)
                        .map(|i| tile(&b, Cell::new(i % 13, i / 13)))
                        .collect(),
                );
                for (width, height) in [(1440., 900.), (1280., 720.), (1024., 768.)] {
                    camera.lens(width, height);
                    let living: Vec<_> = b.units.iter().map(|u| (tile(&b, u.pos), true)).collect();
                    let shot = crate::camera::Shot {
                        living: &living,
                        focus: None,
                        cast: None,
                        placement: true,
                        still: true,
                    };
                    camera.fight(shot, 0.);
                    let vp = camera.view_proj(width / height);
                    let project = |p| vp.project_point3(tile(&b, p)).y;
                    let allies = b.placement_slots.map(project).iter().sum::<f32>() / 6.;
                    let hostiles = f32::midpoint(project(b.units[2].pos), project(b.units[3].pos));
                    assert!(allies < hostiles, "{:?} {dx} {dz}", patrol.id);
                    assert!(project(b.units[usize::from(id == guest)].pos) < hostiles);
                    for x in 0..13 {
                        for z in 0..13 {
                            let p = vp.project_point3(tile(&b, Cell::new(x, z)));
                            assert!(
                                p.x > -1.
                                    && p.x < 1. - 176. / width
                                    && p.y > -1. + 220. / height
                                    && p.y < 1. - 112. / height,
                                "{} {x} {z} {p:?}",
                                patrol.id
                            );
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn camera_restores_exploration_and_never_flips_during_deployment() {
    let (mut client, _) = joined();
    let mut b = encounter();
    let mut s = client.state_mut();
    let target = s.camera.target;
    s.camera.orbit(-700., -20.);
    s.camera.zoom(-1.);
    s.camera.follow(target, 3.);
    let eye = s.camera.eye();
    b.phase = proto::BattlePhase::Placement;
    let settle = |s: &mut crate::world_state::StateMut| {
        for _ in 0..180 {
            let shot = crate::camera::Shot {
                living: &[],
                focus: None,
                cast: None,
                placement: true,
                still: false,
            };
            s.camera.fight(shot, 1. / 60.);
        }
        s.camera.eye()
    };
    s.present_battle(Some(b.clone()));
    let opening = settle(&mut s);
    b.units[0].pos.x = 5;
    s.present_battle(Some(b.clone()));
    assert!(opening.abs_diff_eq(settle(&mut s), 1e-3));
    s.camera.turn(1.);
    s.camera.zoom(4.);
    settle(&mut s);
    s.camera.reset();
    settle(&mut s);
    s.camera.recenter();
    assert!(opening.abs_diff_eq(settle(&mut s), 1e-3));
    s.present_battle(None);
    s.camera.follow(target, 3.);
    assert!(eye.abs_diff_eq(s.camera.eye(), 1e-4));
}

#[test]
fn tactical_display_and_cancel_leave_snapshot_and_pending_intents_untouched() {
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[1].lock = 45;
    b.units[0].dodge = 10;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    let mut s = client.state_mut();
    let enemy = b.units[1].pos;
    let empty = kernel::CellCoord::new(3, 5);
    s.hover_cell(Some(empty));
    assert_eq!(s.view().forecast(), [1, 3, 1, 2]);
    s.hover_cell(Some(enemy));
    assert_ne!(s.combat.tactics.threats, [[sim::Threat::None; 13]; 13]);
    s.select_spell(Some(0));
    s.hover_cell(Some(enemy));
    assert_eq!(s.combat.tactics.threats, [[sim::Threat::None; 13]; 13]);
    let hits = s.view().forecast();
    s.combat.tactics.cycle_tactical();
    assert_eq!(s.view().forecast(), hits);
    assert_eq!(s.combat.tactics.hover, Some(enemy));
    assert!(s.view().tile_intent(empty).is_none());
    assert!(s.cancel_selection());
    assert_eq!(s.combat.tactics.hits, []);
    assert!(matches!(
        s.view().tile_intent(empty),
        Some(Intent::CombatMove { .. })
    ));
    s.select_spell(Some(1));
    assert!(s.cancel_selection());
    assert!(!s.cancel_selection());
    assert_eq!(s.combat.battle.as_ref(), Some(&b));
    assert_eq!(s.combat.tactics.pending, None);
    s.select_spell(Some(3));
    assert!(matches!(
        s.view().tile_intent(empty),
        Some(Intent::CombatCast { .. })
    ));
    s.present_battle(Some(b));
    assert_eq!(s.combat.tactics.selected_spell, None);
    s.present_battle(None);
    assert_eq!(s.combat.tactics.view.tactical as u8, 1);
}

#[test]
fn summary_counts_actual_losses_and_resets_between_encounters() {
    let (mut client, _) = joined();
    let mut s = client.state_mut();
    let mut b = encounter();
    b.units[0].shield = 5;
    s.present_battle(Some(b.clone()));
    b.units[0].shield = 0;
    b.units[0].hp -= 13;
    b.units[1].hp = 0;
    s.present_battle(Some(b.clone()));
    b.units[0].hp += 9;
    s.present_battle(Some(b));
    assert_eq!(s.combat.tactics.summary, [72, 18, 1, 9, 5]);
    s.present_battle(None);
    assert_eq!(s.combat.tactics.summary, [0; 5]);
}

#[test]
fn crypt_room_changes_reset_actor_poses_and_follow_the_current_stripe() {
    use sim::MobKind::{CloisterSentinel, EchoWisp, Latchback};
    let (mut client, _) = joined();
    let mut b = encounter();
    b.mob_id = sim::SILENT_CRYPT;
    b.origin = sim::dawnbreak_map::RING_ORIGIN;
    b.units.truncate(2);
    for (room, kind) in [(1, EchoWisp), (2, CloisterSentinel), (3, Latchback)] {
        b.units[1].kind = Some(kind);
        b.units[1].hp = 50 * room;
        b.units.truncate(2);
        if room == 2 {
            let mut add = b.units[1];
            add.id = 2;
            add.kind = Some(sim::MobKind::ChalkBeetle);
            add.pos.x += 1;
            b.units.push(add);
        }
        client.state_mut().present_battle(Some(b.clone()));
        let s = client.state();
        assert_eq!(s.combat.tactics.visual[1].hp, 50 * room);
        let hazards = s
            .combat
            .battle
            .as_ref()
            .and_then(proto::BattleSnapshot::crypt_hazards);
        assert_eq!(hazards.map(|(r, _)| u32::from(r)), Some(room));
        assert_eq!(
            hazards.map(|(_, h)| h[4]),
            Some(match room {
                1 => 272,
                2 => 0,
                _ => 256,
            })
        );
    }
    b.turn = 2;
    client.state_mut().present_battle(Some(b));
    let s = client.state();
    let hazard = s
        .combat
        .battle
        .as_ref()
        .and_then(proto::BattleSnapshot::crypt_hazards);
    assert_eq!(hazard.map(|(_, h)| h[6]), Some(8191));
    assert_eq!(s.combat.tactics.summary, [250, 0, 3, 0, 0]);
    assert_eq!(s.combat.tactics.visual[2].hp, 0);
}

#[test]
fn turning_waits_for_the_room_and_forecast_uses_the_targets_facing() {
    let (mut client, _) = joined();
    let mut battle = encounter();
    client.receive(Reply::BattleUpdate(Some(battle.clone())), 0);
    client.predict(2, Intent::FaceDirection(proto::Facing::West));
    assert_eq!(client.state().combat.tactics.pending, Some(2));
    assert_eq!(client.state().combat.battle.as_ref(), Some(&battle));
    battle.units[0].facing = proto::Facing::West;
    for (facing, bonus) in [
        (proto::Facing::East, 25),
        (proto::Facing::North, 10),
        (proto::Facing::West, 0),
    ] {
        battle.units[1].facing = facing;
        client.receive(Reply::BattleUpdate(Some(battle.clone())), 0);
        let mut state = client.state_mut();
        assert_eq!(state.combat.tactics.pending, None);
        state.select_spell(Some(0));
        state.hover_cell(Some(battle.units[1].pos));
        let forecast = state.view().forecast();
        assert_eq!(forecast.get(4), Some(&bonus));
        assert_eq!(state.combat.battle.as_ref(), Some(&battle));
    }
}

#[test]
fn managed_dungeon_clear_requires_a_living_ally_and_a_finished_fight() {
    use crate::dungeon::chest_victory;
    let mut b = encounter();
    b.mob_id = 16;
    b.phase = proto::BattlePhase::Finished;
    assert!(!chest_victory(&b));
    b.units[1].hp = 0;
    b.units[2].hp = 0;
    assert!(chest_victory(&b));
    b.mob_id = 15;
    assert!(!chest_victory(&b));
    b.mob_id = 14;
    assert!(chest_victory(&b));
    b.phase = proto::BattlePhase::Placement;
    assert!(!chest_victory(&b));
    b.phase = proto::BattlePhase::Finished;
    b.units[0].hp = 0;
    assert!(!chest_victory(&b));
}
