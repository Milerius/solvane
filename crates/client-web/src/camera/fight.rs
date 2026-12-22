//! The fight lens. One state picks the goal, one proven spring moves there.
//! All values live in the shot, so each fight starts with a clean frame.
use super::{Camera, Vec2, Vec3};
use sim_math::{Damping, FightCamera};

/// CSS pixels covered by the turn order (right), the console and the header.
const RIGHT: f32 = 88.;
const BOTTOM: f32 = 110.;
const TOP: f32 = 56.;
/// Half the vertical field of view.
const HALF_FOV: f32 = 17_f32.to_radians();
/// Room around the walkable tiles, in metres.
const PAD: f32 = 1.25;
/// The tallest fighter that stands on a tile, in metres.
const HEAD: f32 = 1.65;
/// Spring rates in radians per second.
const TIGHT: f32 = 10.;
const SOFT: f32 = 4.5;
const ZOOM: f32 = 8.5;
/// Half size of the soft box in CSS pixels.
const BOX: Vec2 = Vec2::new(80., 45.);
/// Seconds on the impact of a spell before the lens returns to the actor.
const BEAT: f32 = 0.65;

/// Who owns the lens. The order is the browser contract.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum FightCameraMode {
    /// The whole bubble and both teams between the HUD panels.
    #[default]
    Placement,
    /// The weighted centre of all living fighters.
    Intelligent,
    /// Locked on the fighter that acts.
    CenterActive,
    /// The player holds the lens. Only `recenter` gives it back.
    ManualDrag,
}

/// The fight as shown in this frame. The caller owns all combat rules.
#[derive(Clone, Copy)]
pub struct Shot<'a> {
    /// Shown position of each living fighter, and true for an ally.
    pub living: &'a [(Vec3, bool)],
    /// Index of the living fighter that acts or walks.
    pub focus: Option<usize>,
    /// Caster and target cell while a spell is on screen.
    pub cast: Option<[Vec3; 2]>,
    pub placement: bool,
    /// Jump instead of tweening.
    pub still: bool,
}

pub(super) struct Track {
    mode: FightCameraMode,
    velocity: [f32; 4],
    // Goal while the player holds the lens.
    hold: Vec3,
    cast: Option<[Vec3; 2]>,
    impact: Vec3,
    beat: f32,
    // Follow profile chosen by the player: 0 tight, 1 soft, 2 locked.
    profile: u8,
    placement: bool,
    // Still the opening frame: it is the fit itself, with no spring.
    pub(super) fitted: bool,
    tiles: Vec<Vec3>,
    bounds: [Vec3; 2],
    view: Vec2,
    // Metres and age in seconds of the last heavy blow.
    pub(super) jolt: Vec2,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            mode: FightCameraMode::Placement,
            velocity: [0.; 4],
            hold: Vec3::ZERO,
            cast: None,
            impact: Vec3::ZERO,
            beat: 0.,
            profile: 0,
            placement: false,
            fitted: true,
            tiles: Vec::new(),
            bounds: [Vec3::splat(-1e6), Vec3::splat(1e6)],
            view: Vec2::new(1600., 1000.),
            jolt: Vec2::ZERO,
        }
    }
}

/// Weighted centre of the living fighters. Allies weigh 12 and monsters 10. The
/// acting fighter weighs as much as `n` of its kind, about half of the total.
/// `beat` stands in for its position while its spell lands.
pub fn centroid(living: &[(Vec3, bool)], focus: Option<usize>, beat: Option<Vec3>) -> Option<Vec3> {
    let n: f32 = living.iter().map(|_| 1.).sum();
    let mut sum = Vec3::ZERO;
    let mut total = 0.;
    for (i, &(pos, ally)) in living.iter().enumerate() {
        let base = if ally { 12. } else { 10. };
        let (pos, weight) = if focus == Some(i) {
            (beat.unwrap_or(pos), base * n)
        } else {
            (pos, base)
        };
        sum += pos * weight;
        total += weight;
    }
    (total > 0.).then(|| sum / total)
}

impl Camera {
    /// Set once per frame, before the presentation step. CSS pixels.
    pub fn lens(&mut self, width: f32, height: f32) {
        self.shot.track.view = Vec2::new(width.max(1.), height.max(1.));
    }

    /// The tiles of the current board. A dungeon can move on to its next room
    /// inside one fight, so this follows every snapshot.
    pub fn board(&mut self, tiles: Vec<Vec3>) {
        let track = &mut self.shot.track;
        if let Some(&first) = tiles.first() {
            let (mut lo, mut hi) = (first, first);
            for &p in &tiles {
                lo = lo.min(p);
                hi = hi.max(p);
            }
            track.bounds = [lo - 0.5 - PAD, hi + 0.5 + PAD];
        }
        track.tiles = tiles;
    }

    /// World metres of one CSS pixel at the target: across, then into the board.
    fn grain(&self) -> Vec2 {
        let view = self.shot.track.view;
        let across = 2. * HALF_FOV.tan() * self.distance / view.min_element();
        // `view_proj` widens the frame on a screen that is taller than wide.
        Vec2::new(across, across / self.pitch.sin())
    }

    fn axes(&self) -> [Vec3; 2] {
        let (s, c) = self.yaw.sin_cos();
        [Vec3::new(c, 0., -s), Vec3::new(-s, 0., -c)]
    }

    /// The closest lens that shows every tile corner and every standing fighter
    /// between the HUD panels, solved in closed form for the current orbit.
    /// Moving the aim balances near against far, so neither wastes the screen.
    fn bubble(&self) -> (Vec3, f32) {
        let track = &self.shot.track;
        let [lo, hi] = track.bounds;
        let center = (lo + hi) * 0.5;
        let free = (Vec2::ONE - Vec2::new(RIGHT, BOTTOM + TOP) / track.view).max(Vec2::splat(0.2));
        let slope = Vec2::splat(track.view.min_element() / HALF_FOV.tan()) / (track.view * free);
        let [right, ahead] = self.axes();
        let (sin, cos) = self.pitch.sin_cos();
        let up = Vec3::Y * cos + ahead * sin;
        let back = Vec3::Y * sin - ahead * cos;
        let mut edge = [f32::MIN; 4];
        let corners = [
            Vec3::new(-0.5, 0., -0.5),
            Vec3::new(-0.5, 0., 0.5),
            Vec3::new(0.5, 0., -0.5),
            Vec3::new(0.5, 0., 0.5),
            Vec3::Y * HEAD,
        ];
        for tile in &track.tiles {
            for corner in corners {
                let p = *tile + corner - center;
                let (depth, x, y) = (p.dot(back), slope.x * p.dot(right), slope.y * p.dot(up));
                for (edge, need) in
                    edge.iter_mut()
                        .zip([depth + x, depth - x, depth + y, depth - y])
                {
                    *edge = edge.max(need);
                }
            }
        }
        let [east, west, north, south] = edge;
        let toward = (south - north) / (2. * slope.y * sin);
        let side = (east - west) / (2. * slope.x);
        let far = f32::midpoint(east, west).max(f32::midpoint(north, south)) - toward * cos;
        (center - ahead * toward + right * side, far.clamp(18., 34.))
    }

    /// One frame of the lens: pick the goal of the current state, then take one
    /// critically damped step. Nothing dwells, and nothing smooths it twice.
    pub fn fight(&mut self, shot: Shot, dt: f32) {
        if self.shot.flying {
            self.shot.track.velocity = [0.; 4];
            return;
        }
        let dt = dt.clamp(0., 0.5);
        let view = self.shot.track.view;
        // Centre the free part of the canvas, not the canvas.
        self.target_offset = Vec2::new(-RIGHT, BOTTOM - TOP) / view;
        self.ease(if shot.still {
            1.
        } else {
            1. - (-8. * dt).exp()
        });
        let (aim, fit) = self.bubble();
        let track = &mut self.shot.track;
        track.placement = shot.placement;
        track.mode = match track.mode {
            FightCameraMode::ManualDrag => FightCameraMode::ManualDrag,
            _ if shot.placement => FightCameraMode::Placement,
            _ if track.profile == 2 => FightCameraMode::CenterActive,
            _ => FightCameraMode::Intelligent,
        };
        track.beat -= dt;
        if shot.cast != track.cast {
            track.cast = shot.cast;
            if let Some([from, to]) = shot.cast {
                track.beat = BEAT;
                track.impact = from.lerp(to, 0.4);
            }
        }
        let beat = (track.beat > 0.).then_some(track.impact);
        let mut omega = TIGHT;
        let goal = match track.mode {
            FightCameraMode::Placement => aim,
            FightCameraMode::ManualDrag => track.hold,
            FightCameraMode::CenterActive => beat
                .or_else(|| Some(shot.living.get(shot.focus?)?.0))
                .unwrap_or(self.target),
            FightCameraMode::Intelligent => {
                let goal = centroid(shot.living, shot.focus, beat).unwrap_or(self.target);
                if track.profile == 1 && !track.fitted {
                    omega = SOFT;
                    self.soften(goal)
                } else {
                    goal
                }
            }
        };
        let track = &mut self.shot.track;
        if track.fitted {
            self.offset = self.target_offset;
            self.target_distance = fit;
        }
        let cut = shot.still || track.fitted;
        track.fitted &= track.mode == FightCameraMode::Placement;
        let spring = |omega: f32| Damping {
            omega,
            dt,
            decay: if cut { 0. } else { (-omega * dt).exp() },
        };
        let Vec3 { x, y, z } = self.target;
        let next = FightCamera {
            pos: [x, y, z, self.distance],
            vel: track.velocity,
        }
        .step(
            [goal.x, goal.y, goal.z, self.target_distance],
            [spring(omega), spring(ZOOM)],
            track.bounds.map(|p| p.to_array()),
        );
        let [x, y, z, distance] = next.pos;
        self.target = Vec3::new(x, y, z);
        self.distance = distance;
        track.velocity = next.vel;
    }

    /// Hold still while the goal stays inside a box in the middle of the screen.
    fn soften(&self, goal: Vec3) -> Vec3 {
        let gap = goal - self.target;
        let size = BOX * self.grain();
        let axes = self.axes();
        let mut soft = self.target + Vec3::Y * gap.y;
        for (axis, size) in axes.into_iter().zip(size.to_array()) {
            let d = gap.dot(axis);
            soft += axis * (d - d.max(-size).min(size));
        }
        soft
    }

    /// Pan by fractions of the visible height, so the ground stays under the
    /// pointer at every zoom. No turn takes the lens back.
    pub fn pan(&mut self, right: f32, forward: f32) {
        let step = Vec2::new(right, forward) * self.grain() * self.shot.track.view.y;
        let [across, ahead] = self.axes();
        let track = &mut self.shot.track;
        let [lo, hi] = track.bounds;
        self.target = (self.target + across * step.x + ahead * step.y)
            .max(lo)
            .min(hi);
        track.velocity = [0.; 4];
        self.look_at(self.target);
    }

    /// Hold a chosen point, and keep it.
    pub fn look_at(&mut self, p: Vec3) {
        let track = &mut self.shot.track;
        track.hold = p;
        track.mode = FightCameraMode::ManualDrag;
        track.fitted = false;
    }

    /// Give the lens back. It glides to the action, or to the opening frame.
    pub fn recenter(&mut self) {
        self.release(self.shot.track.placement);
    }

    pub(super) fn release(&mut self, whole: bool) {
        if whole {
            self.target_distance = self.bubble().1;
        }
        self.shot.track.mode = FightCameraMode::Intelligent;
    }

    /// 0 follows the fight closely, 1 leaves a soft box, 2 locks on the actor.
    pub fn profile(&mut self, code: u8) {
        self.shot.track.profile = code;
    }

    pub fn fight_mode(&self) -> FightCameraMode {
        self.shot.track.mode
    }

    /// Start a damped vertical jolt of at most 0.14 m, or let the last one fade.
    pub fn shake(&mut self, metres: f32, dt: f32, still: bool) {
        self.shot.track.jolt = if still {
            Vec2::ZERO
        } else if metres > 0. {
            Vec2::new(metres.min(0.14), 0.)
        } else {
            self.shot.track.jolt + Vec2::Y * dt
        };
    }

    /// Exactly zero from 180 ms, so a resting lens never drifts.
    pub(crate) fn lift(&self) -> f32 {
        let left = 1. - self.shot.track.jolt.y / 0.18;
        if left <= 0. {
            return 0.;
        }
        self.shot.track.jolt.x * left * left * (16. * (1. - left)).sin()
    }
}

#[cfg(test)]
mod tests;
