"""Rebuild the Sun-Ink hall from millimetres, preserving the original transit meshes.

blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_guild_hall.py
Use -- --draft for a work print without publishing or -- --mesh to skip Cycles.
Then run python3 tooling/generate_continent_map.py to update the shared Rust grid.
"""

import sys
from pathlib import Path

import bpy

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1] / "tooling"))
from check_coplanar import scan_glb
from guild_hall import (
    architecture,
    council,
    hearth,
    layout,
    masonry,
    pack,
    studio,
    wings,
)

STUDIO = HERE.parents[1] / "assets/blender/guild_hall"


def sculpt():
    instances = {}
    masonry.base()
    masonry.stairs(instances)
    architecture.build(instances)
    hearth.build(instances)
    council.build(instances)
    wings.build(instances)
    return pack.Hall().assemble(instances)


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    STUDIO.mkdir(parents=True, exist_ok=True)
    candidate = STUDIO / pack.OUTPUT.name
    candidate.write_bytes(sculpt())
    scene = studio.unpack(candidate)
    studio.check(scene)
    if "--draft" in sys.argv:
        studio.shoot(scene, STUDIO / "draft.png", True)
        return
    if candidate.stat().st_size > 2_621_440:
        raise ValueError("Transit pack exceeds 2.5 MiB")
    overlaps = scan_glb(candidate)
    if overlaps:
        raise ValueError({pair: len(hits) for pair, hits in overlaps.items()})
    pack.OUTPUT.write_bytes(candidate.read_bytes())
    layout.export()
    print("Published", pack.OUTPUT, flush=True)
    if "--mesh" not in sys.argv:
        studio.shoot(scene, layout.RUNTIME / "textures/guild_hall_preview.png", False)
        bpy.ops.wm.save_as_mainfile(filepath=str(STUDIO / "guild_hall.blend"))


if __name__ == "__main__":
    main()
