use super::*;

#[test]
fn recoil_and_fall_survive_the_next_snapshot_and_clear_all_draw_paths() {
    use proto::CombatLogEvent::{Defeated, Moved};
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[1].hp = 20;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.units[1].hp = 0;
    b.events = vec![strike(1), Defeated(1)];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    until(&mut client, |t| t.bursts.len() == 2);
    client.frame(0.1);
    let life = |client: &ClientWorld, id| {
        let s = client.state();
        s.combat.tactics.life(s.combat.battle.as_ref().unwrap(), id)
    };
    let before = life(&client, 1);
    assert!(before.recoil.length() > 0.05 && before.fall > 0. && !before.gone);
    // A quick follow-up rebuilds every pose from its defaults.
    let to = kernel::CellCoord::new(3, 5);
    b.units[0].pos = to;
    b.events = vec![Moved { unit: 0, to }];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    let after = life(&client, 1);
    assert_eq!(
        (after.recoil, after.fall.to_bits(), after.gone),
        (before.recoil, before.fall.to_bits(), false)
    );
    client.frame(0.1);
    assert!(life(&client, 1).fall > before.fall);
    for _ in 0..6 {
        client.frame(0.1);
    }
    assert!(life(&client, 1).gone);
    // Low health is a posture, not a timer, and the actor stands out.
    b.units[0].hp = b.units[0].max_hp * 3 / 10 - 1;
    b.events.clear();
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.01);
    let hero = life(&client, 0);
    assert!(hero.wounded >= 1. && hero.acting >= 1. && !hero.gone);
    b.units[0].hp = b.units[0].max_hp.div_ceil(10) * 3;
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    assert!(life(&client, 0).wounded <= 0.);
}

#[test]
fn every_monster_breathes_crouches_and_falls_without_leaving_its_tile() {
    use bevy_math::Vec3;
    let rest = Life::default();
    let hurt = Life {
        wounded: 1.,
        ..rest
    };
    let down = Life { fall: 1., ..rest };
    for kind in sim::MobKind::ALL {
        let head = |life: Life, t| life.body(kind, t, 1).transform_point3(Vec3::Y);
        let motion = (1..40_u8)
            .map(|i| head(rest, f32::from(i) * 0.1).distance(head(rest, 0.)))
            .fold(0., f32::max);
        assert!(motion > 0.005, "{kind:?} {motion}");
        // Reduced motion passes a frozen clock and keeps the wounded crouch.
        // A wisp still hovers at the middle of its float.
        assert!((1.0..1.06).contains(&head(rest, 0.).y) && head(rest, 0.).x.abs() < 1e-6);
        assert!(head(hurt, 0.).y < head(rest, 0.).y - 0.05);
        assert!(head(down, 0.).distance(Vec3::Y) > 0.4, "{kind:?}");
        for life in [rest, hurt, down] {
            let m = life.body(kind, 2.7, 3);
            assert!(m.is_finite() && m.w_axis.truncate().length() < 1.);
        }
    }
}

#[test]
fn the_shared_clock_counts_from_the_receipt_through_enemy_playback() {
    let (mut client, _) = joined();
    let mut b = encounter();
    b.turn_ticks = 450;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 10_000);
    let left = |client: &ClientWorld, now| {
        let s = client.state();
        let b = s.combat.battle.as_ref().unwrap();
        s.combat.tactics.turn_left(b, now)
    };
    assert_eq!(left(&client, 10_000), 450);
    assert_eq!(left(&client, 13_000), 420);
    // Late frames keep the ring visible. Only the room ends a turn.
    assert_eq!(left(&client, 90_000), 1);
    b.turn_ticks = 0;
    client.receive(Reply::BattleUpdate(Some(b)), 90_000);
    assert_eq!(left(&client, 90_000), 0);
}
