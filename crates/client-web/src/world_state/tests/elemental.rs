//! Accepted receipts drive the visual instances and the tab mixer's chord.
use super::*;
use kernel::CellCoord as Cell;
use proto::CombatLogEvent::{CastStarted, Damaged, Pushed, StatusTick, Tackled, Teleported};

fn cast(spell_id: u8, to: Cell) -> proto::CombatLogEvent {
    CastStarted {
        unit: 0,
        spell_id,
        to,
    }
}

#[test]
fn affinity_survives_wind_up_and_landing_independently_of_reactions() {
    for (id, tint, style) in [(32, 1, 4), (44, 2, 1), (34, 3, 0), (37, 4, 0)] {
        let (mut client, _) = joined();
        let mut b = encounter();
        b.units[1].shield = 6;
        client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
        b.events = vec![cast(id, b.units[1].pos), strike(1)];
        b.units[1].shield = 0;
        b.units[1].hp -= 14;
        client.receive(Reply::BattleUpdate(Some(b)), 0);
        until(&mut client, |t| t.projectiles().count() == 1);
        assert_eq!(client.state().combat.tactics.cast_tint(), tint);
        until(&mut client, |t| !t.bursts.is_empty());
        let s = client.state();
        let fx = s.combat.tactics.bursts[0];
        assert_eq!((fx.tint, fx.element, fx.absorbed), (tint, style, 6));
        assert_eq!(
            fx.signature(),
            u16::from(tint) << 4 | 0x180 | u16::from(style) << 9
        );
        assert_eq!(fx.chord(), 0x80009 | 1 << (14 + tint));
    }
}

#[test]
fn a_second_receipt_during_flight_still_reports_the_guard_once() {
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[1].shield = 12;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.events = vec![cast(32, b.units[1].pos), strike(1)];
    b.units[1].shield = 0;
    b.units[1].hp -= 8;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    until(&mut client, |t| t.projectiles().count() == 1);
    b.events.clear();
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    client.frame(0.01);
    let s = client.state();
    let t = &s.combat.tactics;
    assert_eq!(t.bursts.len(), 1);
    assert_eq!(t.bursts[0].absorbed, 12);
    assert_eq!(s.ui.sounds.impact, 0x88009);
    assert_eq!(t.visual[1].hp, 64);
}

#[test]
fn closing_before_dispatch_drops_contacts_from_the_retired_roster() {
    let (mut client, _) = joined();
    let mut b = encounter();
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.events = vec![cast(32, b.units[1].pos), strike(1)];
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.events.clear();
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    client.receive(Reply::BattleUpdate(None), 0);
    client.frame(0.01);
    let s = client.state();
    assert!(s.combat.battle.is_none());
    assert!(s.combat.tactics.bursts.is_empty());
    assert_eq!(s.combat.tactics.voices, [] as [(u8, u8); 0]);
    assert_eq!(s.ui.sounds.impact, 0);
}

#[test]
fn a_cross_lights_only_walkable_cells_and_does_not_change_fighter_state() {
    let (mut client, _) = joined();
    let mut b = encounter();
    let to = Cell::new(4, 5);
    b.walkable_mask[5] &= !(1 << 5);
    b.pit_mask[5] |= 1 << 5;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.events = vec![cast(40, to), strike(1)];
    b.units[1].hp -= 20;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    until(&mut client, |t| !t.bursts.is_empty());
    let s = client.state();
    let t = &s.combat.tactics;
    let cells: Vec<_> = t
        .bursts
        .iter()
        .filter(|fx| fx.kind == Impact::Area)
        .collect();
    assert_eq!(cells.len(), 4);
    for (x, z) in [(4, 4), (4, 5), (3, 5), (4, 6)] {
        assert!(
            cells
                .iter()
                .any(|fx| fx.pos == tile(&b, Cell::new(x, z)) && fx.tint == 1)
        );
    }
    assert_eq!(t.visual[0].hp, b.units[0].hp);
    assert_eq!(t.visual[1].hp, b.units[1].hp);
    assert_eq!(t.bursts.iter().filter(|fx| fx.heavy).count(), 1);
    assert_eq!(s.ui.sounds.impact, 0x88201);
}

#[test]
fn displacement_uses_the_landing_axis_and_collision_damage_is_neutral() {
    for (spell_id, from, to) in [(34, 4, 6), (38, 6, 4)] {
        let (mut client, _) = joined();
        let mut b = encounter();
        let start = Cell::new(from, 4);
        let end = Cell::new(to, 4);
        b.units[1].pos = start;
        client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
        b.units[1].pos = end;
        b.events = vec![
            cast(spell_id, start),
            strike(1),
            Pushed { unit: 1, to: end },
            Damaged {
                unit: 1,
                amount: 5,
                backstab: false,
                flank: false,
            },
        ];
        client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
        until(&mut client, |t| t.bursts.len() >= 3);
        let s = client.state();
        let effects = &s.combat.tactics.bursts;
        assert!(effects[1].kind == Impact::Push);
        assert_eq!(effects[1].direction, tile(&b, end) - tile(&b, start));
        assert_eq!((effects[1].tint, effects[2].tint), (3, 0));
    }
}

#[test]
fn blink_leaves_an_echo_and_arrival_precedes_expiry() {
    let (mut client, _) = joined();
    let mut b = encounter();
    let from = b.units[0].pos;
    let to = Cell::new(4, 5);
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.events = vec![cast(45, to), Teleported { unit: 0, to }];
    b.units[0].pos = to;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    until(&mut client, |t| t.bursts.len() == 1);
    let departure = client.state().combat.tactics.bursts[0];
    assert!(departure.kind == Impact::Departure);
    assert_eq!(departure.pos, tile(&b, from));
    assert_eq!(departure.chord(), 0);
    let interval = until(&mut client, |t| t.bursts.len() == 2);
    assert!((0.25..0.27).contains(&interval));
    let arrival = client.state().combat.tactics.bursts[1];
    assert!(arrival.kind == Impact::Blink);
    assert_eq!(arrival.pos, tile(&b, to));
    assert_eq!(arrival.tint, 3);
}

#[test]
fn tick_flares_keep_their_own_ids_and_do_not_start_a_cast() {
    let (mut client, _) = joined();
    let mut b = encounter();
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    b.events = (0..3)
        .map(|status| StatusTick {
            unit: 1,
            status,
            amount: 2,
        })
        .collect();
    b.events.push(Tackled {
        unit: 0,
        ap_lost: 1,
        mp_lost: 2,
    });
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    client.frame(0.01);
    let s = client.state();
    let tags: Vec<_> = s
        .combat
        .tactics
        .bursts
        .iter()
        .map(tactics::Burst::signature)
        .collect();
    assert_eq!(tags, [10, 11, 12, 13]);
    assert!(!s.ui.sounds.cast);
}

#[test]
fn blink_has_one_cast_and_one_arrival_with_or_without_a_public_wind_up() {
    for wind_up in [false, true] {
        let (mut client, _) = joined();
        let mut b = encounter();
        let to = Cell::new(4, 5);
        client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
        b.units[0].pos = to;
        if wind_up {
            b.events.push(cast(45, to));
        }
        b.events.push(Teleported { unit: 0, to });
        client.receive(Reply::BattleUpdate(Some(b)), 0);
        let mut casts = Vec::new();
        let mut impacts = Vec::new();
        for _ in 0..50 {
            client.frame(0.016);
            let cues = std::mem::take(&mut client.state_mut().ui.sounds);
            if cues.cast {
                casts.push(client.state().combat.tactics.cast_tint());
            }
            if cues.impact != 0 {
                impacts.push(cues.impact);
            }
        }
        let tint = if wind_up { 3 } else { 0 };
        assert_eq!(casts, [tint]);
        assert_eq!(impacts, [(1 << 5) | (1 << (14 + tint))]);
    }
}
