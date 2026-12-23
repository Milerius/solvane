use super::*;
use sim_core::{add_free_player, spawn_valdoria_world};

#[test]
fn equipment_postcard_is_four_validated_bytes() -> postcard::Result<()> {
    use kernel::EquipmentLoadout;
    let bytes = [0, 3, 2, 1];
    let gear: EquipmentLoadout = postcard::from_bytes(&bytes)?;
    assert_eq!(gear.to_bytes(), bytes);
    assert_eq!(postcard::to_allocvec(&gear)?, bytes);
    for i in 0..4 {
        let mut bad = bytes;
        bad[i] = 4;
        assert!(postcard::from_bytes::<EquipmentLoadout>(&bad).is_err());
    }
    Ok(())
}

#[test]
fn appearance_postcard_is_twelve_validated_bytes() -> postcard::Result<()> {
    use kernel::CharacterAppearance;
    let mut bytes = [1, 0, 2, 7, 3, 15, 63, 34, 21, 1, 3, 2];
    let appearance: CharacterAppearance = postcard::from_bytes(&bytes)?;
    assert_eq!(appearance.to_bytes(), bytes);
    assert_eq!(postcard::to_allocvec(&appearance)?, bytes);
    bytes[5] = 32;
    assert!(postcard::from_bytes::<CharacterAppearance>(&bytes).is_err());
    Ok(())
}

fn welcome(version: u16) -> WorldServerEnvelope {
    let player = add_free_player(
        &mut spawn_valdoria_world(),
        CharId(4),
        "風".into(),
        ClassId::RIFTWEAVER,
    );
    WorldServerEnvelope::Welcome {
        version,
        char_id: player.char_id,
        equipment: player.equipment,
        region: RegionId::Valdoria,
        tick: 23,
        total_online: 17,
        skiff: (&sim_core::SkiffState::default()).into(),
        players: vec![player],
        satchel: [1, 2, 3],
        harvest_ready_mask: (1_u64 << 44) - (1 << 12),
        mobs: sim_core::CombatRoom::default().mobs(),
        battle: None,
        progression: ProgressionSnapshot::default(),
        emotes: vec![ActiveEmote {
            char_id: CharId(4),
            emote: EmoteKind::Wave,
            started_tick: 10,
        }],
    }
}

#[test]
fn world_client_round_trips_and_rejects_suffixes() -> Result<(), WireError> {
    for intent in [
        WorldClientIntent::Join {
            name: "風".into(),
            class: ClassId::AEGISWARDEN,
            locale: Locale::Ja,
            appearance: [0; 12],
            equipment: Some([1, 2, 3, 0]),
        },
        WorldClientIntent::SetAppearance {
            appearance: [0; 12],
            equipment: [3, 2, 1, 0],
            name: "Aria".into(),
        },
        WorldClientIntent::HarvestNode(11),
        WorldClientIntent::HarvestNode(43),
        WorldClientIntent::UseWorkshop(6),
        WorldClientIntent::Descend { mob: 16, tier: 3 },
        WorldClientIntent::JoinDungeon(CharId(1)),
        WorldClientIntent::UseTonic(16),
        WorldClientIntent::StoryStep(1),
        WorldClientIntent::ChallengeMob(5),
        WorldClientIntent::JoinBattle(3),
        WorldClientIntent::CombatPlace { gx: -1, gz: 8 },
        WorldClientIntent::CombatReady,
        WorldClientIntent::CombatMove { gx: -1, gz: 8 },
        WorldClientIntent::CombatCast {
            spell_slot: 3,
            gx: 2,
            gz: 4,
        },
        WorldClientIntent::FaceDirection(Facing::West),
        WorldClientIntent::CombatEndTurn,
        WorldClientIntent::CombatRetreat,
        WorldClientIntent::TriggerEmote(EmoteKind::ClassGreeting),
        WorldClientIntent::MoveTo {
            x_mm: i32::MIN,
            z_mm: i32::MAX,
        },
        WorldClientIntent::Steer {
            dir_x: -127,
            dir_z: 1,
        },
        WorldClientIntent::WarpWaystone(RegionId::Aethelwood),
        WorldClientIntent::ToggleShrineDoor,
        WorldClientIntent::ToggleSkiff,
        WorldClientIntent::ToggleMount,
        WorldClientIntent::TravelDawnbreak { to_mainland: true },
        WorldClientIntent::TravelDawnbreak { to_mainland: false },
        WorldClientIntent::SetRunMode(false),
        WorldClientIntent::SwitchClass(ClassId::RIFTWEAVER),
        WorldClientIntent::Ping {
            client_ms: u64::MAX,
        },
    ] {
        let frame = WorldClientEnvelope {
            version: WORLD_PROTOCOL_VERSION,
            seq: 32,
            intent,
        };
        let mut bytes = encode_world_client(&frame)?;
        assert_eq!(decode_world_client(&bytes)?, frame);
        bytes.push(0);
        assert_eq!(decode_world_client(&bytes), Err(WireError::TrailingBytes));
    }
    Ok(())
}

#[test]
fn world_server_round_trips_and_rejects_suffixes() -> Result<(), WireError> {
    for frame in [
        welcome(WORLD_PROTOCOL_VERSION),
        WorldServerEnvelope::Snapshot {
            last_seq: 10,
            tick: 24,
            total_online: 61,
            server_tick_us: u16::MAX,
            skiff: (&sim_core::SkiffState::default()).into(),
            players: vec![],
            satchel: [0; 3],
            harvest_ready_mask: 1 << 43,
            emotes: vec![],
            mobs: sim_core::CombatRoom::default().mobs(),
        },
        WorldServerEnvelope::BattleUpdate(None),
        WorldServerEnvelope::Rejected {
            seq: 8,
            reason: "duplicate_seq".into(),
        },
        WorldServerEnvelope::Pong { client_ms: 123 },
    ] {
        let mut bytes = encode_world_server(&frame)?;
        assert_eq!(decode_world_server(&bytes)?, frame);
        bytes.push(0);
        assert_eq!(decode_world_server(&bytes), Err(WireError::TrailingBytes));
    }
    Ok(())
}

#[test]
fn combat_and_legacy_world_versions_are_rejected_in_both_directions() -> postcard::Result<()> {
    for version in [
        crate::PROTOCOL_VERSION,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10,
        11,
        12,
        13,
        14,
        15,
    ] {
        check_incompatible(version)?;
    }
    Ok(())
}

fn check_incompatible(version: u16) -> postcard::Result<()> {
    let client = WorldClientEnvelope {
        version,
        seq: 1,
        intent: WorldClientIntent::Ping { client_ms: 0 },
    };
    let server = welcome(version);
    assert_eq!(
        encode_world_client(&client),
        Err(WireError::Version(version))
    );
    assert_eq!(
        encode_world_server(&server),
        Err(WireError::Version(version))
    );
    assert_eq!(
        decode_world_client(&postcard::to_allocvec(&client)?),
        Err(WireError::Version(version))
    );
    assert_eq!(
        decode_world_server(&postcard::to_allocvec(&server)?),
        Err(WireError::Version(version))
    );
    Ok(())
}

#[test]
fn act_one_postcard_tags_match_the_render_catalog() -> postcard::Result<()> {
    use WorldClientIntent::{Descend, JoinDungeon, StoryStep, UseTonic};
    use sim_core::MobKind::*;
    for (intent, bytes) in [
        (Descend { mob: 16, tier: 3 }, vec![23, 16, 3]),
        (JoinDungeon(CharId(1)), vec![24, 1]),
        (UseTonic(16), vec![25, 16]),
        (StoryStep(16), vec![26, 16]),
    ] {
        assert_eq!(postcard::to_allocvec(&intent)?, bytes);
    }
    for (code, kind) in (12..=16).zip([
        BellArchon,
        BronzeSentinel,
        TideLurker,
        ThornStalker,
        BelfryEcho,
    ]) {
        assert_eq!(postcard::to_allocvec(&kind)?, [code]);
    }
    Ok(())
}

#[test]
fn a_dressed_rider_round_trips_and_a_full_view_stays_within_one_frame() -> Result<(), WireError> {
    use kernel::{
        mount::{Mount, Ride},
        regalia::Regalia,
    };
    let WorldServerEnvelope::Welcome { players, .. } = welcome(WORLD_PROTOCOL_VERSION) else {
        return Err(WireError::InvalidBattle);
    };
    assert!(players[0].regalia.is_empty());
    let row = |ride, regalia, i: u64| WorldPeerState {
        char_id: CharId(1000 + i),
        name: "Twenty letters long.".into(),
        ride,
        regalia,
        ..players[0].clone()
    };
    let rides = Mount::ALL.map(|mount| Ride {
        mount: Some(mount),
        mounted: true,
    });
    let frame = |players| WorldServerEnvelope::Snapshot {
        last_seq: u64::MAX,
        tick: u64::MAX,
        total_online: u16::MAX,
        server_tick_us: u16::MAX,
        skiff: (&sim_core::SkiffState::default()).into(),
        players,
        satchel: [u16::MAX; 3],
        harvest_ready_mask: u64::MAX,
        emotes: vec![],
        mobs: sim_core::CombatRoom::default().mobs(),
    };
    let worn = |i: u64| Regalia {
        ornament: 1 + (i % 14) as u8,
        title: 1 + (i % 30) as u8,
    };
    let dressed = frame(
        (0..49)
            .map(|i| row(rides[(i % 3) as usize], worn(i), i))
            .collect(),
    );
    let bytes = encode_world_server(&dressed)?;
    assert_eq!(decode_world_server(&bytes)?, dressed);
    assert!(bytes.len() <= 4096, "{}", bytes.len());
    let plain = frame(
        (0..49)
            .map(|i| row(Ride::default(), Regalia::default(), i))
            .collect(),
    );
    // One byte per rider beyond the empty saddle. Regalia always cost two.
    assert_eq!(bytes.len(), encode_world_server(&plain)?.len() + 49);
    assert_eq!(postcard::to_allocvec(&worn(1)), Ok(vec![2, 2]));
    assert_eq!(
        postcard::to_allocvec(&WorldClientIntent::ToggleMount)
            .map_err(|_| WireError::InvalidBattle)?,
        [32]
    );
    Ok(())
}

#[test]
fn signed_dungeon_views_and_court_masks_are_checked_both_ways()
-> Result<(), Box<dyn std::error::Error>> {
    use WorldServerEnvelope::{BattleUpdate, Dungeon};
    use sim_core::{BELFRY_DUNGEON, BELFRY_GATE_POS, CombatRoom, descend, restore_position};
    let mut world = spawn_valdoria_world();
    let host = CharId(1);
    for id in (1..=4).map(CharId) {
        add_free_player(&mut world, id, "Mage".into(), ClassId::RIFTWEAVER);
        restore_position(
            &mut world,
            id,
            kernel::SpaceId::Exterior,
            BELFRY_GATE_POS,
            0,
            0,
        )
        .ok_or("gate")?;
        descend(
            &mut world,
            id,
            BELFRY_DUNGEON,
            0,
            (id != host).then_some(host),
            9.into(),
        )?;
    }
    let mut visit = world
        .resource::<CombatRoom>()
        .battle(host)
        .ok_or("admission")?
        .clone();
    let snapshot = BattleSnapshot::from(&visit);
    visit.start_visit();
    visit.checkpoint(u64::MAX)?;
    let v = visit.room_view(host).ok_or("visit")?;
    assert_eq!((v.players.len(), v.pack.len()), (4, 4));
    assert!(v.pack.iter().any(|m| m.1.y < -12));
    for frame in [
        Dungeon(Some(v.clone())),
        BattleUpdate(Some(snapshot.clone())),
    ] {
        let bytes = encode_world_server(&frame)?;
        assert!(bytes.len() <= 4096);
        assert_eq!(decode_world_server(&bytes)?, frame);
    }
    let reject = |frame: WorldServerEnvelope| -> postcard::Result<()> {
        assert_eq!(encode_world_server(&frame), Err(WireError::InvalidBattle));
        assert_eq!(
            decode_world_server(&postcard::to_allocvec(&frame)?),
            Err(WireError::InvalidBattle)
        );
        Ok(())
    };
    for case in 0..7 {
        let mut bad = v.clone();
        match case {
            0 => bad.players[1].1 = CellCoord::new(1, -7),
            1 => bad.players[1].0 = host,
            2 => bad.door.cell.y += 1,
            3 => bad.door.target = kernel::SpaceId::Exterior,
            4 => bad.floor[0] ^= 1,
            5 => bad.flags |= 32,
            _ => bad.origin.y_mm += 1000,
        }
        reject(Dungeon(Some(bad)))?;
    }
    for case in 0..5 {
        let mut bad = snapshot.clone();
        match case {
            0 => bad.board_id = kernel::BoardId(3),
            1 => bad.origin.z_mm += 1,
            2 => bad.pillar_mask[5] = 0,
            3 => bad.placement_slots.swap(1, 2),
            _ => bad.rotation = 2,
        }
        reject(BattleUpdate(Some(bad)))?;
    }
    Ok(())
}
