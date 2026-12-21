use super::*;
use crate::world_state::actors::{
    GaitState, InterpolatedPose, LookAtTarget, NpcKind, RemotePeer, ResidentNpc,
};
use bevy_ecs::prelude::*;

fn peers(client: &mut ClientWorld) -> Vec<(Entity, CharId)> {
    let mut query = client
        .world
        .query::<(Entity, &RemotePeer, &InterpolatedPose, &GaitState)>();
    query
        .iter(&client.world)
        .map(|(e, p, ..)| (e, p.char_id))
        .collect()
}

#[test]
fn remote_entities_keep_identity_across_reordering_and_retire_on_exit() {
    let (mut client, local) = joined();
    let mut a = local.clone();
    a.char_id = CharId(9);
    a.moving = true;
    let mut b = a.clone();
    b.char_id = CharId(10);
    snapshot_tick(&mut client, vec![local.clone(), a.clone(), b.clone()], 1, 1);
    let initial = peers(&mut client);
    assert_eq!(initial.len(), 2);
    let entity = initial.iter().find(|p| p.1 == a.char_id).unwrap().0;
    let start = position(a.pos);
    a.pos.x_mm += 440;
    a.equipment = [2, 2, 2, 2];
    snapshot_tick(&mut client, vec![b, a.clone(), local], 2, 2);
    assert_eq!(peers(&mut client), initial);
    let world = &client.world;
    let pose = world.get::<InterpolatedPose>(entity).unwrap();
    assert_eq!((pose.pos, pose.goal), (start, position(a.pos)));
    assert!(world.get::<GaitState>(entity).unwrap().run);
    client.frame(0.05);
    let pose = client.world.get::<InterpolatedPose>(entity).unwrap();
    assert!(pose.pos.abs_diff_eq(start + Vec3::X * 0.22, 1e-5));
    let view = client.state();
    let frame = view.heroes().find(|p| p.id == a.char_id).unwrap();
    assert_eq!((frame.pos, frame.equipment), (pose.pos, a.equipment));
    snapshot_tick(&mut client, vec![a], 3, 3);
    assert_eq!(peers(&mut client), [(entity, CharId(9))]);
    client.disconnect();
    assert_eq!(peers(&mut client), [] as [(Entity, CharId); 0]);
    assert!(client.state().peers.remotes.is_empty());
}

#[test]
fn confirmed_space_change_retires_off_zone_entities_in_the_receiving_callback() {
    let (mut client, mut local) = joined();
    let mut remote = local.clone();
    remote.char_id = CharId(10);
    snapshot_tick(&mut client, vec![remote.clone()], 1, 10);
    let first = peers(&mut client)[0].0;
    local.space = crate::zone_view::ISLE;
    local.pos = sim::dawnbreak_map::SPAWN_POS;
    snapshot_tick(&mut client, vec![local, remote], 2, 11);
    assert!(client.world.get::<RemotePeer>(first).is_none());
    assert_eq!(client.state().heroes().count(), 1);
}

#[test]
fn resident_and_guide_components_follow_the_clock_and_extraction_is_one_way() {
    let (mut client, mut local) = joined();
    let mut actors = client.world.query::<(
        Entity,
        &ResidentNpc,
        &InterpolatedPose,
        &GaitState,
        &LookAtTarget,
    )>();
    let npcs = actors.iter(&client.world).collect::<Vec<_>>();
    assert_eq!(
        npcs.iter()
            .filter(|(_, n, ..)| n.kind == NpcKind::Guide)
            .count(),
        sim::NPC_COUNT
    );
    assert_eq!(
        npcs.iter()
            .filter(|(_, n, ..)| n.kind == NpcKind::Resident)
            .count(),
        sim::dawnbreak_map::NPCS.len()
    );
    let id = npcs
        .iter()
        .find(|(_, n, ..)| n.kind == NpcKind::Resident && n.id == 0)
        .unwrap()
        .0;
    local.space = crate::zone_view::ISLE;
    let (tick, p) = (1..=240)
        .map(|t| (t, sim::npc_routine_poses(local.space, t).next().unwrap()))
        .find(|(_, p)| !p.walking)
        .unwrap();
    local.pos = p.pos;
    snapshot_tick(&mut client, vec![local], 1, tick);
    let pos = position(p.pos);
    client.state_mut().peers.residents[0].pos = Vec3::splat(900.);
    client.state_mut().hero.local.pos = pos + Vec3::X;
    client.receive(Reply::Pong { client_ms: 0 }, 1);
    assert_eq!(client.world.get::<LookAtTarget>(id).unwrap().yaw_offset, 0.);
    client.frame(0.05);
    assert_eq!(client.state().peers.residents[0].pos, pos);
    let view = client.world.get::<LookAtTarget>(id).unwrap();
    assert_ne!(view.yaw_offset, 0.);
    assert_eq!(client.state().resident_motion(0).2, 0.7 * view.yaw_offset);
}

#[test]
fn battle_keeps_local_signature_meshes_without_replacing_peer_gear_or_saved_bytes() {
    let (mut client, local) = joined();
    let mut remote = local.clone();
    remote.char_id = CharId(10);
    remote.equipment = [2, 1, 2, 1];
    remote.pos.x_mm += 24000;
    let saved = local.equipment;
    snapshot_tick(&mut client, vec![local, remote.clone()], 1, 1);
    client.receive(Reply::BattleUpdate(Some(encounter())), 0);
    for outfit in [[4, 7, 9, 6], [5, 8, 0, 6]] {
        client.state_mut().hero.wardrobe = Some(outfit);
        client.frame(0.016);
        let s = client.state();
        assert!(s.combat.battle.is_some());
        assert_eq!(s.equip(&s.hero.local), outfit);
        assert_eq!(s.equip(&s.peers.remotes[0]), remote.equipment);
        assert_eq!(s.hero.local.equipment, saved);
    }
    client.receive(Reply::BattleUpdate(None), 0);
    client.state_mut().hero.preview_equipment = Some([4, 0, 0, 0]);
    assert_eq!(
        client.state().equip(&client.state().hero.local),
        [4, 0, 0, 0]
    );
    client.state_mut().hero.preview_equipment = None;
    assert_eq!(
        client.state().equip(&client.state().hero.local),
        [5, 8, 0, 6]
    );
}
