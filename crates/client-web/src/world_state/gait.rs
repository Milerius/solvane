//! Distance drives foot contacts. Frame time only damps the body and heading.
use super::{PI, Pose, TAU, actors::GaitState, radians};

pub(crate) fn step_length(stride: f32) -> f32 {
    0.70 + 0.36 * ((stride - 0.55) / 0.40).clamp(0., 1.)
}

// Half-open intervals (previous, next] give the boundary to exactly one frame.
// Even a full 100 ms prediction update covers less than one step.
fn advance(phase: &mut f32, distance: f32, length: f32) -> bool {
    let next = *phase + PI * (distance / length);
    let plant = if *phase < PI { next >= PI } else { next >= TAU };
    *phase = next % TAU;
    plant
}

impl Pose {
    pub(super) fn rest(&mut self) {
        self.phase = 0.;
        self.stride = 0.;
        self.turn = 0.;
        self.speed = 0.;
    }

    pub(super) fn animate(&mut self, dt: f32, distance: f32, yaw: i16, run: bool) -> bool {
        let mut gait = GaitState {
            phase: self.phase,
            stride: self.stride,
            turn: self.turn,
            speed: self.speed,
            run,
            walking: distance > 0.,
        };
        let contact = gait.animate(dt, distance, &mut self.yaw, yaw, self.appearance[1] == 1);
        self.phase = gait.phase;
        self.stride = gait.stride;
        self.turn = gait.turn;
        self.speed = gait.speed;
        contact
    }
}

impl GaitState {
    pub(super) fn animate(
        &mut self,
        dt: f32,
        distance: f32,
        yaw: &mut f32,
        heading: i16,
        small: bool,
    ) -> bool {
        if dt <= 0. {
            return false;
        }
        let k = 1. - (-18. * dt).exp();
        let target = radians(heading);
        let delta = (target - *yaw + PI).rem_euclid(TAU) - PI;
        // Settle even across the angle seam so idle queries can stop writing.
        *yaw = if delta.abs() <= 0.00001 {
            target
        } else {
            *yaw + delta * k
        };
        self.turn += ((delta * 1.8).clamp(-1., 1.) - self.turn) * (1. - (-8. * dt).exp());
        self.speed += (distance / dt - self.speed) * k;
        let target = if self.run { 1. } else { 0.55 };
        self.stride += (f32::from(distance > 0.) * target - self.stride) * k;
        if distance == 0. {
            // Relax into idle without a phantom step or a pose discontinuity.
            if self.stride < 0.001 {
                self.phase = 0.;
                self.stride = 0.;
                self.speed = 0.;
            }
            return false;
        }
        let scale = if small { 0.95 } else { 1. };
        advance(&mut self.phase, distance, scale * step_length(self.stride))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_state::tests::joined;

    #[test]
    fn exact_boundaries_and_wrap_emit_once_even_with_overshoot() {
        let mut phase = 0.;
        for expected in [PI, 0.] {
            assert!(!advance(&mut phase, 0.5, 1.));
            assert!(advance(&mut phase, 0.5, 1.));
            assert!((phase - expected).abs() < 0.00001);
            assert!(!advance(&mut phase, 0., 1.));
        }
        phase = TAU - 0.01;
        assert!(advance(&mut phase, 0.1, 1.));
        assert!(!advance(&mut phase, 0.1, 1.));
    }

    #[test]
    fn doubling_speed_doubles_cadence_and_stopping_resets_without_audio() {
        let count = |travel| {
            let mut phase = 0.;
            (0..120).filter(|_| advance(&mut phase, travel, 1.)).count()
        };
        assert_eq!((count(0.018), count(0.036)), (2, 4));
        let (mut client, _) = joined();
        let h = &mut client.state_mut().hero.local;
        for _ in 0..15 {
            h.animate(0.02, 0.085, 1500, true);
        }
        assert!(h.phase > 0. && h.stride > 0.99);
        for _ in 0..30 {
            assert!(!h.animate(0.02, 0., 1500, true));
        }
        assert_eq!((h.phase, h.stride, h.speed), (0., 0., 0.));
        assert!(!h.animate(0.02, 0.05, 1500, false));
    }
}
