"""Frame the exported mainland in Cycles, including the live ferry at its berth."""

import json
from pathlib import Path
import sys
import tempfile

import blf
import bpy
import imbuf
from mathutils import Vector
import numpy as np
import OpenImageIO as oiio

from . import finishes
from .layout import CHUNKS, OUT, STONE, index
from .runtime import Scene

VIEWS = [
    ("The Grand Mainland", "Valdoria, Solmere & Aethelwood", (20, 5, -39), (20, 185, 241), 253),
    ("Valdoria", "Kip's River-Span & the Sun Court", (-30.7, 5.9, 12.5), (-52, 37, 68), 32.8),
    ("Solmere Marshes", "The Bell-Abbey & Suntide Quay", (85, 6.8, -17), (148, 42, -39), 31.7),
    ("Aethelwood Canopy", "The Crystal Spring & Canopy Watch", (-15, 14.45, -96), (12, 40.95, -56), 27.6),
]
TARGET = "mainland_grand_preview.png"


def link(data):
    item = bpy.data.objects.new(data.name, data)
    bpy.context.scene.collection.objects.link(item)
    return item


def blender(p):
    x, y, z = p
    return Vector((x, -z, y))


def dress(p, m):
    """Match the live draw families. Plates use world projection like the game."""
    name, mat = p.name, p.material
    if name.startswith("Entrance_"):
        return {0: 7, 2: 4, 3: "honey"}[mat]
    if name == "Suntide_Bay" or (name == "Anim_Solmere_Water" and mat == 4):
        return "sea"
    if name == "Anim_Pond" and mat == 4:
        return np.array([-1 if key == "pond" else -2 for _, key, _, size in p.spans for _ in range(size)])
    if mat:
        return {1: 6, 2: "honey", 3: "aether", 4: "pool", 5: "cascade", 6: "foam"}[mat]
    if "Canopy" in name or "Foliage" in name:
        return 11
    if name in ("Env_OakTrunk", "Redwood", "Whispering_Grove", "Suspension_Roots"):
        return 10
    if name in ("Env_Bridge", "Eastern_Cove_Timber_Pier", "Bridge_Valdoria_Aethelwood",
                "Cove_Mooring", "Ferry_Quay", "Anim_Skiff"):
        return 2
    if name in ("Forest_Floor", "Reef", "Env_Island"):
        kinds = np.full(len(p.faces), 0, np.int32)
        for tag, key, start, size in p.spans:
            if key == "coast":
                pos = np.asarray(p.vertices)[p.faces[start:start + size]].mean(axis=1)
                kinds[start:start + size] = [0 if m["surfaces"][index(x, z)] == STONE else 3 for x, _, z in pos]
            elif tag in ("cliff", "bed") or key in ("outcrop", "headwaters", "spillway", "belfry_hill"):
                kinds[start:start + size] = 1
        return kinds
    if name in ("Env_Shrine", "Tower_Joinery", "Bell_Tower", "Abbey_Masonry"):
        normals = np.asarray(p.normals)[p.faces].mean(axis=1)
        rgb = np.asarray(p.colors)[p.faces].mean(axis=1)
        slope = abs(normals[:, 1])
        warm = (rgb[:, 0] > rgb[:, 1] * 1.37) & (rgb[:, 1] > 51)
        dark = (rgb[:, 0] < 123) & (rgb[:, 1] < 67) & (rgb[:, 0] > rgb[:, 1])
        roof = (slope > 0.21) & (slope < 0.95)
        return np.select([roof, dark, warm], [9, 2, 8], default=7)
    if name in ("Watchtower_Terrace", "Ritual_Circle", "Sea_Arch_Bridge",
                "Bridge_Valdoria_Solmere", "Abbey_Terrace"):
        return 0
    if name.startswith(("Anim_Pond", "Anim_Koi", "Anim_Aethel_Spring", "Anim_Solmere_Water")):
        return "plain"
    return 7


def upload(p, atlas, paint):
    mesh = bpy.data.meshes.new(p.name)
    mesh.from_pydata([blender(v) for v in p.vertices], [], p.faces)
    mesh.update()
    mesh.polygons.foreach_set("use_smooth", np.ones(len(mesh.polygons), dtype=bool))
    mesh.normals_split_custom_set_from_vertices([blender(v) for v in p.normals])
    color = mesh.color_attributes.new(name="SunInk", type="FLOAT_COLOR", domain="POINT")
    color.data.foreach_set("color", (np.asarray(p.colors, np.float32) / 255).ravel())
    finish = dress(p, atlas)
    # Keep the cloth in the existing facade draw, but use the twill sheet
    # instead of projecting stone courses across the pennants in Cycles.
    for role, _, start, size in p.spans:
        if role == "cloth":
            if isinstance(finish, int):
                finish = np.full(len(p.faces), finish, np.int32)
            finish[start:start + size] = 4
    if isinstance(finish, np.ndarray):
        labels, ids = np.unique(finish, return_inverse=True)
        for slot in labels:
            mesh.materials.append(paint({-1: "pool", -2: "sea"}.get(int(slot), int(slot))))
        mesh.polygons.foreach_set("material_index", ids.astype(np.int32))
    else:
        mesh.materials.append(paint(finish))
    obj = link(mesh)
    if any(m.name == "Suntide Bay" for m in mesh.materials):
        obj.visible_shadow = False
    if p.name == "Anim_Skiff":
        dock = atlas["skiff_route"]["solmere_dock"]
        obj.location = blender([dock["water_" + k] for k in "xyz"])
        obj.rotation_euler.z = dock["yaw_mrad"] / 1000


def populate(root, draft):
    atlas = json.loads((root / "continent_meta.json").read_text())
    cache = {"sea": finishes.sea(atlas)}

    def paint(k):
        if k not in cache:
            cache[k] = finishes.surface(k, draft) if isinstance(k, int) else finishes.accent(k)
        return cache[k]

    for file in (*CHUNKS, "dungeon_entrances.glb", "transit_and_interior.glb"):
        model = Scene((OUT if file.startswith("transit_") else root) / file)
        for p in model.primitives(lambda name: name not in ("Interior_Shrine", "Entrance_SilentCrypt")):
            upload(p, atlas, paint)
    # Continuous open-water plane supplied separately by the runtime.
    mesh = bpy.data.meshes.new("Open sea")
    mesh.from_pydata([(-650, -650, -0.38), (650, -650, -0.38), (650, 650, -0.38),
                      (-650, 650, -0.38)], [], [(0, 1, 2, 3)])
    mesh.materials.append(cache["sea"])
    link(mesh)
    for lights in atlas["lantern_positions"]:
        for xyz in lights:
            light = bpy.data.lights.new("Lamp honey", "POINT")
            light.energy, light.shadow_soft_size, light.color = 22, 0.34, (1, 0.34, 0.07)
            link(light).location = blender(xyz)


def cycles(scene, draft):
    scene.world = bpy.data.worlds.new("Sea light")
    scene.world.color = (0.31, 0.55, 0.83)
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 6 if draft else 56
    scene.cycles.max_bounces = 5
    scene.cycles.diffuse_bounces = 2
    scene.cycles.use_denoising = True
    scene.render.use_persistent_data = True
    if sys.platform == "darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        if any(d.type == "METAL" for d in prefs.get_devices_for_type("METAL")):
            prefs.compute_device_type = "METAL"
            scene.cycles.device = "GPU"
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.render.image_settings.compression = 14
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    for ray, power, hue, angle in [
        ((-8, -4, 10), 5.63, (1, 0.86, 0.62), 0.127),
        ((4, 8, 6), 1.81, (1, 0.8, 0.53), 0.182),
        ((2, -6, 2), 1.03, (0.75, 0.89, 1), 0.46),
    ]:
        sun = bpy.data.lights.new("Clear morning", "SUN")
        sun.energy, sun.angle, sun.color = power, angle, hue
        link(sun).rotation_euler = Vector(ray).to_track_quat("Z", "Y").to_euler()
    scene.camera = link(bpy.data.cameras.new("Survey"))
    scene.camera.data.clip_end = 1000
    scene.camera.data.sensor_fit = "HORIZONTAL"


def photograph(scene, i, w, h, dest):
    title, _, target, eye, scale = VIEWS[i]
    cam = scene.camera
    cam.data.type = "ORTHO" if i == 0 else "PERSP"
    if i == 0:
        cam.data.ortho_scale = scale
    else:
        cam.data.lens = scale
    cam.location = blender(eye)
    cam.rotation_euler = (cam.location - blender(target)).to_track_quat("Z", "Y").to_euler()
    scene.render.resolution_x, scene.render.resolution_y = w, h
    scene.render.filepath = str(dest)
    print("Rendering", title, w, h, scene.cycles.device, flush=True)
    bpy.ops.render.render(write_still=True)
    src = oiio.ImageInput.open(str(dest))
    rgb = src.read_image(format=oiio.FLOAT)
    src.close()
    return rgb[:, :, :3] * 255


def label(bar, title, text, k):
    width, height = bar.shape[1], bar.shape[0]
    fonts = Path("/System/Library/Fonts/Supplemental")
    spans = []
    for name, value, size, color in [("Georgia", title, 22, (255, 235, 185)),
                                      ("Georgia Italic", text, 17, (208, 221, 209))]:
        path = fonts / (name + ".ttf")
        font = blf.load(str(path)) if path.is_file() else 0
        blf.size(font, k * size)
        spans.append((font, value, int(blf.dimensions(font, value)[0]), color, size))
    pen = (width - spans[0][2] - spans[1][2] - 38 * k) // 2
    marks = [pen - 18 * k]
    for font, value, length, color, size in spans:
        buf = imbuf.new((width, height))
        with blf.bind_imbuf(font, buf):
            blf.size(font, size * k)
            blf.color(font, 1, 1, 1, 1)
            blf.position(font, pen, 12 * k, 0)
            blf.draw_buffer(font, value)
        with buf.with_buffer() as data:
            alpha = np.asarray(data)[::-1, :, 3:4].astype("f") / 255
        bar[:] = bar * (1 - alpha) + np.asarray(color) * alpha
        pen += length + 38 * k
        marks.append(pen - 19 * k)
    mid = height // 2
    bar[mid:mid + k, 18 * k:marks[0]] = (113, 101, 73)
    bar[mid:mid + k, marks[2]:-18 * k] = (113, 101, 73)
    for center in marks:
        for dy in range(-4 * k, 4 * k):
            half = 4 * k - abs(dy)
            bar[mid + dy, center - half:center + half] = (222, 171, 90)


def preview(root, draft):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    cycles(scene, draft)
    populate(root, draft)
    k = 1 if draft else 2
    image = np.full((1080*k, 1920*k, 3), (9, 32, 40), dtype="f")
    with tempfile.TemporaryDirectory(dir=root) as work:
        for i, (title, text, *_) in enumerate(VIEWS):
            x, y = (8 + 956 * (i % 2)) * k, (8 + 536 * (i // 2)) * k
            w, h = 948 * k, 488 * k
            plate = photograph(scene, i, w, h, Path(work) / f"{i}.png")
            image[y:y+h, x:x+w] = plate
            label(image[y+h:y+h+40*k, x:x+w], title, text, k)
    if k > 1:
        image = image.reshape(1080, k, 1920, k, 3).mean(axis=(1, 3))
    path = root / "textures" / TARGET
    path.parent.mkdir(exist_ok=True)
    dst = oiio.ImageOutput.create(str(path))
    dst.open(str(path), oiio.ImageSpec(1920, 1080, 3, oiio.UINT8))
    dst.write_image(np.clip(image + 0.5, 0, 255).astype("u1"))
    dst.close()
    print("Showcase", path, flush=True)
