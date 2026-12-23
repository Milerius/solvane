"""Blender 5.3.1. Run with -b --factory-startup --python-exit-code 1 -P <script> -- --render.
Use --out /tmp/dir --draft for inspection or omit flags for the two GLBs and portals only.
"""

import json
from math import cos, radians, sin
from pathlib import Path
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from spines import abbey, facades, landscape, paving
from spines.layout import BELFRY, CRYPT, OUT, metadata
from spines.pack import Spine
from mainland.layout import PORTAL, YAW


def export(theme, out):
    meta = metadata(theme)
    name = "dungeon_" + theme.name
    for i in range(3):
        paving.courtyard(theme, i)
    for i in range(2):
        paving.passage(theme, i)
    abbey.build(theme)
    landscape.exterior(theme)
    pack = Spine(name, meta)
    pack.dungeon(meta)
    pack.save(out / (name + ".glb"))
    (out / (name + "_meta.json")).write_text(json.dumps(meta, indent=2) + "\n")


def entrances(out):
    """The overworld has its own placement. Both dungeon-local frames stay fixed."""
    for theme in (BELFRY, CRYPT):
        facades.build(theme)
    pack = Spine("Approaches")
    pack.entrances()
    belfry = pack.nodes[pack.roots[0]]
    assert belfry["name"] == "Entrance_SunkenBelfry"
    belfry["translation"] = PORTAL
    if YAW:
        angle = radians(YAW) / 2
        belfry["rotation"] = [0, sin(angle), 0, cos(angle)]
    pack.save(out / "dungeon_entrances.glb")


def main(args):
    out = Path(args[args.index("--out") + 1]).resolve() if "--out" in args else OUT
    out.mkdir(exist_ok=True, parents=True)
    if "--preview-only" not in args:
        if "--entrances-only" not in args:
            for theme in (BELFRY, CRYPT):
                export(theme, out)
        entrances(out)
    if "--check" in args:
        from spines.probes import check, load

        assert all([check(load(out, theme), theme) for theme in (BELFRY, CRYPT)])
    if "--render" in args or "--draft" in args:
        from spines.studio import preview

        preview(out, "--draft" in args, CRYPT if "--crypt" in args else BELFRY)


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
