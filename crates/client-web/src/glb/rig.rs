//! Sun Courier exporter contract. All channels in a clip share one time axis.
//! Bones have translation-only rest transforms. Sockets also carry a grip rotation.
use super::{Accessor, Format, Layout, Mat4, Node, Quat, Result, Value, attribute};
use bevy_math::Vec3;
use std::f32::consts::TAU;

mod fight;
mod locomotion;
mod seat;
pub use seat::RIDER_JOINTS;

pub const BONES: usize = 24;
// The drake has 29 joints. Heroes leave the last eight matrices at zero.
pub const PALETTE: usize = 32;
pub const WAVE_SECONDS: f32 = 1.4;
const SOCKETS: [(&str, &str); 4] = [
    ("Socket_Head", "Head"),
    ("Socket_HandR", "HandR"),
    ("Socket_HandL", "HandL"),
    ("Socket_Back", "Chest"),
];
const MONSTERS: [&str; 3] = ["Mob_BellHound", "Mob_TideSentinel", "Mob_ThornWisp"];
const NATURE: [&str; 8] = [
    "Nat_SunOak",
    "Nat_Cypress",
    "Nat_AmberMaple",
    "Nat_FloweringShrub",
    "Nat_WildGrassTuft",
    "Nat_MossBoulder",
    "Nat_WaterLilyCluster",
    "Nat_ReedCluster",
];
const WORLD_PROPS: [&str; 6] = [
    "Npc_Bellkeeper",
    "Npc_Ferrymaster",
    "Npc_GroveArchivist",
    "Prop_TallyAltar",
    "Prop_BattleSword",
    "Mob_BellArchon",
];
const WEARABLES: [&str; 6] = [
    "head_thistledown_cap",
    "head_amber_bough",
    "cloak_wake_silk",
    "weapon_eddy_crook",
    "weapon_canopy_maul",
    "offhand_bark_sun",
];
const MOUNTS: [&str; 3] = ["Mount_SunStrider", "Mount_ReefSkimmer", "Mount_SkyDrake"];
const ITEMS: [&str; 16] = [
    "Equip_Helm_1",
    "Equip_Helm_2",
    "Equip_Helm_3",
    "Equip_Weapon_1",
    "Equip_Weapon_2",
    "Equip_Weapon_3",
    "Equip_Offhand_1",
    "Equip_Offhand_2",
    "Equip_Offhand_3",
    "Equip_Cloak_1",
    "Equip_Cloak_2",
    "Equip_Cloak_3",
    "tonic_sundew",
    "tonic_saltleaf",
    "key_silent_crypt",
    "key_bell_belfry",
];

pub struct Rig {
    parent: [usize; BONES + 4],
    rest: Vec<Mat4>,
    inverse: Vec<Mat4>,
    clips: Vec<Clip>,
    left_thigh: usize,
    right_hand: usize,
}

struct Clip {
    times: Vec<f32>,
    frames: Vec<Frame>,
}

#[derive(Clone, Copy)]
struct Frame {
    hips: Vec3,
    chest_rise: f32,
    rotations: [Quat; BONES],
}

// The array default writes every bone in its own instruction.
impl Default for Frame {
    fn default() -> Self {
        Self {
            hips: Vec3::ZERO,
            chest_rise: 0.,
            rotations: [Quat::IDENTITY; BONES],
        }
    }
}

pub struct Palette {
    pub bones: [[f32; 16]; PALETTE],
    pub sockets: [Mat4; 4],
}

fn textures(root: &Value) -> Result<()> {
    for (i, name) in ["BaseColor", "Normal", "DyeMask"].into_iter().enumerate() {
        let image = root.field("images")?.at(i)?;
        if image.field("name")?.text != name
            || image.field("mimeType")?.text != "image/png"
            || root.field("textures")?.at(i)?.id("source")? != i
        {
            return Err("invalid hero atlas");
        }
    }
    for m in root.field("materials")?.elements()? {
        if m.field("pbrMetallicRoughness")?
            .field("baseColorTexture")?
            .id("index")?
            != 0
            || m.field("normalTexture")?.id("index")? != 1
            || m.field("extras")?.id("dyeMaskTexture")? != 2
            || m.get("emissiveTexture")
                .is_some_and(|t| t.id("index") != Ok(0))
        {
            return Err("invalid atlas binding");
        }
    }
    Ok(())
}

fn hierarchy(nodes: &[Node]) -> Result<[usize; BONES + 4]> {
    let mut parent = [usize::MAX; BONES + 4];
    parent[0] = 0;
    for (i, n) in nodes[..BONES].iter().enumerate() {
        for &child in &n.children {
            if child >= parent.len() || parent[child] != usize::MAX {
                return Err("invalid bone hierarchy");
            }
            parent[child] = i;
        }
    }
    if parent.contains(&usize::MAX) {
        return Err("detached bone");
    }
    for (i, (name, bone)) in SOCKETS.into_iter().enumerate() {
        if nodes[BONES + i].name != name || nodes[parent[BONES + i]].name != bone {
            return Err("incorrect socket");
        }
    }
    Ok(parent)
}

pub(super) fn validate(
    root: &Value,
    nodes: &[Node],
    roots: &[usize],
    access: &[Accessor],
    meshes: usize,
    layout: Layout,
) -> Result<Option<Rig>> {
    textures(root)?;
    if layout != Layout::Skinned {
        let names = match layout {
            Layout::Monsters => &MONSTERS[..],
            Layout::WorldProps => &WORLD_PROPS[..],
            Layout::Nature => &NATURE[..],
            Layout::Wearables => &WEARABLES[..],
            Layout::Mounts => &MOUNTS[..],
            _ => &ITEMS[..],
        };
        if meshes != names.len() || nodes.len() != meshes || roots.len() != meshes {
            return Err("missing textured meshes");
        }
        for (i, n) in nodes.iter().enumerate() {
            if n.name != names[i]
                || !n.children.is_empty()
                || n.mesh != Some(i)
                || roots[i] != i
                || n.transform != Mat4::IDENTITY
            {
                return Err("invalid textured root");
            }
        }
        return Ok(None);
    }
    let skin = root.field("skins")?.at(0)?;
    if meshes != 1
        || nodes.len() != BONES + 5
        || roots != [0, BONES + 4]
        || nodes[0].name != "Root"
        || nodes[1].name != "Hips"
        || nodes[BONES + 4].name != "SunCourier"
        || nodes[BONES + 4].mesh != Some(0)
        || root.field("nodes")?.at(BONES + 4)?.id("skin")? != 0
        || skin.id("skeleton")? != 0
        || !skin
            .field("joints")?
            .elements()?
            .map(Value::index)
            .eq((0..BONES).map(Ok))
    {
        return Err("invalid Courier skin");
    }
    let parent = hierarchy(nodes)?;
    let bind = attribute(access, skin.id("inverseBindMatrices")?, Format::Matrix)?;
    if bind.len() != BONES * 64 {
        return Err("invalid inverse bind count");
    }
    let mut inverse = Vec::with_capacity(BONES);
    for matrix in bind.as_chunks::<64>().0 {
        inverse.push(Mat4::from_cols_array(&floats(matrix)?));
    }
    let mut clips = Vec::with_capacity(4);
    let animations = root.field("animations")?;
    for (i, name) in ["Idle", "Walk", "Run", "Wave"].into_iter().enumerate() {
        let clip = animations.at(i)?;
        if clip.field("name")?.text != name {
            return Err("missing clip");
        }
        clips.push(Clip::read(clip, access)?);
    }
    // The short rigs export the left leg before the right shoulder.
    let left_thigh = if nodes[11].name == "ThighL" { 11 } else { 15 };
    if nodes[left_thigh].name != "ThighL" || nodes[18].name != "ThighR" {
        return Err("invalid legs");
    }
    Ok(Some(Rig {
        left_thigh,
        right_hand: parent[BONES + 1],
        parent,
        rest: nodes[..BONES + 4].iter().map(|n| n.transform).collect(),
        inverse,
        clips,
    }))
}

fn floats<const N: usize>(bytes: &[u8]) -> Result<[f32; N]> {
    let mut values = [0.; N];
    for (out, b) in values.iter_mut().zip(bytes.as_chunks::<4>().0) {
        *out = f32::from_le_bytes(*b);
        if !out.is_finite() {
            return Err("invalid skeletal value");
        }
    }
    Ok(values)
}

impl Clip {
    fn read(clip: &Value, access: &[Accessor]) -> Result<Self> {
        let samplers = clip.field("samplers")?;
        let input = samplers.at(0)?.id("input")?;
        let data = attribute(access, input, Format::Time)?;
        let times: Vec<_> = data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        if times.len() < 2
            || times[0] != 0.
            || times.windows(2).any(|p| !p[1].is_finite() || p[1] <= p[0])
        {
            return Err("invalid key times");
        }
        let mut frames = vec![Frame::default(); times.len()];
        // Slot zero represents the translation track. Root never rotates.
        let mut seen = [false; BONES];
        for ch in clip.field("channels")?.elements()? {
            let sampler = samplers.at(ch.id("sampler")?)?;
            let target = ch.field("target")?;
            let (track, format, width) = match (target.field("path")?.text, target.id("node")?) {
                ("translation", 1) => (0, Format::Vector, 12),
                ("rotation", i) if (1..BONES).contains(&i) => (i, Format::Vec4, 16),
                _ => return Err("invalid channel"),
            };
            let output = attribute(access, sampler.id("output")?, format)?;
            if seen[track]
                || sampler.id("input")? != input
                || sampler.field("interpolation")?.text != "LINEAR"
                || output.len() / width != times.len()
            {
                return Err("invalid sampler");
            }
            seen[track] = true;
            for (frame, bytes) in frames.iter_mut().zip(output.chunks_exact(width)) {
                if track == 0 {
                    frame.hips = Vec3::from_array(floats(bytes)?);
                } else {
                    let rotation = Quat::from_array(floats(bytes)?);
                    if !rotation.is_normalized() {
                        return Err("invalid rotation");
                    }
                    frame.rotations[track] = rotation;
                }
            }
        }
        if seen.contains(&false) {
            return Err("missing track");
        }
        Ok(Self { times, frames })
    }

    fn duration(&self) -> f32 {
        self.times[self.times.len() - 1]
    }

    fn sample(&self, time: f32) -> Frame {
        let i = self
            .times
            .partition_point(|&key| key < time)
            .clamp(1, self.times.len() - 1);
        let t = (time - self.times[i - 1]) / (self.times[i] - self.times[i - 1]);
        self.frames[i - 1].blend(&self.frames[i], t)
    }
}

impl Frame {
    fn blend(mut self, other: &Self, factor: f32) -> Self {
        if factor <= 0. {
            return self;
        }
        if factor >= 1. {
            return *other;
        }
        self.hips = self.hips.lerp(other.hips, factor);
        self.chest_rise += (other.chest_rise - self.chest_rise) * factor;
        for (q, target) in self.rotations.iter_mut().zip(&other.rotations) {
            *q = q.slerp(*target, factor);
        }
        self
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Rig {
    fn motion(&self, time: f32, phase: f32, stride: f32, wave: Option<f32>) -> Frame {
        let idle = &self.clips[0];
        let gait = |i: usize| self.clips[i].sample(phase / TAU * self.clips[i].duration());
        let mut pose = if stride < 0.4 {
            let rest = idle.sample(time % idle.duration());
            if stride < 0.001 {
                rest
            } else {
                rest.blend(&gait(1), ease(stride / 0.4))
            }
        } else if stride <= 0.55 {
            gait(1)
        } else if stride < 0.75 {
            gait(1).blend(&gait(2), ease((stride - 0.55) / 0.2))
        } else {
            gait(2)
        };
        self.locomotion(&mut pose, time, phase, stride);
        if let Some((wave, weight)) = self.gesture(wave) {
            // An emote never takes control of a moving hero's planted leg.
            if stride > 0.001 {
                self.raise(&mut pose, &wave, weight);
            } else {
                pose = pose.blend(&wave, weight);
            }
        }
        pose
    }

    fn gesture(&self, age: Option<f32>) -> Option<(Frame, f32)> {
        let clip = &self.clips[3];
        let age = age.filter(|age| (0.0..clip.duration()).contains(age))?;
        let weight = ease(age.min(clip.duration() - age) / 0.18);
        Some((clip.sample(age), weight))
    }

    fn raise(&self, pose: &mut Frame, wave: &Frame, weight: f32) {
        for i in self.right_hand - 3..=self.right_hand {
            pose.rotations[i] = pose.rotations[i].slerp(wave.rotations[i], weight);
        }
    }

    pub fn sample(&self, time: f32, phase: f32, stride: f32, wave: Option<f32>) -> Palette {
        self.travelling(time, phase, stride, wave, 0.)
    }

    pub fn travelling(
        &self,
        time: f32,
        phase: f32,
        stride: f32,
        wave: Option<f32>,
        turn: f32,
    ) -> Palette {
        self.drape(
            self.motion(time, phase, stride, wave),
            time,
            phase,
            stride,
            turn,
        )
    }

    // Cloak, tail and back socket trail the gait and the turn.
    fn drape(&self, mut frame: Frame, time: f32, phase: f32, stride: f32, turn: f32) -> Palette {
        let twist = -0.22 * turn + 0.117 * stride * stride * (phase - 0.57).sin();
        let trail = stride * stride * (0.32 + 0.083 * (phase * 2. - 0.74).sin())
            + 0.022 * (time * 1.72).sin();
        for q in &mut frame.rotations[21..] {
            *q *= Quat::from_rotation_y(0.42 * twist) * Quat::from_rotation_x(0.28 * trail);
        }
        let mut palette = self.evaluate(&frame);
        palette.sockets[3] *= Mat4::from_rotation_y(twist) * Mat4::from_rotation_x(trail);
        palette
    }

    fn evaluate(&self, frame: &Frame) -> Palette {
        let mut world = [Mat4::IDENTITY; BONES];
        let mut bones = [[0.; 16]; PALETTE];
        for i in 0..BONES {
            let offset = match i {
                1 => frame.hips,
                3 => self.rest[i].w_axis.truncate() + Vec3::Y * frame.chest_rise,
                _ => self.rest[i].w_axis.truncate(),
            };
            let local = Mat4::from_rotation_translation(frame.rotations[i], offset);
            world[i] = world[self.parent[i]] * local;
            bones[i] = (world[i] * self.inverse[i]).to_cols_array();
        }
        // A socket inherits the animated joint, never its inverse bind.
        let sockets = std::array::from_fn(|i| world[self.parent[BONES + i]] * self.rest[BONES + i]);
        Palette { bones, sockets }
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    pub const HEROES: [(&[u8], i32); 6] = [
        (
            include_bytes!("../../../../assets/runtime/hero_aegiswarden.glb"),
            13_359,
        ),
        (
            include_bytes!("../../../../assets/runtime/hero_riftweaver.glb"),
            13_408,
        ),
        (
            include_bytes!("../../../../assets/runtime/hero_hearthdruid.glb"),
            13_660,
        ),
        (
            include_bytes!("../../../../assets/runtime/hero_golemsmith.glb"),
            13_528,
        ),
        (
            include_bytes!("../../../../assets/runtime/hero_briarhex.glb"),
            13_544,
        ),
        (
            include_bytes!("../../../../assets/runtime/hero_galeblade.glb"),
            13_430,
        ),
    ];
    pub const PACK: &[u8] = include_bytes!("../../../../assets/runtime/equipment_sets_pack.glb");
}

#[cfg(test)]
mod tests;
