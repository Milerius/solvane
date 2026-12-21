"""Solvane humanoid authoring kit. Import in Blender 5.3.1 in Object mode."""

from dataclasses import dataclass
from math import cos, pi, radians, sin, sqrt, tau

import bpy
import numpy as np
from mathutils import Euler, Matrix, Quaternion, Vector

FPS = 30
REVISION = "couture-24-v1"
BODIES = {"Tall": 1.0, "Agile": 0.95}

# Aegiswarden bind in millimetres. This sequence, not Blender's depth-first
# iteration, defines the skin indices. Blender +X is the character's left.
BIND = (
    ("Root", None, (0, 0, 0)),
    ("Hips", "Root", (0, 0, 811)),
    ("Spine", "Hips", (0, 0, 927)),
    ("Chest", "Spine", (0, 0, 1064)),
    ("Neck", "Chest", (0, 0, 1232)),
    ("Head", "Neck", (0, 0, 1317)),
    ("HairBack", "Head", (0, 74, 1409)),
    ("ShoulderL", "Chest", (64, 0, 1195)),
    ("UpperArmL", "ShoulderL", (218, 0, 1177)),
    ("ForearmL", "UpperArmL", (285, 7, 956)),
    ("HandL", "ForearmL", (315, -67, 761)),
    ("ShoulderR", "Chest", (-64, 0, 1195)),
    ("UpperArmR", "ShoulderR", (-218, 0, 1177)),
    ("ForearmR", "UpperArmR", (-285, 7, 956)),
    ("HandR", "ForearmR", (-315, -67, 761)),
    ("ThighL", "Hips", (95, 0, 811)),
    ("ShinL", "ThighL", (134, -23, 451)),
    ("FootL", "ShinL", (170, 0, 94)),
    ("ThighR", "Hips", (-95, 0, 811)),
    ("ShinR", "ThighR", (-134, -23, 451)),
    ("FootR", "ShinR", (-170, 0, 94)),
    ("CloakTop", "Chest", (-122, 68, 1247)),
    ("CloakMid", "CloakTop", (-312, 118, 1230)),
    ("CloakTip", "CloakMid", (-447, 113, 1134)),
)
JOINTS = tuple(name for name, _, _ in BIND)
# Offset from the joint head, followed by XYZ orientation in degrees.
SOCKETS = {
    "Socket_Head": ("Head", (0, 0, 151), (0, 0, 0)),
    "Socket_HandR": ("HandR", (0, -29, -69), (22, -19, 3)),
    "Socket_HandL": ("HandL", (0, -29, -69), (0, 0, 22)),
    "Socket_Back": ("Chest", (0, 163, 116), (0, 0, 0)),
    "Socket_Amulet": ("Chest", (0, -165, 70), (0, 0, 0)),
    "Socket_Waist": ("Hips", (0, -132, 50), (0, 0, 0)),
}
COVERAGE = {"HAIR_UPPER": 1, "HAIR_SIDE": 2, "COLLAR": 4}
ZONES = ("undyed", "skin", "hair", "cloth_primary", "cloth_secondary", "trim", "glow_accent")


def rotation(x=0, y=0, z=0):
    return Euler(tuple(map(radians, (x, y, z))), "XYZ").to_quaternion()


def rest_points(body):
    scale = BODIES[body]
    points = {name: Vector(mm) * (scale / 1000) for name, _, mm in BIND}
    # Keep the head and hat in the same size family on both bodies.
    points["HairBack"] = points["Head"] + Vector((0, .074, .092))
    return points


def _link(name, data=None):
    obj = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def build_rig(body="Tall"):
    """Build an unscaled, neutral, metre-space armature and six bone anchors."""
    points = rest_points(body)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1
    scene.render.fps, scene.render.fps_base = FPS, 1
    rig = _link("Solvane_" + body, bpy.data.armatures.new(REVISION))
    rig["rig_revision"], rig["body"] = REVISION, body
    bpy.context.view_layer.objects.active = rig
    rig.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    try:
        edit = rig.data.edit_bones
        for index, (name, parent, _) in enumerate(BIND):
            bone = edit.new(name)
            bone["joint_index"] = index
            bone.use_deform = True
            bone.head = points[name]
            child = next((key for key, p, _ in BIND if p == name), None)
            bone.tail = points[child] if child else bone.head + Vector((0, 0, -.061))
            if name == "Head":
                bone.tail = bone.head + Vector((0, 0, .151))
            if parent:
                bone.parent = edit[parent]
    finally:
        bpy.ops.object.mode_set(mode="OBJECT")
    for name, (parent, offset, angles) in SOCKETS.items():
        anchor = _link(name)
        anchor["socket_id"] = name
        anchor.empty_display_type, anchor.empty_display_size = "ARROWS", .045
        anchor.parent, anchor.parent_type, anchor.parent_bone = rig, "BONE", parent
        bpy.context.view_layer.update()
        transform = rotation(*angles).to_matrix().to_4x4()
        scale = 1 if parent == "Head" else BODIES[body]
        transform.translation = points[parent] + Vector(offset) * (scale / 1000)
        anchor.matrix_world = transform
    bpy.context.view_layer.update()
    return rig


def sockets(rig):
    """Use logical names even when Blender has suffixed duplicate object names."""
    return {obj["socket_id"]: obj for obj in rig.children if "socket_id" in obj}


def attach_equipment(rig, piece, socket_id, coverage_mask=0):
    """Place a rigid piece authored in local socket space, with its grip at zero."""
    if coverage_mask not in range(8):
        raise ValueError("Invalid coverage bits")
    piece.parent = sockets(rig)[socket_id]
    piece.matrix_parent_inverse = piece.matrix_basis = Matrix.Identity(4)
    piece["coverage_mask"] = coverage_mask
    piece["rig_revision"] = rig["rig_revision"]


def tag_coverage(mesh_obj, panels):
    """Assign complete, disjoint vertex islands. Unlisted geometry stays visible."""
    vertices = mesh_obj.data.vertices
    tags = np.zeros(len(vertices), np.uint8)
    for key, indices in panels.items():
        ids = np.asarray(list(indices))
        if not ids.size:
            continue
        if ids.dtype.kind not in "iu" or ids.min() < 0 or ids.max() >= len(vertices):
            raise ValueError(f"{key} has invalid vertex indices")
        if tags[ids].any():
            raise ValueError(f"{key} overlaps another coverage group")
        tags[ids] = COVERAGE[key]
    edges = np.empty((len(mesh_obj.data.edges), 2), np.int32)
    mesh_obj.data.edges.foreach_get("vertices", edges.ravel())
    if np.any(tags[edges[:, 0]] != tags[edges[:, 1]]):
        raise ValueError("Split coverage boundaries into complete mesh islands")
    groups = mesh_obj.vertex_groups
    for name, bit in COVERAGE.items():
        group = groups.get(name) or groups.new(name=name)
        group.remove(range(len(vertices)))
        indices = np.flatnonzero(tags == bit).tolist()
        if indices:
            group.add(indices, 1, "REPLACE")
    set_coverage(mesh_obj, 0)


def set_coverage(mesh_obj, coverage_mask):
    """Non-destructive hat preview. Combine equipped coverage bits with OR."""
    if coverage_mask not in range(8):
        raise ValueError("Invalid coverage bits")
    mesh_obj["coverage_mask"] = coverage_mask
    for name, bit in COVERAGE.items():
        key = "Hide " + name
        modifier = mesh_obj.modifiers.get(key)
        if coverage_mask & bit:
            modifier = modifier or mesh_obj.modifiers.new(key, "MASK")
            modifier.vertex_group = name
            modifier.invert_vertex_group = True
        elif modifier:
            mesh_obj.modifiers.remove(modifier)


def zone_atlas(legacy, panels):
    """Convert the old RGBA8 mask, then stamp (zone, x, y, w, h) padded islands."""
    if legacy.dtype != np.uint8 or legacy.ndim != 3 or legacy.shape[2] != 4:
        raise ValueError("Expected the original RGBA8 dye atlas")
    height, width = legacy.shape[:2]
    ids = np.where(legacy.max(axis=2) >= 128, legacy.argmax(axis=2) + 1, 0).astype(np.uint8)
    occupied = np.zeros_like(ids, dtype=bool)
    for zone, x, y, w, h in panels:
        if not (0 <= x < x + w <= width and 0 <= y < y + h <= height):
            raise ValueError("Dye panel outside UV atlas")
        rectangle = np.s_[y:y+h, x:x+w]
        if occupied[rectangle].any() or zone not in range(len(ZONES)):
            raise ValueError("Overlapping dye panels or unknown zone")
        occupied[rectangle] = True
        ids[rectangle] = zone
    return ids


def bake_dye_mask(zone_ids):
    """Bake a bottom-up UV atlas. R is the literal ID byte, G is binary coverage."""
    ids = np.asarray(zone_ids)
    if ids.ndim != 2 or not ids.size or ids.dtype.kind not in "iu":
        raise ValueError("Expected a non-empty 2D integer zone map")
    if ids.min() < 0 or ids.max() >= len(ZONES):
        raise ValueError("Dye IDs must be in 0..6")
    h, w = ids.shape
    pixels = np.zeros((h, w, 4), dtype=np.uint8)
    pixels[..., 0] = ids
    pixels[..., 1] = (ids != 0) * 255
    pixels[..., 3] = 255
    image = bpy.data.images.new("DyeMask", w, h, alpha=True, is_data=True)
    image.alpha_mode = "CHANNEL_PACKED"
    image.colorspace_settings.name = "Non-Color"
    image.pixels.foreach_set((pixels.astype(np.float32) / 255).ravel())
    image.update()
    image.pack()
    return image


def mask_node(material, image):
    node = material.node_tree.nodes.new("ShaderNodeTexImage")
    node.image, node.interpolation, node.extension = image, "Closest", "EXTEND"
    node.label = "DyeMask | ID and coverage"
    return node


def stance(drop=0, back=0, pitch=0, twist=0, lean=0, *, right=(0, 0, 0), left=(0, 0, 0), nod=0):
    """Pelvis in mm, torso in degrees, arms as (forward lift, spread, elbow flex)."""
    pose = {
        "offset": (0, back, -drop),
        "Spine": (pitch * .55, lean * .6, twist * .45),
        "Chest": (pitch * .45, lean * .4, twist * .55),
        "Neck": (-pitch * .2, 0, 0),
        "Head": (nod - pitch * .4, -lean * .35, -twist * .45),
    }
    for side, sign, arm in (("R", 1, right), ("L", -1, left)):
        lift, spread, bend = arm
        pose["Shoulder" + side] = (0, sign * spread * .16, -sign * lift * .08)
        pose["UpperArm" + side] = (-lift, sign * spread * .84, 0)
        pose["Forearm" + side] = (-bend, 0, -sign * bend * .18)
        pose["Hand" + side] = (bend * .14, 0, 0)
    return pose


@dataclass(frozen=True)
class Clip:
    end: int
    wind: int
    beat: int
    recover: int
    prepare: dict
    peak: dict
    cue: str = "impact"
    start: dict = None
    finish: dict = None
    loop: bool = False

    def markers(self):
        return {"anticipation": self.wind, self.cue: self.beat,
                "audio_cue": self.beat - 1, "vfx_spawn": self.beat, "recovery": self.recover}


REST = stance()
GUARD = stance(62, 18, 12, -18, right=(18, 18, 62), left=(46, 9, 47))
LOAD = stance(130, 58, 24, 28, right=(-38, 29, 66), left=(47, 21, 20))
CAST = stance(65, 24, 7, -9, right=(21, 22, 79), left=(21, 22, 79), nod=16)
HIGH = stance(16, 0, -9, right=(111, 28, 22), left=(111, 28, 22), nod=-23)
DOWN = stance(647, 450, -82, right=(0, 43, 5), left=(0, 29, 15), nod=-30)
DOWN.update(Spine=(-103, 0, 0), Chest=(0, 0, 0), Neck=(8, 0, 0), Head=(17, 0, 0))
SEAT = stance(364, 286, 6, right=(17, 8, 41), left=(17, 8, 41))
SADDLE = stance(288, 180, 8, right=(34, 3, 53), left=(34, 3, 53))
WAVE = stance(12, 0, 3, 10, 5, right=(10, 127, 21), left=(-8, 4, 8), nod=-5)

# Frame zero is the first sample. The four timing fields are inclusive end,
# wind-up extreme, contact or release, and start of recovery.
CLIPS = {
    "Idle": Clip(72, 12, 30, 48, REST, REST, loop=True),
    "CombatIdle": Clip(48, 9, 22, 32, GUARD, stance(85, 23, 16, -26, right=(20, 10, 73),
                       left=(55, 17, 38)), start=GUARD, finish=GUARD, loop=True),
    "Walk": Clip(24, 5, 12, 18, REST, REST, loop=True),
    "Run": Clip(16, 3, 8, 12, REST, REST, loop=True),
    "RunStop": Clip(21, 3, 7, 10, stance(64, 0, 22, right=(45, 7, 38), left=(-42, 8, 46)),
                    stance(151, 129, -17, right=(28, 35, 18), left=(15, 40, 4))),
    "TurnL": Clip(18, 4, 9, 11, stance(54, 4, 5, -12), stance(26, 6, 8, 58, right=(31, 8, 16))),
    "TurnR": Clip(18, 4, 9, 11, stance(54, 4, 5, 12), stance(26, 6, 8, -58, left=(31, 8, 16))),
    "Dash": Clip(18, 4, 12, 13, LOAD, stance(162, 34, 39, -22, right=(60, 12, 27), left=(-55, 21, 11))),
    "Melee": Clip(11, 3, 5, 6, LOAD, stance(80, 0, 25, 55, right=(105, 0, 0), left=(-42, 27, 38))),
    "Ranged": Clip(26, 9, 14, 16, stance(72, 18, 0, -49, right=(21, 70, 99), left=(79, 32, 0)),
                   stance(45, 14, -6, -32, right=(-19, 57, 86), left=(89, 15, 0)), "release"),
    "Channel": Clip(42, 9, 27, 36, CAST, HIGH, "release", finish=HIGH),
    "Release": Clip(20, 4, 8, 10, HIGH, stance(119, 30, 30, right=(95, 10, 0),
                    left=(95, 10, 0)), "release", start=HIGH),
    "Hit": Clip(15, 2, 4, 6, GUARD, stance(66, 47, -24, -23, 15, right=(-21, 23, 7),
                left=(15, 33, 17), nod=-16), start=GUARD, finish=GUARD),
    "Stagger": Clip(28, 4, 10, 13, stance(60, 45, -19), stance(229, 98, 39, 31, 20,
                    right=(16, 15, 61), left=(-25, 49, 23), nod=28)),
    "Fall": Clip(30, 7, 21, 24, stance(126, 128, -25, right=(33, 55, 8), left=(19, 54, 20)),
                 DOWN, finish=DOWN),
    "Rise": Clip(35, 5, 18, 20, stance(565, 406, -24, right=(-9, 29, 11), left=(35, 18, 49)),
                 stance(367, 213, 53, right=(54, 9, 4), left=(27, 13, 3)), start=DOWN),
    "Sit": Clip(30, 8, 22, 25, stance(121, 92, 24, right=(40, 6, 6), left=(40, 6, 6)),
                SEAT, finish=SEAT),
    "Gather": Clip(42, 9, 21, 24, stance(182, 96, 29, -14), stance(403, 132, 59, 15,
                   right=(49, 0, 2), left=(6, 27, 48), nod=28)),
    "Wave": Clip(42, 6, 12, 31, stance(31, 6, 4, right=(8, 59, 27)), WAVE, loop=True),
    "Bow": Clip(45, 7, 21, 28, stance(10, 0, -4), stance(69, 89, 54, right=(31, 4, 76),
                left=(-27, 5, 9), nod=41)),
    "Cheer": Clip(36, 8, 15, 25, GUARD, stance(8, 0, -10, -15, right=(122, 33, 9),
                   left=(15, 21, 76), nod=-13)),
    "Celebrate": Clip(54, 9, 18, 43, CAST, stance(15, 0, -7, right=(36, 132, 16),
                      left=(36, 132, 16), nod=-14)),
    "Talk": Clip(48, 6, 20, 34, stance(12, 0, 3, -9, left=(10, 10, 34)),
                 stance(9, 0, 6, 8, right=(34, 15, 69), left=(14, 12, 31)), loop=True),
    "MountSit": Clip(36, 6, 16, 25, SADDLE, stance(316, 186, 12, right=(37, 4, 54),
                     left=(37, 4, 54)), start=SADDLE, finish=SADDLE, loop=True),
    "Accent_Aegiswarden": Clip(28, 8, 13, 20, LOAD, stance(143, 28, 19, -31,
                              right=(-12, 9, 49), left=(56, 16, 29))),
    "Accent_Riftweaver": Clip(39, 10, 23, 28, CAST, stance(18, 0, -15, 26, -8,
                              right=(122, 28, 16), left=(58, 67, 8), nod=-22), "release"),
    "Accent_Hearthdruid": Clip(42, 14, 25, 31, stance(199, 110, 30, right=(36, 0, 12),
                               left=(36, 0, 12)), stance(23, 8, -6, right=(48, 62, 23),
                               left=(48, 62, 23), nod=-16), "release"),
    "Accent_Golemsmith": Clip(35, 13, 19, 23, stance(54, 21, -14, -23, right=(124, 26, 40),
                             left=(93, 2, 49)), stance(263, 97, 46, 21, right=(58, 5, 0), left=(49, 5, 5))),
    "Accent_Briarhex": Clip(33, 9, 17, 23, CAST, stance(103, 23, 20, -44, -15,
                           right=(7, 55, 90), left=(99, 14, 7), nod=11), "release"),
    "Accent_Galeblade": Clip(22, 6, 10, 12, stance(183, 41, 28, -58, right=(1, 21, 90)),
                            stance(142, 0, 29, 63, 17, right=(39, 72, 2), left=(-27, 36, 10))),
}


def _smooth(x):
    x = min(1., max(0., x))
    return x * x * (3 - 2 * x)


def _gesture(name, frame):
    clip = CLIPS[name]
    keys = [(0, clip.start or REST), (clip.wind, clip.prepare), (clip.beat, clip.peak),
            (clip.recover, clip.peak), (clip.end, clip.finish or REST)]
    for (a, first), (b, last) in zip(keys, keys[1:]):
        if frame <= b:
            weight = _smooth((frame - a) / (b - a))
            pose = {k: Vector(v).lerp(Vector(last[k]), weight) for k, v in first.items()}
            break
    t = frame / clip.end
    envelope = _smooth(frame / clip.beat) * _smooth((clip.end - frame) / (clip.end - clip.recover))
    flutter = envelope * sin(3 * tau * t)
    if name == "Wave":
        pose["ForearmR"].y += 21 * flutter
        pose["HandR"].y += 31 * flutter
    elif name == "Talk":
        pose["HandR"].z += 26 * flutter
        pose["Head"].x += 7 * flutter
    elif name == "Celebrate":
        pose["Chest"].y += 13 * flutter
        pose["offset"].z -= 35 * envelope * sin(3 * tau * t) ** 2
    elif name == "Accent_Aegiswarden":
        pose["HandL"].x += 53 * envelope
    elif name == "Dash" and clip.wind < frame < clip.beat:
        pose["offset"].z += 184 * sin(pi * (frame - clip.wind) / (clip.beat - clip.wind)) ** 2
    if name in {"Idle", "CombatIdle", "MountSit"}:
        pose["Spine"].y += 2.4 * sin(tau * t)
        pose["Chest"].x += 2.1 * cos(tau * t)
        pose["Head"].z += 4 * sin(tau * t - .5)
        pose["UpperArmL"].x += 3 * sin(tau * t)
        pose["UpperArmR"].x -= 3 * sin(tau * t)
    return pose


def _gait(run, phase):
    drive = cos(tau * phase)
    bounce = sin(tau * phase * 2) ** 2
    drop = 45 + 40 * bounce if run else 21 + 18 * bounce
    swing, elbow = (43, 62) if run else (25, 20)
    # Left foot starts in front, right arm reaches forward.
    pose = stance(drop, 0, 17 if run else 5, 12 * drive, 3 * sin(tau * phase),
                  right=(swing * drive, 5, elbow), left=(-swing * drive, 5, elbow))
    return {k: Vector(v) for k, v in pose.items()}


def _foot_offset(name, side, frame):
    """In-place ankle target. During stance travel cancels actor displacement."""
    clip = CLIPS[name]
    t = frame / clip.end
    if name in {"Walk", "Run"}:
        support, reach, height = (.5, .14, .086) if name == "Walk" else (.375, .20, .178)
        phase = (t + (.5 if side == "R" else 0)) % 1
        if phase <= support:
            return Vector((0, reach * (2 * phase / support - 1), 0))
        swing = (phase - support) / (1 - support)
        return Vector((0, reach * cos(pi * swing), height * sin(pi * swing) ** 2))
    if name == "Dash" and clip.wind < frame < clip.beat:
        lift = sin(pi * (frame - clip.wind) / (clip.beat - clip.wind)) ** 2
        return Vector((0, .22 if side == "L" else -.21, .235)) * lift
    if name in {"TurnL", "TurnR"}:
        phase = 2 * t - (side != name[-1])
        if 0 < phase < 1:
            return Vector((.035 if side == "L" else -.035, -.05, .06)) * sin(pi * phase) ** 2
    return Vector()


def _fit_pelvis(rest, targets, shift):
    """Lower both hips together if a long step exhausts either leg's reach."""
    for side, target in targets.items():
        hip, knee, ankle = (rest[key + side] for key in ("Thigh", "Shin", "Foot"))
        reach = (hip - knee).length + (ankle - knee).length
        delta = hip + shift - target
        if delta.length > reach:
            vertical = reach ** 2 - delta.x ** 2 - delta.y ** 2
            if vertical <= 0 or delta.z < 0:
                raise ValueError(f"{side} step exceeds leg span")
            shift.z -= delta.z - sqrt(vertical) + .0001


def _solve_leg(rest, side, shift, target, rotations):
    """Two rigid links, projected knee pole and a counter-rotated level sole."""
    thigh, shin, foot = (part + side for part in ("Thigh", "Shin", "Foot"))
    upper = rest[shin] - rest[thigh]
    lower = rest[foot] - rest[shin]
    line = target - (rest[thigh] + shift)
    distance = line.length
    if not abs(upper.length - lower.length) < distance <= upper.length + lower.length + 1e-6:
        raise ValueError(f"{side} ankle outside IK reach at {distance:.5f} m")
    axis = line.normalized()
    pole = upper - upper.project(upper + lower)
    if pole.length < 1e-5 or pole.y >= 0:
        pole = Vector((0, -1, 0))
    pole = (pole - pole.project(axis)).normalized()
    along = (upper.length_squared - lower.length_squared + distance ** 2) / (2 * distance)
    bent = axis * along + pole * sqrt(max(0, upper.length_squared - along ** 2))
    thigh_q = upper.rotation_difference(bent)
    shin_q = lower.rotation_difference(line - bent)
    rotations[thigh] = thigh_q
    rotations[shin] = thigh_q.inverted() @ shin_q
    rotations[foot] = shin_q.inverted()


def _sample(name, frame, rest, scale):
    clip = CLIPS[name]
    if clip.loop and frame == clip.end:
        frame = 0
    phase = frame / clip.end
    gait = name in {"Walk", "Run"}
    pose = _gait(name == "Run", phase) if gait else _gesture(name, frame)
    shift = pose.pop("offset") * (scale / 1000)
    rotations = {key: rotation(*angles) for key, angles in pose.items()}
    targets = {s: rest["Foot" + s] + _foot_offset(name, s, frame) * scale for s in "LR"}
    _fit_pelvis(rest, targets, shift)
    for side, target in targets.items():
        _solve_leg(rest, side, shift, target, rotations)
    pulse = sin(pi * phase) ** 2
    if name in {"Fall", "Rise", "Sit", "Channel"}:
        pulse = 0
    for i, key in enumerate(("HairBack", "CloakTop", "CloakMid", "CloakTip")):
        sway = sin(tau * phase * (2 if gait else 1) - .52 * i)
        strength = (9 if gait else 4) * (1 if clip.loop else pulse)
        rotations[key] = rotation(strength * sway, strength * .4 * cos(tau * phase), 0)
    return shift, rotations


def _add_curves(bag, bone, prop, values):
    path = bone.path_from_id(prop)
    for index, column in enumerate(zip(*values)):
        curve = bag.fcurves.new(path, index=index, group_name=bone.name)
        points = curve.keyframe_points
        points.add(len(column))
        coords = np.column_stack((np.arange(len(column)), column)).astype(np.float32)
        points.foreach_set("co", coords.ravel())
        for point in points:
            point.interpolation = "LINEAR"
        curve.update()


def _action(rig, name, rest, scale):
    clip = CLIPS[name]
    samples = [_sample(name, f, rest, scale) for f in range(clip.end + 1)]
    action = bpy.data.actions.new(name)
    action["clip_id"], action["fps"] = name, FPS
    action["event_markers"] = clip.markers()
    action["stride_m"] = {"Walk": .56, "Run": .40 / .375}.get(name, 0.) * scale
    action.use_cyclic = clip.loop
    for key, frame in clip.markers().items():
        action.pose_markers.new(key).frame = frame
    slot = action.slots.new("OBJECT", rig.name)
    strip = action.layers.new("Pose").strips.new(type="KEYFRAME")
    bag = strip.channelbags.new(slot)
    # Map world-aligned rest rotations into each Blender edit bone's local basis.
    for key in JOINTS[1:]:
        bone = rig.pose.bones[key]
        basis = bone.bone.matrix_local.to_quaternion()
        inverse = basis.inverted()
        if key == "Hips":
            _add_curves(bag, bone, "location", [inverse @ delta for delta, _ in samples])
        values = []
        for _, angles in samples:
            q = inverse @ angles.get(key, Quaternion()) @ basis
            q.normalize()
            if values and values[-1].dot(q) < 0:
                q.negate()
            values.append(q)
        _add_curves(bag, bone, "rotation_quaternion", values)
    return action


def attach_actions(rig):
    """Bake a fresh named library on an unanimated Solvane armature."""
    data = rig.animation_data_create()
    if data.action or data.nla_tracks:
        raise ValueError("Use an unanimated rig to preserve existing Actions and NLA tracks")
    scene = bpy.context.scene
    scene.render.fps, scene.render.fps_base = FPS, 1
    rest = {k: rig.data.bones[k].head_local.copy() for k in JOINTS}
    scale = (rest["Hips"].z - rest["Root"].z) / .811
    for key in JOINTS:
        rig.pose.bones[key].rotation_mode = "QUATERNION"
    actions = {}
    for name in CLIPS:
        action = actions[name] = _action(rig, name, rest, scale)
        track = data.nla_tracks.new()
        track.name, track.mute = name, True
        strip = track.strips.new(name, 0, action)
        strip.action_slot = action.slots[0]
        strip.extrapolation = "NOTHING"
    data.action = actions["Idle"]
    data.action_slot = data.action.slots[0]
    return actions
