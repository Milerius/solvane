"""Cycles look development with the game's Sun-Ink pigments and relief sheets."""

import json

import bpy
import numpy as np

from build_4k_pbr_materials import decode_webp, expand_color, linear

from .layout import DEPTH, OUT, WATER, WIDTH

MAPS = OUT / "textures/pbr_4k"
MATERIALS = [
    "limestone_cobbles", "mossy_cliff_strata", "honey_cedar_planks", "sun_meadow_loam",
    "couture_twill", "stitched_leather", "hammered_metal", "limestone_ashlar",
    "sunlit_plaster_stucco", "terracotta_slate_roof", "furrowed_bark", "veined_leaf_blossom",
]
REPEAT = (2.4, 3.2, 1.8, 1.6, 1.9, 1.6, 1.4, 2.88, 2.16, 2.52, 1.65, 2.6)
RELIEF = (0.054, 0.081, 0.017, 0.041, 0.01, 0.01, 0.006, 0.034, 0.019, 0.069, 0.031, 0.015)


def pixels(label, rgb, alpha):
    h, w, _ = rgb.shape
    image = bpy.data.images.new(label, w, h, alpha=True, float_buffer=True, is_data=True)
    image.alpha_mode = "CHANNEL_PACKED"
    rgba = np.empty((h, w, 4), dtype="f")
    rgba[:, :, :3], rgba[:, :, 3] = rgb, alpha
    image.pixels.foreach_set(np.ascontiguousarray(rgba[::-1]).ravel())
    image.update()
    return image


def detail(slot, draft):
    """Reconstruct linear albedo with the original 2K basis, preserving each roof's dye."""
    name = MATERIALS[slot]
    size = "512" if draft else ("4k" if slot == 0 else "2k")
    if slot < 4:
        root = MAPS
        rgb = decode_webp(root / f"{name}_{size}_albedo.webp")[:, :, :3].astype("f") / 255
    else:
        root = MAPS / "world"
        items = json.loads((root / "manifest.json").read_text())["materials"]
        basis = next(m["basis"] for m in items if m["id"] == name)
        packed = decode_webp(root / f"{name}_{size}_pigment_xy.webp")
        rgb = expand_color(packed, np.array(basis, dtype="f"))
    ormh = decode_webp(root / f"{name}_{size}_ormh.webp").astype("f") / 255
    relief = linear(rgb) * ormh[:, :, :1]
    # Remove the average colour so that the sheet adds grain to local vertex pigments.
    relief /= np.maximum(0.01, relief.mean((0, 1), dtype=np.float64))
    return pixels(name, np.clip(relief, 0.07, 2.35), ormh[:, :, 3])


class Finish:
    def __init__(self, name):
        self.mat = bpy.data.materials.new(name)
        self.mat.use_nodes = True
        self.graph = self.mat.node_tree
        self.bsdf = self.graph.nodes["Principled BSDF"]
        self.inputs = self.bsdf.inputs
        self.world = self.new("TexCoord").outputs["Object"]

    def new(self, kind):
        return self.graph.nodes.new("ShaderNode" + kind)

    def wire(self, value, target):
        if isinstance(value, bpy.types.NodeSocket):
            self.graph.links.new(value, target)
        else:
            target.default_value = value

    def vector(self, coord, op, v):
        node = self.new("VectorMath")
        node.operation = op
        self.wire(coord, node.inputs[0])
        self.wire(v, node.inputs[1])
        return node.outputs[0]

    def mix(self, a, b, amount, mode="MIX"):
        node = self.new("MixRGB")
        node.blend_type = mode
        for i, value in enumerate((amount, a, b)):
            self.wire(value, node.inputs[i])
        return node.outputs[0]

    def texture(self, data, uv, box=False):
        tex = self.new("TexImage")
        tex.image = data
        self.wire(uv, tex.inputs["Vector"])
        if box:
            tex.projection = "BOX"
            tex.projection_blend = 0.18
        else:
            tex.extension = "EXTEND"
        return tex.outputs["Color"], tex.outputs["Alpha"]

    def noise(self, coord, scale, detail=2):
        noise = self.new("TexNoise")
        self.wire(coord, noise.inputs[0])
        noise.inputs["Scale"].default_value = scale
        noise.inputs["Detail"].default_value = detail
        return noise.outputs["Fac"]

    def bump(self, height, strength, distance):
        node = self.new("Bump")
        self.wire(height, node.inputs["Height"])
        node.inputs["Strength"].default_value = strength
        node.inputs["Distance"].default_value = distance
        self.wire(node.outputs[0], self.inputs["Normal"])

    def dye(self):
        vc = self.new("VertexColor")
        vc.layer_name = "SunInk"
        return vc.outputs[0]


def surface(slot, draft):
    f = Finish(MATERIALS[slot])
    vertex = f.dye()
    uv = f.vector(f.world, "MULTIPLY", (1 / REPEAT[slot],) * 3)
    pigment, lift = f.texture(detail(slot, draft), uv, True)
    color = f.mix(vertex, pigment, 0.37 if slot in (3, 11) else 0.56, "MULTIPLY")
    f.wire(color, f.inputs["Base Color"])
    f.bump(lift, 0.73, RELIEF[slot])
    f.inputs["Roughness"].default_value = 0.78 if slot != 6 else 0.33
    if slot == 6:
        f.inputs["Metallic"].default_value = 0.68
    if slot == 11:
        f.wire(color, f.inputs["Emission Color"])
        f.inputs["Emission Strength"].default_value = 0.18
    return f.mat


def accent(name):
    f = Finish(name)
    color = f.dye()
    f.wire(color, f.inputs["Base Color"])
    power = {"honey": 4.1, "aether": 4.8, "foam": 0.47, "cascade": 0.42, "pool": 0.27}.get(name)
    if power:
        f.wire(color, f.inputs["Emission Color"])
        f.inputs["Emission Strength"].default_value = power
    if name in ("pool", "cascade"):
        f.inputs["Roughness"].default_value = 0.21
        uv = f.vector(f.world, "MULTIPLY", (3, 2, 0.37) if name == "cascade" else (0.55, 2.8, 1))
        f.bump(f.noise(uv, 2.7), 0.31, 0.061)
        f.inputs["Transmission Weight"].default_value = 0.28
        f.inputs["IOR"].default_value = 1.333
    return f.mat


def bathymetry(atlas):
    """Measure distance to the dry silhouette for a shallow, translucent green fringe."""
    land = np.asarray(atlas["surfaces"]).reshape(DEPTH, WIDTH) != WATER
    d = np.where(land, 0.0, 64.0)
    for _ in range(64):
        v = np.pad(d, 1, mode="edge")
        d = np.minimum.reduce([d] + [v[j:j+DEPTH, i:i+WIDTH] + (1.414 if i != 1 and j != 1 else 1)
                                   for i in range(3) for j in range(3) if (i, j) != (1, 1)])
    ramp = [(0, (0.32, 0.83, 0.64)), (2, (0.085, 0.68, 0.57)), (6, (0.012, 0.49, 0.49)),
            (13, (0.006, 0.278, 0.382)), (26, (0.009, 0.167, 0.295)), (32, (0.011, 0.131, 0.25))]
    t, colors = zip(*ramp)
    rgb = np.stack([np.interp(0.5 * d, t, c) for c in zip(*colors)], axis=2)
    return pixels("Suntide depths", rgb, np.exp(-0.15 * d))


def sea(atlas):
    f = Finish("Suntide Bay")
    uv = f.vector(f.world, "ADD", (98, 76, 0))
    uv = f.vector(uv, "MULTIPLY", (1 / 240, 1 / 210, 0))
    water, near = f.texture(bathymetry(atlas), uv)
    cloud = f.noise(f.world, 0.046, 3)
    water = f.mix(water, cloud, 0.47, "OVERLAY")
    ripples = f.vector(f.world, "MULTIPLY", (0.65, 2.6, 1))
    short = f.noise(ripples, 2.08, 2)
    swell = f.noise(ripples, 0.55, 3)
    caustic = f.new("TexVoronoi")
    caustic.feature = "DISTANCE_TO_EDGE"
    caustic.inputs["Scale"].default_value = 0.69
    warped = f.vector(f.world, "ADD", f.noise(f.world, 0.91, 2))
    f.wire(warped, caustic.inputs["Vector"])
    line = f.new("ValToRGB")
    f.wire(caustic.outputs["Distance"], line.inputs["Fac"])
    line.color_ramp.elements[0].color = (0.43, 0.76, 0.57, 1)
    line.color_ramp.elements[1].position = 0.051
    line.color_ramp.elements[1].color = (0, 0, 0, 1)
    water = f.mix(water, line.outputs[0], f.mix(near, swell, 1, "MULTIPLY"), "ADD")
    stipple = f.new("ValToRGB")
    f.wire(f.mix(short, swell, 0.34), stipple.inputs["Fac"])
    stipple.color_ramp.elements[0].position = 0.631
    stipple.color_ramp.elements[1].position = 0.754
    stipple.color_ramp.elements[1].color = (0.68, 0.96, 1, 1)
    water = f.mix(water, stipple.outputs[0], 0.61, "ADD")
    f.wire(water, f.inputs["Base Color"])
    f.inputs["IOR"].default_value = 1.333
    f.inputs["Roughness"].default_value = 0.145
    f.inputs["Metallic"].default_value = 0.12
    f.bump(f.mix(short, swell, 0.53), 0.57, 0.113)
    return f.mat
