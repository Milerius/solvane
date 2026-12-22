//! Consume the same two authenticated visits as the published-renderer smoke.
use super::*;
use std::collections::BTreeMap;

const VISITS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testing/protocol-models/tests/replay/spine_frames.txt"
));

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn packets(input: &str) -> Result<BTreeMap<&str, Reply>> {
    let mut replies = BTreeMap::new();
    for row in input.lines().skip(1) {
        let (key, hex) = row.split_once(' ').ok_or("missing frame name")?;
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert!(
            replies
                .insert(key, proto::decode_world_server(&bytes)?)
                .is_none()
        );
    }
    Ok(replies)
}

#[test]
fn gate_landing_and_delayed_public_snapshots_preserve_the_stride_and_lens() -> Result {
    for visit in VISITS.split('[').skip(1) {
        let frames = packets(visit)?;
        let Reply::Welcome { players, .. } = &frames["welcome"] else {
            return Err("missing welcome".into());
        };
        for flight in [1, 2] {
            let (mut client, _) = joined();
            client.receive(frames["welcome"].clone(), 0);
            let start = &frames[&*format!("{flight}-step-1")];
            client.receive(start.clone(), 1);
            assert_eq!(client.state().combat.seal, 1.);
            client.predict(
                1,
                Intent::Steer {
                    dir_x: 0,
                    dir_z: -1,
                },
            );
            for i in 2..=6 {
                let key = format!("{flight}-step-{i}");
                let Reply::Dungeon(Some(view)) = &frames[&*key] else {
                    return Err("missing step".into());
                };
                let pose = client.state().hero.local.pos;
                let focus = client.state().camera.target;
                client.receive(Reply::Dungeon(Some(view.clone())), i * 200);
                snapshot_tick(&mut client, players.clone(), 1, i);
                let state = client.state();
                assert_eq!(state.motion.steer, (0, -1));
                assert_eq!(state.camera.target, focus);
                assert_eq!(state.hero.local.pos, pose);
                assert_eq!(state.zone.space, view.space);
                let end = position(sim::spine::point(
                    seat(view, state.hero.local.id).ok_or("missing hero")?.0,
                ));
                assert!(end.y > pose.y);
                for frame in 1..=10_u8 {
                    client.frame(0.02);
                    let actual = client.state().hero.local.pos;
                    let fraction = f32::from(frame) * 0.1;
                    // A route may finish by centring on either outside lane.
                    let desired = pose.lerp(end, fraction);
                    assert!(
                        actual.distance(desired) < 0.001,
                        "{key}: {actual:?} {desired:?}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn victory_follows_from_the_combat_target_and_opens_one_gate() -> Result {
    for visit in VISITS.split('[').skip(1) {
        let frames = packets(visit)?;
        let (mut client, _) = joined();
        client.receive(frames["welcome"].clone(), 0);
        for stage in 1..=3 {
            client.receive(frames[&*format!("{stage}-floor")].clone(), 0);
            client.receive(frames[&*format!("{stage}-active")].clone(), 0);
            for _ in 0..15 {
                client.frame(0.05);
            }
            let target = client.state().camera.target;
            client.receive(frames[&*format!("{stage}-clear")].clone(), 0);
            assert_eq!(client.state().camera.target, target);
            assert_eq!(client.state().combat.seal, 0.);
            for _ in 0..11 {
                client.frame(0.05);
            }
            assert!((client.state().combat.seal - 0.5).abs() < 0.001);
            for _ in 0..12 {
                client.frame(0.05);
            }
            assert_eq!(client.state().combat.seal, 1.);
        }
    }
    Ok(())
}

#[test]
fn every_chamber_stages_four_five_then_six_bodies_on_free_floor() -> Result {
    use sim::spine;
    let (mut client, _) = joined();
    for visit in VISITS.split('[').skip(1) {
        let frames = packets(visit)?;
        for stage in 1..=3_u8 {
            let reply = frames[&*format!("{stage}-floor")].clone();
            let Reply::Dungeon(Some(room)) = &reply else {
                return Err("missing room".into());
            };
            client.receive(reply.clone(), 0);
            let staged = client.state().staged(1.);
            // The next chamber already shows its own bodies through the grille.
            for near in stage..=(stage + 1).min(3) {
                let count = staged.iter().filter(|b| b.stage == near).count();
                assert_eq!(count, usize::from(near + 3), "{near} from {stage}");
            }
            assert!(
                staged
                    .iter()
                    .all(|b| (stage..=stage + 1).contains(&b.stage))
            );
            for (i, a) in staged.iter().enumerate() {
                let on_floor = (-48..=6).any(|z| {
                    (-7..=7).any(|x| {
                        let p = kernel::CellCoord::new(x, z);
                        p != spine::EXIT
                            && spine::walkable(p, room.belfry(), 3)
                            && position(spine::point(p)).distance(a.pos) < 1e-3
                    })
                });
                assert!(on_floor, "{stage} {i}");
                assert!(staged[..i].iter().all(|b| b.pos.distance(a.pos) > 0.9));
            }
            let fighters: Vec<_> = staged
                .iter()
                .filter(|b| b.fights)
                .map(|b| (b.kind as u8, b.pos))
                .collect();
            let real: Vec<_> = room
                .pack
                .iter()
                .map(|p| (p.0, position(spine::point(p.1))))
                .collect();
            assert_eq!(fighters, real);
        }
        // A cleared chamber stages only what waits ahead, the last one nobody.
        client.receive(frames["3-clear"].clone(), 0);
        assert!(client.state().staged(1.).is_empty());
    }
    client.receive(Reply::Dungeon(None), 0);
    assert!(client.state().staged(1.).is_empty());
    Ok(())
}

#[test]
fn sleepers_wake_within_four_and_a_half_metres_and_face_the_hero_without_a_jump() -> Result {
    let (mut client, _) = joined();
    let visit = VISITS.split('[').nth(1).ok_or("missing visit")?;
    client.receive(packets(visit)?["3-floor"].clone(), 0);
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
    Ok(())
}
