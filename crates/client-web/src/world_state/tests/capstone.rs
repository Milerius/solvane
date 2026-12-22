use super::*;
use kernel::CellCoord as Cell;

fn with_spell(id: u8) -> proto::BattleSnapshot {
    let mut battle = encounter();
    let unit = &mut battle.units[0];
    unit.level = 18;
    unit.book.slots = [255; 10];
    unit.book.slots[9] = id;
    battle
}

#[test]
fn tenth_slot_cast_obeys_cost_cooldown_and_turn_cap() {
    let (mut client, _) = joined();
    let b = with_spell(32);
    client.receive(Reply::BattleUpdate(Some(b)), 0);
    let enemy = Cell::new(4, 4);
    client.state_mut().select_spell(Some(9));
    assert_eq!(
        client.state().tile_intent(enemy),
        Some(Intent::CombatCast {
            spell_slot: 9,
            gx: 4,
            gz: 4
        })
    );
    for i in 0..5 {
        let mut b = with_spell(38);
        let unit = &mut b.units[0];
        match i {
            0 => unit.mp = 0,
            1 => unit.ap = 0,
            2 => unit.book.casts[9] = 1,
            3 => unit.book.cooldown[9] = 2,
            _ => unit.book.slots[9] = 255,
        }
        client.receive(Reply::BattleUpdate(Some(b)), 0);
        client.state_mut().select_spell(Some(9));
        assert_eq!(client.state().combat.tactics.selected_spell, None);
    }
}

#[test]
fn valid_hover_projects_every_area_shape_and_clears_on_leave() {
    let (mut client, _) = joined();
    for (id, x, count) in [(40, 4, 5), (41, 4, 3), (43, 3, 13), (36, 4, 9), (42, 3, 8)] {
        client.receive(Reply::BattleUpdate(Some(with_spell(id))), 0);
        let mut s = client.state_mut();
        s.select_spell(Some(9));
        s.hover_cell(Some(Cell::new(x, 4)));
        let rows = s.combat.tactics.footprint;
        assert_eq!(
            rows.iter().map(|r| r.count_ones()).sum::<u32>(),
            count,
            "id {id}"
        );
        assert_eq!(rows[4] & (1 << x) == 0, id == 42);
        s.hover_cell(None);
        assert_eq!(s.combat.tactics.footprint, [0; 13]);
    }
}

#[test]
fn private_room_tracks_stride_crossing_latest_revision_and_paid_receipt() {
    let (mut client, p) = joined();
    let mut room = sim::RoomView {
        run: u64::MAX,
        revision: u64::MAX - 4,
        space: crate::zone_view::NAVE,
        flags: 1,
        crossed: 0,
        origin: p.pos,
        floor: [511; 13],
        door: sim::DoorTrigger {
            cell: 4,
            target: crate::zone_view::MAINLAND,
        },
        chest: None,
        guide: None,
        players: vec![(p.char_id, 43, 76, 80)],
        pack: vec![(1, 29, 60)],
    };
    client.receive(Reply::Dungeon(Some(room.clone())), 0);
    assert!(client.state().walking_tower());
    assert_eq!(client.state().hero.local.pos, position(room.point(43)));
    assert_eq!(
        client.state().room_action(),
        Some(Intent::EngagePack {
            run: room.run,
            revision: room.revision
        })
    );
    room.crossed = 1;
    client.receive(Reply::Dungeon(Some(room.clone())), 0);
    assert_eq!(client.state().room_action(), None);
    room.crossed = 0;
    room.players[0].1 = 52;
    client.receive(Reply::Dungeon(Some(room.clone())), 0);
    assert_eq!(client.state().room_action(), None);
    room.flags = 3 | 4 | 16;
    room.chest = Some(54);
    room.pack.clear();
    client.receive(Reply::Dungeon(Some(room.clone())), 0);
    assert_eq!(client.state().combat.seal, 0.);
    assert_eq!(client.state().room_action(), None);
    room.revision += 3;
    room.players[0].1 += 1;
    client.receive(Reply::Dungeon(Some(room.clone())), 0);
    assert_eq!(
        client.state().room_action(),
        Some(Intent::OpenBossChest {
            run: room.run,
            revision: room.revision
        })
    );
    client.receive(
        Reply::BossLoot {
            first: true,
            items: vec![("helm".into(), 1)],
            xp: 200,
            sunmarks: u64::MAX,
        },
        0,
    );
    assert_eq!(
        client.state().combat.loot,
        "1 200 18446744073709551615\nhelm 1"
    );
    room.flags |= 32;
    client.receive(Reply::Dungeon(Some(room)), 0);
    assert_eq!(client.state().room_action(), None);
    client.receive(Reply::Dungeon(None), 0);
    snapshot(&mut client, vec![p], 2);
    assert!(!client.state().walking_tower());
    assert!(client.state().combat.room.is_none());
}

fn chamber(p: &Peer, space: kernel::SpaceId, room: u8) -> sim::RoomView {
    // The rosters and cells of `sim_core::ActiveBattle::room_view`.
    let bell = crate::zone_view::tower(space);
    let (pack, floor) = if bell {
        let mut floor = [0; 13];
        floor[..9].fill(511);
        match room {
            1 => floor[3] &= !0b0100_0100,
            2 => floor[4] &= !16,
            _ => floor[4] &= !0b0100_0100,
        }
        let pack = match room {
            1 => vec![(13, 29, 72), (16, 31, 48)],
            2 => vec![(14, 42, 82), (15, 44, 68)],
            _ => vec![(12, 43, 360)],
        };
        (pack, floor)
    } else {
        let layout = sim::Layout::new(kernel::BoardId(3), room - 1);
        let pack = match room {
            1 => vec![(4, 71, 54)],
            2 => vec![(9, 83, 88), (10, 85, 105)],
            _ => vec![(11, 84, 190)],
        };
        (pack, layout.map_or([0; 13], |l| l.floor))
    };
    sim::RoomView {
        run: 1,
        revision: 1,
        space,
        flags: room,
        crossed: 0,
        origin: p.pos,
        floor,
        door: sim::DoorTrigger {
            cell: 4,
            target: crate::zone_view::MAINLAND,
        },
        chest: None,
        guide: None,
        players: vec![(p.char_id, if bell { 98 } else { 136 }, 76, 80)],
        pack,
    }
}

#[test]
fn every_chamber_stages_four_five_then_six_bodies_on_free_floor() {
    use kernel::SpaceId::{Bell, Crown, Gallery, Hall, Nave, Silt};
    let (mut client, p) = joined();
    for (spaces, count) in [([Nave, Silt], 4), ([Gallery, Hall], 5), ([Crown, Bell], 6)] {
        for space in spaces {
            let room = chamber(&p, space, count - 3);
            client.receive(Reply::Dungeon(Some(room.clone())), 0);
            let staged = client.state().staged(1.);
            assert_eq!(staged.len(), usize::from(count), "{space:?}");
            for (i, a) in staged.iter().enumerate() {
                let on_floor = (0..169_u8).any(|cell| {
                    room.floor[usize::from(cell / 13)] & (1 << (cell % 13)) != 0
                        && position(room.point(cell)).distance(a.pos) < 1e-3
                });
                assert!(on_floor, "{space:?} {i}");
                assert!(staged[..i].iter().all(|b| b.pos.distance(a.pos) > 0.9));
            }
            for (body, real) in staged.iter().zip(&room.pack) {
                assert_eq!(
                    (body.kind as u8, body.pos),
                    (real.0, position(room.point(real.1)))
                );
            }
        }
    }
    // A cleared room stages nobody, and neither does the open world.
    let mut room = chamber(&p, Crown, 3);
    room.pack.clear();
    client.receive(Reply::Dungeon(Some(room)), 0);
    assert!(client.state().staged(1.).is_empty());
    client.receive(Reply::Dungeon(None), 0);
    assert!(client.state().staged(1.).is_empty());
}

#[test]
fn sleepers_wake_within_four_and_a_half_metres_and_face_the_hero_without_a_jump() {
    let (mut client, p) = joined();
    let room = chamber(&p, kernel::SpaceId::Crown, 3);
    client.receive(Reply::Dungeon(Some(room)), 0);
    let stand = client.state().staged(0.)[1].pos;
    let naps = |client: &mut ClientWorld, metres: f32| {
        client.state_mut().hero.local.pos = stand + Vec3::Z * metres;
        client.state().staged(2.)[1].nap
    };
    assert_eq!(naps(&mut client, 5.4), 1.);
    assert!((0.01..0.99).contains(&naps(&mut client, 4.9)));
    assert_eq!(naps(&mut client, 4.5), 0.);
    client.state_mut().hero.local.pos = stand + Vec3::Z * 9.;
    let asleep: Vec<_> = client.state().staged(2.).iter().map(|b| b.nap).collect();
    assert_eq!(asleep, [0., 1., 0., 1., 0., 1.]);
    // A full walk around one body turns it smoothly, also behind its back.
    let mut last: Option<f32> = None;
    for step in 0..=360_u16 {
        let (sin, cos) = f32::from(step).to_radians().sin_cos();
        client.state_mut().hero.local.pos = stand + Vec3::new(sin, 0., cos) * 1.5;
        let yaw = client.state().staged(2.)[1].yaw;
        if let Some(old) = last {
            assert!((yaw - old).abs() < 0.2, "{step}");
        }
        last = Some(yaw);
    }
    // Reduced motion holds every body still.
    client.state_mut().ui.reduced_motion = true;
    let [a, b] = [1., 7.].map(|t| {
        client
            .state()
            .staged(t)
            .iter()
            .map(|b| b.body)
            .collect::<Vec<_>>()
    });
    assert_eq!(a, b);
}
