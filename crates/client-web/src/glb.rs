//! Continent GLB v2. Validate packed accessors up front, then upload directly from BIN.
mod json;
pub mod rig;

use bevy_math::{Mat4, Quat};
use json::Value;

type Result<T> = std::result::Result<T, &'static str>;

pub struct Node {
    pub name: String,
    pub transform: Mat4,
    pub mesh: Option<usize>,
    pub children: Vec<usize>,
}

pub struct Material {
    pub base: [f32; 4],
    pub dye_zone: u8,
    pub rough_metal: [f32; 2],
    pub emission: [f32; 3],
    pub blend: bool,
}

pub struct Primitive<'a> {
    pub attributes: [&'a [u8]; 6],
    pub indices: &'a [u8],
    pub layout: Layout,
    pub count: i32,
    pub material: usize,
}

pub struct Scene<'a> {
    pub nodes: Vec<Node>,
    pub roots: Vec<usize>,
    pub placements: Vec<usize>,
    pub meshes: Vec<Vec<Primitive<'a>>>,
    pub materials: Vec<Material>,
    pub rig: Option<rig::Rig>,
}

impl Scene<'_> {
    // The keeper is sculpted in bind pose. Skip the skeleton and retain the boss,
    // keeping the bell as a parent so all three orbit pivots follow its motion.
    pub fn dawn_cast(&mut self) -> Result<()> {
        let find = |name| {
            self.roots
                .iter()
                .copied()
                .find(|&r| self.nodes[r].name == name)
                .ok_or("missing cast")
        };
        let keeper = find("NPC_ElderBellkeeper")?;
        let echo = find("Mob_HollowEcho")?;
        let body = *self.nodes[keeper].children.last().ok_or("missing keeper")?;
        let bell = *self.nodes[echo].children.first().ok_or("missing echo")?;
        let parts = &self.nodes[bell].children;
        if !self.nodes[body].children.is_empty()
            || self.nodes[body].mesh.is_none()
            || self.nodes[bell].mesh.is_none()
            || parts.len() != 3
            || parts.iter().any(|&i| self.nodes[i].mesh.is_none())
        {
            return Err("invalid cast");
        }
        let boss = find("Mob_BellArchon_Boss")?;
        if self.nodes[boss].mesh.is_none() {
            return Err("missing Archon");
        }
        self.roots.clear();
        self.roots.extend([body, bell, boss]);
        Ok(())
    }
}

fn word(b: &mut &[u8]) -> Result<usize> {
    let (n, tail) = b.split_first_chunk::<4>().ok_or("short GLB")?;
    *b = tail;
    Ok(u32::from_le_bytes(*n) as usize)
}

fn chunk<'a>(b: &mut &'a [u8], kind: usize) -> Result<&'a [u8]> {
    let n = word(b)?;
    if word(b)? != kind || !n.is_multiple_of(4) {
        return Err("bad GLB chunk");
    }
    let (data, tail) = b.split_at_checked(n).ok_or("truncated chunk")?;
    *b = tail;
    Ok(data)
}

fn node(v: &Value) -> Result<Node> {
    let scale = v.vector("scale", [1.; 3])?;
    let rotation = v.vector("rotation", [0., 0., 0., 1.])?;
    let translation = v.vector("translation", [0.; 3])?;
    Ok(Node {
        // Secondary-scene instances may be unnamed. Live bindings still
        // require exact names in the selected scene.
        name: v.get("name").map_or("", |name| name.text).into(),
        transform: Mat4::from_scale_rotation_translation(
            scale.into(),
            Quat::from_array(rotation),
            translation.into(),
        ),
        mesh: v.get("mesh").map(Value::index).transpose()?,
        children: v
            .get("children")
            .map(|a| a.array(Value::index))
            .transpose()?
            .unwrap_or_default(),
    })
}

fn material(v: &Value) -> Result<Material> {
    let p = v.field("pbrMetallicRoughness")?;
    Ok(Material {
        dye_zone: match v.field("name")?.text {
            "Dye_Skin" => 1,
            "Dye_Hair" => 2,
            "Dye_Primary" => 3,
            "Dye_Accent" => 4,
            _ => 0,
        },
        base: p.vector("baseColorFactor", [1.; 4])?,
        rough_metal: [
            p.field("roughnessFactor")?.number()?,
            p.field("metallicFactor")?.number()?,
        ],
        emission: v.vector("emissiveFactor", [0.; 3])?,
        blend: v.get("alphaMode").is_some_and(|mode| mode.text == "BLEND"),
    })
}

fn offset(v: &Value) -> Result<usize> {
    v.get("byteOffset").map_or(Ok(0), Value::index)
}

fn view<'a>(v: &Value, bin: &'a [u8]) -> Result<&'a [u8]> {
    if v.id("buffer")? != 0 || v.get("byteStride").is_some() {
        return Err("expected packed BIN");
    }
    let len = v.id("byteLength")?;
    bin.get(offset(v)?..)
        .and_then(|s| s.get(..len))
        .ok_or("invalid buffer view")
}

struct Accessor<'a> {
    bytes: &'a [u8],
    count: usize,
    format: Format,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Time,
    Uv,
    Vector,
    Vec4,
    Matrix,
    Bytes,
    Normalized,
    Index,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Colored,
    Botanical,
    Textured,
    Wearables,
    Monsters,
    WorldProps,
    Nature,
    Skinned,
    Mounts,
}

fn accessor<'a>(v: &Value, views: &[&'a [u8]]) -> Result<Accessor<'a>> {
    let component = v.id("componentType")?;
    let normalized = v.get("normalized").is_some_and(|n| n.text == "true");
    let (format, width) = match (component, v.field("type")?.text, normalized) {
        (5126, "SCALAR", false) => (Format::Time, 4),
        (5126, "VEC2", false) => (Format::Uv, 8),
        (5126, "VEC3", false) => (Format::Vector, 12),
        (5126, "VEC4", false) => (Format::Vec4, 16),
        (5126, "MAT4", false) => (Format::Matrix, 64),
        (5121, "VEC4", true) => (Format::Normalized, 4),
        (5121, "VEC4", false) => (Format::Bytes, 4),
        (5123, "SCALAR", false) => (Format::Index, 2),
        _ => return Err("unsupported attribute"),
    };
    let count = v.id("count")?;
    let size = count.checked_mul(width).ok_or("oversized accessor")?;
    let bytes = views
        .get(v.id("bufferView")?)
        .ok_or("bad view")?
        .get(offset(v)?..)
        .and_then(|b| b.get(..size))
        .ok_or("truncated accessor")?;
    Ok(Accessor {
        bytes,
        count,
        format,
    })
}

fn attribute<'a>(access: &[Accessor<'a>], index: usize, format: Format) -> Result<&'a [u8]> {
    access
        .get(index)
        .filter(|a| a.format == format)
        .map(|a| a.bytes)
        .ok_or("invalid attribute")
}

fn primitive<'a>(
    v: &Value,
    access: &[Accessor<'a>],
    materials: usize,
    layout: Layout,
) -> Result<Primitive<'a>> {
    let attr = v.field("attributes")?;
    let pos = attr.id("POSITION")?;
    let positions = attribute(access, pos, Format::Vector)?;
    let count = access[pos].count;
    let get = |key, format| {
        let i = attr.id(key)?;
        let bytes = attribute(access, i, format)?;
        if access[i].count != count {
            return Err("unequal vertex counts");
        }
        Ok(bytes)
    };
    let mut attributes: [&[u8]; 6] = [&[]; 6];
    attributes[0] = positions;
    attributes[1] = get("NORMAL", Format::Vector)?;
    if matches!(layout, Layout::Colored | Layout::Botanical) {
        attributes[2] = get("COLOR_0", Format::Normalized)?;
        if layout == Layout::Botanical {
            attributes[3] = get("TEXCOORD_0", Format::Uv)?;
        } else if attr.get("JOINTS_0").is_some() {
            // The cast uses one rigid joint per vertex, including the entire staff.
            attributes[4] = get("JOINTS_0", Format::Bytes)?;
        }
    } else {
        attributes[2] = get("TANGENT", Format::Vec4)?;
        attributes[3] = get("TEXCOORD_0", Format::Uv)?;
        if matches!(layout, Layout::Skinned | Layout::Mounts) {
            let joints = if layout == Layout::Mounts {
                rig::PALETTE
            } else {
                rig::BONES
            };
            attributes[4] = get("JOINTS_0", Format::Bytes)?;
            attributes[5] = get("WEIGHTS_0", Format::Normalized)?;
            if attributes[4].iter().any(|&i| usize::from(i) >= joints)
                || attributes[5]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|w| w.iter().copied().map(u16::from).sum::<u16>() != 255)
            {
                return Err("invalid skin weights");
            }
        }
    }
    let indices = attribute(access, v.id("indices")?, Format::Index)?;
    let material = v.id("material")?;
    if material >= materials
        || indices.is_empty()
        || !indices.len().is_multiple_of(6)
        || indices
            .as_chunks::<2>()
            .0
            .iter()
            .any(|i| usize::from(u16::from_le_bytes(*i)) >= count)
    {
        return Err("bad triangle list");
    }
    Ok(Primitive {
        attributes,
        indices,
        layout,
        count: i32::try_from(indices.len() / 2).map_err(|_| "too many indices")?,
        material,
    })
}

pub fn parse(b: &[u8]) -> Result<Scene<'_>> {
    load(b, Layout::Colored)
}

pub fn load(mut b: &[u8], layout: Layout) -> Result<Scene<'_>> {
    let len = b.len();
    if word(&mut b)? != 0x4654_6c67 || word(&mut b)? != 2 || word(&mut b)? != len {
        return Err("invalid GLB header");
    }
    let mut json = std::str::from_utf8(chunk(&mut b, 0x4e4f_534a)?).map_err(|_| "bad UTF-8")?;
    let bin = chunk(&mut b, 0x004e_4942)?;
    let root = Value::parse(&mut json, 0)?;
    if !json.trim().is_empty() || !b.is_empty() {
        return Err("trailing GLB data");
    }
    let views = root.field("bufferViews")?.array(|v| view(v, bin))?;
    let access = root.field("accessors")?.array(|v| accessor(v, &views))?;
    let materials = root.field("materials")?.array(material)?;
    let meshes = root.field("meshes")?.array(|m| {
        m.field("primitives")?
            .array(|p| primitive(p, &access, materials.len(), layout))
    })?;
    let nodes = root.field("nodes")?.array(node)?;
    let mut scenes = root
        .field("scenes")?
        .array(|s| s.field("nodes")?.array(Value::index))?;
    let placements = if layout == Layout::Botanical {
        let names = root.field("materials")?.array(|m| {
            if m.field("name")?.text == "Mat_FoliageCards"
                && (m.field("alphaMode")?.text != "MASK" || m.field("doubleSided")?.text != "true")
            {
                return Err("invalid leaf material");
            }
            Ok(m.field("name")?.text.to_owned())
        })?;
        if names
            != [
                "Mat_Bark",
                "Mat_FoliageCards",
                "Mat_RiverStone",
                "Mat_HammeredBrass",
                "Mat_HoneyGlass",
            ]
            || scenes.len() != 2
            || scenes[0].len() != 10
            || meshes.len() != 10
            || scenes[1].len() != 1209
        {
            return Err("invalid botanical collection");
        }
        scenes.remove(1)
    } else {
        Vec::new()
    };
    let roots = scenes
        .into_iter()
        .nth(root.id("scene")?)
        .ok_or("missing scene")?;
    // Exporter writes parents before children. This also excludes cycles.
    for (i, n) in nodes.iter().enumerate() {
        if n.mesh.is_some_and(|m| m >= meshes.len())
            || n.children.iter().any(|&j| j <= i || j >= nodes.len())
        {
            return Err("invalid node");
        }
    }
    if roots.iter().chain(&placements).any(|&i| i >= nodes.len())
        || placements.iter().any(|&i| nodes[i].mesh.is_none())
    {
        return Err("invalid root");
    }
    let rig = if matches!(layout, Layout::Colored | Layout::Botanical) {
        None
    } else {
        rig::validate(&root, &nodes, &roots, &access, meshes.len(), layout)?
    };
    Ok(Scene {
        nodes,
        roots,
        placements,
        meshes,
        materials,
        rig,
    })
}

#[cfg(test)]
mod tests;
