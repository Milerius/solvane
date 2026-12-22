"""Bake and verify the optional Sun-Ink world detail pack with Blender 5.3.1.

blender -b --factory-startup --python-exit-code 1 -t 8 -P tools/blender/build_world_detail_pbr.py
Add -- --verify to audit existing textures, or -- --verify-delivery to regenerate
the optional 1K and 2K native delivery sources and check every SHA-256 receipt.
"""
import argparse
import ast
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import bpy
import numpy as np

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import build_4k_pbr_materials as terrain
from build_4k_pbr_materials import check, footprint_filter, mix, quantize
from world_detail_fields import RECIPES

PACK = terrain.PACK / "world"
ROLES = ("pigment_xy", "ormh")
QUANTA = ((48, 48, 7, 23), (15, 23, 7, 63))
LIMIT = 48 * 1024**2


def names(recipe, size):
    suffix = "512" if size == 512 else f"{size//1024}k"
    return [f"{recipe.key}_{suffix}_{role}.webp" for role in ROLES]


def tile_cut(light, normal, data):
    """Pick a common low-energy origin across all channels and five footprints."""
    maps = light, normal, data
    worst = np.zeros((2, len(light)//16))
    for level in range(5):
        for plane in (np.dstack((maps[1][:, :, :2], maps[0])), maps[2]):
            for axis in (0, 1):
                samples = np.swapaxes(plane, axis, 0)
                step = 16 >> level
                before = np.roll(samples[step-1::step], 1, axis=0)
                edges = np.abs(samples[::step] - before).mean(axis=(1, 2))
                worst[axis] = np.maximum(worst[axis], edges / max(1e-6, edges.mean()))
        if level < 4:
            maps = terrain.downsample(*maps)
    return tuple(-16*int(np.argmin(a)) for a in worst)


def synthesize(recipe, painter):
    print("Baking", recipe.key, flush=True)
    s = painter(terrain.Field(recipe))
    light = terrain.bake_pigment(s)
    h = np.clip(s.height, .035, .98).astype("f")
    # Keep narrow filaments and raised veins. Filter roughness in squared space.
    h = mix(h, footprint_filter(h, (1, 2)), .48)
    normal, ao = terrain.relief(h, recipe)
    data = np.empty((*h.shape, 4), "f")
    data[:, :, 0] = footprint_filter(ao, (1, 2))
    data[:, :, 1] = np.sqrt(footprint_filter(s.rough**2, (1, 2)))
    data[:, :, 2] = s.metal
    data[:, :, 3] = footprint_filter(h, (1,))
    # The leaf card sheet has fixed UVs and padded internal boundaries.
    if recipe.key == "veined_leaf_blossom":
        return light, normal, data
    shift = tile_cut(light, normal, data)
    return tuple(np.roll(x, shift, (0, 1)) for x in (light, normal, data))


def packed(maps, basis):
    light, normal, data = maps
    xy = terrain.paint_xy(light, normal, basis)
    return quantize(xy.astype("f")/255, QUANTA[0]), quantize(data, QUANTA[1])


def write_maps(folder, recipe, maps, basis):
    for size in (2048, 1024, 512):
        if size < 2048:
            maps = terrain.downsample(*maps)
        write_level(folder, recipe, size, maps, basis)


def write_level(folder, recipe, size, maps, basis):
    for name, pixels in zip(names(recipe, size), packed(maps, basis), strict=True):
        raw = terrain.encode_webp(pixels, lossless=True)
        path = folder / name
        path.write_bytes(raw)
        check(np.array_equal(terrain.decode_webp(path), pixels), f"{name}: straight RGBA changed")
        print(name, len(raw), flush=True)


def read_maps(folder, recipe, basis):
    pigment, ormh = (terrain.decode_webp(folder/name) for name in names(recipe, 2048))
    return (terrain.linear(terrain.expand_color(pigment, basis)), terrain.decode_normal(pigment),
            ormh.astype("f")/255)


def map_info(path, role, size):
    blob = path.read_bytes()
    check(blob[:4] == b"RIFF" and blob[8:16] == b"WEBPVP8L", f"{path}: expected lossless WebP")
    data = terrain.decode_webp(path)
    check(data.shape == (size, size, 4), f"{path}: invalid dimensions")
    canonical = quantize(data.astype("f")/255, QUANTA[ROLES.index(role)])
    check(np.array_equal(canonical, data), f"{path}: channel quantization")
    span = np.ptp(data.reshape(-1, 4), axis=0)
    if role == "ormh":
        check(span[0] >= 17 and span[1] >= 22 and span[3] >= 53, f"{path}: flat relief {span}")
    else:
        check(min(span[:2]) >= 10 and span[3] >= 130, f"{path}: flat XY or pigment {span}")
        xy = data[:, :, :2].astype("f")/127.5 - 1
        check(np.max(np.sum(xy**2, axis=2)) < 1, f"{path}: invalid tangent XY")
    return {"role": role, "file": path.name, **terrain.blob_info(blob),
            "seam": terrain.seam_test(path.name, data, 1)}


def delivery_info(path, size, role, maps, basis):
    blob = path.read_bytes()
    offsets, chain = terrain.validate_ktx(blob, size, 11 if size == 1024 else 1)
    top = chain[0]
    light, normal, data = maps
    if role == "pigment_xy":
        a = terrain.mean_error(terrain.unorm(terrain.expand_color(top, basis)), terrain.unorm(terrain.srgb(light)))
        b = terrain.mean_error(top[:, :, :2], terrain.unorm(normal[:, :, :2]*.5+.5))
        check(a < 8 and b < 10, f"{path}: color and normal errors {a}, {b}")
        quality = {"albedoMae": a, "normalXyMae": b}
    else:
        err = terrain.mean_error(top, terrain.unorm(data))
        check(err < 5, f"{path}: ORMH error {err}")
        quality = {"ormhMae": err}
    item = {"role": role, **terrain.blob_info(blob), "mipOffsets": offsets, "mae8": quality,
            "seam": terrain.seam_test(path.name, top)}
    if size == 1024:
        prefix = blob[:offsets[0]]
        item["prefix512"] = terrain.blob_info(prefix)
        for a, b in zip(terrain.read_prefix(prefix), chain[1:], strict=True):
            check(np.array_equal(a, b), f"{path}: 512 prefix mismatch")
            if len(a) >= 128:
                terrain.seam_test(path.name + f"/{len(a)}", a)
    return item


def delivery_sources(folder, output, recipe, basis):
    """Both the release transcoder and the baker start with the checked WebP pair."""
    maps = read_maps(folder, recipe, basis)
    terrain.validate_gradient(maps[1], maps[2])
    for size in (1024, 2048):
        levels = terrain.downsample(*maps) if size == 1024 else maps
        terrain.write_pair(output, recipe, levels, basis, size)
        yield size, levels


def record(folder, recipe, auxiliary, basis, output=None, prior=None):
    info = {"id": recipe.key, "tileMetres": recipe.metres, "reliefMm": recipe.relief_mm,
            "maxWaterline": 0, "auxiliary": auxiliary, "basis": basis.astype("d").round(7).tolist()}
    tiers = info["tiers"] = {str(n): {"pxPerM": round(n/recipe.metres, 3)} for n in (512, 1024, 2048)}
    for size in (512, 1024, 2048):
        tiers[str(size)]["webp"] = [map_info(folder/name, role, size)
                                    for name, role in zip(names(recipe, size), ROLES, strict=True)]
    if output:
        for size, levels in delivery_sources(folder, output, recipe, basis):
            tiers[str(size)]["deliveryRecipe"] = [
                delivery_info(output/f"{recipe.key}_{size//1024}k_{r}.ktx2", size, r, levels, basis)
                for r in ROLES]
    else:
        for n in ("1024", "2048"):
            tiers[n]["deliveryRecipe"] = prior["tiers"][n]["deliveryRecipe"]
    return info


def starter(folder, materials):
    """Interleave a complete small array by mip so seven writes warm all 16 layers."""
    levels = [[] for _ in range(7)]
    for (recipe, _, _), material in zip(RECIPES, materials, strict=True):
        basis = np.array(material["basis"], dtype="f")
        xy, data = (terrain.decode_webp(folder/name) for name in names(recipe, 512))
        maps = (terrain.linear(terrain.expand_color(xy, basis)), terrain.decode_normal(xy),
                data.astype("f")/255)
        for i in range(9):
            maps = terrain.downsample(*maps)
            if i>=2:
                light, normal, scalars = maps
                levels[i-2].extend((terrain.paint_xy(light, normal, basis), terrain.unorm(scalars)))
    return b"".join(layer.tobytes() for mip in levels for layer in mip)


def manifest(materials, preview):
    wire = {n: sum(r["bytes"] for m in materials for r in m["tiers"][n]["webp"])
            for n in ("512", "1024", "2048")}
    check(wire["512"]+len(preview) <= 4 * 1024**2, "512 starter cap")
    doc = {"schema": "solvane.pbr.detail.v1", "bootBytes": 0, "wasmBytes": 0, "packLimitBytes": LIMIT,
           "assetBytes": sum(wire.values())+len(preview), "starterBytes": wire["512"]+len(preview),
           "packBytes": 0, "preview": {"file": "detail_64.bin", **terrain.blob_info(preview)},
           "encoding": "lossless straight RGBA", "orientation": "top left, repeat, tangent +Y up",
           "channels": {"pigment_xy": "normal XY, minor, major", "ormh": "AO, roughness, auxiliary, height"},
           "quantizationDenominators": QUANTA, "materials": materials}
    while True:
        data = (json.dumps(doc, sort_keys=True, separators=(",", ":"), allow_nan=False)+"\n").encode()
        size = len(data)+doc["assetBytes"]
        if doc["packBytes"] == size:
            break
        doc["packBytes"] = size
    check(len(data) <= 65536 and size <= LIMIT, f"Detail pack budget exceeded: {size}")
    print("World detail", len(materials), "materials", size, "bytes", terrain.blob_info(data)["sha256"], flush=True)
    return data


def verify(folder, output=None):
    raw = (folder/"manifest.json").read_bytes()
    existing = json.loads(raw)["materials"]
    inventory = {"manifest.json", "detail_64.bin"}
    materials = []
    for (recipe, _, aux), old in zip(RECIPES, existing, strict=True):
        basis = np.array(old["basis"], dtype="f")
        for size in (512, 1024, 2048):
            inventory.update(names(recipe, size))
        materials.append(record(folder, recipe, aux, basis, output, old))
    preview = starter(folder, materials)
    check((folder/"detail_64.bin").read_bytes() == preview, "World detail preview drift")
    check(raw == manifest(materials, preview), "World detail SHA-256, metadata or delivery drift")
    check(all(p.is_file() and not p.is_symlink() and p.name in inventory for p in folder.iterdir()),
          "Unexpected world detail pack entry")


def finalize(folder, materials):
    preview = starter(folder, materials)
    (folder/"detail_64.bin").write_bytes(preview)
    (folder/"manifest.json").write_bytes(manifest(materials, preview))
    verify(folder)


def bake(work):
    folder, output = work/"world", work/"delivery"
    folder.mkdir()
    output.mkdir()
    materials = []
    for recipe, painter, aux in RECIPES:
        maps = synthesize(recipe, painter)
        basis = terrain.pigment_axes(maps[0])
        write_maps(folder, recipe, maps, basis)
        del maps
        materials.append(record(folder, recipe, aux, basis, output))
    finalize(folder, materials)
    if PACK.exists():
        expected = {p.name for p in folder.iterdir()}
        check(not PACK.is_symlink() and all(p.name in expected and p.is_file()
              and not p.is_symlink() for p in PACK.iterdir()), "Unmanaged content in world pack")
        PACK.rename(work/"previous")
    try:
        folder.rename(PACK)
    except OSError:
        if (work/"previous").exists():
            (work/"previous").rename(PACK)
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--verify", action="store_true")
    modes.add_argument("--verify-delivery", action="store_true")
    args = parser.parse_args(sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else [])
    for name in ("build_world_detail_pbr.py", "world_detail_fields.py"):
        text = (HERE/name).read_text()
        lengths = [n.end_lineno-n.lineno+1 for n in ast.walk(ast.parse(text)) if isinstance(n, ast.FunctionDef)]
        check(max(lengths) <= 85 and not any(chr(c) in text for c in (8211, 8212)), "Source ratchet")
    check(bpy.app.version == (5, 3, 1), "Use Blender 5.3.1")
    check(subprocess.check_output(["cwebp", "-version"]).startswith(b"1.6.0"), "Use libwebp 1.6.0")
    with tempfile.TemporaryDirectory(dir=terrain.PACK.parent) as temp:
        if args.verify or args.verify_delivery:
            verify(PACK, Path(temp) if args.verify_delivery else None)
        else:
            bake(Path(temp))


if __name__ == "__main__":
    main()
