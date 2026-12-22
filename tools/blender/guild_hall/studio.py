"""Re-import the actual packed scene. Check the walkable surface and light it for Cycles."""

import sys
from math import cos, radians, sin, tau

import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree

from . import layout, pack


def unpack(path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(path))
    root = bpy.data.objects[pack.ROOT]
    assert root.type == "MESH"
    assert all(bpy.data.objects[name].parent == root for name in (pack.TABLE, pack.FIRE))
    for obj in list(bpy.context.scene.objects):
        if obj != root and obj.parent != root:
            bpy.data.objects.remove(obj, do_unlink=True)
    bpy.context.view_layer.update()
    return bpy.context.scene


def spatial_index(scene):
    points, triangles, labels = [], [], []
    for obj in scene.objects:
        offset = len(points)
        points.extend(obj.matrix_world @ v.co for v in obj.data.vertices)
        triangles.extend(tuple(offset + i for i in p.vertices) for p in obj.data.polygons)
        labels.extend([obj.name] * len(obj.data.polygons))
    return BVHTree.FromPolygons(points, triangles, all_triangles=True), labels


def obstruction(tree, labels, feet, eye, start, subject=None):
    """Trace through the fully transparent part of the GLSL and WGSL cutaway."""
    focus = feet + Vector((0, 0, 0.55))
    ray = eye - focus
    inv = 1 / ray.length
    ray.normalize()
    direction = (eye - start).normalized()
    for _ in range(64):
        # The exploration camera clips at 1.5 m. No credit for the dithered rim.
        p, _, index, _ = tree.ray_cast(start, direction, (eye - start).length - 1.5)
        if p is None:
            return None
        rel = p - focus
        depth = rel.dot(ray)
        radius = (rel - ray * depth).length / max(0.25, 1 - depth * inv)
        if labels[index] == pack.FIRE:
            hidden = depth > 0.86 and p.z > 0.54 and radius < 0.5
        else:
            front = rel.xy.dot(ray.xy)
            tread = min(3.36 + 0.11, focus.z - 0.44 + max(0.0, 0.48 * rel.y))
            wall = front >= 0.54 and rel.z >= 2.15
            hidden = front > 0.04 and p.z > tread and (radius < 1.95 or wall)
        if not hidden and labels[index] != subject:
            return labels[index]
        start = p + direction * 0.004
    raise ValueError("Too many surfaces between subject and camera")


def probes():
    """Sample each centre and the edges and corners one millimetre inside its cell."""
    inset = layout.CELL // 2 - 1
    for x, z, surface, _ in layout.centres():
        if surface:
            for dx in (-inset, 0, inset):
                for dz in (-inset, 0, inset):
                    kind, y = layout.sample(x + dx, z + dz)
                    assert kind == surface
                    yield x + dx, z + dz, y


def sightlines(tree, labels):
    """Check legs, torso and head at each probe in eight directions of orbit."""
    count = 0
    for x, z, y in probes():
        feet = Vector((x * 0.001, -z * 0.001, y * 0.001))
        for pitch, distance in ((36, 7.5), (36, 25), (44, 15.5), (62, 7.5), (62, 25)):
            a = radians(pitch)
            out = distance * cos(a)
            for i in range(8):
                b = i * tau / 8
                eye = feet + Vector((out * sin(b), -out * cos(b), 1.05 + distance * sin(a)))
                for height in (0.21, 1.05, 2.1):
                    hit = obstruction(tree, labels, feet, eye, feet + Vector((0, 0, height)))
                    if hit:
                        raise ValueError(f"{hit} hides hero at {(x, z)} from {(pitch, i * 45, distance)}")
                    count += 1
    print("Clear sightlines", count, flush=True)


def table_views(tree, labels):
    """Keep the tactical relief visible from the door, quest stop and gallery."""
    angle = radians(44)
    count = 0
    for x, y, z in (layout.SPAWN, (250, 0, 1750), (250, layout.RISE, -8250), (250, layout.RISE, -8750)):
        feet = Vector((x * 0.001, -z * 0.001, y * 0.001))
        south = 1 if z < 0 else -1
        eye = feet + Vector((0, south * 15.5 * cos(angle), 1.05 + 15.5 * sin(angle)))
        for i in range(-4, 5):
            for j in range(-2, 3):
                point = Vector((i * 0.25, j * 0.25, layout.TABLE[1] * 0.001))
                hit = obstruction(tree, labels, feet, eye, point, pack.TABLE)
                if hit:
                    raise ValueError(f"{hit} hides the relief at {point} from {(x, z)}")
                count += 1
    print("Clear table views", count, flush=True)


def check(scene):
    # Scan centre and near-edge boot positions. Blender's local +Y faces north.
    tree, labels = spatial_index(scene)
    count, misses, worst = 0, [], 0
    for px, pz, h in probes():
        base = (px * 0.001, -pz * 0.001, h * 0.001 + 0.13)
        p, _, _, d = tree.ray_cast(base, (0, 0, -1), 0.26)
        if p is None:
            misses.append((px, pz, h, "gap"))
        else:
            worst = max(worst, abs(d - 0.13))
        # Probe a 40 cm wide body up to 2.06 m, including steering
        # within one millimetre of the edge of every traversable cell.
        for ox, oz in [
            (0, 0),
            (200, 0),
            (-200, 0),
            (0, 200),
            (0, -200),
            (141, 141),
            (141, -141),
            (-141, 141),
            (-141, -141),
        ]:
            foot = ((px + ox) * 0.001, -(pz + oz) * 0.001, h * 0.001 + 0.21)
            hit = tree.ray_cast(foot, (0, 0, 1), 1.85)
            if hit[0] is not None:
                misses.append((px, pz, h, labels[hit[2]]))
        count += 1
    print(
        "Walkable probes",
        count,
        "max floor error (mm)",
        round(1000 * worst, 1),
        "FAILED",
        len(misses),
        misses[:12],
        flush=True,
    )
    if misses or worst >= 0.10:
        raise ValueError("Floor gap or obstructed route in the packed scene")
    table_views(tree, labels)
    sightlines(tree, labels)


def link(data):
    obj = bpy.data.objects.new(data.name, data)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def light(p, energy, color, r, target=None):
    item = link(bpy.data.lights.new("Softbox" if target else "Wick", "AREA" if target else "POINT"))
    item.location = p
    item.data.energy, item.data.color = energy, color
    if target:
        item.data.size = r
        item.rotation_euler = (Vector(p) - Vector(target)).to_track_quat("Z", "Y").to_euler()
    else:
        item.data.shadow_soft_size = r


def cycles(scene, draft):
    scene.world = bpy.data.worlds.new("Indigo dusk")
    scene.world.color = (0.15, 0.19, 0.34)
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 4 if draft else 96
    scene.cycles.max_bounces = 5
    scene.cycles.use_denoising = True
    if sys.platform == "darwin":
        prefs = bpy.context.preferences.addons["cycles"].preferences
        if any(d.type == "METAL" for d in prefs.get_devices_for_type("METAL")):
            prefs.compute_device_type = "METAL"
            scene.cycles.device = "GPU"
    scene.render.resolution_x = 1920
    scene.render.resolution_y = 1080
    scene.render.resolution_percentage = 60 if draft else 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.render.image_settings.compression = 54
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    for mat in bpy.data.materials:
        if mat.name in ("Aether", "Honey", "Amber", "Garnet", "Lapis", "Embers"):
            bsdf = mat.node_tree.nodes.get("Principled BSDF")
            bsdf.inputs["Emission Strength"].default_value = 2.3 if mat.name != "Honey" else 3.1


def lighting():
    bpy.ops.mesh.primitive_plane_add(size=220, location=(0, 0, -0.833))
    mat = bpy.data.materials.new("Midnight ink")
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.017, 0.035, 0.077, 1)
    bsdf.inputs["Roughness"].default_value = 0.95
    bsdf.inputs["Specular IOR Level"].default_value = 0
    bpy.context.object.data.materials.append(mat)
    light((-8, -10, 18), 2900, (1, 0.79, 0.60), 12, (0, 0, 0))
    light((10, -4, 12), 2240, (0.58, 0.72, 1), 10, (0, 0, 3))
    light((-6, 14, 13), 7500, (0.31, 0.68, 1), 11, (0, 0, 0))
    light((0, -14, 5), 1360, (1, 0.68, 0.39), 7, (0, -8, 2))
    light((0, 10, 7), 680, (0.42, 0.83, 1), 1.45)
    light((0, 5.6, 1.34), 690, (1, 0.23, 0.043), 0.7)
    light((0, -0.4, 4.4), 524, (1, 0.77, 0.52), 2.6, (0, 0, 0))
    for x, y, z in layout.LAMPS:
        light((x * 0.001, -z * 0.001 - 0.20, y * 0.001 + 0.13), 127, (1, 0.44, 0.107), 0.32)
    for x, y, z in layout.CROWNS:
        light((x * 0.001, -z * 0.001, y * 0.001 - 0.42), 322, (1, 0.59, 0.22), 0.9)


def shoot(scene, output, draft):
    cycles(scene, draft)
    lighting()
    scene.camera = camera = link(bpy.data.cameras.new("Grand Hall"))
    camera.data.type = "PERSP"
    camera.data.sensor_fit = "HORIZONTAL"
    camera.data.lens = 35.5
    a, b = radians(10), radians(28)
    eye = Vector((sin(a) * cos(b), -cos(a) * cos(b), sin(b)))
    camera.location = Vector((0, 1, 3.5)) + eye * 43.5
    camera.rotation_euler = eye.to_track_quat("Z", "Y").to_euler()
    scene.render.filepath = str(output)
    bpy.ops.render.render(write_still=True)
