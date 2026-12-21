//! The same preview functions also consume snapshots taken between ECS commands.
use super::*;

struct Inactive<'a>(&'a ActiveBattle);

impl BattleView for Inactive<'_> {
    fn acting_unit(&self) -> Option<u8> {
        None
    }
    fn battlefield(&self) -> (WorldPos, [u16; 13], &[BattleUnitSnapshot]) {
        self.0.battlefield()
    }
    fn obstacles(&self) -> ([u16; 13], [u16; 13]) {
        self.0.obstacles()
    }
}

#[test]
fn inactive_projection_has_no_damage_targets_or_out_of_bounds_movement() -> Result<(), &'static str>
{
    let b = fight(ClassId::AEGISWARDEN)?;
    let view = Inactive(&b);
    assert_eq!(view.device(), None);
    assert_eq!(view.archon_state(), (false, 0));
    let spell = way_spell(32).ok_or("attack")?;
    assert_eq!(preview_hit(&view, spell, CENTER), []);
    let (origin, mask, units) = view.battlefield();
    let preview = BattlePreview::for_view(&view, None);
    for p in [Cell::new(-1, 4), Cell::new(4, 13), Cell::new(13, 0)] {
        assert_eq!(preview.mark(p), TileMark::None);
        assert_eq!(preview.path(p), []);
        assert_eq!(find_battle_path(origin, mask, units, units[0].pos, p), []);
        assert_eq!(find_battle_path(origin, mask, units, p, units[0].pos), []);
    }
    Ok(())
}

#[test]
fn threat_rows_are_empty_for_absent_friendly_dead_or_scripted_units() -> Result<(), &'static str> {
    let mut b = fight(ClassId::HEARTHDRUID)?;
    let none = [[Threat::None; 13]; 13];
    assert_eq!(threat_rows(&b, 0), none);
    assert_eq!(threat_rows(&b, 255), none);
    b.units[1].kind = Some(MobKind::BellArchon);
    assert_eq!(threat_rows(&b, 1), none);
    b.units[1].kind = Some(MobKind::ThornSprout);
    assert_eq!(turns::attack(b.units[1]), Some((1..=5, 12)));
    assert_eq!(threat_rows(&b, 1)[4][3], Threat::Immediate);
    b.units[1].hp = 0;
    assert_eq!(threat_rows(&b, 1), none);
    Ok(())
}

#[test]
fn applying_weakened_scales_actual_and_projected_strike_power_consistently()
-> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    let spell = b.units[0].equipped_spell(0).ok_or("kit")?;
    let defender = b.units[1].status;
    let base = b.units[0].strike_power(spell, defender);
    b.units[0].status.apply(StateFlag::Weakened);
    assert_eq!(b.units[0].strike_power(spell, defender), base * 3 / 4);
    let forecast = preview_hit(&b, spell, CENTER);
    let cast = b.after(cast(0, CENTER))?;
    assert_eq!(
        forecast.first().ok_or("expected hit")?.hp_after,
        cast.units[1].hp
    );
    Ok(())
}

#[test]
fn malformed_roster_and_late_join_cannot_publish_new_seats() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    let player = crate::FreePlayer::predicted("Mira".into(), [0; 12], [0; 4])?;
    let previous = b.clone();
    assert_eq!(b.join(&player, 1), Err("combat_unavailable"));
    assert_eq!(b, previous);
    b.units.resize(9, b.units[1]);
    assert_eq!(b.after(CombatEndTurn), Err("combat_unavailable"));
    Ok(())
}

#[test]
fn an_ally_falling_first_fails_first_blood_even_if_an_enemy_falls_on_the_same_turn()
-> Result<(), &'static str> {
    let before = fight(ClassId::AEGISWARDEN)?;
    let mut b = before.clone();
    b.challenge = challenge::Objective::new(4);
    b.units[0].hp = 0;
    b.units[1].hp = 0;
    b.events = vec![CombatLogEvent::Defeated(0), CombatLogEvent::Defeated(1)];
    b.track_challenge(&before, CombatEndTurn, 0);
    assert_eq!(b.challenge_status(), ChallengeStatus::Failed);
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_bell_device_never_forecasts_damage_and_displacement_clears_its_lane()
-> Result<(), &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    b.mob_id = BELFRY_DUNGEON;
    b.belfry_room(3);
    b.dungeon.pillar = Some(kernel::dungeon::BELL_SOCKETS[0]);
    let pad = b.device().ok_or("pad")?;
    assert_eq!(preview_hit(&b, way_spell(32).ok_or("attack")?, pad), []);
    b.dungeon.power = 25;
    b.dungeon.warning = [1; 13];
    let before = b.clone();
    b.units[1].pos = Cell::new(7, 6);
    b.advance_belfry(&before, cast(0, pad), 0);
    assert_eq!((b.dungeon.power, b.dungeon.warning), (0, [0; 13]));
    b.dungeon.pillar = None;
    b.dungeon.phase = 3;
    b.units[1].hp = 1;
    b.units[1].status.apply(StateFlag::Poisoned);
    b.archon_ticks(1);
    assert_eq!(b.units[1].hp, 0);
    assert!(matches!(b.status(), BattleStatus::Victory(_)));
    Ok(())
}
