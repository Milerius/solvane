"""Verify the shipped Grand Mainland without Blender, a browser or external packages."""

from collections import Counter
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tooling"))

from check_coplanar import parse_glb_triangles, scan_triangles
from mainland import geometry, routes
from mainland.layout import CHUNKS, OUT
from mainland.runtime import Scene


def exterior(root):
    """Scan all coexisting opaque triangles together, including seams between files."""
    triangles = []
    for path in [*(root / name for name in CHUNKS), root / "dungeon_entrances.glb",
                 OUT / "transit_and_interior.glb"]:
        # Exclude the other island's portal and the separately instanced guild interior.
        if path.name in CHUNKS:
            triangles.extend(parse_glb_triangles(path))
            continue
        visible = {p.name for p in Scene(path).primitives(
            lambda name: name not in ("Interior_Shrine", "Entrance_SilentCrypt"))}
        triangles.extend(t for t in parse_glb_triangles(path) if t[0] in visible)
    hits = scan_triangles(triangles)
    if hits:
        raise ValueError(f"Exterior overlap {[(k, v[0]) for k, v in hits.items()][:5]}")
    print(len(triangles), "opaque exterior triangles together, 0 coplanar overlaps")


def main(root):
    m = routes.read_atlas(root / "continent_meta.json")
    peak = routes.grade(m)
    ceiling = routes.interpolation_bound(m)
    reached = routes.flood(m)
    routes.network(m, reached)
    routes.riding_lanes(m)
    fields = routes.exploration(m, reached)
    routes.mounted(m)
    print("Grand Guild Hall unchanged, 480 x 420 cells at 0.5 m")
    print(f"BFS {len(reached)} connected, {len(reached)/4:.2f} square metres, max eight-way step {peak} mm")
    print(f"Maximum absolute walk height {ceiling} mm, signed 32-bit height interpolation safe")
    print("Cells by province", sorted(Counter(m["regions"][i] for i in reached).items()))
    print(f"9 districts, 18 level combat fields ({len(fields)} cells), 24 harvest sites, all stops grounded")
    length = geometry.check(root, m, reached)
    print(f"Skiff {length:.2f} m, 6 waypoints, 7001 linear and 7001 spline poses clear")
    exterior(root)
    routes.controls(m)
    print("Rejected severed tidal causeway, 400 mm step, height overflow and submerged route obstruction")


if __name__ == "__main__":
    if not __debug__:
        sys.exit("Run the checker with assertions enabled")
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else OUT)
