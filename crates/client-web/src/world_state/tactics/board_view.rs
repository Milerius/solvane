//! How the player reads the board, and the four numbers that carry it to both
//! renderers. The two choices outlive a fight. The veil eases around it.
use super::{BattleSnapshot, Cell, tile};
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
    shown: bool,
    // The mask of the last board. It outlives the fight until the veil lifts.
    center: Vec4,
    rows: [f32; 32],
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

    pub(super) fn hold(&mut self, battle: Option<&BattleSnapshot>) {
        if let Some(b) = battle {
            // Thirteen exact bitfields per layer, padded to four vec4s.
            for i in 0..13 {
                self.rows[i] = f32::from(b.walkable_mask[i] | b.pillar_mask[i] | b.pit_mask[i]);
                self.rows[i + 16] = f32::from(b.pit_mask[i]);
            }
            self.center = tile(b, Cell::new(6, 6)).extend(1.);
        } else {
            // The pits of a finished board must not open the live ground.
            self.rows[16..].fill(0.);
        }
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
        self.shown = shown;
        self.dim = toward(self.dim, f32::from(live), dt / DIM);
        let rate = if veil > self.veil {
            veil / FADE
        } else {
            1. / RESTORE
        };
        self.veil = toward(self.veil, veil, dt * rate);
    }

    /// Board centre and mask. The last component is zero without a board, one
    /// with a board and two on the plain one.
    pub fn arena(&self, shown: bool) -> (Vec4, &[f32; 32]) {
        let mut center = Vec4::ZERO;
        if shown || self.dim > 0. || self.veil > 0. {
            center = self.center;
            center.w += f32::from(shown && self.tactical == TacticalMode::Full);
        }
        (center, &self.rows)
    }

    /// The `combat_fx` lane: exterior dimming, occluder opacity, tactical mode
    /// and the radius of the window around a covered fighter in metres.
    pub fn lane(&self) -> [f32; 4] {
        let t = self.dim;
        let (mode, xray) = if self.shown {
            (f32::from(self.tactical as u8), XRAY)
        } else {
            (0., 0.)
        };
        [t * t * (3. - 2. * t), 1. - self.veil, mode, xray]
    }
}

fn toward(from: f32, to: f32, step: f32) -> f32 {
    from + (to - from).max(-step).min(step)
}
