use super::*;
use spine::{EXIT, kind, point};

fn reach(b: &mut ActiveBattle, id: CharId, to: Cell) -> Result<bool, &'static str> {
    let v = b.room_view(id).ok_or("landing")?;
    let at = point(to);
    let mut previous = v.players.iter().find(|p| p.0 == id).ok_or("seat")?.1;
    let mut leave = false;
    for cell in v.path(id, at.x_mm, at.z_mm)? {
        assert_eq!(distance(previous, cell), 1);
        assert!(point(previous).y_mm.abs_diff(point(cell).y_mm) <= 280);
        leave = b.step_room(id, cell)?;
        if !leave {
            let view = b.room_view(id).ok_or("lost seat")?;
            assert!(view.valid_floor());
            assert_eq!(
                view.players.iter().find(|p| p.0 == id).ok_or("seat")?.1,
                cell
            );
            assert_eq!(view.flags & 3, spine::room(cell));
        }
        previous = cell;
    }
    assert_eq!(previous, to);
    Ok(leave)
}

#[test]
fn continuous_spine_gate_walkability() -> Result<(), &'static str> {
    for mob in [SILENT_CRYPT, BELFRY_DUNGEON] {
        let mut b = fight(ClassId::RIFTWEAVER)?;
        b.mob_id = mob;
        b.dungeon.run = 77;
        b.dungeon.managed = true;
        b.dungeon.revision = 1;
        b.start_visit();
        let id = b.units[0].owner.ok_or("hero")?;
        for (stage, gate) in [(1, -7), (2, -27), (3, -48)] {
            let v = b.room_view(id).ok_or("floor")?;
            assert_eq!(v.flags & 7, stage);
            let beyond = if stage == 3 {
                EXIT
            } else {
                Cell::new(1, gate - 7)
            };
            assert_eq!(reach(&mut b, id, beyond), Err("door_locked"));
            for lane in -1..=1 {
                if stage == 3 && lane != 0 {
                    continue;
                }
                reach(&mut b, id, Cell::new(lane, gate + 1))?;
                let before = b.clone();
                assert_eq!(b.step_room(id, Cell::new(lane, gate)), Err("door_locked"));
                assert_eq!(b, before);
            }
            reach(&mut b, id, v.pack[0].1)?;
            b.engage_pack(id)?;
            for u in &mut b.units[1..] {
                u.hp = 0;
            }
            b.explore(true);
            assert_eq!(reach(&mut b, id, beyond)?, stage == 3);
            if stage != 3 {
                reach(&mut b, id, Cell::new(-1, gate + 1))?;
                assert!(b.engage_pack(id).is_err());
                reach(&mut b, id, beyond)?;
            }
        }
        assert!(b.room_view(id).is_none());
    }
    Ok(())
}

#[test]
fn every_spine_tile_and_pad_has_a_matching_combat_surface() {
    for bell in [false, true] {
        let mut counts = [0; 3];
        let mut stairs = [0; 2];
        for z in -48..=6 {
            for x in -7..=7 {
                let p = Cell::new(x, z);
                if kind(p, bell) == CellKind::Walkable {
                    match z {
                        -11..=-7 => stairs[0] += 1,
                        -31..=-27 => stairs[1] += 1,
                        _ => counts[usize::from(spine::room(p) - 1)] += 1,
                    }
                }
            }
        }
        assert_eq!(counts, [145, 170, 225]);
        assert_eq!(stairs, [15, 15]);
        for stage in 1..=3 {
            let layout = spine::board(stage, bell);
            let a = Arena::instance(spine::origin(stage), Exterior, layout);
            for p in arena::cells() {
                let absolute = spine::tile(stage, p);
                assert_eq!(a.kind(p), kind(absolute, bell));
            }
            for p in layout.blue.into_iter().chain(layout.red) {
                assert!(a.walkable(p), "{p:?}");
            }
            if stage == 3 {
                for socket in kernel::dungeon::BELL_SOCKETS {
                    assert_eq!(a.kind(socket), CellKind::Pillar);
                    assert!(a.walkable(kernel::dungeon::bell_pad(socket)));
                }
            }
        }
    }
}
