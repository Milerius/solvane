//! The fight lens: one critically damped spring per axis, then a hard bound.

/// Closest fight distance in metres.
pub const MIN_FIGHT_DIST: f32 = 14.0;
/// Farthest fight distance in metres.
pub const MAX_FIGHT_DIST: f32 = 36.0;
/// Fastest lens in metres per second. A cut across a whole board stays below it.
const MAX_SPEED: f32 = 400.0;
/// Longest frame in seconds and stiffest spring in radians per second.
const MAX_FRAME: f32 = 0.5;
const MAX_OMEGA: f32 = 20.0;

/// Ground target (x, y, z) and eye distance, with the velocity of each.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FightCamera {
    /// Metres. The last axis is the eye distance.
    pub pos: [f32; 4],
    /// Metres per second.
    pub vel: [f32; 4],
}

/// One frame of a spring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Damping {
    /// Natural frequency in radians per second.
    pub omega: f32,
    /// Seconds.
    pub dt: f32,
    /// `exp(-omega * dt)`, evaluated by the caller.
    pub decay: f32,
}

// `max` drops a NaN operand, so the result is a number for every input.
const fn bound(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

/// Exact critically damped step of one axis, equal at every frame rate. The
/// result is finite and `lo <= position <= hi` for every input, including NaN
/// and infinity, because no unbounded number enters the arithmetic.
#[must_use]
pub const fn spring_axis(
    [pos, vel]: [f32; 2],
    goal: f32,
    spring: Damping,
    [lo, hi]: [f32; 2],
) -> [f32; 2] {
    let omega = bound(spring.omega, 0.0, MAX_OMEGA);
    let dt = bound(spring.dt, 0.0, MAX_FRAME);
    let decay = bound(spring.decay, 0.0, 1.0);
    let vel = bound(vel, -MAX_SPEED, MAX_SPEED);
    let aim = bound(goal, lo, hi);
    let gap = bound(pos, lo, hi) - aim;
    let push = vel + gap * omega;
    [
        bound(aim + (gap + push * dt) * decay, lo, hi),
        bound((vel - push * omega * dt) * decay, -MAX_SPEED, MAX_SPEED),
    ]
}

impl FightCamera {
    /// One frame. `lo` and `hi` are the padded arena box in metres.
    #[must_use]
    pub const fn step(
        self,
        goal: [f32; 4],
        [ground, zoom]: [Damping; 2],
        [lo, hi]: [[f32; 3]; 2],
    ) -> Self {
        let [x, y, z, d] = self.pos;
        let [vx, vy, vz, vd] = self.vel;
        let [x, vx] = spring_axis([x, vx], goal[0], ground, [lo[0], hi[0]]);
        let [y, vy] = spring_axis([y, vy], goal[1], ground, [lo[1], hi[1]]);
        let [z, vz] = spring_axis([z, vz], goal[2], ground, [lo[2], hi[2]]);
        let [d, vd] = spring_axis([d, vd], goal[3], zoom, [MIN_FIGHT_DIST, MAX_FIGHT_DIST]);
        Self {
            pos: [x, y, z, d],
            vel: [vx, vy, vz, vd],
        }
    }
}
