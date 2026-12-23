use super::*;

#[test]
fn distinct_obstacles_and_all_twelve_pads_follow_the_snapshot() {
    let (client, _) = crate::world_state::tests::joined();
    let mut b = crate::world_state::tests::encounter();
    b.phase = proto::BattlePhase::Placement;
    b.board_id = kernel::BoardId(1);
    b.placement_slots = [0, 1, 2, 3, 4, 5].map(|x| Cell::new(x, 12));
    b.red_slots = [7, 8, 9, 10, 11, 12].map(|x| Cell::new(x, 0));
    b.walkable_mask[0] = 0x1f80;
    b.walkable_mask[12] = 0x3f;
    b.pit_mask[12] = 1 << 9;
    b.pillar_mask[12] = 1 << 10;
    let mode = |cell: Cell| {
        let mask = b.walkable_mask[usize::try_from(cell.y).unwrap_or_default()];
        Patch::new(&b, cell.x, cell.y, mask).mode(&client.state(), &b)
    };
    assert_eq!(b.placement_slots.map(mode), [43; 6]);
    assert_eq!(b.red_slots.map(mode), [47; 6]);
    assert_eq!(mode(Cell::new(9, 12)), 46);
    assert_eq!(mode(Cell::new(10, 12)), 45);
    assert_eq!(mode(Cell::new(11, 12)), 0);
}

#[test]
fn all_ring_subdivisions_follow_the_island_plane() {
    let mut b = crate::world_state::tests::encounter();
    b.mob_id = sim_core::HOLLOW_ECHO.id;
    b.board_id = kernel::BoardId(1);
    b.origin = sim_core::HOLLOW_ECHO.pos;
    b.origin.x_mm -= 6000;
    b.origin.z_mm -= 6000;
    for z in 0..13 {
        for x in 0..13 {
            let patch = Patch::new(&b, x, z, 8191);
            assert!((patch.center.y - 1.0).abs() < 0.00001);
            assert!(patch.heights.iter().all(|h| (h - 1.0).abs() < 0.00001));
        }
    }
}

/// Two hounds on the first mainland's plaza, between a pillar and a pit.
fn recorded_fight() -> proto::BattleSnapshot {
    let mut battle = crate::world_state::tests::encounter();
    battle.origin = kernel::WorldPos {
        x_mm: -1250,
        y_mm: 24,
        z_mm: -3750,
    };
    battle.board_id = kernel::BoardId(1);
    for unit in &mut battle.units[1..] {
        unit.actor_id += 3;
    }
    battle.walkable_mask = [8191; 13];
    battle.walkable_mask[2] = 8191 & !(1 << 2) & !(1 << 9);
    battle.pillar_mask[2] = 1 << 2;
    battle.pit_mask[2] = 1 << 9;
    battle
}

// battle_replay.mjs feeds these frames to the published binary and records the
// tactical overlay above WebGPU. Refresh the file after a protocol change.
#[test]
fn recorded_battle_frames_match_the_protocol() -> Result<(), Box<dyn std::error::Error>> {
    use crate::Reply;
    use crate::world_state::tests::{PLAZA, recorded_skiff};
    use kernel::mount::{Mount, Ride};
    use std::fmt::Write;
    let (_, mut peer) = crate::world_state::tests::joined();
    peer.pos = PLAZA;
    let battle = recorded_fight();
    // Then a class spell strikes the nearest hound.
    let mut cast = battle.clone();
    let spell_id = (32..104)
        .find(|&id| sim_core::way_spell(id).is_some_and(|s| s.damage > 0))
        .ok_or("no damage spell")?;
    cast.revision += 1;
    cast.units[1].hp -= 20;
    cast.events = vec![
        proto::CombatLogEvent::CastStarted {
            unit: 0,
            spell_id,
            to: cast.units[1].pos,
        },
        proto::CombatLogEvent::Damaged {
            unit: 1,
            amount: 20,
            backstab: false,
            flank: false,
        },
    ];
    // Last, the hero and a neighbor ride past for mount_replay.mjs.
    let mut riders = vec![peer.clone(), peer.clone()];
    riders[1].char_id = kernel::CharId(9);
    riders[1].pos.x_mm += 2500;
    for (rider, mount) in riders.iter_mut().zip([Mount::SkyDrake, Mount::ReefSkimmer]) {
        rider.ride = Ride {
            mount: Some(mount),
            mounted: true,
        };
    }
    let mut text = String::new();
    for frame in [
        Reply::Welcome {
            total_online: 1,
            battle: None,
            progression: proto::ProgressionSnapshot::default(),
            mobs: vec![],
            satchel: [0; 3],
            harvest_ready_mask: 4095,
            emotes: vec![],
            version: proto::WORLD_PROTOCOL_VERSION,
            char_id: peer.char_id,
            equipment: peer.equipment,
            region: peer.region,
            tick: 0,
            skiff: recorded_skiff(),
            players: vec![peer],
        },
        Reply::BattleUpdate(Some(battle)),
        Reply::BattleUpdate(Some(cast)),
        Reply::Snapshot {
            total_online: 2,
            server_tick_us: 400,
            mobs: vec![],
            satchel: [0; 3],
            harvest_ready_mask: 4095,
            emotes: vec![],
            players: riders,
            last_seq: 1,
            tick: 1,
            skiff: recorded_skiff(),
        },
    ] {
        for byte in proto::encode_world_server(&frame)? {
            write!(text, "{byte:02x}")?;
        }
        text.push('\n');
    }
    assert_eq!(
        text,
        include_str!("../../../test/battle_frames.txt"),
        "{text}"
    );
    Ok(())
}
