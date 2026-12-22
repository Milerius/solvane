//! Proofs for the shipped fight lens step, compiled only by Kani.
//! Position, velocity, goal and spring are arbitrary bit patterns, NaN and
//! infinity included. Kani also rejects a NaN in any intermediate result.
use super::*;

/// World coordinates stay within a thousand kilometres.
const WORLD: f32 = 1.0e6;

fn damping() -> Damping {
    Damping {
        omega: kani::any(),
        dt: kani::any(),
        decay: kani::any(),
    }
}

fn span() -> [f32; 2] {
    let [lo, hi]: [f32; 2] = kani::any();
    kani::assume(-WORLD <= lo && lo <= hi && hi <= WORLD);
    [lo, hi]
}

fn camera() -> FightCamera {
    FightCamera {
        pos: kani::any(),
        vel: kani::any(),
    }
}

// The axis contract, used by `step` for all four axes.
#[kani::proof]
fn a_spring_axis_is_finite_and_never_leaves_its_span() {
    let [lo, hi] = span();
    let [pos, vel] = spring_axis(kani::any(), kani::any(), damping(), [lo, hi]);
    assert!(pos.is_finite() && vel.is_finite());
    assert!(lo <= pos && pos <= hi);
}

#[kani::proof]
#[kani::solver(kissat)]
fn fight_camera_step_keeps_the_target_in_the_padded_arena() {
    let [[ax, bx], [ay, by], [az, bz]] = [span(), span(), span()];
    let next = camera().step(
        kani::any(),
        [damping(), damping()],
        [[ax, ay, az], [bx, by, bz]],
    );
    let [x, y, z, _] = next.pos;
    assert!(ax <= x && x <= bx && ay <= y && y <= by && az <= z && z <= bz);
}

#[kani::proof]
fn fight_camera_step_keeps_the_zoom_range_and_finite_numbers() {
    let next = camera().step(kani::any(), [damping(), damping()], [[0.0; 3], [12.0; 3]]);
    let [x, y, z, d] = next.pos;
    let [vx, vy, vz, vd] = next.vel;
    assert!(x.is_finite() && y.is_finite() && z.is_finite() && d.is_finite());
    assert!(vx.is_finite() && vy.is_finite() && vz.is_finite() && vd.is_finite());
    assert!(MIN_FIGHT_DIST <= d && d <= MAX_FIGHT_DIST);
}

// Negative control: a goal that skips the bound does leave the zoom range.
#[kani::proof]
#[kani::should_panic]
fn an_unbounded_goal_would_leave_the_zoom_range() {
    let goal: f32 = kani::any();
    kani::assume(goal.is_finite());
    assert!((MIN_FIGHT_DIST..=MAX_FIGHT_DIST).contains(&goal));
}
