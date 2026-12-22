//! Follow the action without taking the lens from the player. All values
//! live in the shot, so each fight starts with a clean frame.
use super::{Camera, Vec3};

/// Farthest pan and tracking offset from the board center, in metres.
const REACH: f32 = 6.5;
/// Ignore smaller moves of the point of interest.
const DEAD_ZONE: f32 = 1.2;
/// Keep one point of interest for at least this long, unless the actor changes.
const DWELL: f32 = 0.45;
/// A manual pan stays for this long before it drains.
const HOLD: f32 = 3.;
const FOLLOW: f32 = 6.;
const ANSWER: f32 = 14.;

/// The accepted action on screen. The caller owns all combat rules.
#[derive(Clone, Copy)]
pub struct Action {
    pub center: Vec3,
    pub point: Vec3,
    pub actor: u8,
    pub aiming: bool,
    /// Jump instead of tweening.
    pub still: bool,
}

pub(super) struct Track {
    velocity: Vec3,
    pan: Vec3,
    // Held point of interest relative to the board center.
    focus: Vec3,
    actor: u8,
    age: f32,
    hold: f32,
    manual: bool,
    snap: bool,
    // Frozen base while a spell is armed.
    anchor: Option<Vec3>,
    pub(super) framing: bool,
    pub(super) aspect: f32,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            velocity: Vec3::ZERO,
            pan: Vec3::ZERO,
            focus: Vec3::ZERO,
            actor: 255,
            age: 0.,
            hold: 0.,
            manual: false,
            snap: false,
            anchor: None,
            framing: false,
            aspect: 1.6,
        }
    }
}

impl Camera {
    /// Zoomed out shows the whole board, so the frame barely moves.
    fn gain(&self) -> f32 {
        ((40. - self.target_distance) / 30.).clamp(0., 0.8)
    }

    /// True if a board point is clear of the top bar and the bottom console.
    pub fn framed(&self, p: Vec3) -> bool {
        let p = self.view_proj(self.shot.track.aspect).project_point3(p);
        p.x.abs() < 1. && p.y > -0.68 && p.y < 0.82
    }

    /// Set once per frame, before the presentation step.
    pub fn lens(&mut self, aspect: f32) {
        self.shot.track.aspect = aspect;
    }

    /// Exact critically damped step toward the action, equal at every frame
    /// rate. `covered` is asked once when the player arms a spell: either all
    /// targets are visible and the lens freezes, or it moves once to the center.
    pub fn fight(&mut self, action: Action, dt: f32, covered: impl FnOnce(&Self) -> bool) {
        if self.shot.flying {
            self.shot.track.velocity = Vec3::ZERO;
            return;
        }
        let gain = self.gain();
        if !action.aiming {
            self.shot.track.anchor = None;
        } else if self.shot.track.anchor.is_none() {
            let visible = covered(self);
            let base = if visible {
                self.target - self.shot.track.pan
            } else {
                action.center
            };
            self.shot.track.anchor = Some(base);
            self.shot.track.framing = !visible;
        }
        let track = &mut self.shot.track;
        track.age += dt;
        track.hold = if action.aiming {
            HOLD
        } else {
            (track.hold - dt).max(0.)
        };
        if track.hold == 0. && !track.manual {
            track.pan *= (-4. * dt).exp();
        }
        let point = action.point - action.center;
        let moved = point.distance_squared(track.focus) > DEAD_ZONE * DEAD_ZONE;
        if track.snap
            || (!track.manual && (action.actor != track.actor || (moved && track.age >= DWELL)))
        {
            track.focus = point;
            track.actor = action.actor;
            track.age = 0.;
        }
        let base = track.anchor.unwrap_or(action.center + track.focus * gain) + track.pan;
        let goal = action.center + (base - action.center).clamp_length_max(REACH);
        if action.still {
            self.target = goal;
            track.velocity = Vec3::ZERO;
        } else {
            let rate = if track.snap || track.hold > 0. {
                ANSWER
            } else {
                FOLLOW
            };
            let d = self.target - goal;
            let v = track.velocity + d * rate;
            let e = (-rate * dt).exp();
            self.target = goal + (d + v * dt) * e;
            track.velocity = (track.velocity - v * rate * dt) * e;
        }
        if self.target.distance_squared(goal) < 0.0025 {
            track.snap = false;
            track.framing = false;
        }
        self.follow(self.target, dt);
    }

    /// Pan by fractions of the visible height, so the ground follows a finger
    /// at every zoom. The next enemy action cannot steal the frame.
    pub fn pan(&mut self, right: f32, forward: f32) {
        let height = 2. * 17_f32.to_radians().tan() * self.distance;
        let (right, forward) = (right * height, forward * height / self.pitch.sin());
        let (s, c) = self.yaw.sin_cos();
        let step = Vec3::new(c * right - s * forward, 0., -s * right - c * forward);
        let track = &mut self.shot.track;
        track.pan = (track.pan + step).clamp_length_max(2. * REACH);
        track.hold = HOLD;
    }

    /// Return to the acting fighter now.
    pub fn recenter(&mut self) {
        let track = &mut self.shot.track;
        track.pan = Vec3::ZERO;
        track.hold = 0.;
        track.snap = true;
        track.anchor = None;
    }

    /// Hold a chosen fighter in the middle, then return to the action.
    pub fn look_at(&mut self, center: Vec3, p: Vec3) {
        let gain = self.gain();
        let track = &mut self.shot.track;
        let base = track.anchor.unwrap_or(center + track.focus * gain);
        track.pan = p - base;
        track.hold = HOLD;
    }

    /// Follow the acting fighter, or keep the frame where the player left it.
    pub fn track(&mut self, on: bool) {
        self.shot.track.manual = !on;
        if on {
            self.recenter();
        }
    }

    pub fn tracking(&self) -> bool {
        !self.shot.track.manual
    }

    /// Lens impulse. `follow` already drains the offset at 8 per second.
    pub fn kick(&mut self, amount: f32) {
        self.offset.y += amount;
    }
}

#[cfg(test)]
mod tests;
