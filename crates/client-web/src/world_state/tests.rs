use super::*;
use sim::WorldTransform;

pub(crate) fn joined() -> (ClientWorld, Peer) {
    let mut s = ClientWorld::with_equipment("Mira".into(), [0; 12], [0; 4])
        .unwrap_or_else(|e| panic!("{e}"));
    let p = sim::add_free_player(
        &mut sim::spawn_valdoria_world(),
        CharId(3),
        String::new(),
        ClassId::AEGISWARDEN,
    );
    welcome(&mut s, &p);
    (s, p)
}

/// The plaza and ferry of the recorded frames, whatever map is exported.
pub(crate) const PLAZA: WorldPos = WorldPos {
    x_mm: -3750,
    y_mm: 69,
    z_mm: 750,
};

pub(crate) fn recorded_skiff() -> proto::SkiffSnapshot {
    proto::SkiffSnapshot {
        pos: WorldPos {
            x_mm: 20_000,
            y_mm: -350,
            z_mm: -7550,
        },
        yaw_mrad: -1571,
        ..(&sim::SkiffState::default()).into()
    }
}

fn welcome(s: &mut ClientWorld, p: &Peer) {
    s.receive(welcome_frame(p), 0);
}

fn welcome_frame(p: &Peer) -> Reply {
    Reply::Welcome {
        total_online: 1,
        battle: None,
        progression: proto::ProgressionSnapshot::default(),
        mobs: vec![],
        satchel: [0; 3],
        harvest_ready_mask: 4095,
        emotes: vec![],
        version: proto::WORLD_PROTOCOL_VERSION,
        char_id: p.char_id,
        equipment: p.equipment,
        region: RegionId::Valdoria,
        tick: 0,
        skiff: (&sim::SkiffState::default()).into(),
        players: vec![p.clone()],
    }
}

#[test]
fn guild_hall_login_for_the_published_renderer_matches_the_wire()
-> Result<(), Box<dyn std::error::Error>> {
    use std::fmt::Write;
    let (_, mut peer) = joined();
    peer.space = crate::zone_view::SHRINE;
    peer.pos = sim::SHRINE_SPAWN_POS;
    let mut text = String::new();
    let mut frame = welcome_frame(&peer);
    if let Reply::Welcome { skiff, .. } = &mut frame {
        *skiff = recorded_skiff();
    }
    for byte in proto::encode_world_server(&frame)? {
        write!(text, "{byte:02x}")?;
    }
    assert_eq!(
        text,
        include_str!("../../test/guild_frame.txt").trim(),
        "{text}"
    );
    Ok(())
}

pub(super) fn snapshot(s: &mut ClientWorld, players: Vec<Peer>, last_seq: u64) {
    snapshot_tick(s, players, last_seq, 1);
}
pub(crate) fn snapshot_tick(s: &mut ClientWorld, players: Vec<Peer>, last_seq: u64, tick: u64) {
    s.receive(
        Reply::Snapshot {
            total_online: u16::try_from(players.len()).unwrap_or_default(),
            server_tick_us: 400,
            mobs: vec![],
            satchel: [0; 3],
            harvest_ready_mask: 4095,
            emotes: vec![],
            players,
            last_seq,
            tick,
            skiff: (&sim::SkiffState::default()).into(),
        },
        0,
    );
}

fn travel_to(s: &mut ClientWorld, seq: u64, point: WorldPos) {
    s.predict(
        seq,
        Intent::MoveTo {
            x_mm: point.x_mm,
            z_mm: point.z_mm,
        },
    );
}

pub(crate) fn encounter() -> proto::BattleSnapshot {
    let mut origin = sim::CombatRoom::default().mobs()[0].pos;
    origin.x_mm -= 4000;
    origin.z_mm -= 4000;
    let units = (0..3)
        .map(|id| proto::BattleUnitSnapshot {
            book: sim_core::Book::default(),
            actor_id: id,
            level: 1,
            initiative: 55,
            archmonster: 0,
            id,
            team: if id == 0 {
                kernel::Team::Ally
            } else {
                kernel::Team::Enemy
            },
            owner: (id == 0).then_some(kernel::CharId(3)),
            class: (id == 0).then_some(ClassId::AEGISWARDEN),
            leader: id == 1,
            damage_pct: 0,
            lock: 0,
            dodge: 0,
            status: proto::UnitStatus::default(),
            kind: (id != 0).then_some(sim::MobKind::BellHound),
            pos: kernel::CellCoord::new(3 + i16::from(id), 4),
            hp: 72,
            max_hp: 72,
            ap: 6,
            mp: 3,
            lp: 6,
            max_lp: 6,
            shield: 0,
            facing: proto::Facing::East,
            mastery: [0; 4],
            points: [0; 2],
        })
        .collect();
    proto::BattleSnapshot {
        battle_id: kernel::MatchId(1),
        board_id: kernel::BoardId(0),
        rotation: 0,
        pillar_mask: [0; 13],
        pit_mask: [0; 13],
        red_slots: [kernel::CellCoord::new(9, 6); 6],
        timeline: vec![0, 1, 2],
        placement_ticks: 0,
        generation: 0,
        revision: 0,
        access: 0,
        watchable: false,
        reward_track: 0,
        victory: false,
        origin,
        dungeon_room: 0,
        boss_phase: 0,
        active_pillar: None,
        resonance_tier: 0,
        warning: [0; 13],
        pulse: 0,
        exposed: 0,
        ready_mask: 0,
        tonic_mask: 0,
        turn_ticks: 0,
        challenge_id: 0,
        challenge_status: 0,
        mob_id: 0,
        walkable_mask: [511; 13],
        turn: 1,
        hero_turn: true,
        active_unit: 0,
        placement_slots: [kernel::CellCoord::new(3, 4); 6],
        phase: proto::BattlePhase::Active,
        units,
        events: vec![],
        outcome: None,
    }
}

/// The wind-up announcement of an automatic enemy.
fn claw(unit: u8, to: kernel::CellCoord) -> proto::CombatLogEvent {
    proto::CombatLogEvent::CastStarted {
        unit,
        spell_id: 0,
        to,
    }
}

/// Advance in small steps until the condition holds. Return the elapsed time.
fn until(client: &mut ClientWorld, done: impl Fn(&Tactics) -> bool) -> f64 {
    let mut seconds = 0.;
    while !done(&client.state().combat.tactics) {
        client.frame(0.005);
        seconds += 0.005;
        assert!(seconds < 3., "the queue never reached the condition");
    }
    seconds
}

fn strike(unit: u8) -> proto::CombatLogEvent {
    proto::CombatLogEvent::Damaged {
        unit,
        amount: 20,
        backstab: false,
        flank: false,
    }
}

mod bodies;
mod capstone;
mod combat;
mod crowd;
mod discovery;
mod ecology;
mod elemental;
mod entities;
mod juice;
mod peers;
mod playback;
mod spines;
mod studio;
mod travel;
