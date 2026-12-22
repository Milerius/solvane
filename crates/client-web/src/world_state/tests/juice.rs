//! What a hover promises and how a blow feels.
use super::*;
use kernel::CellCoord as Cell;
use proto::CombatLogEvent::{CastStarted, Damaged, Defeated};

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
    // The wolf in front hides the tile, by its exact cell.
    let wolf = b.units[1].pos;
    assert_eq!(s.combat.tactics.blocker, Some(wolf));
    let cell = u32::from((wolf.y * 13 + wolf.x).unsigned_abs());
    assert_eq!(s.view().forecast(), [3, cell]);
    assert!(s.combat.tactics.intent(shadow).is_none());
    s.hover_cell(Some(Cell::new(3, 10)));
    assert_eq!(s.combat.tactics.blocker, None);
    assert_eq!(s.view().forecast(), [7]);
    s.hover_cell(Some(b.units[1].pos));
    assert_eq!(s.view().forecast(), [6, 1, 35, 25, 0, 0, 100, 37, 0, 0]);
    s.select_spell(Some(2));
    s.hover_cell(Some(b.units[1].pos));
    assert_eq!(s.view().forecast(), [6, 1, 27, 25, 1, 8, 100, 37, 0, 0]);
    assert_eq!(s.combat.tactics.hits[0].landing, Some(shadow));
    s.hover_cell(None);
    assert_eq!(s.view().forecast(), []);
    assert_eq!(s.combat.tactics.hits, []);
    s.select_spell(Some(1));
    s.hover_cell(Some(b.units[0].pos));
    // Guarded is the fifth state bit.
    assert_eq!(s.view().forecast(), [6, 0, 0, 0, 0, 0, 100, 72, 26, 16]);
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
fn a_pull_is_told_apart_from_a_push_and_states_are_carried_along() {
    let (mut client, _) = joined();
    let mut b = encounter();
    // Way spell 38 pulls by two tiles and soaks its target.
    b.units[0].level = 18;
    b.units[0].book.slots = [255; 10];
    b.units[0].book.slots[9] = 38;
    b.units[1].pos = Cell::new(5, 6);
    b.units[2].pos = Cell::new(9, 9);
    b.units[0].pos = Cell::new(3, 4);
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    let mut s = client.state_mut();
    s.select_spell(Some(9));
    s.hover_cell(Some(Cell::new(5, 6)));
    let record = s.view().forecast();
    assert_eq!(record[..2], [6, 1]);
    assert_eq!(record[4], 2 | 256);
}

fn anchors(s: &super::super::State) -> Vec<(i32, i32)> {
    let mut out = vec![];
    crate::hud::forecast_anchors(s, s.camera.view_proj(1.6), 1600, 1000, &mut out);
    out.as_chunks::<5>()
        .0
        .iter()
        .map(|a| (a[2], a[3]))
        .collect()
}

#[test]
fn every_path_tile_and_the_exact_cover_have_a_screen_point() {
    let (mut client, _) = joined();
    client.receive(Reply::BattleUpdate(Some(encounter())), 0);
    client.frame(0.05);
    let mut s = client.state_mut();
    assert_eq!(anchors(&s.view()), []);
    s.hover_cell(Some(Cell::new(2, 5)));
    assert_eq!(s.view().forecast(), [1, 2, 0, 0]);
    // The goal is zero, then each step back to the tile of the hero.
    assert_eq!(anchors(&s.view()), [(17, 0), (17, 1), (17, 2)]);
    s.select_spell(Some(0));
    s.hover_cell(Some(Cell::new(6, 4)));
    let marks = anchors(&s.view());
    assert!(marks.contains(&(18, 0)) && marks.contains(&(17, 0)));
    s.hover_cell(None);
    assert_eq!(anchors(&s.view()), []);
}

// One solar blow. Returns the landed burst, the frames before the next motion
// may start and the largest lift of the lens.
fn strike(blow: proto::CombatLogEvent, still: bool) -> (super::super::tactics::Burst, f32, usize) {
    let (mut client, _) = joined();
    let mut b = encounter();
    b.units[1].shield = 9;
    client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
    client.state_mut().ui.reduced_motion = still;
    let to = b.units[1].pos;
    b.events = vec![
        CastStarted {
            unit: 0,
            spell_id: 32,
            to,
        },
        blow,
    ];
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    let (mut fx, mut peak, mut rest) = (None, 0_f32, 0);
    for _ in 0..800 {
        client.frame(0.001);
        let s = client.state();
        fx = fx.or(s.combat.tactics.bursts.first().copied());
        peak = peak.max(s.camera.lift().abs());
        rest += usize::from(fx.is_some() && s.combat.tactics.playing());
    }
    (fx.unwrap_or_else(|| panic!("no blow landed")), peak, rest)
}

#[test]
fn only_a_heavy_blow_stops_time_for_55_ms_and_shakes_and_reduced_motion_never_shakes() {
    let hit = |amount, backstab| Damaged {
        unit: 1,
        amount,
        backstab,
        flank: false,
    };
    // Below a quarter of 72 health the fight just goes on.
    let (light, peak, rest) = strike(hit(17, false), false);
    assert!(!light.heavy && peak == 0. && rest == 0);
    assert_eq!((light.tint, light.absorbed, light.amount), (1, 9, 17));
    for blow in [hit(18, false), hit(1, true), Defeated(1)] {
        let (heavy, peak, rest) = strike(blow, false);
        assert!(heavy.heavy);
        assert!(peak > 0.05 && peak <= 0.14, "{peak}");
        assert!((53..=57).contains(&rest), "{rest}");
        let (calm, peak, _) = strike(blow, true);
        assert!(calm.heavy && peak == 0.);
    }
}
