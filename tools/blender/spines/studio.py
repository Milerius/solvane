"""Light the shipped meshes and the same shared terrain library for Cycles."""

from math import cos, radians, sin

import bpy
from mathutils import Vector
from guild_hall.studio import cycles, light, link
from .layout import OUT, LAMPS
from .probes import load


def surface(mat, bsdf, geo, noise, cliff):
    graph = mat.node_tree
    name = "mossy_cliff_strata" if cliff else "limestone_cobbles"
    tex = graph.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(
        str(OUT / "textures/pbr_4k" / (name + "_2k_albedo.webp")), check_existing=True
    )
    tex.projection = "BOX"
    tex.projection_blend = 0.38
    scale = graph.nodes.new("ShaderNodeVectorMath")
    scale.operation = "SCALE"
    scale.inputs["Scale"].default_value = 0.18 if cliff else 0.25
    graph.links.new(geo, scale.inputs[0])
    graph.links.new(scale.outputs[0], tex.inputs[0])
    mix = graph.nodes.new("ShaderNodeMixRGB")
    mix.blend_type = "OVERLAY"
    mix.inputs[0].default_value = 0.32
    graph.links.new(bsdf.inputs["Base Color"].links[0].from_socket, mix.inputs[1])
    graph.links.new(tex.outputs["Color"], mix.inputs[2])
    graph.links.new(mix.outputs[0], bsdf.inputs["Base Color"])
    detail = graph.nodes.new("ShaderNodeMixRGB")
    detail.inputs[0].default_value = 0.39
    graph.links.new(tex.outputs["Color"], detail.inputs[1])
    graph.links.new(noise, detail.inputs[2])
    return detail.outputs[0]


def sea(mat, bsdf, geo, noise):
    graph = mat.node_tree
    voro = graph.nodes.new("ShaderNodeTexVoronoi")
    voro.feature = "DISTANCE_TO_EDGE"
    voro.inputs["Scale"].default_value = 0.39
    graph.links.new(geo, voro.inputs["Vector"])
    warp = graph.nodes.new("ShaderNodeMath")
    warp.operation = "MULTIPLY_ADD"
    graph.links.new(noise, warp.inputs[0])
    warp.inputs[1].default_value = 0.77
    graph.links.new(voro.outputs["Distance"], warp.inputs[2])
    ramp = graph.nodes.new("ShaderNodeValToRGB")
    r = ramp.color_ramp
    r.elements[0].position = 0.17
    r.elements[0].color = (0.32, 0.88, 0.91, 1)
    r.elements[1].position = 0.66
    r.elements[1].color = (0.009, 0.051, 0.133, 1)
    r.elements.new(0.32).color = (0.039, 0.287, 0.36, 1)
    r.elements.new(0.44).color = (0.016, 0.172, 0.244, 1)
    graph.links.new(warp.outputs[0], ramp.inputs[0])
    graph.links.new(ramp.outputs[0], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.19
    bsdf.inputs["IOR"].default_value = 1.333


def finishes():
    for mat in bpy.data.materials:
        graph = mat.node_tree
        if not graph or not (bsdf := graph.nodes.get("Principled BSDF")):
            continue
        if mat.name in ("Amber Flame", "Luminous Inlay"):
            bsdf.inputs["Emission Strength"].default_value = 6 if mat.name == "Amber Flame" else 3.9
            continue
        water = mat.name == "Brine"
        geo = graph.nodes.new("ShaderNodeNewGeometry").outputs["Position"]
        noise = graph.nodes.new("ShaderNodeTexNoise")
        graph.links.new(geo, noise.inputs[0])
        noise.inputs["Scale"].default_value = 0.94 if water else 6
        noise.inputs["Detail"].default_value = 5
        height = noise.outputs["Fac"]
        if water:
            sea(mat, bsdf, geo, height)
        elif mat.name in ("Sea Limestone", "Travertine", "Sea Stack"):
            height = surface(mat, bsdf, geo, height, mat.name == "Sea Stack")
        bump = graph.nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = 0.36
        bump.inputs["Distance"].default_value = 0.29 if water else 0.039
        graph.links.new(height, bump.inputs["Height"])
        graph.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])


def oculus():
    # Confine participating dust to the cone between the brass orrery and the dais.
    bpy.ops.mesh.primitive_cone_add(
        vertices=64, radius1=2.49, radius2=1.69, depth=7.15, location=(0, 46, 6.56)
    )
    mat = bpy.data.materials.new("Sun dust")
    graph = mat.node_tree
    nodes = graph.nodes
    dust = nodes.new("ShaderNodeVolumeScatter")
    dust.inputs["Color"].default_value = (1, 0.77, 0.31, 1)
    dust.inputs["Density"].default_value = 0.052
    dust.inputs["Anisotropy"].default_value = -0.12
    out = nodes.get("Material Output")
    for item in list(out.inputs["Surface"].links):
        graph.links.remove(item)
    graph.links.new(dust.outputs[0], out.inputs["Volume"])
    bpy.context.object.data.materials.append(mat)
    zenith = link(bpy.data.lights.new("Zenith", "SPOT"))
    zenith.location = (0, 46, 16)
    zenith.data.energy = 38700
    zenith.data.spot_size = radians(24)
    zenith.data.spot_blend = 0.45
    zenith.data.shadow_soft_size = 0.41
    zenith.data.color = (1, 0.71, 0.30)


def mist():
    # A thin band of coastal spray just below the promenades. Fade it before
    # the waterline and before it reaches the lowest paving stones.
    bpy.ops.mesh.primitive_cube_add(size=2, location=(0, 21, -2.82), scale=(66, 77, 4.12))
    mat = bpy.data.materials.new("Sea mist")
    g = mat.node_tree
    cloud = g.nodes.new("ShaderNodeVolumeScatter")
    cloud.inputs["Color"].default_value = (0.31, 0.75, 0.94, 1)
    cloud.inputs["Anisotropy"].default_value = -0.23
    spline = g.nodes.new("ShaderNodeValToRGB")
    spline.color_ramp.elements[0].color = (0, 0, 0, 1)
    spline.color_ramp.elements[1].color = (0, 0, 0, 1)
    spline.color_ramp.elements.new(0.44).color = (0.057, 0.057, 0.057, 1)
    split = g.nodes.new("ShaderNodeSeparateXYZ")
    g.links.new(g.nodes.new("ShaderNodeTexCoord").outputs["Generated"], split.inputs[0])
    g.links.new(split.outputs["Z"], spline.inputs["Fac"])
    g.links.new(spline.outputs["Color"], cloud.inputs["Density"])
    out = g.nodes.get("Material Output")
    for item in list(out.inputs["Surface"].links):
        g.links.remove(item)
    g.links.new(cloud.outputs[0], out.inputs["Volume"])
    bpy.context.object.data.materials.append(mat)


def light_spine(scene):
    scene.world.color = (0.18, 0.29, 0.54)
    sun = link(bpy.data.lights.new("Silver lining", "SUN"))
    sun.data.energy = 0.93
    sun.data.color = (0.76, 0.9, 1)
    sun.data.angle = radians(9)
    sun.rotation_euler = (radians(54), radians(-20), radians(24))
    for j, lights in enumerate(LAMPS):
        for x, y, z in lights:
            light(
                (x, -z, y + 0.27),
                (298, 417, 366)[j],
                [(1, 0.33, 0.061), (1, 0.44, 0.103), (1, 0.24, 0.047)][j],
                0.53,
            )
    light((4, -4, 14), 3150, (0.39, 0.75, 1), 13, (0, 0, 0))
    light((0, 17, 15), 2900, (1, 0.55, 0.28), 11, (0, 19, 1))
    light((-5, 39, 17), 2880, (0.41, 0.70, 1), 10, (0, 40, 2))
    light((-3, -4, 2), 196, (0.15, 1, 0.87), 0.75)
    for x in (-2, 2):
        light((x, 40, 3.34), 85, (1, 0.53, 0.15), 0.64)
    light((24, 20, 10), 3880, (0.37, 0.64, 0.95), 24, (0, 20, 0))
    light((-20, 38, 17), 5160, (0.37, 0.77, 1), 19, (0, 20, 0))
    oculus()
    mist()


def preview(out, draft, theme):
    scene = load(out, theme)
    cycles(scene, draft)
    scene.cycles.samples = 8 if draft else 96
    finishes()
    light_spine(scene)
    scene.camera = camera = link(bpy.data.cameras.new("Three tolls"))
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = 66
    camera.data.clip_end = 300
    a, b = radians(67), radians(43)
    eye = Vector((sin(a) * cos(b), -cos(a) * cos(b), sin(b)))
    camera.location = Vector((0, 21, 2.85)) + eye * 84
    camera.rotation_euler = eye.to_track_quat("Z", "Y").to_euler()
    image = out / "textures" / f"dungeon_{theme.name}_spine_preview.png"
    image.parent.mkdir(exist_ok=True)
    scene.render.filepath = str(image)
    bpy.ops.render.render(write_still=True)
