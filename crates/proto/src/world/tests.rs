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
fn a_mounted_peer_round_trips_and_a_full_view_stays_within_one_frame() -> Result<(), WireError> {
    use kernel::mount::{Mount, Ride};
    let WorldServerEnvelope::Welcome { players, .. } = welcome(WORLD_PROTOCOL_VERSION) else {
        return Err(WireError::InvalidBattle);
    };
    let row = |ride, i: u64| WorldPeerState {
        char_id: CharId(1000 + i),
        name: "Twenty letters long.".into(),
        ride,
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
    let mounted = frame((0..49).map(|i| row(rides[(i % 3) as usize], i)).collect());
    let bytes = encode_world_server(&mounted)?;
    assert_eq!(decode_world_server(&bytes)?, mounted);
    assert!(bytes.len() <= 4096, "{}", bytes.len());
    let on_foot = frame((0..49).map(|i| row(Ride::default(), i)).collect());
    // One byte per rider beyond the empty saddle.
    assert_eq!(bytes.len(), encode_world_server(&on_foot)?.len() + 49);
    assert_eq!(
        postcard::to_allocvec(&WorldClientIntent::ToggleMount)
            .map_err(|_| WireError::InvalidBattle)?,
        [32]
    );
    Ok(())
}
