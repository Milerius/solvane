"""Optional release step, run headless by publish_pbr.py on a foundry workstation.

The Worker can inflate these native blocks without a Basis WASM dependency.
Both encodings derive from the same verified linear UASTC sources.
"""
import ctypes
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import zlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import build_4k_pbr_materials as foundry


def receipt(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def blocks(lib, source, target, lengths):
    handle = ctypes.c_void_p()
    status = lib.ktxTexture2_CreateFromMemory(source, ctypes.c_size_t(len(source)), 1,
                                             ctypes.byref(handle))
    foundry.check(status == 0, "Invalid Basis source")
    try:
        foundry.check(lib.ktxTexture2_TranscodeBasis(handle, target, 0) == 0, "Transcode failed")
        foundry.inspect_levels(lib, handle, target, lengths)
        base = lib.ktxTexture_GetData(handle)
        levels = []
        for i, size in enumerate(lengths):
            offset = ctypes.c_size_t()
            status = lib.ktxTexture2_GetImageOffset(handle, i, 0, 0, ctypes.byref(offset))
            foundry.check(status == 0, "Missing mip")
            levels.append(ctypes.string_at(base + offset.value, size))
        return levels
    finally:
        lib.ktxTexture2_Destroy(handle)


def stage(output, folder, material, size, records, index):
    lib = ctypes.CDLL(str(foundry.dll_path("ktx", "KTX")))
    for record in records:
        stem = f"{material['id']}_{size // 1024}k_{record['role']}"
        source = (folder / (stem + ".ktx2")).read_bytes()
        foundry.check(receipt(source) == {k: record[k] for k in ("bytes", "sha256")},
                      f"Source mismatch {stem}")
        count = 11 if size == 1024 else 1
        lengths = [max(4, size >> i)**2 for i in range(count)]
        for name, fmt in (("bc7", foundry.BC7), ("astc", foundry.ASTC_4X4)):
            levels = blocks(lib, source, fmt, lengths)
            # Two independent deflate members allow range promotion without a second tail.
            prefix = zlib.compress(b"".join(levels[1:]), 6) if count > 1 else b""
            blob = prefix + zlib.compress(levels[0], 6)
            filename = f"{stem}.{name}.bin"
            (output / filename).write_bytes(blob)
            row = {**receipt(blob), "source": record["sha256"]}
            if prefix:
                row["prefix512"] = receipt(prefix)
            index[name][filename] = row


def stage_world(output, folder, index):
    import build_world_detail_pbr as world

    doc = json.loads((world.PACK/"manifest.json").read_bytes())
    for (recipe, _, _), material in zip(world.RECIPES, doc["materials"], strict=True):
        basis = foundry.np.array(material["basis"], dtype="f")
        for size, _ in world.delivery_sources(world.PACK, folder, recipe, basis):
            records = material["tiers"][str(size)]["deliveryRecipe"]
            stage(output, folder, material, size, records, index)


def build(output, detail=False):
    index = {"bc7": {}, "astc": {}}
    with tempfile.TemporaryDirectory(dir=output) as temp:
        folder = Path(temp)
        if detail:
            stage_world(output, folder, index)
        else:
            stage_terrain(output, folder, index)
    (output / "index.json").write_text(json.dumps(index, sort_keys=True, separators=(",", ":")))


def stage_terrain(output, folder, index):
    doc = json.loads(foundry.MANIFEST.read_bytes())
    for recipe, material in zip(foundry.TILES, doc["materials"], strict=True):
        tiers = material["tiers"]
        stage(output, foundry.PACK, material, 1024, tiers["1024"]["ktx2"], index)
        basis = foundry.pigment_axes(foundry.read_maps(foundry.PACK, recipe, recipe.size)[0])
        for size in (2048, 4096):
            if str(size) in tiers:
                maps = foundry.read_maps(foundry.PACK, recipe, size)
                foundry.write_pair(folder, recipe, maps, basis, size)
                del maps
                stage(output, folder, material, size, tiers[str(size)]["deliveryRecipe"], index)


if __name__ == "__main__":
    build(Path(sys.argv[sys.argv.index("--") + 1]), "--world" in sys.argv)
