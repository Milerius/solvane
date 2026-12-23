//! Two real two-seat visits. Walk every tread, restore during the ascent,
//! reverse a split party, then open the paid coffer and leave independently.
use super::*;
use proto::WorldServerEnvelope as Frame;
use sim_core::{
    BELFRY_DUNGEON, DescentProgress, SILENT_CRYPT, SpaceMembership, descend,
    spine::{EXIT, point, room},
};

fn restore_tread(durable: &ActiveBattle, current: &mut ActiveBattle) -> Replay {
    let mut source = spawn_valdoria_world();
    commit_encounter(&mut source, current.clone());
    let saved = DescentProgress::capture(&source, current)?;
    let mut restarted = spawn_valdoria_world();
    saved.restore(&mut restarted, durable.clone())?;
    let restored = restarted
        .resource::<CombatRoom>()
        .battle(A)
        .ok_or("restore")?;
    for id in [A, B] {
        assert_eq!(restored.room_view(id), current.room_view(id));
    }
    *current = restored.clone();
    Ok(())
}

fn walk(b: &mut ActiveBattle, id: CharId, cell: CellCoord) -> Replay {
    let view = b.room_view(id).ok_or("room")?;
    let mut previous = view.players.iter().find(|p| p.0 == id).ok_or("seat")?.1;
    let flights = room(cell).saturating_sub(room(previous));
    let at = point(cell);
    let durable = b.clone();
    let mut treads = 0;
    for step in view.path(id, at.x_mm, at.z_mm)? {
        assert_eq!(previous.x.abs_diff(step.x) + previous.y.abs_diff(step.y), 1);
        assert!(point(previous).y_mm.abs_diff(point(step).y_mm) <= 280);
        assert_eq!(b.step_room(id, step)?, step == EXIT);
        if flights > 0 && step.y < previous.y && matches!(step.y, -11..=-7 | -31..=-27) {
            treads += 1;
            if treads % 5 == 3 {
                restore_tread(&durable, b)?;
            }
        }
        if step != EXIT {
            let frame = b.room_view(id).ok_or("lost seat")?;
            assert!(frame.valid_floor());
            assert_eq!(frame.flags & 3, room(step));
            assert!(frame.players.iter().any(|p| (p.0, p.1) == (id, step)));
        }
        previous = step;
    }
    assert_eq!(treads, 5 * flights);
    assert_eq!(previous, cell);
    Ok(())
}

// Native simulation generates the exact frames fed to the published WASM.
// One named line per message keeps the smoke harness independent of postcard.
fn record(frames: &mut String, tag: &str, message: Frame) -> Replay {
    use std::fmt::Write;
    let bytes = proto::encode_world_server(&message).map_err(|_| "invalid packet")?;
    assert!(bytes.len() <= 4096);
    assert_eq!(proto::decode_world_server(&bytes), Ok(message));
    frames.push_str(tag);
    frames.push(' ');
    for byte in bytes {
        write!(frames, "{byte:02x}").map_err(|_| "hex")?;
    }
    frames.push('\n');
    Ok(())
}

fn passage(frames: &mut String, mut b: ActiveBattle, stage: u8) -> Replay {
    let v = b.room_view(A).ok_or("gate")?;
    let end = point(v.door.cell);
    let z = v.door.cell.y;
    let mut next = z + 5;
    for cell in v.path(A, end.x_mm, end.z_mm)? {
        assert!(!b.step_room(A, cell)?);
        if cell.y == next {
            next -= 1;
            let tag = format!("{}-step-{}", stage, 6 + z - cell.y);
            record(frames, &tag, Frame::Dungeon(b.room_view(A)))?;
        }
    }
    Ok(())
}

fn chamber(b: &mut ActiveBattle, stage: u8, frames: &mut String) -> Replay {
    let v = b.room_view(A).ok_or("landing")?;
    assert_eq!(v.flags & 7, stage);
    record(
        frames,
        &format!("{stage}-floor"),
        Frame::Dungeon(Some(v.clone())),
    )?;
    let door = point(v.door.cell);
    assert_eq!(v.path(A, door.x_mm, door.z_mm), Err("door_locked"));
    walk(b, A, v.pack[0].1)?;
    b.engage_pack(A)?;
    assert!(b.engage_pack(B).is_err());
    b.checkpoint(v.run)?;
    record(
        frames,
        &format!("{stage}-place"),
        Frame::BattleUpdate(Some((&*b).into())),
    )?;
    let active = ready(b)?;
    record(
        frames,
        &format!("{stage}-active"),
        Frame::BattleUpdate(Some((&active).into())),
    )?;
    *b = win(active)?;
    b.explore(true);
    b.checkpoint(v.run)?;
    record(
        frames,
        &format!("{stage}-clear"),
        Frame::Dungeon(b.room_view(A)),
    )?;
    if stage < 3 {
        passage(frames, b.clone(), stage)?;
        walk(b, A, v.door.cell)?;
        b.checkpoint(v.run)?;
        let waiting = b.room_view(A).ok_or("next")?;
        assert_eq!(waiting.flags & 0b1011, (stage + 1) | 8);
        assert_eq!(b.room_view(B).ok_or("previous")?.flags & 3, stage);
        walk(b, A, waiting.pack[0].1)?;
        assert!(b.engage_pack(A).is_err());
        walk(b, A, CellCoord::new(1, v.door.cell.y + 6))?;
        b.checkpoint(v.run)?;
        assert_eq!(b.room_view(A).ok_or("return")?.crossed, 0);
        walk(b, A, CellCoord::new(-1, v.door.cell.y))?;
        b.checkpoint(v.run)?;
        walk(b, B, CellCoord::new(1, v.door.cell.y))?;
        b.checkpoint(v.run)?;
        assert_eq!(b.room_view(B).ok_or("together")?.players.len(), 2);
    }
    Ok(())
}

fn return_to_nave(b: &mut ActiveBattle) -> Replay {
    let paid = b.clone();
    walk(b, A, CellCoord::new(0, 0))?;
    let nave = b.room_view(A).ok_or("nave")?;
    assert_eq!((nave.flags & 3, nave.unlocked, nave.crossed), (1, 3, 0));
    assert_eq!(nave.revision, paid.dungeon().revision);
    assert_eq!(nave.players.len(), 1);
    assert_eq!(nave.pack, []);
    assert_eq!(b.reveal(A), Err("combat_too_far"));
    assert!(b.engage_pack(A).is_err());
    restore_tread(&paid, b)?;
    walk(b, A, nave.chest.ok_or("coffer")?)?;
    assert_eq!(b.room_view(A), paid.room_view(A));
    assert_eq!(b.room_view(B), paid.room_view(B));
    Ok(())
}

#[test]
fn walk_all_three_chambers_and_reveal_per_seat() -> Replay {
    let mut frames = String::new();
    for mob in [SILENT_CRYPT, BELFRY_DUNGEON] {
        frames.push_str(if mob == BELFRY_DUNGEON {
            "[belfry]\n"
        } else {
            "[crypt]\n"
        });
        let mut world = spawn_valdoria_world();
        for id in [A, B] {
            add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
        }
        for (actor, mut pose, mut zone) in world
            .query::<(&ActorIdentity, &mut WorldTransform, &mut SpaceMembership)>()
            .iter_mut(&mut world)
        {
            if [A, B].contains(&actor.char_id) {
                if mob == SILENT_CRYPT {
                    pose.pos = sim_core::dawnbreak_map::CRYPT_GATE;
                    zone.space = kernel::SpaceId::Dawnbreak;
                } else {
                    pose.pos = sim_core::BELFRY_GATE_POS;
                }
            }
        }
        let mut peer = player_state(&mut world, A).ok_or("login")?;
        let mut partner = player_state(&mut world, B).ok_or("partner")?;
        // The recording keeps the first mainland's gate and ferry.
        let mut skiff = proto::SkiffSnapshot::from(&sim_core::SkiffState::default());
        let at = |x_mm, y_mm, z_mm| kernel::WorldPos { x_mm, y_mm, z_mm };
        (skiff.pos, skiff.yaw_mrad) = (at(20_000, -350, -7550), -1571);
        if mob != SILENT_CRYPT {
            (peer.pos, partner.pos) = (at(-1750, 0, -4680), at(-1750, 0, -4680));
        }
        record(
            &mut frames,
            "welcome",
            Frame::Welcome {
                total_online: 2,
                battle: None,
                progression: proto::ProgressionSnapshot::default(),
                mobs: vec![],
                satchel: [0; 3],
                harvest_ready_mask: 4095,
                emotes: vec![],
                version: proto::WORLD_PROTOCOL_VERSION,
                char_id: A,
                equipment: peer.equipment,
                region: peer.region,
                tick: 0,
                skiff,
                players: vec![peer, partner],
            },
        )?;
        descend(&mut world, A, mob, 0, None, stats())?;
        descend(&mut world, B, mob, 0, Some(A), stats())?;
        let mut b = ready(world.resource::<CombatRoom>().battle(A).ok_or("descent")?)?;
        b.start_visit();
        b.checkpoint(9)?;
        for stage in 1..=3 {
            chamber(&mut b, stage, &mut frames)?;
        }
        for id in [A, B] {
            let v = b.room_view(id).ok_or("boss")?;
            assert_eq!(v.flags & 32, 0);
            walk(&mut b, id, v.chest.ok_or("chest")?)?;
            b.reveal(id)?;
            if id == A {
                record(&mut frames, "reveal", Frame::Dungeon(b.room_view(id)))?;
                return_to_nave(&mut b)?;
            }
            let opened = b.clone();
            b.reveal(id)?;
            assert_eq!(b, opened);
            walk(&mut b, id, EXIT)?;
            assert!(b.room_view(id).is_none());
        }
        assert_eq!(
            b.progress().ok_or("progress")?.1.ok_or("revealed")?.opened,
            3
        );
        record(&mut frames, "exit", Frame::Dungeon(None))?;
    }
    assert_eq!(frames, include_str!("spine_frames.txt"));
    Ok(())
}
