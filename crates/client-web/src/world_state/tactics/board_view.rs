//! How the player reads the board, and the four numbers that carry it to both
//! renderers. The two choices outlive a fight. The veil eases around it.
use super::{BattleSnapshot, Vec3, arena_center};
use bevy_math::Vec4;

/// Seconds for the surroundings to dim or return.
const DIM: f32 = 0.5;
/// Seconds for an occluder to fade out, then to come back.
const FADE: f32 = 1.;
const RESTORE: f32 = 0.05;
/// Radius in metres of the window around a covered fighter.
const XRAY: f32 = 1.15;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum TacticalMode {
    /// The real ground under translucent tiles.
    #[default]
    Scenic,
    /// The real ground with strong outlines and obstacle borders.
    Semi,
    /// A plain two-tone board.
    Full,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum OcclusionMode {
    #[default]
    Ghost,
    Hidden,
    Opaque,
}

#[derive(Default)]
pub struct BoardView {
    pub tactical: TacticalMode,
    pub occlusion: OcclusionMode,
    // Linear progress of the dimming, and one minus the occluder opacity.
    dim: f32,
    veil: f32,
    center: Vec3,
    /// The mask of the last board. It outlives the fight until the veil lifts.
    /// The three free lanes of each layer belong to the covered fighters.
    pub rows: [f32; 32],
}

impl BoardView {
    pub fn cycle_tactical(&mut self) {
        self.tactical = match self.tactical {
            TacticalMode::Scenic => TacticalMode::Semi,
            TacticalMode::Semi => TacticalMode::Full,
            TacticalMode::Full => TacticalMode::Scenic,
        };
    }

    pub fn cycle_occlusion(&mut self) {
        self.occlusion = match self.occlusion {
            OcclusionMode::Ghost => OcclusionMode::Hidden,
            OcclusionMode::Hidden => OcclusionMode::Opaque,
            OcclusionMode::Opaque => OcclusionMode::Ghost,
        };
    }

    pub(super) fn hold(&mut self, b: &BattleSnapshot) {
        // Thirteen exact bitfields per layer, padded to four vec4s.
        for i in 0..13 {
            self.rows[i] = f32::from(b.walkable_mask[i] | b.pillar_mask[i] | b.pit_mask[i]);
            self.rows[i + 16] = f32::from(b.pit_mask[i]);
        }
        self.center = arena_center(b);
    }

    /// One frame. `shown` lasts as long as the board, `live` ends with the last
    /// blow, so the room is bright again behind the victory banner.
    pub fn step(&mut self, shown: bool, live: bool, dt: f32, still: bool) {
        // Long enough to finish every ramp in one step.
        let dt = if still { FADE } else { dt };
        let veil = match self.occlusion {
            _ if !shown => 0.,
            OcclusionMode::Ghost => 0.6,
            OcclusionMode::Hidden => 1.,
            OcclusionMode::Opaque => 0.,
        };
        self.dim = toward(self.dim, f32::from(live), dt / DIM);
        let rate = if veil > self.veil {
            veil / FADE
        } else {
            1. / RESTORE
        };
        self.veil = toward(self.veil, veil, dt * rate);
    }

    /// Board centre. The last component is one with a board, zero without one
    /// and minus one while the light returns. A retired pit never opens the ground.
    pub fn arena(&self, shown: bool) -> Vec4 {
        if shown {
            self.center.extend(1.)
        } else if self.dim > 0. || self.veil > 0. {
            self.center.extend(-1.)
        } else {
            Vec4::ZERO
        }
    }

    /// The `combat_fx` lane: exterior dimming, occluder opacity, tactical mode
    /// and the radius of the window around a covered fighter in metres. The
    /// window also follows a hero who walks through a dungeon.
    pub fn lane(&self, shown: bool, walking: bool) -> [f32; 4] {
        let t = self.dim;
        [
            t * t * (3. - 2. * t),
            1. - self.veil,
            if shown {
                f32::from(self.tactical as u8)
            } else {
                0.
            },
            if shown || walking { XRAY } else { 0. },
        ]
    }
}

fn toward(from: f32, to: f32, step: f32) -> f32 {
    from + (to - from).max(-step).min(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(view: &BoardView, shown: bool, walking: bool, want: [f32; 4]) {
        let lane = view.lane(shown, walking);
        assert!(
            lane.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-5),
            "{lane:?} {want:?}"
        );
    }

    #[test]
    fn ramps_reverse_restore_and_snap_for_reduced_motion() {
        let mut v = BoardView::default();
        close(&v, false, false, [0., 1., 0., 0.]);
        v.step(true, true, 0.25, false);
        close(&v, true, false, [0.5, 0.85, 0., 1.15]);
        v.step(true, true, 0.25, false);
        close(&v, true, false, [1., 0.7, 0., 1.15]);
        v.step(true, true, 0.5, false);
        close(&v, true, false, [1., 0.4, 0., 1.15]);
        // The room is bright behind the banner while the board is still up.
        v.step(true, false, 0.5, false);
        close(&v, true, false, [0., 0.4, 0., 1.15]);
        v.step(true, true, 1., false);
        v.step(false, false, 0.05, false);
        close(&v, false, false, [0.972, 1., 0., 0.]);
        assert!((v.arena(false).w + 1.).abs() < 1e-6);
        v.step(false, false, 0.45, false);
        close(&v, false, true, [0., 1., 0., 1.15]);
        assert_eq!(v.arena(false), Vec4::ZERO);
        v.step(true, true, 0., true);
        close(&v, true, false, [1., 0.4, 0., 1.15]);
        v.step(false, false, 0., true);
        close(&v, false, true, [0., 1., 0., 1.15]);
    }

    #[test]
    fn both_choices_cycle_and_outlive_the_fight() {
        let mut v = BoardView::default();
        for style in [1., 2., 0., 1.] {
            v.cycle_tactical();
            close(&v, true, false, [0., 1., style, 1.15]);
        }
        for alpha in [0., 1., 0.4] {
            v.cycle_occlusion();
            v.step(true, true, 1., false);
            close(&v, true, false, [1., alpha, 1., 1.15]);
        }
        v.step(false, false, 1., false);
        close(&v, false, false, [0., 1., 0., 0.]);
        assert_eq!(
            (v.tactical, v.occlusion),
            (TacticalMode::Semi, OcclusionMode::Ghost)
        );
    }
}
