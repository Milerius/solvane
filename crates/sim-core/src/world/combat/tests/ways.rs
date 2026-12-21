use super::*;
use kernel::deck::Deck;
type Result = std::result::Result<(), &'static str>;

#[test]
fn directional_forecast_matches_the_structural_opcode_for_every_way() -> Result {
    for id in u8::MIN..=u8::MAX {
        if !(32..104).contains(&id) {
            assert!(spell_rule(id).is_none());
            assert!(way_spell(id).is_none());
            continue;
        }
        let s = way_spell(id).ok_or("missing spell")?;
        assert_eq!(
            s.pulls(),
            s.program().any(|(op, _)| matches!(op, EffectOp::Pull(_)))
        );
    }
    Ok(())
}

fn build(id: u8) -> std::result::Result<ActiveBattle, &'static str> {
    let class = ClassId::PLAYABLE[usize::from((id - 32) / 12)];
    let mut b = fight(class)?;
    b.units.truncate(2);
    b.units[0].level = 18;
    b.units[0].book.slots = Deck::BLANK.fill(class, 18).slots;
    if !b.units[0].book.slots.contains(&id) {
        b.units[0].book.slots[9] = id;
    }
    let i = b.units[0]
        .book
        .slots
        .iter()
        .position(|&s| s == id)
        .ok_or("slot")?;
    b.units[0].book.slots.swap(i, 9);
    b.units[1].hp = 300;
    b.units[1].max_hp = 300;
    Ok(b)
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn golems_cannot_overlay_the_lit_bell_or_its_tactical_pad() -> Result {
    let pillar = kernel::dungeon::BELL_SOCKETS[0];
    for id in [71, 79] {
        let b = build(id)?;
        for target in [pillar, kernel::dungeon::bell_pad(pillar)] {
            assert!(b.after(cast(9, target)).is_ok());
            let mut active = b.clone();
            active.dungeon.pillar = Some(pillar);
            assert_eq!(active.after(cast(9, target)), Err("invalid_cell"));
            assert_eq!(active.units, b.units);
        }
    }
    Ok(())
}

#[test]
fn all_ways_execute_from_slot_ten_and_validate_before_debit() -> Result {
    assert_eq!(std::mem::size_of::<[[u8; 21]; 72]>(), 1512);
    for id in 32..104 {
        let mut b = build(id)?;
        let rule = spell_rule(id).ok_or("rule")?;
        let spell = way_spell(id).ok_or("spell")?;
        assert!(spell.program().next().is_some());
        assert_eq!(b.units[0].equipped_spell(9), Some(spell));
        assert!(b.after(cast(10, CENTER)).is_err());
        if rule[7] == 2 {
            b.units[1].pos = Cell::new(4, 5);
        }
        if rule[7] != 2 && rule[3] >= 2 || (rule[9] == 3 && rule[8] == 2) {
            b.units[1].pos = Cell::new(5, 4);
        }
        let p = arena::cells()
            .find(|&p| b.after(cast(9, p)).is_ok())
            .ok_or("no valid target")?;
        let hits = preview_hit(&b, spell, p);
        let after = b.after(cast(9, p))?;
        assert_eq!(
            after.events.first(),
            Some(&CombatLogEvent::CastStarted {
                unit: 0,
                spell_id: id,
                to: p
            })
        );
        let hero = after.units[0];
        assert_eq!(hero.ap, 6 - rule[0], "spell {id}");
        assert_eq!(hero.book.casts[9], 1);
        assert_eq!(
            hero.book.cooldown[9],
            if rule[10] > 0 { rule[10] + 1 } else { 0 }
        );
        if rule[11] == 1 {
            assert!(after.after(cast(9, p)).is_err());
        }
        if spell.damage != 0 {
            assert_eq!(hits.len(), 1, "spell {id}");
            assert_eq!(hits[0].hp_after, after.units[1].hp, "spell {id}");
        }
        let mut short = b;
        short.units[0].ap = 0;
        assert_eq!(short.after(cast(9, p)), Err("no_points"));
    }
    Ok(())
}

#[test]
fn automated_turns_heal_critical_allies_without_spending_when_nobody_needs_aid() -> Result {
    let mut b = build(57)?;
    b.units[0].mp = 0;
    b.units[0].book.slots = Deck::BLANK.slots;
    b.units[0].book.slots[0] = 57;
    let before = b.units.clone();
    b.automatic_turn(0);
    assert_eq!(b.units, before);
    b.units[0].hp = 1;
    b.automatic_turn(0);
    assert!(b.units[0].hp > 1 && b.units[0].ap < before[0].ap);
    b.units[1].hp = 0;
    let won = b.clone();
    b.automatic_turn(0);
    assert_eq!(b, won);
    Ok(())
}

#[test]
fn solar_root_gale_and_tide_apply_independent_scaling() -> Result {
    let mut b = build(32)?;
    b.units[0].mastery = [80, 0, 60, 60];
    let u = b.units[0];
    assert_eq!(u.spell_damage(way_spell(32).ok_or("solar")?), 36);
    assert_eq!(u.spell_damage(way_spell(34).ok_or("gale")?), 28);
    assert_eq!(u.aid(way_spell(33).ok_or("root")?, 20), 26);
    assert_eq!(u.aid(way_spell(35).ok_or("neutral")?, 12), 12);
    let next = b.after(cast(9, CENTER))?;
    assert_eq!(next.units[1].book.ticks[0], 11);
    assert_eq!(next.units[0].shield, 6);
    let twice = next.after(cast(9, CENTER))?;
    assert_eq!(twice.units[0].shield, 6);
    assert!(twice.after(cast(9, CENTER)).is_err());
    let mut tide = build(57)?;
    tide.units[0].hp = 50;
    tide.units[0].mastery[1] = 100;
    let healed = tide.after(cast(9, tide.units[0].pos))?;
    assert_eq!(healed.units[0].hp, 81);
    Ok(())
}

#[test]
fn twelve_order_triggers_and_reactions_are_bounded() -> Result {
    let mut b = build(32)?.after(cast(9, CENTER))?;
    b.effect(1, 0, EffectOp::Damage(4), None, CENTER);
    assert!(b.units[0].status.has(StateFlag::Hasted));
    assert_eq!(b.units[0].book.used, 3);
    let mut b = build(45)?.after(cast(9, Cell::new(3, 3)))?;
    b.units[1].status.apply(StateFlag::Wet);
    let b = b.after(cast(6, CENTER))?;
    assert_eq!((b.units[0].shield, b.units[0].mp), (8, 4));
    let mut b = build(57)?;
    b.units[1].team = Team::Ally;
    b.units[1].hp = 100;
    b.units[1].status.apply(StateFlag::Burned);
    b.units[0].hp = 100;
    b.units.push(BattleUnitSnapshot::monster(
        2,
        Cell::new(6, 4),
        CENTER,
        MobKind::BellPup,
        true,
    ));
    let b = b.after(cast(9, CENTER))?;
    assert_eq!((b.units[0].hp, b.units[1].shield), (106, 10));
    let mut smith = build(71)?;
    smith.units[0].pos = Cell::new(5, 3);
    let mut primed = smith.after(cast(9, Cell::new(5, 4)))?;
    primed.units[0].pos = Cell::new(3, 4);
    let predicted = preview_hit(&primed, way_spell(69).ok_or("cairn toss")?, CENTER);
    let b = primed.after(cast(1, CENTER))?;
    assert_eq!(predicted[0].hp_after, b.units[1].hp);
    assert!(b.units[1].status.has(StateFlag::Burned));
    assert_eq!(b.units[0].shield, 10);
    assert!(b.units[0].field().is_none());
    let mut b = build(90)?.after(cast(0, CENTER))?;
    b.units[1].status.apply(StateFlag::Burned);
    let b = b.after(cast(9, CENTER))?;
    assert_eq!((b.units[0].shield, b.units[0].lp), (5, 6));
    assert_eq!(b.units[1].status.flags, 0);
    let mut b = build(93)?;
    b.units[1].facing = Facing::East;
    let b = b.after(cast(9, CENTER))?;
    assert_eq!((b.units[0].shield, b.units[0].mp), (12, 4));
    Ok(())
}

#[test]
fn gear_and_cairn_effects_follow_live_neighbors_and_apply_healing_riders_once() -> Result {
    let mut battle = build(32)?;
    battle.units[0].pos = Cell::new(4, 4);
    battle.units[0].book.gear = 15;
    battle.units[0].hp = battle.units[0].max_hp / 2;
    battle.units[1].pos = Cell::new(5, 4);
    let mut ally = battle.units[0];
    ally.pos = Cell::new(4, 5);
    ally.id = 2;
    ally.actor_id = 1;
    ally.owner = None;
    battle.units.push(ally);
    let b = &mut battle;
    b.start_turn(0);
    assert_eq!(b.units[0].shield, 8 + 4 + 6);
    assert!(b.units[0].status.has(StateFlag::Guarded));
    b.units[1].hp = 0;
    b.units[0].shield = 0;
    b.start_turn(0);
    assert_eq!(b.units[0].shield, 8 + 6 + 6);
    b.units[0].book.cairn = [4 + 13 * 5, 2];
    b.field_entry(2);
    assert_eq!(b.units[2].shield, 18);
    assert!(b.units[0].field().is_none());
    b.units[0].book.gear = 32;
    b.on_heal(0, 2);
    b.on_heal(0, 2);
    assert_eq!(b.units[2].shield, 23);
    b.units[2].hp = 0;
    b.units[0].book.cairn = [4 + 13 * 5, 2];
    b.field_entry(2);
    assert!(b.units[0].field().is_some());
    assert_eq!(b.units[2].shield, 23);
    Ok(())
}

#[test]
fn pinned_cost_and_effect_amount_drive_resolution_while_the_compiled_kit_is_stable() -> Result {
    let mut rows = (32..104)
        .filter_map(spell_rule)
        .copied()
        .collect::<Vec<_>>();
    let mut original = build(32)?;
    original.rules = BattleRules::compile(1, [1; 32], &rows)?;
    let mut tuned = original.clone();
    rows[0][0] = 3;
    rows[0][14] = 35;
    tuned.rules = BattleRules::compile(2, [2; 32], &rows)?;
    assert_eq!(original.content_version(), 1);
    assert_eq!(tuned.content_version(), 2);
    assert!(tuned.rules.valid());
    let p = original.units[1].pos;
    let a = original.after(cast(9, p))?;
    let b = tuned.after(cast(9, p))?;
    assert_eq!(a.units[0].ap, 4);
    assert_eq!(b.units[0].ap, 3);
    assert!(a.units[1].hp > b.units[1].hp);
    assert_eq!(original.after(cast(9, p))?, a);
    assert_eq!(way_spell(32).ok_or("spell")?.damage, 20);
    assert_eq!(b.content_version(), 2);
    assert!(BattleRules::compile(0, [0; 32], &rows).is_err());
    assert!(BattleRules::compile(2, [0; 32], &rows[..71]).is_err());
    Ok(())
}

#[test]
fn every_health_effect_tunes_in_place_without_changing_neighboring_instructions() -> Result {
    let mut rows = (32..104)
        .filter_map(spell_rule)
        .copied()
        .collect::<Vec<_>>();
    for row in &mut rows {
        for op in row[13..].as_chunks_mut::<2>().0 {
            if matches!(op[0], 1..=3) {
                op[1] = 77;
            }
        }
    }
    let rules = BattleRules::compile(8, [8; 32], &rows)?;
    let mut found = [false; 3];
    for (id, row) in (32..104).zip(&rows) {
        let base = way_spell(id).ok_or("missing spell")?;
        let tuned = rules.tune(base);
        let mut expected = base;
        for &[op, n] in row[13..].as_chunks::<2>().0 {
            let field = match op {
                1 => &mut expected.damage,
                2 => &mut expected.heal,
                3 => &mut expected.shield,
                _ => continue,
            };
            *field = n.into();
            found[usize::from(op - 1)] = true;
        }
        assert_eq!(tuned, expected);
    }
    assert_eq!(found, [true; 3]);
    Ok(())
}
