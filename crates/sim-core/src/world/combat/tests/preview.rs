use super::*;

fn compare_move(b: &ActiveBattle, map: &BattlePreview, p: Cell) -> Result<(), &'static str> {
    let i = usize::from(b.active_unit);
    let u = b.units[i];
    let walked = b.after_for(u.owner.ok_or("owner")?, CombatMove(p));
    assert_eq!(map.mark(p) == TileMark::MoveReachable, walked.is_ok());
    let path = map.path(p);
    let Ok(next) = walked else {
        assert_eq!(path, []);
        return Ok(());
    };
    let mut tax = (0, 0);
    let mut steps = vec![];
    for &event in next.events() {
        match event {
            CombatLogEvent::Tackled {
                unit,
                ap_lost,
                mp_lost,
            } => {
                assert_eq!(unit, u.id);
                tax = (ap_lost, mp_lost);
            }
            CombatLogEvent::Moved { unit, to } => {
                assert_eq!(unit, u.id);
                steps.push(to);
            }
            _ => return Err("unexpected move event"),
        }
    }
    assert_eq!(steps, path);
    assert_eq!(map.tackle, tax);
    let after = next.units[i];
    assert_eq!((after.pos, after.ap), (p, u.ap - tax.0));
    assert_eq!(usize::from(u.mp - after.mp - tax.1), path.len());
    assert_eq!(after.facing, facing(map.predecessor(p).ok_or("step")?, p));
    Ok(())
}

fn compare_cast(
    b: &ActiveBattle,
    slot: u8,
    spell: ClassSpell,
    map: &BattlePreview,
    p: Cell,
) -> Result<(), &'static str> {
    let i = usize::from(b.active_unit);
    let u = b.units[i];
    let cast = b.after_for(u.owner.ok_or("owner")?, cast(slot, p));
    assert_eq!(
        map.mark(p) == TileMark::SpellValidTarget,
        cast.is_ok(),
        "{u:?} {slot} {p:?}"
    );
    let hits = preview_hit(b, spell, p);
    let Ok(next) = cast else {
        assert_eq!(hits, []);
        return Ok(());
    };
    let hero = next.units[i];
    assert_eq!(
        (hero.ap, hero.lp),
        (u.ap - spell.ap_cost, u.lp - spell.lp_cost)
    );
    assert_eq!(
        hero.pos,
        if spell.effect == SpellEffect::Teleport {
            p
        } else {
            u.pos
        }
    );
    assert_eq!(hero.hp, (u.hp + u32::from(spell.heal)).min(u.max_hp));
    assert_eq!(hero.shield, u.shield + u32::from(spell.shield));
    for (before, after) in b
        .units
        .iter()
        .zip(next.units())
        .filter(|(unit, _)| unit.team == Team::Enemy)
    {
        let Some(hit) = hits.iter().find(|h| h.unit == before.id) else {
            assert_eq!(before, after);
            continue;
        };
        let mut damage = next.events().iter().filter_map(|&e| match e {
            CombatLogEvent::Damaged { unit, amount, .. } if unit == hit.unit => Some(amount),
            _ => None,
        });
        assert_eq!(damage.next(), Some(hit.damage));
        assert_eq!(damage.next().unwrap_or_default(), hit.collision);
        let landed = next.events().iter().find_map(|&e| match e {
            CombatLogEvent::Pushed { unit, to } if unit == hit.unit => Some(to),
            _ => None,
        });
        assert_eq!(hit.landing, landed);
        assert_eq!(after.pos, landed.unwrap_or(before.pos));
        assert_eq!((after.hp, after.shield), (hit.hp_after, hit.shield_after));
        assert_eq!(
            before.hp - after.hp + (before.shield - after.shield),
            hit.damage + hit.collision
        );
    }
    Ok(())
}

#[test]
fn preview_matches_room_for_every_cell_and_order() -> Result<(), &'static str> {
    for class in ClassId::PLAYABLE {
        let mut b = fight(class)?;
        let mut ally = b.units[0];
        ally.owner = Some(CharId(42));
        ally.pos = STEPS
            .map(|step| offset(CENTER, step))
            .into_iter()
            .find(|&p| b.arena.can_step(CENTER, p) && !b.occupied().contains(&p))
            .ok_or("ally spawn")?;
        b.units.insert(1, ally);
        for (id, u) in (0..).zip(&mut b.units) {
            u.id = id;
            u.shield = 9;
            u.hp -= 15;
        }
        b.units[2].lock = 45;
        for seat in [0, 1] {
            b.active_unit = seat;
            for (ap, mp, lp) in [(6, 3, 6), (2, 1, 0), (0, 0, 0)] {
                let actor = &mut b.units[usize::from(seat)];
                (actor.ap, actor.mp, actor.lp) = (ap, mp, lp);
                let grid = |sp| {
                    BattlePreview::for_unit(b.origin(), b.walkable_mask(), b.units(), seat, sp)
                };
                let movement = grid(None);
                assert_eq!(movement.predecessor(Cell::new(-1, 4)), None);
                assert_eq!(movement.predecessor(Cell::new(0, 9)), None);
                for p in arena::cells() {
                    compare_move(&b, &movement, p)?;
                }
                for (slot, &spell) in (0..).zip(class_spells(class).ok_or("kit")?) {
                    let casts = grid(Some(spell));
                    for p in arena::cells() {
                        compare_cast(&b, slot, spell, &casts, p)?;
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn threat_refills_then_applies_ticks_tackle_and_sight() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    b.units[1].ap = 0;
    b.units[1].mp = 0;
    b.units[0].lock = 55;
    let stationary = threat_rows(&b, 1);
    assert_eq!(stationary[4][3], Threat::Immediate);
    assert_eq!(stationary[4][6], Threat::None);
    b.units[0].lock = 0;
    let mobile = threat_rows(&b, 1);
    assert_eq!(mobile[4][6], Threat::AfterMove);
    b.units[1].kind = Some(MobKind::TideSentinel);
    b.units[0].lock = 80;
    let ranged = threat_rows(&b, 1);
    assert_eq!(ranged[4][3], Threat::None);
    assert_eq!(ranged[4][2], Threat::None);
    assert_eq!(ranged[4][6], Threat::Immediate);
    b.units[1].status.poisoned = 1;
    b.units[1].hp = 1;
    assert_eq!(threat_rows(&b, 1), [[Threat::None; 13]; 13]);
    assert_eq!(b.units[1].hp, 1);
    Ok(())
}

#[test]
fn preview_obeys_mask_and_bresenham_sight_through_empty_cells() -> Result<(), &'static str> {
    let b = fight(ClassId::RIFTWEAVER)?;
    let mut mask = [0x1ff; 13];
    mask[4] &= !(1 << 4);
    let blink = class_spells(b.units[0].class.ok_or("hero")?).ok_or("kit")?[1];
    let preview = BattlePreview::new(b.origin(), mask, b.units(), Some(blink));
    assert_eq!(preview.predecessor(CENTER), None);
    assert_eq!(preview.predecessor(Cell::new(5, 4)), None);
    assert_eq!(preview.predecessor(Cell::new(3, 5)), Some(b.units[0].pos));
    Ok(())
}

#[test]
fn living_defender_blocks_cast_but_defeated_defender_does_not() -> Result<(), &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    b.units[2].pos = Cell::new(5, 4);
    let shot = cast(0, b.units[2].pos);
    assert_eq!(b.after(shot), Err("combat_blocked"));
    b.units[1].hp = 0;
    assert!(b.after(shot).is_ok());
    Ok(())
}

#[test]
fn bolt_marks_the_entire_diamond_without_enabling_empty_casts() -> Result<(), &'static str> {
    let mut b = fight(ClassId::RIFTWEAVER)?;
    let bolt = class_spells(b.units[0].class.ok_or("hero")?).ok_or("kit")?[0];
    b.units[0].pos = CENTER;
    b.units[1].pos = Cell::new(6, 4);
    b.units[2].hp = 0;
    let mut mask = [8191; 13];
    mask[2] &= !(1 << 4);
    let preview = BattlePreview::new(b.origin(), mask, &b.units, Some(bolt));
    assert_eq!(preview.mark(Cell::new(4, 0)), TileMark::SpellBlockedLoS);
    assert_eq!(preview.mark(Cell::new(7, 4)), TileMark::SpellBlockedLoS);
    assert_eq!(preview.mark(Cell::new(4, 2)), TileMark::None);
    let mut clear = 0;
    for z in 0..13 {
        for x in 0..13 {
            let p = Cell::new(x, z);
            let d = distance(p, CENTER);
            if !(1..=5).contains(&d) || p == Cell::new(4, 2) {
                assert_eq!(preview.mark(p), TileMark::None);
            } else if p == b.units[1].pos {
                assert_eq!(preview.mark(p), TileMark::SpellValidTarget);
                assert_eq!(preview.predecessor(p), Some(CENTER));
            } else {
                assert_eq!(preview.predecessor(p), None);
                if (x == 4 && z < 2)
                    || (x > 6 && z == 4)
                    || (x == 8 && z.abs_diff(4) == 1)
                    || (z == 0 && x.abs_diff(4) == 1)
                {
                    assert_eq!(preview.mark(p), TileMark::SpellBlockedLoS, "{p:?}");
                } else {
                    assert_eq!(preview.mark(p), TileMark::SpellInRange, "{p:?}");
                    clear += 1;
                }
            }
        }
    }
    assert_eq!(clear, 47);
    Ok(())
}

#[test]
fn paths_replay_the_same_detour_as_room_events() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    b.units[0].dodge = 35;
    b.units[0].mp = 4;
    b.units[2].pos = Cell::new(7, 4);
    let to = Cell::new(5, 4);
    let steps = find_battle_path(b.origin(), b.walkable_mask(), &b.units, b.units[0].pos, to);
    let preview = BattlePreview::new(b.origin(), b.walkable_mask(), &b.units, None);
    assert_eq!(steps.len(), 4);
    assert_eq!(steps, preview.path(to));
    assert_eq!(preview.path(CENTER), []);
    let after = b.after(CombatMove(to))?;
    for (p, event) in steps.into_iter().zip(after.events()) {
        assert_eq!(preview.mark(p), TileMark::MoveReachable);
        assert_eq!(*event, CombatLogEvent::Moved { unit: 0, to: p });
    }
    Ok(())
}

#[test]
fn forecast_matches_direction_guard_collision_and_cross_events() -> Result<(), &'static str> {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    let spells = class_spells(b.units[0].class.ok_or("hero")?).ok_or("kit")?;
    b.units[1].facing = Facing::East;
    b.units[2].facing = Facing::South;
    b.units[2].pos = Cell::new(5, 4);
    let cross = preview_hit(&b, spells[3], CENTER);
    assert_eq!(cross.len(), 2);
    assert!(cross[0].backstab && cross[1].flank);
    for (hit, event) in cross.iter().zip(b.after(cast(3, CENTER))?.events()) {
        assert_eq!(
            *event,
            CombatLogEvent::Damaged {
                unit: hit.unit,
                amount: hit.damage,
                backstab: hit.backstab,
                flank: hit.flank
            }
        );
    }
    b.units[2].pos = Cell::new(6, 4);
    b.units[1].shield = 5;
    b.units[1].hp = 25;
    let push = preview_hit(&b, spells[2], CENTER)[0];
    let next = b.after(cast(2, CENTER))?;
    assert_eq!(push.landing, Some(next.units[1].pos));
    assert_eq!(push.damage + push.collision, 30);
    assert!(push.collision > 0 && push.collision < 8);
    assert_eq!(next.units[1].hp, 0);
    b.units[1].hp = 1;
    assert_eq!(preview_hit(&b, spells[2], CENTER)[0].landing, None);
    Ok(())
}
