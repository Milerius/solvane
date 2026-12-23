"""Build the three playable provinces and their atlas in Blender 5.3.1.

blender -b --factory-startup --python-exit-code 1 -P tools/blender/build_grand_mainland.py -- --render
"""

from argparse import ArgumentParser
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

import bpy

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from build_dungeon_spines import entrances
from mainland import aethelwood, architecture, flora, ground, kit, lanterns, pack, shore, solmere, spans, valdoria, water
from mainland.atlas import Atlas
from mainland.layout import CHUNKS, OUT


def build(folder):
    atlas = Atlas()
    for r, province in enumerate((valdoria, solmere, aethelwood)):
        shop = kit.Workshop(r)
        ground.landscape(shop)
        if r == 1:
            ground.tide(shop)
        ground.surf(shop)
        spans.walkways(shop)
        lanterns.street(shop)
        water.build(shop)
        architecture.waystone(shop)
        province.build(shop)
        flora.build(shop)
        shore.build(shop)
        ground.courts(shop)
        atlas.add(shop)
        for kind, faces in shop.setbacks.items():
            for tri in faces:
                atlas.obstruction(kind, tri, False)
        pack.export(shop, folder)
    atlas.finish()
    atlas.export(folder)
    entrances(folder)


def publish(args):
    """Finish and verify every file before replacing any shipped content."""
    from check_grand_mainland import main as verify

    with TemporaryDirectory(dir=args.out) as temp:
        stage = Path(temp)
        build(stage)
        verify(stage)
        if args.art_only:
            for name in ("continent_meta.json", "dungeon_entrances.glb"):
                assert (stage / name).read_bytes() == (OUT / name).read_bytes(), f"Contract drift in {name}"
        if args.render or args.draft:
            from mainland.studio import preview, TARGET

            preview(stage, args.draft)
            (args.out / "textures").mkdir(exist_ok=True)
            (stage / "textures" / TARGET).replace(args.out / "textures" / TARGET)
        publish_files = CHUNKS if args.art_only else (*CHUNKS, "dungeon_entrances.glb", "continent_meta.json")
        for filename in publish_files:
            (stage / filename).replace(args.out / filename)


def main(argv):
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUT)
    parser.add_argument("--art-only", action="store_true", help="Verify both contracts and publish only terrain meshes")
    parser.add_argument("--render", action="store_true")
    parser.add_argument("--preview-only", action="store_true", help="Render already packed GLBs")
    parser.add_argument("--draft", action="store_true", help="Quick lighting proof")
    args = parser.parse_args(argv)
    if bpy.app.version != (5, 3, 1):
        parser.error("Use Blender 5.3.1 for reproducible geometry")
    if not __debug__:
        parser.error("The geometry verifier requires assertions")
    args.out.mkdir(exist_ok=True, parents=True)
    if not args.preview_only:
        publish(args)
    else:
        from mainland.studio import preview

        preview(args.out, args.draft)


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
