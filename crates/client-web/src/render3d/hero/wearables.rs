//! Model numbers 1..=3 are the shared starter appearances. Codes 4..=9 select
//! the ordered Act I extension roots. They are never legal network equipment.
use super::{DrawKey, GlStateCache, Heroes, Instance, Vec3, model, palette};

const SOCKETS: [usize; 6] = [0, 0, 3, 1, 1, 2];

pub(super) fn mesh(pack: usize, slot: usize, code: u8) -> Option<usize> {
    match (pack, code) {
        (0, 1..=3) => Some(slot * 3 + usize::from(code) - 1),
        (1, 4..=9) => {
            let index = usize::from(code - 4);
            (SOCKETS[index] == slot).then_some(index)
        }
        _ => None,
    }
}

pub(super) fn covers_hair(head: u8) -> bool {
    matches!(head, 3..=5)
}

pub(super) fn hidden_hair(head: u8, class: usize, primitive: usize) -> &'static [(i32, i32)] {
    match head {
        3 => super::coverage::hair(class, primitive),
        4 | 5 => hair(class, primitive),
        _ => &[],
    }
}

pub(crate) fn visual_equipment(bytes: &[u8]) -> Result<[u8; 4], &'static str> {
    let gear: [u8; 4] = bytes.try_into().map_err(|_| "invalid_appearance")?;
    if gear
        .iter()
        .enumerate()
        .any(|(i, &code)| code > 3 && mesh(1, i, code).is_none())
        || (gear[1] == 8 && gear[2] != 0)
    {
        return Err("invalid_appearance");
    }
    Ok(gear)
}

impl super::Programs {
    pub(in crate::render3d) fn portrait(
        &self,
        gl: &GlStateCache,
        actors: &Heroes,
        look: [u8; 12],
        gear: [u8; 4],
        yaw: f32,
        time: f32,
    ) {
        let class = usize::from(look[0]);
        let Some((Some(rig), _)) = actors.bodies.get(class).and_then(Option::as_ref) else {
            return;
        };
        let key = DrawKey {
            root: Vec3::ZERO,
            aboard: false,
            seated: false,
            shadow: false,
            gear,
            class: look[0],
        };
        let instance = Instance {
            flash: 0.,
            model: model(Vec3::ZERO, yaw, 0.),
            dyes: palette(look),
            pose: rig.sample(time, 0., 0., None),
        };
        let focus = Vec3::Y * 0.88;
        let eye = focus + Vec3::new(0., 0.38, 4.);
        let vp = glam::camera::rh::proj::opengl::orthographic(-1.10, 1.10, -1.10, 1.10, 0.1, 10.)
            * glam::camera::rh::view::look_at_mat4(eye, focus, Vec3::Y);
        gl.program(&self.color.shader);
        self.env.portrait(gl, eye, focus);
        gl.uniform4f(Some(&self.plant_focus), 0., 0., 0., -1.);
        self.color
            .draw(gl, actors, vp, Some(self), Some((&key, &instance)));
        gl.uniform4f(Some(&self.plant_focus), 0., 0., 0., 0.);
    }
}

// Half-open triangle runs derived from HAIR_UPPER | HAIR_SIDE. The extra
// head ornaments span the metal and glow primitives as well as dyed cloth.
pub(super) fn hair(class: usize, primitive: usize) -> &'static [(i32, i32)] {
    match (class, primitive) {
        (0, 0) => &[(1720, 2538)],
        (0, 1) => &[(0, 559)],
        (0, 2) => &[(0, 60)],
        (1, 0) => &[(0, 992), (2230, 2954)],
        (1, 1) => &[(420, 776)],
        (1, 2) => &[(260, 300)],
        (2, 0) => &[(1424, 3174)],
        (2, 1) => &[(80, 646)],
        (2, 2) => &[(100, 150)],
        (3, 0) => &[(1424, 1712), (2070, 2140), (2598, 2668), (3006, 3466)],
        (3, 1) => &[(170, 1030)],
        (3, 2) => &[(50, 406)],
        (4, 0) => &[(1566, 1662), (1802, 2108), (2178, 4774)],
        (4, 1) => &[(0, 272)],
        (4 | 6, 2) => &[(0, 80)],
        (6, 0) => &[(2656, 4816)],
        (6, 1) => &[(0, 724)],
        _ => &[],
    }
}
