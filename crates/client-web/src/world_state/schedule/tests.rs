use super::*;
use crate::{
    world_state::tests::{joined, snapshot},
    zone_view::{ISLE, MAINLAND, descriptor},
};

#[test]
fn only_a_confirmed_transition_dispatches_and_rotates_the_bus() {
    let (mut client, mut peer) = joined();
    client.state_mut().ui.dirty = false;
    client.predict(1, Intent::TravelDawnbreak { to_mainland: false });
    assert!(client.world.resource::<Messages<ClientEvent>>().is_empty());
    assert_eq!(client.state().zone.space, MAINLAND);
    assert!(!client.state().ui.dirty);

    peer.space = ISLE;
    peer.pos = descriptor(ISLE).default_spawn;
    snapshot(&mut client, vec![peer.clone()], 1);
    let messages = client.world.resource::<Messages<ClientEvent>>();
    let mut reader = messages.get_cursor();
    let events: Vec<_> = reader.read(messages).copied().collect();
    assert!(matches!(
        events.as_slice(),
        [
            ClientEvent::AudioCue(AudioCue::World(Cue::Door)),
            ClientEvent::HudDirty,
            ClientEvent::ZoneChanged {
                from: MAINLAND,
                to: ISLE
            }
        ]
    ));
    assert!(client.state().ui.dirty);
    assert!(client.state().zone.view.has_cloud_sea);
    assert_eq!(client.state().zone.view.audio_preset, descriptor(ISLE).id);
    assert_eq!(client.state_mut().ui.cue.take(), Some(Cue::Door));

    client.frame(0.);
    snapshot(&mut client, vec![peer], 2);
    let messages = client.world.resource::<Messages<ClientEvent>>();
    assert!(
        reader
            .read(messages)
            .all(|event| matches!(event, ClientEvent::HudDirty))
    );
    assert_eq!(client.state().ui.cue, None);
    client.frame(0.);
    assert!(client.world.resource::<Messages<ClientEvent>>().is_empty());
}

#[test]
fn wet_bank_dispatches_one_step_and_a_fading_splash_but_the_bridge_stays_dry() {
    use kernel::{SurfaceKind, WorldPos};
    let (mut client, mut peer) = joined();
    peer.space = ISLE;
    peer.pos = WorldPos {
        x_mm: -46400,
        y_mm: 4835,
        z_mm: -1250,
    };
    peer.surface = SurfaceKind::Grass;
    snapshot(&mut client, vec![peer], 1);
    client.predict(
        2,
        Intent::Steer {
            dir_x: 100,
            dir_z: 0,
        },
    );
    for _ in 0..8 {
        if client.frame(0.05) {
            break;
        }
        assert_eq!(client.state().ui.sounds.step, None);
    }
    assert_eq!(
        client.state_mut().ui.sounds.step.take(),
        Some(SurfaceKind::Water)
    );
    let splash = client.state().zone.splashes[0];
    assert_eq!(splash.0, client.state().hero.local.pos);
    assert!(splash.1 > 0.);
    client.predict(3, Intent::Steer { dir_x: 0, dir_z: 0 });
    for _ in 0..8 {
        assert!(!client.frame(0.1));
    }
    assert_eq!(client.state().ui.sounds.step, None);
    assert!(
        client
            .state()
            .zone
            .splashes
            .iter()
            .all(|(_, age)| *age == 0.)
    );
    let mut state = client.state_mut();
    state.hero.local.pos = bevy_math::Vec3::new(-51., 5.075, -4.);
    state.zone.surface = SurfaceKind::Bridge;
    assert_eq!(crate::audio::surface(&state.view()), SurfaceKind::Wood);
}

#[test]
fn one_cast_and_one_impact_for_a_combined_heal_and_ward() {
    use proto::CombatLogEvent::{Healed, Shielded};
    let (mut client, _) = joined();
    let mut battle = crate::world_state::tests::encounter();
    client.receive(Reply::BattleUpdate(Some(battle.clone())), 0);
    battle.events = vec![
        Healed {
            unit: 0,
            amount: 22,
        },
        Shielded {
            unit: 0,
            amount: 10,
        },
    ];
    client.receive(Reply::BattleUpdate(Some(battle)), 0);
    let mut cues = vec![];
    for _ in 0..10 {
        client.frame(0.05);
        let sounds = std::mem::take(&mut client.state_mut().ui.sounds);
        if sounds.cast || sounds.impact != 0 {
            cues.push((sounds.cast, sounds.impact));
        }
    }
    // Both impact bits in the same frame and a single neutral affinity.
    assert_eq!(cues, [(true, 0), (false, (1 << 14) | (1 << 4) | (1 << 3))]);
}

#[test]
fn running_on_the_dais_emits_one_stone_cue_and_dust_on_each_plant() {
    use crate::{
        world_state::tests::{joined, snapshot},
        zone_view::{ISLE, descriptor},
    };
    use kernel::SurfaceKind;
    let (mut client, mut peer) = joined();
    peer.space = ISLE;
    peer.pos = descriptor(ISLE).default_spawn;
    peer.surface = SurfaceKind::Stone;
    snapshot(&mut client, vec![peer], 1);
    client.predict(
        2,
        Intent::Steer {
            dir_x: 100,
            dir_z: 0,
        },
    );
    let mut count = 0;
    for _ in 0..96 {
        let before = client.state().hero.local.phase;
        let step = client.frame(1. / 120.);
        let after = client.state().hero.local.phase;
        assert_eq!(
            step,
            (before < std::f32::consts::PI) != (after < std::f32::consts::PI)
        );
        let mut s = client.state_mut();
        assert_eq!(s.ui.sounds.step.take(), step.then_some(SurfaceKind::Stone));
        if step {
            count += 1;
            let track = s.zone.prints[0];
            assert!(track.dust && track.remaining > 0.85);
        }
    }
    assert_eq!(count, 3);
}
