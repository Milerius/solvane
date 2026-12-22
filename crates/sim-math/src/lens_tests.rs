use super::*;

const SPRING: Damping = Damping {
    omega: 2.0,
    dt: 0.25,
    decay: 0.5,
};

#[test]
fn a_lens_axis_follows_the_exact_critically_damped_step() {
    let axis = |state, goal, spring, span| spring_axis(state, goal, spring, span);
    let wide = [-10.0, 10.0];
    assert_eq!(axis([2.0, 3.0], 5.0, SPRING, wide), [3.125, 2.25]);
    // A closed span or goal wins over the spring, and speed stays bounded.
    assert_eq!(axis([2.0, 3.0], 50.0, SPRING, [0.0, 3.0]), [2.625, 1.25]);
    assert_eq!(axis([9.0, 40.0], 10.0, SPRING, wide), [10.0, 10.5]);
    assert_eq!(axis([0.0, 1.0e9], 0.0, SPRING, wide), [10.0, 100.0]);
    assert_eq!(axis([0.0, -1.0e9], 0.0, SPRING, wide), [-10.0, -100.0]);
    // A stalled tab integrates half a second, a stiff spring 20 rad/s.
    let stall = Damping {
        omega: 1.0e9,
        dt: 1.0e9,
        decay: 0.5,
    };
    assert_eq!(axis([1.0, 0.0], 0.0, stall, wide), [5.5, -100.0]);
    let rest = Damping {
        omega: -1.0,
        dt: -1.0,
        decay: 7.0,
    };
    assert_eq!(axis([1.0, 2.0], 0.0, rest, wide), [1.0, 2.0]);
}

#[test]
fn no_input_makes_the_lens_leave_its_span_or_lose_its_number() {
    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, 0.0];
    for a in odd {
        for b in odd {
            let spring = Damping {
                omega: a,
                dt: b,
                decay: a,
            };
            for goal in odd {
                let [pos, vel] = spring_axis([a, b], goal, spring, [-3.0, 4.0]);
                assert!((-3.0..=4.0).contains(&pos) && vel.is_finite());
            }
        }
    }
}

#[test]
fn the_fight_lens_bounds_every_axis_with_its_own_spring() {
    let still = Damping {
        dt: 0.0,
        decay: 1.0,
        ..SPRING
    };
    let lens = FightCamera {
        pos: [2.0, 4.0, 6.0, 20.0],
        vel: [3.0, 0.0, -3.0, 8.0],
    };
    let arena = [[0.0, 1.0, 5.0], [9.0, 8.0, 7.0]];
    let goal = [5.0, 2.0, 60.0, 90.0];
    let ground = lens.step(goal, [SPRING, still], arena);
    assert_eq!(ground.pos, [3.125, 3.5, 5.875, 20.0]);
    assert_eq!(ground.vel, [2.25, -1.0, -0.25, 8.0]);
    let zoom = lens.step(goal, [still, SPRING], arena);
    assert_eq!(zoom.pos, [2.0, 4.0, 6.0, 25.0]);
    assert_eq!(zoom.vel, [3.0, 0.0, -3.0, 10.0]);
}
