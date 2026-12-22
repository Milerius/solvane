"""Blender 5.3.1. Run with -b --factory-startup --python-exit-code 1 -P <script> -- --render.
Use --out /tmp/dir --draft for inspection or omit flags for the two GLBs and portals only.
"""

import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from spines import abbey, facades, landscape, paving
from spines.layout import BELFRY, CRYPT, OUT, metadata
from spines.pack import Spine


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


def main(args):
    out = Path(args[args.index("--out") + 1]).resolve() if "--out" in args else OUT
    out.mkdir(exist_ok=True, parents=True)
    if "--preview-only" not in args:
        for theme in (BELFRY, CRYPT):
            export(theme, out)
        # Facades go in their own overworld pack, never in the dungeon scene.
        for theme in (BELFRY, CRYPT):
            facades.build(theme)
        pack = Spine("Approaches")
        pack.entrances()
        pack.save(out / "dungeon_entrances.glb")
    if "--check" in args:
        from spines.probes import check, load

        assert all([check(load(out, theme), theme) for theme in (BELFRY, CRYPT)])
    if "--render" in args or "--draft" in args:
        from spines.studio import preview

        preview(out, "--draft" in args, CRYPT if "--crypt" in args else BELFRY)


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
