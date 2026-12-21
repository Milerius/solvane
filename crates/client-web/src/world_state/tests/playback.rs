use super::*;
#[test]
fn selection_uses_order_cost_and_does_not_spend_points_on_rejection() {
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[0].lp = 1;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.state_mut().select_spell(Some(3));
    assert_eq!(client.state().combat.tactics.selected_spell, None);
    client.state_mut().select_spell(Some(0));
    let target = b.units[1].pos;
    let t = &client.state().combat.tactics;
    assert_eq!(
        t.intent(target),
        Some(Intent::CombatCast {
            spell_slot: 0,
            gx: 4,
            gz: 4
        })
    );
    assert_eq!(t.intent(b.units[0].pos), None);
    client.predict(
        4,
        Intent::CombatCast {
            spell_slot: 0,
            gx: 4,
            gz: 4,
        },
    );
    client.receive(
        Reply::Rejected {
            seq: 4,
            reason: "accounts_unavailable".into(),
        },
        0,
    );
    assert!(client.state().combat.tactics.pending.is_none());
    assert_eq!(client.state().combat.tactics.selected_spell, Some(0));
    assert_eq!(client.state().combat.battle.as_ref(), Some(&b));
    client.state_mut().select_spell(Some(0));
    let t = &client.state().combat.tactics;
    assert_eq!(t.intent(target), None);
    assert_eq!(
        t.intent(kernel::CellCoord::new(2, 4)),
        Some(Intent::CombatMove { gx: 2, gz: 4 })
    );
}

#[test]
fn event_positions_follow_push_order_and_public_frames_never_replay_effects() {
    use proto::CombatLogEvent::{Damaged, Pushed};
    let (mut client, peer) = joined();
    let mut b = encounter();
    let from = tile(&b, b.units[1].pos);
    let to = kernel::CellCoord::new(6, 4);
    let dest = tile(&b, to);
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.units[1].pos = to;
    b.events = vec![
        Damaged {
            unit: 1,
            amount: 35,
            backstab: true,
            flank: false,
        },
        Pushed { unit: 1, to },
        Damaged {
            unit: 1,
            amount: 8,
            backstab: false,
            flank: false,
        },
    ];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.06);
    let s = client.state();
    assert_eq!(s.hero.local.pos, tile(&b, b.units[0].pos));
    assert_eq!(
        s.hero.local.yaw.to_bits(),
        std::f32::consts::FRAC_PI_2.to_bits()
    );
    assert!(s.combat.tactics.bursts.is_empty());
    assert!(s.combat.tactics.visual[0].lunge() > 0.);
    assert_eq!(s.combat.tactics.projectiles().count(), 1);
    client.frame(0.1);
    client.frame(0.1);
    let s = client.state();
    assert!(s.combat.tactics.flash(1) > 0. && s.combat.tactics.visual[0].lunge() > 0.);
    assert_eq!(s.combat.tactics.bursts.len(), 1);
    let sliding = s.combat.tactics.visual[1].pos;
    assert!(sliding.x > from.x && sliding.x < dest.x);
    client.frame(0.1);
    client.frame(0.1);
    let fx = &client.state().combat.tactics.bursts;
    assert_eq!(fx.len(), 3);
    assert!(fx[0].kind == Impact::Backstab && fx[0].pos == from && fx[0].amount == 35);
    assert!(fx[1].kind == Impact::Push && fx[1].pos == dest);
    assert!(fx[2].kind == Impact::Hit && fx[2].pos == dest);
    assert_eq!(client.state().combat.tactics.visual[1].pos, dest);
    for _ in 0..18 {
        snapshot(&mut client, vec![peer.clone()], 3);
        client.frame(0.1);
    }
    assert!(client.state().combat.tactics.bursts.is_empty());
    let center = tile(&b, kernel::CellCoord::new(6, 6));
    assert!(client.state().camera.target.abs_diff_eq(center, 1e-5));
    client.receive(Reply::BattleUpdate(None), 0);
    client.frame(0.1);
    assert_eq!(client.state().hero.local.pos, position(peer.pos));
}

#[test]
fn reconnect_and_victory_preserve_receipt_without_replaying_damage() {
    let (mut client, peer) = joined();
    let mut b = encounter();
    b.events.push(proto::CombatLogEvent::Healed {
        unit: 0,
        amount: 12,
    });
    client.disconnect();
    client.receive(
        Reply::Welcome {
            total_online: 1,
            version: proto::WORLD_PROTOCOL_VERSION,
            char_id: peer.char_id,
            equipment: peer.equipment,
            region: peer.region,
            tick: 1,
            players: vec![peer],
            emotes: vec![],
            satchel: [0; 3],
            harvest_ready_mask: 0,
            mobs: vec![],
            skiff: (&sim::SkiffState::default()).into(),
            progression: proto::ProgressionSnapshot::default(),
            battle: Some(b.clone()),
        },
        0,
    );
    assert!(client.state().combat.tactics.bursts.is_empty());
    b.events.clear();
    b.hero_turn = false;
    b.phase = proto::BattlePhase::Finished;
    let progression = proto::ProgressionSnapshot {
        level: 2,
        xp: 5,
        kamas: 75,
        seals: [3, 0, 0],
    };
    b.outcome = Some(proto::BattleReward {
        xp_gained: 45,
        kamas_gained: 25,
        region_seal: RegionId::Valdoria,
        progression,
    });
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    assert!(client.state().combat.tactics.level_up && client.state().combat.tactics.fanfare);
    client.dismiss_result();
    assert!(client.state().combat.battle.is_none());
    assert_eq!(client.state().hero.progression, progression);
}

#[test]
fn hero_runs_cardinal_segments_and_quick_cast_starts_from_authoritative_tile() {
    use kernel::CellCoord as Cell;
    let (mut client, _) = joined();
    let mut b = encounter();
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    let start = tile(&b, b.units[0].pos);
    let middle = tile(&b, Cell::new(3, 5));
    let to = Cell::new(4, 5);
    let end = tile(&b, to);
    b.units[0].pos = to;
    b.events = vec![proto::CombatLogEvent::Moved { unit: 0, to }];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.08);
    let hero = &client.state().hero.local;
    assert!(hero.pos.abs_diff_eq(start.lerp(middle, 0.5), 1e-5));
    assert!(hero.stride > 0.9 && hero.phase > 0.9 && hero.yaw < 0.3);
    client.frame(0.08);
    assert_eq!(client.state().hero.local.pos, middle);
    client.frame(0.04);
    assert!(client.state().hero.local.pos.x > middle.x);
    client.state_mut().select_spell(Some(0));
    assert!(
        client
            .state()
            .combat
            .tactics
            .intent(b.units[1].pos)
            .is_some()
    );
    b.units[1].hp -= 20;
    b.events = vec![strike(1)];
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    client.frame(0.05);
    assert_eq!(client.state().hero.local.pos, end);
    assert!(
        client
            .state()
            .combat
            .tactics
            .projectiles()
            .any(|shot| shot.from == end + Vec3::Y * 0.95)
    );
}

#[test]
fn enemy_moves_and_stationary_attacks_play_in_slot_order() {
    use kernel::CellCoord as Cell;
    use proto::CombatLogEvent::Moved;
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[0].pos = Cell::new(3, 5);
    b.units[1].pos = Cell::new(4, 4);
    b.units[2].pos = Cell::new(5, 5);
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    let second = tile(&b, b.units[2].pos);
    b.units[1].pos = Cell::new(3, 4);
    b.units[2].pos = Cell::new(4, 5);
    b.units[0].hp -= 40;
    b.units[1].ap = 0;
    b.units[2].ap = 0;
    b.events = vec![
        Moved {
            unit: 1,
            to: b.units[1].pos,
        },
        strike(0),
        Moved {
            unit: 2,
            to: b.units[2].pos,
        },
        strike(0),
    ];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.08);
    let poses = client.state().combat.tactics.visual;
    assert!(poses[1].hop > 0.1);
    assert_eq!(poses[2].pos, second);
    for id in [1, 2] {
        client.frame(0.10);
        let t = &client.state().combat.tactics;
        assert!(
            t.projectiles()
                .any(|p| p.class.is_none() && p.from == tile(&b, b.units[id].pos) + Vec3::Y * 0.95)
        );
        client.frame(0.1);
        client.frame(0.1);
        client.frame(0.08);
        let t = &client.state().combat.tactics;
        assert_eq!(t.bursts.len(), id);
        if id == 1 {
            assert!(t.visual[2].hop > 0.1);
            assert_eq!(t.visual[0].hp, 52);
        }
    }
    assert_eq!(client.state().combat.tactics.visual[0].hp, 32);
    b.events = vec![strike(0), strike(0)];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    for id in [1, 2] {
        assert!(
            client
                .state()
                .combat
                .tactics
                .projectiles()
                .any(|p| p.from == tile(&b, b.units[id].pos) + Vec3::Y * 0.95)
        );
        for _ in 0..3 {
            client.frame(0.08);
        }
    }
}

#[test]
fn simultaneous_cross_kills_hold_models_until_impact_and_delay_result() {
    use proto::CombatLogEvent::Defeated;
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[1].hp = 20;
    b.units[2].hp = 20;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.units[1].hp = 0;
    b.units[2].hp = 0;
    b.events = vec![strike(1), Defeated(1), strike(2), Defeated(2)];
    b.hero_turn = false;
    b.phase = proto::BattlePhase::Finished;
    b.outcome = Some(proto::BattleReward {
        xp_gained: 45,
        kamas_gained: 25,
        region_seal: RegionId::Valdoria,
        progression: proto::ProgressionSnapshot::default(),
    });
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    client.frame(0.1);
    client.frame(0.1);
    let t = &client.state().combat.tactics;
    assert_eq!(t.projectiles().count(), 2);
    assert_eq!(t.visual[1].hp, 20);
    assert!(t.bursts.is_empty() && t.result_pending() && !t.fanfare);
    client.frame(0.03);
    let t = &client.state().combat.tactics;
    assert_eq!(t.projectiles().count(), 0);
    assert!(t.flash(1) > 0.9 && t.flash(2) > 0.9);
    assert_eq!(t.visual[1].hp, 0);
    assert_eq!(t.visual[2].hp, 0);
    for _ in 0..4 {
        client.frame(0.1);
    }
    assert!(client.state().combat.tactics.result_pending());
    client.frame(0.05);
    assert!(
        !client.state().combat.tactics.result_pending() && client.state().combat.tactics.fanfare
    );
}

#[test]
fn blink_disappears_before_arrival_and_self_support_shares_one_cast() {
    use proto::CombatLogEvent::{Healed, Shielded, Teleported};
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[0].hp = 50;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    let to = kernel::CellCoord::new(3, 6);
    b.units[0].pos = to;
    b.events = vec![Teleported { unit: 0, to }];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.1);
    assert!(client.state().combat.tactics.bursts[0].kind == Impact::Departure);
    assert!(client.state().combat.tactics.visual[0].shrink >= 1.);
    client.frame(0.1);
    client.frame(0.07);
    assert_eq!(client.state().hero.local.pos, tile(&b, to));
    assert!(client.state().combat.tactics.bursts[1].kind == Impact::Blink);
    b.events = vec![
        Healed {
            unit: 0,
            amount: 22,
        },
        Shielded {
            unit: 0,
            amount: 10,
        },
    ];
    b.units[0].hp = 72;
    b.units[0].shield = 10;
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    client.frame(0.1);
    assert_eq!(client.state().combat.tactics.projectiles().count(), 1);
    assert_eq!(client.state().combat.tactics.visual[0].hp, 50);
    client.frame(0.1);
    client.frame(0.03);
    let t = &client.state().combat.tactics;
    assert_eq!((t.visual[0].hp, t.visual[0].shield), (72, 10));
    assert!(t.bursts[2].kind == Impact::Heal && t.bursts[3].kind == Impact::Shield);
}

#[test]
fn rapid_cast_receipts_land_previous_hit_once_and_keep_the_new_projectile() {
    let (mut client, _) = joined();
    let mut b = encounter();
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.events = vec![strike(1)];
    for _ in 0..2 {
        b.units[1].hp -= 20;
        client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
        client.frame(0.06);
    }
    let t = &client.state().combat.tactics;
    assert_eq!(t.visual[1].hp, 52);
    assert_eq!(t.bursts.len(), 1);
    assert_eq!(t.projectiles().count(), 1);
    client.frame(0.1);
    client.frame(0.1);
    let t = &client.state().combat.tactics;
    assert_eq!(t.visual[1].hp, 32);
    assert_eq!(t.bursts.len(), 2);
    assert_eq!(t.projectiles().count(), 0);
}

#[test]
fn resolved_impacts_use_per_recipient_flags_before_consumption_and_expire() {
    use sim::StateFlag::{Burned, Wet};
    for (class, spell_slot, flags, expected) in [
        (ClassId::RIFTWEAVER, 0, 0, 1),
        (ClassId::RIFTWEAVER, 3, Wet as u8, 3),
        (ClassId::GALEBLADE, 3, Wet as u8 | Burned as u8, 7),
        (ClassId::HEARTHDRUID, 0, Burned as u8, 5),
        (ClassId::GOLEMSMITH, 0, 0, 4),
    ] {
        let (mut client, _) = joined();
        let mut b = encounter();
        b.units[0].class = Some(class);
        b.units[1].status.flags = flags;
        client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
        client.predict(
            2,
            Intent::CombatCast {
                spell_slot,
                gx: 4,
                gz: 4,
            },
        );
        assert!(client.state().combat.tactics.bursts.is_empty());
        b.units[1].status.flags = 0;
        b.events = vec![strike(1)];
        if class == ClassId::RIFTWEAVER && spell_slot == 3 {
            b.events.push(strike(2));
        }
        client.receive(Reply::BattleUpdate(Some(b)), 0);
        for _ in 0..3 {
            client.frame(0.1);
        }
        let effects = &client.state().combat.tactics.bursts;
        assert_eq!(effects[0].element, expected);
        if expected == 3 {
            assert_eq!(effects[1].element, 2);
        }
        for _ in 0..12 {
            client.frame(0.1);
        }
        assert!(client.state().combat.tactics.bursts.is_empty());
    }
}
