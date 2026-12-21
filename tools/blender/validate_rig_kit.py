"""Headless proof for both proportions. Writes only scratch artifacts in /tmp."""

import sys
from math import cos, isfinite, pi, sin
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "assets/blender"), str(ROOT / "tooling")]
import check_coplanar
import export_heroes_bastion_astral as bastion
import solvane_rig_kit as kit

# Reuse the project's panel tessellator, MikkTSpace, PNG and binary accessors.
# Never invoke the asset build, preview or main entry points.
g = bastion.g
PROOF = Path("/tmp/solvane_rig_kit_proof.glb")
REFERENCE = ROOT / "assets/runtime/hero_aegiswarden.glb"
EXPECTED = (
    "Idle CombatIdle Walk Run RunStop TurnL TurnR Dash Melee Ranged Channel Release Hit "
    "Stagger Fall Rise Sit Gather Wave Bow Cheer Celebrate Talk MountSit Accent_Aegiswarden "
    "Accent_Riftweaver Accent_Hearthdruid Accent_Golemsmith Accent_Briarhex Accent_Galeblade"
).split()
ANCHORS = ("Socket_Head", "Socket_HandR", "Socket_HandL", "Socket_Back",
           "Socket_Amulet", "Socket_Waist")


def check_bind(rig):
    ref = bastion.Hero(REFERENCE)
    bones = rig.data.bones
    body = rig["body"]
    expected = kit.rest_points(body)
    assert rig["rig_revision"] == kit.REVISION
    assert len(bones) == 24 and tuple(n["name"] for n in ref.nodes[:24]) == kit.JOINTS
    assert bpy.context.scene.unit_settings.scale_length == 1
    assert np.allclose(rig.matrix_world, np.eye(4))
    inverse = ref.read(ref.doc["skins"][0]["inverseBindMatrices"]).reshape(24, 4, 4)
    for i, key in enumerate(kit.JOINTS):
        bone = bones[key]
        parent = ref.nodes[ref.parents[i]]["name"] if i else None
        assert bone.use_deform and bone["joint_index"] == i and bone.length > .001, key
        assert (bone.parent.name if bone.parent else None) == parent, key
        assert (bone.head_local - expected[key]).length < 1e-6, key
        if body == "Tall":
            assert np.allclose(g.xyz(bone.head_local), -inverse[i, 3, :3], atol=1e-6), key
    anchors = kit.sockets(rig)
    assert set(anchors) == set(ANCHORS)
    assert sum("socket_id" in obj for obj in rig.children) == 6
    for i, name in enumerate(ANCHORS, 24):
        anchor = anchors[name]
        parent, offset, angles = kit.SOCKETS[name]
        mat = anchor.matrix_world
        assert anchor.parent_type == "BONE" and anchor.parent_bone == parent
        assert np.isfinite(mat).all() and abs(mat.determinant() - 1) < 1e-5
        delta = mat.translation - bones[parent].head_local
        factor = 1 if parent == "Head" else kit.BODIES[body]
        assert delta.length > .01 and (delta - Vector(offset) * (factor / 1000)).length < 1e-6
        assert np.allclose(mat.to_3x3(), kit.rotation(*angles).to_matrix(), atol=1e-6)
        if i < 28 and body == "Tall":
            assert ref.nodes[i]["name"] == name and ref.nodes[ref.parents[i]]["name"] == parent
            assert np.allclose(g.xyz(delta), ref.nodes[i]["translation"], atol=1e-6)
            assert np.allclose(g.quat(mat.to_quaternion()), ref.nodes[i]["rotation"], atol=1e-6)


def check_roster():
    """Exercise the leg solver on all shipped Order binds, including alternate joint orders."""
    for key in EXPECTED[-6:]:
        name = key.removeprefix("Accent_").lower()
        hero = bastion.Hero(ROOT / f"assets/runtime/hero_{name}.glb")
        skin, = hero.doc["skins"]
        inverse = hero.read(skin["inverseBindMatrices"]).reshape(24, 4, 4)
        rest = {hero.nodes[i]["name"]: Vector((-m[3, 0], m[3, 2], -m[3, 1]))
                for i, m in zip(skin["joints"], inverse)}
        assert rest.keys() == set(kit.JOINTS)
        scale = rest["Hips"].z / .811
        for clip, spec in kit.CLIPS.items():
            for frame in range(spec.end + 1):
                shift, q = kit._sample(clip, frame, rest, scale)
                for s in "LR":
                    hip, knee, ankle = (rest[k + s] for k in ("Thigh", "Shin", "Foot"))
                    actual = hip + shift + q["Thigh"+s] @ (
                        knee - hip + q["Shin"+s] @ (ankle - knee))
                    target = ankle + kit._foot_offset(clip, s, frame) * scale
                    assert (actual - target).length < 1e-5, (name, clip, frame, s)
    print("Roster | 6 shipped Order binds x 30 clips | ankle reach OK", flush=True)


def make_panels():
    """Build the existing adult fixture in memory with its original UV islands."""
    bastion.configure(False)
    bastion.bastion_head()
    bastion.cuirass()
    bastion.pauldrons()
    g.bind = "neck"
    g.lathe("skin", [(1194, 58), (1231, 48), (1311, 45), (1355, 58)], (12, 6), (64, 72))
    for sign, side in g.SIDES:
        bastion.arms(sign, side, False)
        bastion.legs(sign, side, False)
    for panel in g.PANELS:
        n, m = panel.resolution
        if panel.style == "face":
            panel.resolution = (40, 19)
        elif panel.style not in {"ice", "votive", "hair"}:
            panel.resolution = (max(5, round(.86 * n)), max(3, round(.84 * m)))
    g.subdivide()
    crest = next(p for p in g.PANELS if p.style == "crest")
    z = crest.xyz[:, 2]
    z += (1560 - z.max()) * g.smooth(1490, z.max(), z)
    return g.atlas(g.PANELS)


def read_pixels(image):
    w, h = image.size
    pixels = np.empty((h, w, 4), dtype=np.float32)
    image.pixels.foreach_get(pixels.ravel())
    assert np.isfinite(pixels).all() and pixels.min() >= 0 and pixels.max() <= 1
    assert np.max(abs(pixels * 255 - np.rint(pixels * 255))) < .0001
    return np.rint(pixels * 255).astype(np.uint8)


def check_dyes(legacy, materials):
    # Resolve the original four painted coverages once, before sampling.
    # Preserve the padded panel rectangles used by the existing UV atlas.
    panels = []
    for p in g.PANELS:
        if p.style in {"gold", "ice"}:
            x, y, w, h, gap = p.box
            panels.append((5 if p.style == "gold" else 6, x, y, w + 8, h + 2 * gap))
    ids = kit.zone_atlas(legacy, panels)
    image = kit.bake_dye_mask(ids)
    assert image.colorspace_settings.name == "Non-Color" and image.packed_file
    for mat in materials:
        assert kit.mask_node(mat, image).interpolation == "Closest"
    rgba = read_pixels(image)
    assert set(np.unique(rgba[..., 0])) == set(range(7))
    assert np.array_equal(rgba[..., 0], ids)
    assert np.array_equal(rgba[..., 1], (ids > 0) * 255)
    assert not rgba[..., 2].any() and (rgba[..., 3] == 255).all()
    # Adversarial adjacent IDs must survive the Blender image path exactly.
    pattern = np.array([[6, 0, 3, 5], [1, 4, 2, 0]])
    small = kit.bake_dye_mask(pattern)
    assert np.array_equal(read_pixels(small)[..., 0], pattern)
    bpy.data.images.remove(small)
    return rgba


def evaluated_mesh(obj):
    graph = bpy.context.evaluated_depsgraph_get()
    return obj.evaluated_get(graph).data


def check_coverage(obj, panels, coverage_mask):
    assert panels.keys() == kit.COVERAGE.keys()
    kit.tag_coverage(obj, panels)
    for name, indices in panels.items():
        group = obj.vertex_groups[name]
        assert indices and all(group.weight(i) == 1 for i in indices)
    for mask in range(8):
        kit.set_coverage(obj, mask)
        count = sum(len(panels[k]) for k, bit in kit.COVERAGE.items() if mask & bit)
        assert obj["coverage_mask"] == mask
        assert len(evaluated_mesh(obj).vertices) == len(obj.data.vertices) - count, mask
    kit.set_coverage(obj, coverage_mask)


def make_body(rig):
    maps = make_panels()
    mats = g.finishes("Couture", maps, ["ffffff"] * 4)
    for mat in mats[:2]:
        bastion.contour(mat)
    mask = check_dyes(maps[2], mats)
    obj = g.model(g.BODY, mats)
    groups = [obj.vertex_groups.new(name=key) for key in kit.JOINTS]
    panels = {key: [] for key in kit.COVERAGE}
    scale = kit.BODIES[rig["body"]]
    coords = []
    start = 0
    for p in g.PANELS:
        joints, weights = g.weights(p)
        for i, j in zip(*np.nonzero(weights)):
            groups[joints[i, j]].add([start + int(i)], int(weights[i, j]) / 255, "REPLACE")
        indices = range(start, start + len(p.xyz))
        if p.style == "hair":
            group = "HAIR_UPPER" if p.xyz[:, 2].min() > 1420 else "HAIR_SIDE"
            panels[group].extend(indices)
        elif p.style in {"scarf", "silk"} and p.binding == "Chest":
            panels["COLLAR"].extend(indices)
        if p.binding in {"Head", "HairBack"}:
            coords.append(p.xyz + [0, 0, 1317 * (scale - 1)])
        else:
            coords.append(p.xyz * scale)
        start += len(p.xyz)
    obj.data.vertices.foreach_set("co", (np.vstack(coords) / 1000).astype(np.float32).ravel())
    obj.data.update()
    obj.modifiers.new("Skin", "ARMATURE").object = rig
    return obj, (*maps[:2], mask), panels


def skin_nodes(out, rig):
    nodes = out.doc["nodes"]
    bones = rig.data.bones
    matrices = []
    for key in kit.JOINTS:
        bone = bones[key]
        head = bone.head_local
        offset = head - bone.parent.head_local if bone.parent else head
        index = out.add("nodes", {"name": key, "translation": g.xyz(offset)})
        if bone.parent:
            nodes[bone.parent["joint_index"]].setdefault("children", []).append(index)
        matrices.append([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, *g.xyz(-head), 1])
    out.doc["skins"] = [{"name": kit.REVISION, "joints": list(range(24)), "skeleton": 0,
                         "inverseBindMatrices": out.accessor(matrices, "MAT4")}]
    anchors = kit.sockets(rig)
    for i, name in enumerate(ANCHORS):
        if i == 4:
            out.add("nodes", {"name": g.BODY, "mesh": 0, "skin": 0})
        anchor = anchors[name]
        parent = bones[anchor.parent_bone]
        mat = anchor.matrix_world
        desc = {"name": name, "translation": g.xyz(mat.translation - parent.head_local),
                "rotation": g.quat(mat.to_quaternion())}
        nodes[parent["joint_index"]].setdefault("children", []).append(out.add("nodes", desc))
    out.doc["scenes"][0]["nodes"] = [0, 28]


def vertex_attributes(mesh):
    # Each panel has its own vertices. Reject unsplit seams rather than losing UVs.
    assert len(mesh.loops) == len(mesh.polygons) * 3 and mesh.uv_layers.active
    index = np.empty(len(mesh.loops), np.int32)
    mesh.loops.foreach_get("vertex_index", index)
    uv = np.empty((len(index), 2), np.float32)
    normals = np.empty((len(index), 3), np.float32)
    mesh.uv_layers.active.data.foreach_get("uv", uv.ravel())
    mesh.corner_normals.foreach_get("vector", normals.ravel())
    first = np.zeros(len(mesh.vertices), np.int32)
    first[index] = np.arange(len(index))
    assert np.array_equal(uv[first[index]], uv), "Split UV seams before export"
    assert np.allclose(normals[first[index]], normals, atol=1e-5), "Split sharp edges before export"
    uv[:, 1] = 1 - uv[:, 1]
    return uv[first], normals[first]


def mesh_primitive(out, mesh, group_ids, material, attributes):
    faces = np.array([p.vertices[:] for p in mesh.polygons if p.material_index == material])
    ids, remap = np.unique(faces.ravel(), return_inverse=True)
    faces = remap.reshape(-1, 3)
    assert 0 < len(ids) < 65536
    uv, normal = (values[ids] for values in attributes)
    pos = np.array([mesh.vertices[i].co[:] for i in ids])
    joints = np.zeros((len(ids), 4), np.uint8)
    weights = np.zeros_like(joints)
    for i, vertex in enumerate(ids):
        influences = [v for v in mesh.vertices[vertex].groups if v.group in group_ids and v.weight > 0]
        assert 1 <= len(influences) <= 4
        cumulative = 0.
        for j, v in enumerate(influences):
            joints[i, j] = group_ids[v.group]
            weights[i, j] = round((cumulative + v.weight) * 255) - round(cumulative * 255)
            cumulative += v.weight
        assert abs(cumulative - 1) < 1e-5
    attrs = {
        "POSITION": out.accessor(pos[:, [0, 2, 1]] * [1, 1, -1], "VEC3", target=34962, bounds=True),
        "NORMAL": out.accessor(normal[:, [0, 2, 1]] * [1, 1, -1], "VEC3", target=34962),
        "TANGENT": out.accessor(g.tangents(pos, normal, uv, faces), "VEC4", target=34962),
        "TEXCOORD_0": out.accessor(uv, "VEC2", target=34962),
        "JOINTS_0": out.accessor(joints, "VEC4", 5121, 34962),
        "WEIGHTS_0": out.accessor(weights, "VEC4", 5121, 34962, normalized=True),
    }
    return {"material": material, "indices": out.accessor(faces.ravel(), "SCALAR", 5123, 34963),
            "attributes": attrs}


def proof_mesh(rig, obj, maps):
    out = g.Glb(maps)
    out.doc["asset"].update(generator="Solvane modular QA / Blender " + bpy.app.version_string,
                            extras={"revision": kit.REVISION, "body": rig["body"], "fps": kit.FPS,
                                    "dye_zones": kit.ZONES, "coverage_mask": obj["coverage_mask"]})
    out.doc["samplers"] = [{"minFilter": 9728, "magFilter": 9728, "wrapS": 33071, "wrapT": 33071}]
    out.doc["textures"][2]["sampler"] = 0
    skin_nodes(out, rig)
    mesh = evaluated_mesh(obj)
    groups = {obj.vertex_groups[key].index: i for i, key in enumerate(kit.JOINTS)}
    attributes = vertex_attributes(mesh)
    primitives = [mesh_primitive(out, mesh, groups, i, attributes) for i in range(3)]
    out.add("meshes", {"name": g.BODY, "primitives": primitives})
    return out, len(mesh.polygons)


def play(rig, action, frame):
    data = rig.animation_data
    data.action = action
    data.action_slot = action.slots[0]
    bpy.context.scene.frame_set(frame)


def check_keys(name, action):
    clip = kit.CLIPS[name]
    assert action["clip_id"] == name and action["fps"] == 30
    assert tuple(action.frame_range) == (0, clip.end) and clip.end > 0
    markers = action["event_markers"].to_dict()
    assert markers == {m.name: m.frame for m in action.pose_markers} == clip.markers()
    assert {"anticipation", "audio_cue", "vfx_spawn", "recovery"} <= markers.keys()
    assert len({"release", "impact"} & markers.keys()) == 1
    assert all(type(f) is int and 0 <= f <= clip.end for f in markers.values())
    assert markers["anticipation"] < markers[clip.cue] < markers["recovery"]
    curves = action.layers[0].strips[0].channelbags[0].fcurves
    assert len(curves) == 23 * 4 + 3
    animated = False
    for curve in curves:
        points = curve.keyframe_points
        assert len(points) == clip.end + 1
        for frame, point in enumerate(points):
            assert point.co.x == frame and isfinite(point.co.y) and point.interpolation == "LINEAR"
            animated |= abs(point.co.y - points[0].co.y) > .001
        if clip.loop:
            assert abs(points[0].co.y - points[-1].co.y) < 1e-6
    assert animated, name


def foot_error(rig, action, frame, side):
    """Measure foot drift in simulated world space at all authored contacts."""
    name = action["clip_id"]
    clip = kit.CLIPS[name]
    key = "Foot" + side
    bone = rig.pose.bones[key]
    rest = bone.bone
    delta = bone.head - rest.head_local
    assert np.allclose(bone.matrix.to_3x3(), rest.matrix_local.to_3x3(), atol=2e-5), (name, frame, side)
    assert delta.z > -1e-5, (name, frame, side, "ground penetration", delta)
    t = frame / clip.end
    if name in {"Walk", "Run"}:
        stance = .5 if name == "Walk" else .375
        phase = (t + (.5 if side == "R" else 0)) % 1
        if phase > stance:
            assert delta.z > 0, (name, frame, "missing swing")
            return None
        delta.y -= (phase - stance / 2) * action["stride_m"]
    if name == "Dash" and clip.wind < frame < clip.beat:
        assert delta.z > 0
        return None
    if name in {"TurnL", "TurnR"} and 0 < 2 * t - (side != name[-1]) < 1:
        assert delta.z > 0
        return None
    assert delta.length < 1e-5, (name, frame, side, delta)
    return delta.length


def sample_action(rig, action, errors):
    """Sample Blender's evaluated pose back into the project's aligned joint axes."""
    name = action["clip_id"]
    check_keys(name, action)
    bones = rig.pose.bones
    basis = {k: bones[k].bone.matrix_local.to_quaternion() for k in kit.JOINTS}
    samples = []
    anchors = kit.sockets(rig)
    play(rig, action, 0)
    for frame in range(kit.CLIPS[name].end + 1):
        bpy.context.scene.frame_set(frame)
        assert np.allclose(bones["Root"].matrix_basis, np.eye(4), atol=1e-6)
        for side in "LR":
            error = foot_error(rig, action, frame, side)
            if error is not None:
                errors.append(error)
        values = [g.xyz(bones["Hips"].head)]
        for key in kit.JOINTS[1:]:
            q = basis[key] @ bones[key].matrix_basis.to_quaternion() @ basis[key].inverted()
            values.append(g.quat(q.normalized()))
        for anchor in anchors.values():
            assert abs(anchor.matrix_world.determinant() - 1) < 1e-5
        samples.append(values)
    play(rig, action, kit.CLIPS[name].beat)
    grips = [g.xyz(anchors[key].matrix_world.translation) for key in ANCHORS[:4]]
    return samples, grips


def add_animation(out, action, samples):
    count = len(samples)
    time = out.accessor(np.arange(count) / kit.FPS, "SCALAR", bounds=True)
    clip = {"name": action["clip_id"], "channels": [], "samplers": [],
            "extras": {"event_markers": action["event_markers"].to_dict(), "fps": kit.FPS,
                       "stride_m": action["stride_m"], "loop": action.use_cyclic}}
    for i, track in enumerate(zip(*samples)):
        values = np.asarray(track)
        if i:
            for j in range(1, count):
                if values[j - 1] @ values[j] < 0:
                    values[j] *= -1
        output = out.accessor(values, "VEC4" if i else "VEC3")
        target = {"node": i or 1, "path": "rotation" if i else "translation"}
        clip["channels"].append({"sampler": i, "target": target})
        clip["samplers"].append({"input": time, "output": output, "interpolation": "LINEAR"})
    return clip


def check_actions(rig, actions, out):
    assert list(actions) == EXPECTED and len(actions) == 30
    tracks = rig.animation_data.nla_tracks
    assert len(tracks) == 30
    errors, grips = [], {}
    clips = {}
    for name, action in actions.items():
        track = tracks[name]
        assert track.mute and len(track.strips) == 1
        strip = track.strips[0]
        assert strip.action == action and strip.action_slot == action.slots[0]
        assert strip.frame_start == 0 and strip.frame_end == kit.CLIPS[name].end
        frames, grips[name] = sample_action(rig, action, errors)
        clips[name] = add_animation(out, action, frames)
    assert grips["Wave"][1][1] - grips["Idle"][1][1] > .3
    assert len({tuple(np.round(np.ravel(p), 4)) for p in grips.values()}) == 30
    order = ["Idle", "Walk", "Run", "Wave"]
    out.doc["animations"] = [clips[k] for k in order + [n for n in clips if n not in order]]
    print(f'{rig["body"]} | 30 Actions, 30 NLA strips, {len(errors)} planted foot samples, '
          f'max drift {max(errors) * 1000:.6f} mm', flush=True)
    return grips


def check_glb(path, count, mask, grips, body):
    hero = bastion.Hero(path)
    doc = hero.doc
    nodes = hero.nodes
    order = [*kit.JOINTS, *ANCHORS[:4], g.BODY, *ANCHORS[4:]]
    assert [n["name"] for n in nodes] == order
    assert doc["scenes"][0]["nodes"] == [0, 28] and nodes[28]["skin"] == 0
    skin, = doc["skins"]
    assert skin["joints"] == list(range(24)) and skin["skeleton"] == 0
    inverse = hero.read(skin["inverseBindMatrices"]).reshape(24, 4, 4)
    for i, (name, parent, _) in enumerate(kit.BIND):
        if parent:
            assert order[hero.parents[i]] == parent
        world = np.eye(4)
        world[:3, 3] = g.xyz(kit.rest_points(body)[name])
        assert np.allclose(world @ inverse[i].T, np.eye(4), atol=1e-6)
    for name in ANCHORS:
        i = order.index(name)
        assert nodes[hero.parents[i]]["name"] == kit.SOCKETS[name][0]
        assert abs(np.linalg.norm(nodes[i]["rotation"]) - 1) < 1e-6
    assert len(doc["animations"]) == 30 and {c["name"] for c in doc["animations"]} == set(EXPECTED)
    for clip in doc["animations"]:
        spec = kit.CLIPS[clip["name"]]
        assert clip["extras"]["event_markers"] == spec.markers()
        assert len(clip["channels"]) == len(clip["samplers"]) == 24
        assert len({s["input"] for s in clip["samplers"]}) == 1
        times = hero.read(clip["samplers"][0]["input"]).ravel()
        assert np.allclose(times, np.arange(spec.end + 1) / 30)
        for i, sampler in enumerate(clip["samplers"]):
            values = hero.read(sampler["output"])
            assert len(values) == len(times) and sampler["interpolation"] == "LINEAR"
            if i:
                assert np.allclose(np.linalg.norm(values, axis=1), 1)
        _, actual = hero.palette(clip, spec.beat)
        assert np.allclose(actual, grips[clip["name"]], atol=2e-6), clip["name"]
    assert g.mesh_count(doc, doc["meshes"][0], hero.read, True) == count
    g.validate_textures(doc, hero.view)
    assert np.array_equal(list(hero.maps())[2], mask)
    sampler = doc["samplers"][doc["textures"][2]["sampler"]]
    assert sampler["minFilter"] == sampler["magFilter"] == 9728
    triangles = check_coplanar.parse_glb_triangles(path)
    assert len(triangles) == count > 0
    hits = check_coplanar.scan_triangles(triangles)
    assert not hits, hits
    print(f"{body} | {path.stat().st_size:,} bytes, {count:,} triangles, 0 coplanar overlapping pairs",
          flush=True)


def validate_character(rig, obj, maps, panels, coverage_mask=0):
    """Run the same authoring gate on a custom unanimated panel assembly."""
    body = rig["body"]
    check_bind(rig)
    assert obj.find_armature() == rig and np.allclose(obj.matrix_world, np.eye(4))
    assert len(obj.data.materials) == 3
    check_coverage(obj, panels, coverage_mask)
    mask = maps[2]
    assert mask.shape == (1024, 1024, 4) and mask.dtype == np.uint8
    assert set(np.unique(mask[..., 0])) == set(range(7))
    assert np.array_equal(mask[..., 1], (mask[..., 0] > 0) * 255)
    assert not mask[..., 2].any() and (mask[..., 3] == 255).all()
    print(f"{body} | bind, 6 anchors, 8 coverage states, 1024x1024 DyeMask IDs 0..6 OK")
    out, count = proof_mesh(rig, obj, maps)
    actions = kit.attach_actions(rig)
    obj.hide_set(True)
    try:
        grips = check_actions(rig, actions, out)
    finally:
        obj.hide_set(False)
        play(rig, actions["Idle"], 0)
    out.save(PROOF)
    check_glb(PROOF, count, mask, grips, body)
    return actions


def shield_fixture(rig):
    pack = bastion.Hero(ROOT / "assets/runtime/equipment_couture_pack.glb")
    mesh = next(m for m in pack.doc["meshes"] if m["name"] == "Equip_Offhand_1")
    mats = g.finishes("Shield", tuple(pack.maps()), ["ffffff"] * 4)
    verts, normals, faces, uvs, materials = [], [], [], [], []
    for prim in mesh["primitives"]:
        attributes = prim["attributes"]
        indices = pack.read(prim["indices"]).reshape(-1, 3)
        faces.extend(indices + len(verts))
        materials.extend([prim["material"]] * len(indices))
        for key, dst in (("POSITION", verts), ("NORMAL", normals)):
            dst.extend(pack.read(attributes[key])[:, [0, 2, 1]] * [1, -1, 1])
        uvs.extend(pack.read(attributes["TEXCOORD_0"])[indices] * [1, -1] + [0, 1])
    piece = g.stage_mesh(mesh["name"], verts, faces, mats, materials, True)
    piece.data.uv_layers.new().data.foreach_set("uv", np.asarray(uvs, np.float32).ravel())
    piece.data.normals_split_custom_set_from_vertices(normals)
    kit.attach_equipment(rig, piece, "Socket_HandL")
    piece.hide_render = True
    return piece


# All tiles share one orthographic camera, light rig, scale and floor baseline.
ROWS = (("Idle", "Idle"), ("Gather", "Crouch"), ("Hit", "Recoil"),
        ("Channel", "Overhead"), ("Accent_Aegiswarden", "Shield"), ("Sit", "Seated"))
TILT = .19
UP = Vector((0, sin(TILT), cos(TILT)))
FRONT = Vector((0, -cos(TILT), sin(TILT)))


def stage_position(x, y, depth=0):
    return Vector((x, 0, 0)) + y * UP + depth * FRONT


def stage_material(color):
    mat = bpy.data.materials.new(color)
    tree = mat.node_tree
    emission = tree.nodes.new("ShaderNodeEmission")
    emission.inputs[0].default_value = (*g.linear(g.rgb(color)), 1)
    tree.links.new(emission.outputs[0], tree.nodes["Material Output"].inputs[0])
    return mat


def label(text, x, y, size, material):
    font = bpy.data.curves.new(text, "FONT")
    font.body, font.size, font.align_y = text, size, "CENTER"
    font.materials.append(material)
    obj = g.link(bpy.data.objects.new(text, font))
    obj.location = stage_position(x, y, -1)
    obj.rotation_euler.x = pi / 2 - TILT
    obj.visible_shadow = False


def sheet_stage(body):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 4
    scene.cycles.max_bounces = 1
    scene.cycles.use_denoising = True
    scene.render.resolution_x, scene.render.resolution_y = 2048, 1728
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.render.filepath = f"/tmp/solvane_rig_kit_{body}.png"
    scene.view_settings.view_transform = "Standard"
    cam = g.link(bpy.data.objects.new("Proof", bpy.data.cameras.new("Orthographic")))
    scene.camera = cam
    cam.data.type, cam.data.ortho_scale = "ORTHO", 16
    cam.location, cam.rotation_euler.x = 12 * FRONT, pi / 2 - TILT
    scene.world = bpy.data.worlds.new("Sky")
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (.48, .55, .72, 1)
    for position, power, color in [((-3, -4, 6), 3.2, "ffe4c5"), ((4, 2, 3), 4, "90e5ff")]:
        sun = bpy.data.lights.new("Soft sun", "SUN")
        sun.energy, sun.color, sun.use_shadow = power, g.linear(g.rgb(color)), False
        obj = g.link(bpy.data.objects.new("Key", sun))
        obj.rotation_euler = (-Vector(position)).to_track_quat("-Z", "Y").to_euler()
    white, gold = stage_material("edf5ff"), stage_material("ffc976")
    bands = [stage_material(c) for c in ("18243a", "283850", "30435a")]
    for i, y in enumerate([0] + [4.46 - 2 * r for r in range(6)]):
        h = .99 if i else 7
        corners = [stage_position(x, y + z, -2 if i else -3)
                   for x, z in [(-9, -h), (9, -h), (9, h), (-9, h)]]
        tile = g.stage_mesh("Row", corners, [(0, 1, 2, 3)], [bands[1+i%2 if i else 0]])
        tile.visible_shadow = tile.visible_diffuse = tile.visible_glossy = False
    label("SOLVANE   /   " + body.upper(), -7.76, 6.32, .34, white)
    label("SUN-INK COUTURE     /     24 JOINTS     /     30 FPS", 1.65, 6.32, .20, gold)
    label("POSE", -7.76, 5.77, .18, gold)
    for col in range(8):
        label(f"{45 * col:03d}°", -5.38 + col * 1.72, 5.77, .21, white)
    for i, (name, title) in enumerate(ROWS):
        label(title, -7.76, 4.52 - i * 2, .245, white)
        label(f"F {kit.CLIPS[name].beat:02d}", -7.76, 4.23 - i * 2, .18, gold)
    return scene


def turntable(rig, obj, actions):
    body = rig["body"]
    scene = sheet_stage(body)
    obj.hide_render = True
    shield = shield_fixture(rig)
    for row, (name, _) in enumerate(ROWS):
        play(rig, actions[name], kit.CLIPS[name].beat)
        graph = bpy.context.evaluated_depsgraph_get()
        posed = bpy.data.meshes.new_from_object(obj.evaluated_get(graph))
        assert len(posed.polygons) > 0
        for col in range(8):
            origin = stage_position(-5.16 + col * 1.72, 3.68 - row * 2)
            placement = Matrix.Translation(origin) @ Matrix.Rotation(col * pi / 4, 4, "Z")
            model = g.link(bpy.data.objects.new(name, posed))
            model.matrix_world = placement
            if name == "Accent_Aegiswarden":
                grip = kit.sockets(rig)["Socket_HandL"].matrix_world
                assert np.allclose(shield.matrix_world, grip, atol=1e-6)
                prop = g.link(bpy.data.objects.new("Shield", shield.data))
                prop.matrix_world = placement @ shield.matrix_world
    bpy.ops.render.render(write_still=True)
    sheet = bpy.data.images.load(scene.render.filepath, check_existing=False)
    assert tuple(sheet.size) == (2048, 1728)
    image = np.empty((1728, 2048, 4), dtype=np.float32)
    sheet.pixels.foreach_get(image.ravel())
    for row in range(6):
        for col in range(8):
            x, y = round((2.84 + col * 1.72) * 128), round((11.21 - row * 2) * 128)
            tile = image[y-100:y+100, x-90:x+90, :3]
            assert np.isfinite(tile).all() and tile.std() > .045, (row, col, tile.std())
    print(f"{scene.render.filepath} | 6 poses x 8 views OK", flush=True)


def main():
    if bpy.app.version != (5, 3, 1) or not __debug__:
        raise RuntimeError("Run Blender 5.3.1 with Python assertions enabled")
    check_roster()
    for body in ("Agile", "Tall"):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        rig = kit.build_rig(body)
        obj, maps, panels = make_body(rig)
        actions = validate_character(rig, obj, maps, panels, kit.COVERAGE["HAIR_UPPER"])
        turntable(rig, obj, actions)
    print(f"PASS | both Solvane bodies | retained Tall proof at {PROOF}", flush=True)


if __name__ == "__main__":
    main()
