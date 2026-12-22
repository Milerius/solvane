"""Check the packed geometry after transforms, including shared door meshes."""

from math import radians

import bpy
from mathutils import Quaternion
from mathutils.bvhtree import BVHTree
from .layout import ROOMS, field, metadata, GATES, EXIT


def samples(theme):
    for i, (_, _, w, _) in enumerate(ROOMS):
        for z, h, mask in field(theme, i):
            for x in range(-w, w + 1):
                if mask & (1 << (x + w)):
                    yield x, z, h / 1000
    for gallery in metadata(theme)["corridors"]:
        for j, y in enumerate(gallery["treads_mm"]):
            for x in gallery["lanes"]:
                yield x, gallery["z"][0] - 0.5 - j, y / 1000


def check(scene, theme):
    # Rotate through the same hinge space as the live presentation. Restore
    # closed leaves before lighting the still.
    leaves = [
        obj for root in [*(g[0] for g in GATES), EXIT[0]] for obj in bpy.data.objects[root].children
    ]
    saved = [obj.rotation_quaternion.copy() for obj in leaves]
    for obj, q in zip(leaves, saved):
        d = -98 if obj.name.endswith("_R") else 98
        if obj.name.startswith("Gate_"):
            obj.location.z += 0.43 if "Nave" in obj.name else 0.61
        obj.rotation_quaternion = q @ Quaternion((0, 0, 1), radians(d))
    bpy.context.view_layer.update()
    points, triangles, names = [], [], []
    for obj in scene.objects:
        if obj.type != "MESH":
            continue
        base = len(points)
        points.extend(obj.matrix_world @ v.co for v in obj.data.vertices)
        triangles.extend(tuple(base + i for i in p.vertices) for p in obj.data.polygons)
        names.extend([obj.name] * len(obj.data.polygons))
    tree = BVHTree.FromPolygons(points, triangles, all_triangles=True)
    bad, worst, count = [], 0, 0
    for x, z, y in samples(theme):
        for dx, dz in [(0, 0), (-0.22, 0), (0.22, 0), (0, -0.22), (0, 0.22)]:
            p = (x + dx, -z + dz, y + 0.14)
            foot = tree.ray_cast(p, (0, 0, -1), 0.3)
            body = tree.ray_cast(p, (0, 0, 1), 1.94)
            if foot[0] is None or abs(foot[3] - 0.14) > 0.077:
                bad.append((x, z, "feet", names[foot[2]] if foot[0] else None))
            else:
                worst = max(worst, abs(foot[3] - 0.14))
            if body[0] is not None:
                bad.append((x, z, "body", names[body[2]]))
            count += 1
    print(
        theme.name,
        count,
        "capsule probes,",
        round(worst * 1000),
        "mm maximum floor relief,",
        len(bad),
        "obstructions",
        sorted(set(bad), key=str)[:90],
        flush=True,
    )
    for obj, q in zip(leaves, saved):
        obj.rotation_quaternion = q
        if obj.name.startswith("Gate_"):
            obj.location.z -= 0.43 if "Nave" in obj.name else 0.61
    bpy.context.view_layer.update()
    return not bad


def load(out, theme):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(out / f"dungeon_{theme.name}.glb"))
    bpy.context.view_layer.update()
    return bpy.context.scene
