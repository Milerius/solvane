//! Overlay distance-locked boot trajectories on the exported upper-body clips.
//! World here means the rig's Y-up, +Z-forward model space.
use super::{Frame, Quat, Rig, Vec3, ease};
use crate::world_state::step_length;
use std::f32::consts::{PI, TAU};

pub(super) struct Leg {
    joint: usize,
    upper: Vec3,
    lower: Vec3,
    hip: Vec3,
    ankle: Vec3,
    roll: f32,
}

impl Leg {
    pub(super) fn new(rig: &Rig, joint: usize, cycle: f32, stride: f32) -> Self {
        let offset = |i: usize| rig.rest[i].w_axis.truncate();
        let hip = offset(joint);
        let upper = offset(joint + 1);
        let lower = offset(joint + 2);
        let mut ankle = offset(1) + hip + upper + lower;
        let length = upper.length() + lower.length();
        let step = step_length(stride);
        let run = ease((stride - 0.55) / 0.38);
        // The support foot moves backward by exactly the travel of the root.
        // Shorter legs leave the ground earlier. Match the return curve's
        // velocity at both ends so the toe peels away without a pop.
        let reach = (0.32 - 0.025 * run).min(0.45 * length);
        let support = reach / step;
        let swing = ((cycle - support) / (1. - support)).max(0.);
        let lift = (PI * swing).sin().max(0.);
        let travel = reach + 2. * step * (ease(swing) - cycle);
        ankle.z = ankle.z * 0.24 + travel;
        ankle.x = hip.x + 0.74 * (ankle.x - hip.x);
        ankle.y += lift * length * (0.11 + 0.35 * run) * (1. + 0.29 * (TAU * swing).sin());
        let roll = lift * (0.22 + 0.24 * run) * (0.55 + (TAU * swing).sin());
        Self {
            joint,
            upper,
            lower,
            hip,
            ankle,
            roll,
        }
    }

    fn max_height(&self, frame: &Frame) -> f32 {
        let delta = self.ankle - frame.hips - frame.rotations[1] * self.hip;
        let reach = self.upper.length() + self.lower.length() - 0.001;
        let vertical = (reach * reach - delta.x * delta.x - delta.z * delta.z)
            .max(0.)
            .sqrt();
        frame.hips.y + delta.y + vertical
    }

    pub(super) fn solve(&self, frame: &mut Frame) {
        let pelvis = frame.rotations[1];
        let axis = self.ankle - frame.hips - pelvis * self.hip;
        let distance = axis.length().max(0.001);
        let direction = axis / distance;
        let forward = (Vec3::Z - direction * direction.z).normalize_or_zero();
        let a2 = self.upper.length_squared();
        let along = (a2 - self.lower.length_squared() + distance * distance) / (2. * distance);
        let knee = direction * along + forward * (a2 - along * along).max(0.).sqrt();
        let thigh = Quat::from_rotation_arc(self.upper.normalize(), knee.normalize());
        let shin = Quat::from_rotation_arc(self.lower.normalize(), (axis - knee).normalize());
        frame.rotations[self.joint] = pelvis.conjugate() * thigh;
        frame.rotations[self.joint + 1] = thigh.conjugate() * shin;
        frame.rotations[self.joint + 2] = shin.conjugate() * Quat::from_rotation_x(self.roll);
    }
}

impl Rig {
    pub(super) fn locomotion(&self, pose: &mut Frame, t: f32, phase: f32, stride: f32) {
        let weight = ease(stride / 0.48);
        let idle = 1. - weight;
        let breath = (2.42 * t).sin();
        let shift = (1.34 * t).sin() * idle;
        pose.chest_rise = 0.012 * breath * idle;
        pose.hips.x += shift * 0.013;
        pose.rotations[3] *= Quat::from_rotation_x(0.024 * breath * idle);
        pose.rotations[5] *= Quat::from_rotation_y(0.081 * (0.89 * t).sin() * idle);
        pose.rotations[5] *= Quat::from_rotation_x(0.022 * (1.71 * t).sin() * idle);
        for &hand in &[10, self.right_hand] {
            pose.rotations[hand] *= Quat::from_rotation_z(0.038 * shift);
        }
        if weight == 0. {
            return;
        }
        let run = ease((stride - 0.55) / 0.4);
        let (swing, contact) = phase.sin_cos();
        let mut moving = *pose;
        moving.hips.x = 0.028 * swing;
        moving.hips.y = self.rest[1].w_axis.y
            - 0.054
            - (0.022 + 0.024 * run) * (2. * phase).sin()
            - 0.023 * (2. * phase).cos();
        moving.rotations[1] = Quat::from_rotation_z(0.052 * swing);
        moving.rotations[2] *=
            Quat::from_rotation_x(0.206 * run) * Quat::from_rotation_z(-0.034 * swing);
        moving.rotations[3] *= Quat::from_rotation_y(-0.073 * swing);
        moving.rotations[5] *= Quat::from_rotation_x(-0.134 * run);
        let pump = (0.057 + 0.245 * run) * contact;
        moving.rotations[8] *= Quat::from_rotation_x(pump);
        moving.rotations[self.right_hand - 2] *= Quat::from_rotation_x(-pump);
        let left = Leg::new(self, self.left_thigh, phase / TAU, stride);
        let right = Leg::new(self, 18, (phase / TAU + 0.5).fract(), stride);
        moving.hips.y = moving
            .hips
            .y
            .min(left.max_height(&moving))
            .min(right.max_height(&moving));
        left.solve(&mut moving);
        right.solve(&mut moving);
        *pose = pose.blend(&moving, weight);
    }
}
