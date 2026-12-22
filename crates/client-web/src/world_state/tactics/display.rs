//! Presentation preferences never alter a combat intent. Keep the final mask
//! long enough for the lighting to recover after the battle snapshot goes away.
use super::{BattleSnapshot, Tactics, Vec3, arena_center};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum ArenaStyle {
    #[default]
    Scenic,
    Semi,
    Full,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum OcclusionMode {
    Opaque,
    #[default]
    Ghost,
    Hidden,
}

#[derive(Clone, Copy, Default)]
struct Fade {
    from: f32,
    to: f32,
    age: f32,
}

impl Fade {
    fn value(self) -> f32 {
        let t = self.age;
        self.from + (self.to - self.from) * (t * t * (3. - 2. * t))
    }

    fn step(&mut self, to: f32, delta: f32) {
        // Restart at the last displayed opacity even on a mid-ramp reversal.
        if (self.to - to).abs() > f32::EPSILON {
            self.from = self.value();
            self.to = to;
            self.age = 0.;
        }
        self.age = (self.age + delta).clamp(0., 1.);
    }
}

#[derive(Default)]
pub(crate) struct Display {
    style: ArenaStyle,
    occlusion: OcclusionMode,
    dim: Fade,
    transparency: Fade,
    pub center: Vec3,
    pub mask: [u16; 13],
}

impl Display {
    pub fn preferences(&mut self, other: &Self) {
        self.style = other.style;
        self.occlusion = other.occlusion;
    }

    pub fn step(&mut self, battle: Option<&BattleSnapshot>, dt: f32, calm: bool) {
        if let Some(b) = battle {
            self.center = arena_center(b);
            for (i, row) in self.mask.iter_mut().enumerate() {
                *row = b.walkable_mask[i] | b.pillar_mask[i] | b.pit_mask[i];
            }
        }
        let seconds = if calm { 1. } else { dt };
        self.dim.step(f32::from(battle.is_some()), seconds * 2.);
        let veil = match (battle.is_some(), self.occlusion) {
            (false, _) | (_, OcclusionMode::Opaque) => 0.,
            (_, OcclusionMode::Ghost) => 0.6,
            (_, OcclusionMode::Hidden) => 1.,
        };
        self.transparency
            .step(veil, seconds * if veil > 0. { 1. } else { 20. });
    }

    pub fn uniforms(&self, fighting: bool, walking: bool) -> [f32; 4] {
        [
            self.dim.value(),
            1. - self.transparency.value(),
            if fighting { self.style() } else { 0. },
            if fighting || walking { 1.15 } else { 0. },
        ]
    }

    pub fn style(&self) -> f32 {
        match self.style {
            ArenaStyle::Scenic => 0.,
            ArenaStyle::Semi => 1.,
            ArenaStyle::Full => 2.,
        }
    }
}

impl Tactics {
    pub fn tactical(&self) -> bool {
        self.display.style != ArenaStyle::Scenic
    }

    pub fn full_tactical(&self) -> bool {
        self.display.style == ArenaStyle::Full
    }

    pub fn toggle_style(&mut self) {
        self.display.style = match self.display.style {
            ArenaStyle::Scenic => ArenaStyle::Semi,
            ArenaStyle::Semi => ArenaStyle::Full,
            ArenaStyle::Full => ArenaStyle::Scenic,
        };
        self.changed();
    }

    pub fn toggle_occlusion(&mut self) {
        self.display.occlusion = match self.display.occlusion {
            OcclusionMode::Opaque => OcclusionMode::Ghost,
            OcclusionMode::Ghost => OcclusionMode::Hidden,
            OcclusionMode::Hidden => OcclusionMode::Opaque,
        };
        self.changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_state::tests::encounter;

    #[test]
    fn exact_endpoints_reversal_and_calm_mode() {
        let b = encounter();
        let battle = Some(&b);
        let mut f = Display::default();
        assert_eq!(f.uniforms(false, false), [0., 1., 0., 0.]);
        f.step(battle, 0.25, false);
        assert!(
            f.uniforms(true, false)[..2]
                .iter()
                .zip([0.5, 0.90625])
                .all(|(a, b)| (a - b).abs() < 1e-6)
        );
        f.step(battle, 0.25, false);
        let [dim, alpha, ..] = f.uniforms(true, false);
        assert!((dim - 1.).abs() < 1e-6 && (alpha - 0.7).abs() < 1e-6);
        f.step(battle, 0.5, false);
        assert!((f.uniforms(true, false)[1] - 0.4).abs() < 1e-6);
        f.occlusion = OcclusionMode::Hidden;
        f.step(battle, 0.5, false);
        assert!((f.uniforms(true, false)[1] - 0.2).abs() < 1e-6);
        f.step(None, 0., false);
        assert!((f.uniforms(false, false)[1] - 0.2).abs() < 1e-6);
        f.step(None, 0.05, false);
        assert!((f.uniforms(false, false)[1] - 1.).abs() < 1e-6);
        f.step(None, 0.45, false);
        assert_eq!(f.uniforms(false, false), [0., 1., 0., 0.]);
        f.step(battle, 0., true);
        assert_eq!(f.uniforms(true, false), [1., 0., 0., 1.15]);
        f.step(None, 0., true);
        assert_eq!(f.uniforms(false, true), [0., 1., 0., 1.15]);
    }

    #[test]
    fn cycles_and_rejoin_preserve_preferences_without_live_fx() {
        let mut t = Tactics::default();
        for v in [1., 2., 0., 1.] {
            t.toggle_style();
            assert!((t.display.style() - v).abs() < 1e-6);
        }
        for alpha in [0., 1., 0.4] {
            t.toggle_occlusion();
            t.display.step(Some(&encounter()), 1., false);
            assert!((t.display.uniforms(true, false)[1] - alpha).abs() < 1e-6);
        }
        let mut f = Display::default();
        f.preferences(&t.display);
        assert_eq!(f.uniforms(true, false), [0., 1., 1., 1.15]);
    }
}
