//! Hold a saddle. The mount module supplies local rotations and the hips.
use super::{Palette, Quat, Rig, Vec3};

pub const RIDER_JOINTS: usize = 18;

impl Rig {
    /// Spine, chest, neck and head, then the left arm, right arm, left leg and
    /// right leg. Breathing, hair and cloak keep their idle motion.
    pub fn seated(&self, time: f32, joints: &[[f32; 4]], wave: Option<f32>) -> Palette {
        let mut pose = self.motion(time, 0., 0., None);
        // The hips joint sits exactly on the saddle socket.
        pose.hips = Vec3::ZERO;
        pose.rotations[1] = Quat::IDENTITY;
        let chains = [
            (2, 4),
            (7, 4),
            (self.right_hand - 3, 4),
            (self.left_thigh, 3),
            (18, 3),
        ];
        let bones = chains.into_iter().flat_map(|(start, n)| start..start + n);
        for (i, &q) in bones.zip(joints) {
            pose.rotations[i] = Quat::from_array(q);
        }
        if let Some((wave, weight)) = self.gesture(wave) {
            self.raise(&mut pose, &wave, weight);
        }
        self.evaluate(&pose)
    }
}
