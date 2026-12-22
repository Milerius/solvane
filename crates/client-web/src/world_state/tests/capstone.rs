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
        unlocked: 0,
        tier: 0,
        origin: p.pos,
        floor: [511; 13],
        door: sim::DoorTrigger {
            cell: Cell::new(0, -12),
            target: crate::zone_view::MAINLAND,
        },
        chest: None,
        guide: None,
        players: vec![(p.char_id, Cell::new(0, 6), 76, 80)],
        pack: vec![(1, Cell::new(-1, 5), 60)],
    };
    client.receive(Reply::Dungeon(Some(room.clone())), 0);
    assert_eq!(client.state().dungeon(), Some(sim::BELFRY_DUNGEON));
    assert_eq!(
        client.state().hero.local.pos,
        position(sim::spine::point(room.players[0].1))
    );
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
    room.players[0].1 = Cell::new(-2, -46);
    client.receive(Reply::Dungeon(Some(room.clone())), 0);
    assert_eq!(client.state().room_action(), None);
    room.flags = 3 | 4 | 16;
    room.unlocked = 3;
    room.chest = Some(sim::spine::CHEST);
    room.pack.clear();
    client.receive(Reply::Dungeon(Some(room.clone())), 0);
    assert_eq!(client.state().combat.seal, 0.);
    assert_eq!(client.state().room_action(), None);
    room.revision += 3;
    room.players[0].1.x -= 1;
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
    assert_eq!(client.state().dungeon(), None);
    assert!(client.state().combat.room.is_none());
}
