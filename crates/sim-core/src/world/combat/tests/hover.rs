//! The hover against the room: every spell, every tile, every fighter.
use super::*;
use std::collections::BTreeMap;
type Result = std::result::Result<(), &'static str>;

// A small fixed generator, so a failure repeats.
fn roll(seed: &mut u32, sides: u32) -> u32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) % sides
}

fn melee(class: ClassId, seed: &mut u32) -> std::result::Result<ActiveBattle, &'static str> {
    use Facing::{East, North, South, West};
    let mut b = fight(class)?;
    let (hero, foe) = (b.units[0], b.units[1]);
    b.units = [hero, hero, foe, foe, foe].to_vec();
    let kinds = [
        MobKind::HollowEcho,
        MobKind::Briarback,
        MobKind::ThornWisp,
        MobKind::BellHound,
        MobKind::BellArchon,
    ];
    let mut taken = vec![];
    for (id, u) in (0..).zip(&mut b.units) {
        u.id = id;
        u.actor_id = id;
        if id == 1 {
            u.owner = None;
        }
        // Crowd the middle, so blows, shoves and passives meet each other.
        let free: Vec<_> = arena::cells()
            .filter(|&p| distance(p, CENTER) <= 3 && b.arena.walkable(p) && !taken.contains(&p))
            .collect();
        u.pos = free[usize::try_from(roll(seed, 1000)).unwrap_or(0) % free.len()];
        taken.push(u.pos);
        u.max_hp = 90;
        u.hp = 1 + roll(seed, 90);
        u.shield = roll(seed, 3) * 9;
        u.facing = [East, North, South, West][usize::try_from(roll(seed, 4)).unwrap_or(0)];
        u.level = 18;
        for bit in 0..8 {
            if roll(seed, 3) == 0 {
                u.status.flags |= 1 << bit;
            }
        }
        if u.kind.is_some() {
            u.kind = Some(kinds[usize::try_from(roll(seed, 5)).unwrap_or(0)]);
        } else {
            (u.ap, u.mp, u.lp) = (6, 3, 6);
            u.mastery = [40, 25, 60, 15];
            u.book.gear = 63;
        }
    }
    if roll(seed, 2) == 0 {
        let p = b.units[4].pos;
        b.units[4].hp = 0;
        b.units[0].book.cairn = [u8::try_from(p.y * 13 + p.x).unwrap_or(0), 2];
    }
    Ok(b)
}

type Shown = (u32, u32, Cell, u8, u8);

fn shown(b: &ActiveBattle) -> BTreeMap<u8, Shown> {
    let row = |u: &BattleUnitSnapshot| (u.id, (u.hp, u.shield, u.pos, u.status.flags, u.mp));
    b.units.iter().map(row).collect()
}

fn compare(b: &ActiveBattle, slot: u8, spell: ClassSpell, p: Cell) -> bool {
    let hits = preview_hit(b, spell, p);
    let Ok(room) = b.after(cast(slot, p)) else {
        assert_eq!(hits, [], "{} {p:?}", spell.id);
        return false;
    };
    // Pay first, exactly as the room does. The hover never shows a cost.
    let mut paid = b.clone();
    paid.units[0].pay(spell);
    let mut expected = shown(&paid);
    for hit in &hits {
        let Some(row) = expected.get_mut(&hit.unit) else {
            panic!("unknown fighter");
        };
        let pos = hit.landing.unwrap_or(row.2);
        *row = (
            hit.hp_after,
            hit.shield_after,
            pos,
            hit.flags,
            row.4 + hit.mp_gain,
        );
    }
    assert_eq!(shown(&room), expected, "{} {p:?}", spell.id);
    let foes = |u: u8| b.units[usize::from(u)].team == Team::Enemy;
    let order: Vec<_> = hits.iter().map(|h| (!foes(h.unit), h.unit)).collect();
    assert!(order.is_sorted());
    true
}

#[test]
fn every_spell_and_tile_previews_the_exact_room_result_for_both_sides() -> Result {
    let mut seed = 36;
    let mut landed = BTreeMap::new();
    for round in 0..240 {
        let id = 32 + round % 72;
        let class = ClassId::PLAYABLE[usize::from((id - 32) / 12)];
        let mut b = melee(class, &mut seed)?;
        for (slot, &spell) in (0..).zip(class_spells(class).ok_or("kit")?) {
            for p in arena::cells() {
                compare(&b, slot, spell, p);
            }
        }
        b.units[0].book.slots = [255; 10];
        b.units[0].book.slots[9] = id;
        let spell = way_spell(id).ok_or("spell")?;
        for p in arena::cells() {
            *landed.entry(id).or_insert(0) += u32::from(compare(&b, 9, spell, p));
        }
    }
    assert_eq!(landed.len(), 72);
    assert!(
        landed.values().filter(|&&n| n > 0).count() > 64,
        "{landed:?}"
    );
    Ok(())
}

#[test]
fn a_blocked_tile_names_the_nearest_cover_and_free_sight_has_none() -> Result {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    let at = |x| Cell::new(x, 4);
    b.units[1].pos = at(6);
    assert_eq!(sight_blocker(&b, at(8)), Some(at(6)));
    assert_eq!(sight_blocker(&b, at(6)), None);
    b.arena.board.pillars = vec![at(5)];
    assert_eq!(sight_blocker(&b, at(8)), Some(at(5)));
    b.arena.board.pillars.clear();
    b.units[1].hp = 0;
    assert_eq!(sight_blocker(&b, at(8)), None);
    Ok(())
}

#[test]
fn the_area_covers_floor_only_and_stops_at_pillars() -> Result {
    let mut b = fight(ClassId::AEGISWARDEN)?;
    let cross = way_spell(40).ok_or("cross")?;
    let count = |b: &ActiveBattle| {
        let rows = preview_cast(b, cross, CENTER).1;
        rows.iter().map(|r| r.count_ones()).sum::<u32>()
    };
    assert_eq!(count(&b), 5);
    b.arena.mask[4] &= !(1 << (CENTER.x + 1));
    b.arena.board.pillars = vec![offset(CENTER, (1, 0))];
    assert_eq!(count(&b), 4);
    Ok(())
}
