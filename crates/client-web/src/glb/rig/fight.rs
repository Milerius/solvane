//! Combat stance on the exported locomotion clips. The pelvis drops, both
//! boots stay planted, and each order winds up and releases in its own way.
use super::{Frame, Mat4, Palette, Quat, Rig, Vec3, ease, locomotion::Leg};
use crate::world_state::{Life, RELEASE};
use kernel::ClassId;

/// Wind-up lean, release lean and torso coil in radians.
fn accent(class: ClassId) -> [f32; 3] {
    match class {
        ClassId::RIFTWEAVER => [-0.24, 0.16, 0.],
        ClassId::HEARTHDRUID => [-0.16, 0.10, -0.22],
        ClassId::GOLEMSMITH => [-0.30, 0.42, 0.06],
        ClassId::BRIARHEX => [0.18, -0.20, -0.30],
        ClassId::GALEBLADE => [-0.08, 0.26, 0.52],
        // The Aegiswarden shield slam.
        _ => [-0.10, 0.34, 0.10],
    }
}

impl Rig {
    /// Planted stance, wounded crouch, wind-up and release. The gait blends the
    /// stance out while the hero runs between tiles.
    pub fn fight(
        &self,
        time: f32,
        [phase, stride, turn]: [f32; 3],
        age: f32,
        class: ClassId,
        life: &Life,
    ) -> Palette {
        let still = 1. - ease(stride / 0.4);
        let mut f = self.motion(time * (1. + 0.4 * life.wounded), phase, stride, None);
        if age > 0. {
            let raise = self.clips[3].sample(0.30 + 0.45 * (age / RELEASE).min(1.));
            f = f.blend(&raise, ease(age / 0.085) * ease((0.46 - age) / 0.20));
            let [back, forth, coil] = accent(class);
            let wind = ease(age / 0.10) * ease((RELEASE + 0.05 - age) / 0.08);
            let release = ease((age - RELEASE) / 0.06) * ease((0.46 - age) / 0.20);
            f.rotations[3] *= Quat::from_rotation_x(back * wind + forth * release)
                * Quat::from_rotation_y(coil * (wind - release));
        }
        let drop = 0.045 + 0.075 * life.wounded + 0.012 * life.acting * (3.1 * time).sin();
        f.hips.y -= drop * still;
        f.rotations[3] *= Quat::from_rotation_x(still * 0.08 + 0.20 * life.wounded);
        if still > 0. {
            let mut stance = f;
            self.plant(&mut stance);
            f = f.blend(&stance, still);
        }
        self.drape(f, time, phase, stride, turn)
    }

    /// Stagger both boots on the floor under a lowered pelvis.
    fn plant(&self, frame: &mut Frame) {
        Leg::new(self, self.left_thigh, 0.13, 0.).solve(frame);
        Leg::new(self, 18, 0.33, 0.).solve(frame);
    }
}

impl Life {
    /// Whole-body recoil and collapse of a rigged hero around the boots.
    pub fn topple(&self) -> Mat4 {
        Mat4::from_rotation_x(-1.38 * self.fall * self.fall - 1.2 * self.recoil.length())
            * Mat4::from_translation(Vec3::Y * 0.12 * self.fall)
    }
}
