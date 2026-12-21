#!/usr/bin/env python3
"""Exact coplanar overlapping-triangle detector for exported glTF 2.0 (.glb) assets.

Flags triangle pairs on the same plane (within 3 mm) with at least 1 cm²
of projected overlap, which can cause depth-buffer z-fighting / blinking
during camera motion in WebGL2.
"""

from __future__ import annotations

import json
import math
import struct
import sys
from collections import defaultdict
from pathlib import Path

PLANE_TOL = 0.003   # 3.0 mm coplanar threshold
AREA_TOL = 1e-4     # 1 cm^2 minimum overlap area to report
NORM_DOT = 0.9985


def mat4_mul(a: list[float], b: list[float]) -> list[float]:
    out = [0.0] * 16
    for c in range(4):
        for r in range(4):
            out[c * 4 + r] = sum(a[k * 4 + r] * b[c * 4 + k] for k in range(4))
    return out


def node_matrix(node: dict) -> list[float]:
    if "matrix" in node:
        return list(node["matrix"])
    tx, ty, tz = node.get("translation", [0.0, 0.0, 0.0])
    qx, qy, qz, qw = node.get("rotation", [0.0, 0.0, 0.0, 1.0])
    sx, sy, sz = node.get("scale", [1.0, 1.0, 1.0])
    xx, yy, zz = qx * qx, qy * qy, qz * qz
    xy, xz, yz = qx * qy, qx * qz, qy * qz
    wx, wy, wz = qw * qx, qw * qy, qw * qz
    return [
        (1 - 2 * (yy + zz)) * sx, (2 * (xy + wz)) * sx, (2 * (xz - wy)) * sx, 0.0,
        (2 * (xy - wz)) * sy, (1 - 2 * (xx + zz)) * sy, (2 * (yz + wx)) * sy, 0.0,
        (2 * (xz + wy)) * sz, (2 * (yz - wx)) * sz, (1 - 2 * (xx + yy)) * sz, 0.0,
        tx, ty, tz, 1.0,
    ]


def xform(m: list[float], p: tuple[float, float, float]) -> tuple[float, float, float]:
    x, y, z = p
    return (
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    )


def parse_glb_triangles(path: Path):
    data = path.read_bytes()
    magic, version, _ = struct.unpack_from("<III", data, 0)
    assert magic == 0x46546C67 and version == 2
    jlen, jtype = struct.unpack_from("<II", data, 12)
    assert jtype == 0x4E4F534A
    gltf = json.loads(data[20 : 20 + jlen])
    boff = 20 + jlen
    blen, btype = struct.unpack_from("<II", data, boff)
    assert btype == 0x004E4942
    blob = memoryview(data[boff + 8 : boff + 8 + blen])

    def accessor_view(idx: int):
        acc = gltf["accessors"][idx]
        bv = gltf["bufferViews"][acc["bufferView"]]
        start = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
        return acc, blob[start:]

    nodes = gltf.get("nodes", [])
    scenes = gltf.get("scenes", [])
    roots = scenes[gltf.get("scene", 0)].get("nodes", []) if scenes else []
    ident = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]
    tris = []

    def walk(ni: int, parent_m: list[float]):
        node = nodes[ni]
        name = node.get("name", f"node_{ni}")
        # Skip origin-parked hero templates and interior cutaway from exterior cross-checks
        m = mat4_mul(parent_m, node_matrix(node))
        if "mesh" in node:
            mesh = gltf["meshes"][node["mesh"]]
            for prim in mesh["primitives"]:
                mat_idx = prim.get("material", 0)
                mat = gltf.get("materials", [{}])[mat_idx]
                if mat.get("alphaMode") == "BLEND":
                    continue
                pos_acc, pos_buf = accessor_view(prim["attributes"]["POSITION"])
                verts = [
                    xform(m, struct.unpack_from("<fff", pos_buf, i * 12))
                    for i in range(pos_acc["count"])
                ]
                idx_acc, idx_buf = accessor_view(prim["indices"])
                fmt = "<H" if idx_acc["componentType"] == 5123 else "<I"
                step = 2 if idx_acc["componentType"] == 5123 else 4
                inds = [struct.unpack_from(fmt, idx_buf, i * step)[0] for i in range(idx_acc["count"])]
                for t in range(0, len(inds), 3):
                    a, b, c = verts[inds[t]], verts[inds[t + 1]], verts[inds[t + 2]]
                    tris.append((name, a, b, c))
        for ch in node.get("children", []):
            walk(ch, m)

    for r in roots:
        nname = nodes[r].get("name", "")
        if nname.startswith("Hero_") or nname == "Anim_Skiff" or nname.startswith("Anim_Koi"):
            continue
        walk(r, ident)
    return tris


def tri_plane(a, b, c):
    ux, uy, uz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
    vx, vy, vz = c[0] - a[0], c[1] - a[1], c[2] - a[2]
    nx, ny, nz = uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx
    mag = math.sqrt(nx * nx + ny * ny + nz * nz)
    if mag < 1e-7:
        return None
    nx, ny, nz = nx / mag, ny / mag, nz / mag
    # Canonicalize normal orientation so front/back coplanar faces bucket together
    if (nx < -1e-5) or (abs(nx) <= 1e-5 and ny < -1e-5) or (abs(nx) <= 1e-5 and abs(ny) <= 1e-5 and nz < 0):
        nx, ny, nz = -nx, -ny, -nz
    d = nx * a[0] + ny * a[1] + nz * a[2]
    return (nx, ny, nz, d)


def basis(n):
    nx, ny, nz = n
    ref = (1.0, 0.0, 0.0) if abs(nx) < 0.8 else (0.0, 1.0, 0.0)
    ux = ny * ref[2] - nz * ref[1]
    uy = nz * ref[0] - nx * ref[2]
    uz = nx * ref[1] - ny * ref[0]
    um = math.sqrt(ux * ux + uy * uy + uz * uz)
    ux, uy, uz = ux / um, uy / um, uz / um
    vx = ny * uz - nz * uy
    vy = nz * ux - nx * uz
    vz = nx * uy - ny * ux
    return (ux, uy, uz), (vx, vy, vz)


def poly_area(pts):
    if len(pts) < 3:
        return 0.0
    s = 0.0
    for i in range(len(pts)):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % len(pts)]
        s += x1 * y2 - x2 * y1
    return abs(s) * 0.5


def clip_poly(subject, clip):
    out = list(subject)
    # Ensure clip is CCW
    s = sum(clip[i][0] * clip[(i + 1) % len(clip)][1] - clip[(i + 1) % len(clip)][0] * clip[i][1] for i in range(len(clip)))
    if s < 0:
        clip = list(reversed(clip))
    for i in range(len(clip)):
        a = clip[i]
        b = clip[(i + 1) % len(clip)]
        if not out:
            return []
        inp = out
        out = []
        ax, ay = a
        bx, by = b
        ex, ey = bx - ax, by - ay
        prev = inp[-1]
        prev_in = (ex * (prev[1] - ay) - ey * (prev[0] - ax)) >= -1e-7
        for curr in inp:
            curr_in = (ex * (curr[1] - ay) - ey * (curr[0] - ax)) >= -1e-7
            if curr_in:
                if not prev_in:
                    out.append(intersect(prev, curr, a, b))
                out.append(curr)
            elif prev_in:
                out.append(intersect(prev, curr, a, b))
            prev, prev_in = curr, curr_in
    return out


def intersect(p1, p2, p3, p4):
    dx1, dy1 = p2[0] - p1[0], p2[1] - p1[1]
    dx2, dy2 = p4[0] - p3[0], p4[1] - p3[1]
    denom = dx1 * dy2 - dy1 * dx2
    if abs(denom) < 1e-12:
        return p1
    t = ((p3[0] - p1[0]) * dy2 - (p3[1] - p1[1]) * dx2) / denom
    return (p1[0] + t * dx1, p1[1] + t * dy1)


def scan_glb(path: Path):
    return scan_triangles(parse_glb_triangles(path))


def scan_triangles(tris):
    buckets = defaultdict(list)
    for name, a, b, c in tris:
        pl = tri_plane(a, b, c)
        if pl is None:
            continue
        nx, ny, nz, d = pl
        # Sweep by plane distance below so a rounding boundary cannot split a joint.
        bx = (round(nx * 50), round(ny * 50), round(nz * 50))
        minx = min(a[0], b[0], c[0])
        maxx = max(a[0], b[0], c[0])
        miny = min(a[1], b[1], c[1])
        maxy = max(a[1], b[1], c[1])
        minz = min(a[2], b[2], c[2])
        maxz = max(a[2], b[2], c[2])
        buckets[bx].append((d, name, a, b, c, pl, (minx, maxx, miny, maxy, minz, maxz)))

    findings = defaultdict(list)
    for items in buckets.values():
        n = len(items)
        if n < 2:
            continue
        items.sort(key=lambda item: item[0])
        for i in range(n):
            d1, n1, a1, b1, c1, p1, bb1 = items[i]
            for j in range(i + 1, n):
                d2, n2, a2, b2, c2, p2, bb2 = items[j]
                if d2 - d1 > PLANE_TOL:
                    break
                # Axis-aligned faces have zero extent on one axis. Test projected
                # area after clipping, never require positive volume in 3D.
                if (
                    bb1[1] < bb2[0] - PLANE_TOL or bb2[1] < bb1[0] - PLANE_TOL
                    or bb1[3] < bb2[2] - PLANE_TOL or bb2[3] < bb1[2] - PLANE_TOL
                    or bb1[5] < bb2[4] - PLANE_TOL or bb2[5] < bb1[4] - PLANE_TOL
                ):
                    continue
                if abs(p1[0] * p2[0] + p1[1] * p2[1] + p1[2] * p2[2]) < NORM_DOT:
                    continue
                u, v = basis(p1[:3])
                proj = lambda pt: (pt[0] * u[0] + pt[1] * u[1] + pt[2] * u[2], pt[0] * v[0] + pt[1] * v[1] + pt[2] * v[2])
                poly = clip_poly([proj(a1), proj(b1), proj(c1)], [proj(a2), proj(b2), proj(c2)])
                area = poly_area(poly)
                if area >= AREA_TOL:
                    center = (
                        round((a1[0] + b1[0] + c1[0] + a2[0] + b2[0] + c2[0]) / 6, 2),
                        round((a1[1] + b1[1] + c1[1] + a2[1] + b2[1] + c2[1]) / 6, 2),
                        round((a1[2] + b1[2] + c1[2] + a2[2] + b2[2] + c2[2]) / 6, 2),
                    )
                    key = (min(n1, n2), max(n1, n2))
                    findings[key].append((area, center, (round(p1[0], 2), round(p1[1], 2), round(p1[2], 2))))
    return findings


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("assets/runtime")
    total_pairs = 0
    for glb in sorted(root.glob("*.glb")):
        findings = scan_glb(glb)
        pairs = sum(len(v) for v in findings.values())
        total_pairs += pairs
        print(f"=== {glb.name}: {pairs} coplanar overlapping triangle pairs ===")
        for (n1, n2), hits in sorted(findings.items(), key=lambda kv: -len(kv[1])):
            sample_area = max(h[0] for h in hits)
            sample_c = hits[0][1]
            sample_n = hits[0][2]
            print(f"  {n1} <-> {n2}: {len(hits)} pairs (max_area={sample_area:.4f} m^2, sample={sample_c}, norm={sample_n})")
    return 1 if total_pairs > 0 else 0


if __name__ == "__main__":
    raise SystemExit(main())
