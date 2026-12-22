use super::*;
use kernel::{CellCoord as Cell, MatchId};
use proto::{BattlePhase, CombatLogEvent, PublicRound, TacticalIntent};

#[test]
fn public_rounds_do_not_hold_the_command_queue_or_survive_revocation() {
    let (mut client, _) = joined();
    let key = MatchId(7);
    client.predict(2, Intent::Tactics(TacticalIntent::Watch(Some((1, key)))));
    assert_eq!(client.state().combat.subscription, Some(2));
    assert_eq!(client.state().combat.tactics.pending, None);
    client.receive(Reply::WatchUpdate(None), 0);
    assert_eq!(client.state().combat.watching, Some(1));
    let frame = PublicRound {
        battle_id: key,
        turn: 2,
        actors: vec![(0, None, Some(3), Cell::new(12, 12), 11)],
    };
    client.receive(Reply::WatchUpdate(Some(frame.clone())), 0);
    assert_eq!(client.state().combat.audience, Some(frame));
    client.receive(Reply::WatchUpdate(None), 0);
    assert_eq!(client.state().combat.watching, None);
    assert_eq!(client.state().combat.audience, None);
}

#[test]
fn four_heroes_include_a_companion_and_reconcile_a_departure() {
    let (mut client, _) = joined();
    let mut b = encounter();
    b.phase = BattlePhase::Placement;
    for (id, owner) in [(1, Some(CharId(4))), (2, Some(CharId(5))), (3, None)] {
        let mut ally = b.units[0];
        ally.owner = owner;
        ally.pos = Cell::new(2, id);
        b.units.insert(1, ally);
    }
    for (i, u) in (0..).zip(&mut b.units) {
        u.id = i;
    }
    b.timeline = vec![0, 4, 1, 5, 2, 3];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.1);
    let s = client.state();
    assert_eq!(s.heroes().count(), 4);
    for h in s.heroes() {
        let i = usize::from(s.ally_slot(h.id));
        assert_eq!(h.pos, tile(&b, b.units[i].pos));
    }
    client.receive(Reply::BattleUpdate(Some(encounter())), 0);
    assert_eq!(client.state().heroes().count(), 1);
}

#[test]
fn interleaved_monster_voices_follow_initiative_and_report_hits_and_defeats() {
    let (mut client, _) = joined();
    let mut b = encounter();
    b.timeline = vec![0, 2, 1];
    b.units[2].kind = Some(sim::MobKind::Latchback);
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.turn += 1;
    b.units[1].ap = 0;
    b.units[2].ap = 1;
    let hero = b.units[0].pos;
    b.events = vec![claw(2, hero), strike(0), claw(1, hero), strike(0)];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.frame(0.05);
    assert_eq!(client.state().combat.tactics.displayed_actor(0), 2);
    // The performer keeps the turn through its own impact and hit-stop.
    until(&mut client, |t| !t.bursts.is_empty());
    assert_eq!(client.state().combat.tactics.displayed_actor(0), 2);
    for _ in 0..6 {
        client.frame(0.10);
    }
    let hound = sim::MobKind::BellHound as u8;
    assert_eq!(
        client.state().combat.tactics.voices,
        vec![(sim::MobKind::Latchback as u8, 0), (hound, 0)]
    );
    b.units[1].hp = 0;
    b.events = vec![strike(1), CombatLogEvent::Defeated(1)];
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    for _ in 0..6 {
        client.frame(0.10);
    }
    assert!(
        client
            .state()
            .combat
            .tactics
            .voices
            .ends_with(&[(hound, 1), (hound, 2)])
    );
}
