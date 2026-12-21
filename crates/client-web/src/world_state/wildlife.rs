//! Fixed homes in world space. Only the presentation clock advances these paths.
use super::{ActiveZoneState, HudState, Vec3, schedule::Prediction};
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use std::f32::consts::TAU;

#[derive(Component, Clone, Copy)]
#[repr(u8)]
pub(super) enum WildlifeKind {
    Butterfly,
    Dragonfly,
    SkyBird,
    BrookFish,
}

#[derive(Component)]
pub(super) struct AmbientWander {
    home: Vec3,
    radius: f32,
    phase: f32,
    speed: f32,
}
#[derive(Component)]
pub(super) struct WingFlap {
    frequency: f32,
    phase: f32,
    amplitude: f32,
}
#[derive(Component)]
pub(super) struct OrbitFlight {
    center: Vec3,
    radius: f32,
    altitude: f32,
    angular_velocity: f32,
    phase: f32,
}
#[derive(Component)]
pub(super) struct SwimPath {
    center: Vec3,
    radii: Vec3,
    phase: f32,
    tail: f32,
    gold: bool,
}

pub(super) fn populate(world: &mut World) {
    use WildlifeKind::{BrookFish, Butterfly, Dragonfly, SkyBird};
    let beds = [
        (-64., 8., 46.),
        (-60., 8., 41.),
        (-53.65, 8., 49.36),
        (-50., 6., -49.),
        (-52., 6.27, -60.),
        (-39., 6., -38.),
        (-46., 4.61, -4.),
        (-62., 4.61, -2.),
        (-35., 4.61, 8.),
        (-70., 4.61, -5.),
    ];
    for i in 0..20_u8 {
        let (x, y, z) = beds[usize::from(i % 10)];
        let phase = f32::from(i) * 2.39996;
        let brook = i % 10 >= 6;
        world.spawn((
            if brook { Dragonfly } else { Butterfly },
            AmbientWander {
                home: Vec3::new(x, y + 0.93, z),
                radius: 1.75 + 0.52 * phase.sin(),
                phase,
                speed: if brook { 0.93 } else { 0.51 },
            },
            WingFlap {
                frequency: if brook { 48. } else { 27. },
                phase,
                amplitude: 0.87,
            },
        ));
    }
    for i in 0..6_u8 {
        let (x, z) = [
            (-74., -4.),
            (-35., 20.),
            (-63., 41.),
            (-54., -45.),
            (58., 48.),
            (-68., -6.),
        ][usize::from(i)];
        let k = f32::from(i);
        world.spawn((
            SkyBird,
            OrbitFlight {
                center: Vec3::new(x, 0., z),
                radius: 7. + k,
                altitude: 9.5 + 0.72 * k,
                angular_velocity: 0.32 + 0.02 * k,
                phase: k * 1.6,
            },
            WingFlap {
                frequency: 4. + k * 0.2,
                phase: k,
                amplitude: 0.52,
            },
        ));
    }
    for i in 0..10_u8 {
        let (x, z, rx, rz) = match i {
            0..=4 => (-63., -4., 4.6, 3.8),
            5..=7 => (-45.5, -4.4, 2.1, 0.65),
            _ => (-35., 6., 0.74, 2.9),
        };
        let k = f32::from(i);
        world.spawn((
            BrookFish,
            SwimPath {
                center: Vec3::new(x, 4.46, z),
                radii: Vec3::new(rx, 0.045, rz) * (0.84 + 0.16 * k.cos()),
                phase: k * 2.39,
                tail: k,
                gold: i % 2 == 0,
            },
        ));
    }
}

type Wildlife<'a> = (
    &'a WildlifeKind,
    Option<&'a mut AmbientWander>,
    Option<&'a mut WingFlap>,
    Option<&'a mut OrbitFlight>,
    Option<&'a mut SwimPath>,
);

pub(super) fn step_ambient_wildlife(
    clock: Res<Prediction>,
    ui: Res<HudState>,
    mut zone: ResMut<ActiveZoneState>,
    mut animals: Query<Wildlife>,
) {
    let Some(dt) = clock.into_inner().elapsed else {
        return;
    };
    let dt = if ui.into_inner().reduced_motion {
        0.
    } else {
        dt
    };
    // Keep phase continuity while away, but only project island sprites on the island.
    let visible = crate::zone_view::island(zone.space);
    if dt == 0. && visible && !zone.wildlife.is_empty() {
        return;
    }
    if !zone.wildlife.is_empty() {
        zone.wildlife.clear();
    }
    if dt == 0. && !visible {
        return;
    }
    for (&kind, wander, wing, orbit, swim) in &mut animals {
        let mut beat = 0.;
        let mut gold = false;
        if let Some(mut w) = wing {
            w.phase = (w.phase + dt * w.frequency) % TAU;
            if visible {
                beat = w.amplitude * w.phase.sin();
            }
        }
        let (p, direction) = if let Some(mut w) = wander {
            w.phase = (w.phase + dt * w.speed) % TAU;
            if !visible {
                continue;
            }
            let a = w.phase;
            let (s, c) = a.sin_cos();
            (
                w.home
                    + Vec3::new(
                        w.radius * s,
                        0.33 * (a * 5.).sin(),
                        w.radius * 0.61 * (a * 2.).cos(),
                    ),
                Vec2::new(c, -1.22 * (2. * a).sin()).normalize_or_zero(),
            )
        } else if let Some(mut o) = orbit {
            o.phase = (o.phase + dt * o.angular_velocity) % TAU;
            if !visible {
                continue;
            }
            let (s, c) = o.phase.sin_cos();
            beat *= c.max(0.);
            (
                o.center + Vec3::new(o.radius * s, o.altitude + s * 0.85, o.radius * c),
                Vec2::new(c, -s),
            )
        } else if let Some(mut fish) = swim {
            fish.phase = (fish.phase + dt * 0.94 / fish.radii.x.max(fish.radii.z)) % TAU;
            fish.tail = (fish.tail + dt * 8.) % TAU;
            if !visible {
                continue;
            }
            beat = fish.tail.sin();
            gold = fish.gold;
            let (s, c) = fish.phase.sin_cos();
            let r = fish.radii;
            (
                fish.center + Vec3::new(s, (fish.phase * 3.).sin(), c) * r,
                Vec2::new(r.x * c, -r.z * s).normalize(),
            )
        } else {
            continue;
        };
        zone.wildlife
            .push(p.extend(f32::from(kind as u8)).to_array());
        zone.wildlife
            .push([direction.x, direction.y, beat, f32::from(gold)]);
    }
}

#[cfg(test)]
#[test]
fn animals_advance_while_the_hero_stands_still() {
    use super::tests::{joined, snapshot};
    let (mut client, mut peer) = joined();
    peer.space = crate::zone_view::ISLE;
    peer.pos = sim_core::dawnbreak_map::SPAWN_POS;
    snapshot(&mut client, vec![peer], 1);
    client.frame(0.);
    let before = client.state().zone.wildlife.clone();
    client.frame(0.1);
    assert_eq!(client.state().hero.local.speed, 0.);
    let mut counts = [0; 4];
    for (a, b) in before
        .as_chunks::<2>()
        .0
        .iter()
        .zip(client.state().zone.wildlife.as_chunks::<2>().0)
    {
        assert_ne!(a[0], b[0]);
        let id = [0., 1., 2., 3.]
            .iter()
            .position(|&id| (id - a[0][3]).abs() < 0.01)
            .unwrap();
        counts[id] += 1;
        if id == 3 {
            assert!(b[0][1] < 4.61);
        }
    }
    assert_eq!(counts, [12, 8, 6, 10]);
}

#[cfg(test)]
#[test]
fn fish_complete_their_circuits_below_water_without_crossing_banks() {
    use crate::{camera::millimeters, zone_view::ISLE};
    let (mut client, mut p) = super::tests::joined();
    p.space = ISLE;
    p.pos = sim_core::dawnbreak_map::SPAWN_POS;
    super::tests::snapshot(&mut client, vec![p], 1);
    // The slowest fish completes a circuit in slightly under 31 seconds.
    for _ in 0..320 {
        client.frame(0.1);
        for [[x, y, z, kind], _] in client.state().zone.wildlife.as_chunks::<2>().0 {
            if *kind > 2.5 {
                assert!(*y < 4.61);
                assert_eq!(
                    sim_core::FreeWorldMap::surface_at_mm(ISLE, millimeters(*x), millimeters(*z)),
                    kernel::SurfaceKind::Water
                );
            }
        }
    }
}
