"""Publish the optional PBR pack beside the client. Nothing here is preloaded."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PACK = ROOT / "assets/runtime/textures/pbr_4k"
TRANSCODER = ROOT / "tools/blender/pbr_blocks.py"
IDS = ("limestone_cobbles", "mossy_cliff_strata", "honey_cedar_planks", "sun_meadow_loam")
WORLD = ("couture_twill", "stitched_leather", "hammered_metal", "limestone_ashlar",
         "sunlit_plaster_stucco", "terracotta_slate_roof", "furrowed_bark", "veined_leaf_blossom")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def checked(path, record):
    if path.is_symlink() or not path.is_file() or path.stat().st_size != record["bytes"]:
        raise ValueError(f"Missing or incomplete PBR object {path.name}")
    if sha(path.read_bytes()) != record["sha256"]:
        raise ValueError(f"PBR digest mismatch {path.name}")


def files(doc, folder, detail):
    schema, ids = ("solvane.pbr.detail.v1", WORLD) if detail else ("solvane.pbr.v1", IDS)
    if doc["schema"] != schema or [m["id"] for m in doc["materials"]] != list(ids):
        raise ValueError("Unsupported PBR release")
    if detail:
        preview = doc["preview"]
        if preview["file"] != "detail_64.bin" or preview["bytes"] != 349504:
            raise ValueError("Unexpected detail preview")
        checked(folder / preview["file"], preview)
        yield preview["file"]
    for material in doc["materials"]:
        key = material["id"]
        sizes = [512, 1024, 2048] + ([4096] if key == IDS[0] else [])
        if sorted(map(int, material["tiers"])) != sizes:
            raise ValueError(f"Unexpected tiers for {key}")
        for size in sizes:
            tier = material["tiers"][str(size)]
            suffix = "512" if size == 512 else f"{size//1024}k"
            ext = "ktx2" if size == 1024 and not detail else "webp"
            roles = ("pigment_xy", "ormh") if detail or ext == "ktx2" else ("albedo", "normal", "ormh")
            for role, record in zip(roles, tier[ext], strict=True):
                name = f"{key}_{suffix}_{role}.{ext}"
                if record["file"] != name or record["role"] != role:
                    raise ValueError(f"Unexpected PBR path for {name}")
                checked(folder / name, record)
                yield name


def native_cache(revision, detail):
    # The offline cache never lives in source assets. Publishing on a machine
    # without the authoring tools still produces a complete ordinary-image pack.
    mode = os.getenv("SOLVANE_PBR_BLOCKS", "auto")
    if mode == "0":
        return None
    cache = ROOT / "target/pbr" / revision
    if cache.is_dir():
        return cache
    if mode == "auto" and not all(shutil.which(cmd) for cmd in ("blender", "dwebp")):
        return None
    cache.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=cache.parent) as temp:
        output = Path(temp) / "blocks"
        output.mkdir()
        try:
            subprocess.run(["blender", "-b", "--factory-startup", "--python-exit-code", "1",
                            "-t", "8", "--python", str(TRANSCODER), "--", str(output),
                            *(["--world"] if detail else [])],
                           check=True, timeout=1800, cwd=ROOT,
                           env={**os.environ, "BLENDER_USER_RESOURCES": temp, "TMPDIR": temp})
        except (OSError, subprocess.SubprocessError) as error:
            if mode != "auto":
                raise
            print(f"Native blocks unavailable ({error}). Using WebP.", file=sys.stderr)
            return None
        output.rename(cache)
    return cache


def publish_blocks(directory, revision, doc, detail):
    cache = native_cache(revision, detail)
    if cache is None:
        return None
    index = (cache / "index.json").read_bytes()
    if len(index) > 65536:
        raise ValueError("Oversized PBR block index")
    directory.mkdir()
    contents = json.loads(index)
    for fmt in ("bc7", "astc"):
        size = 0
        for material in doc["materials"]:
            key = material["id"]
            for n in (1024, 2048, 4096) if key == IDS[0] else (1024, 2048):
                tier = material["tiers"][str(n)]
                sources = tier.get("ktx2") or tier["deliveryRecipe"]
                for role, src in zip(("pigment_xy", "ormh"), sources, strict=True):
                    name = f"{key}_{n//1024}k_{role}.{fmt}.bin"
                    row = contents[fmt][name]
                    if row["source"] != src["sha256"] or src["role"] != role:
                        raise ValueError(f"Stale native blocks {name}")
                    checked(cache / name, row)
                    size += row["bytes"]
                    shutil.copyfile(cache / name, directory / name)
        if size > (86 if detail else 48) * 1024**2:
            raise ValueError(f"{fmt} wire budget exceeded")
        print(f"Cinema {fmt} blocks {size} B")
    (directory / "index.json").write_bytes(index)
    return sha(index)


def stage(temp, detail):
    folder = PACK / "world" if detail else PACK
    if folder.is_symlink() or (folder / "manifest.json").is_symlink():
        raise ValueError("Invalid PBR source")
    manifest = (folder / "manifest.json").read_bytes()
    doc = json.loads(manifest)
    revision = sha(manifest)
    names = list(files(doc, folder, detail))
    size = len(manifest) + sum((folder / name).stat().st_size for name in names)
    limit = (48 if detail else 28) * 1024**2
    if len(manifest) > 65536 or not size == doc["packBytes"] <= limit or doc["packLimitBytes"] != limit:
        raise ValueError("PBR pack budget mismatch")
    release = temp / revision
    release.mkdir()
    for name in names:
        shutil.copyfile(folder / name, release / name)
    (release / "manifest.json").write_bytes(manifest)
    blocks = publish_blocks(release / "blocks", revision, doc, detail)
    print(f"Optional PBR release {revision} ({len(names)} maps, {size} B)")
    return {"revision": revision, "blocks": blocks}


def install(source, dest):
    # A revision already in use may still serve range requests from earlier
    # clients, including native blocks absent from this particular build.
    if dest.is_symlink():
        raise ValueError(f"Unexpected symlink in PBR output {dest.name}")
    if source.is_file() or not dest.exists():
        source.replace(dest)
        return
    for child in source.iterdir():
        install(child, dest / child.name)


def publish(root):
    root.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=root) as temp:
        path = Path(temp)
        pointer = stage(path, False)
        if (PACK / "world").exists():
            pointer["world"] = stage(path, True)
        # Validate both packs before exposing any new objects. The pointer
        # moves last, once both immutable directories have been installed.
        shutil.copyfile(path / pointer["revision"] / "manifest.json", path / "manifest.json")
        (path / "release.json").write_bytes(json.dumps(pointer).encode())
        for item in (pointer, pointer.get("world")):
            if item:
                install(path / item["revision"], root / item["revision"])
        for name in ("manifest.json", "release.json"):
            (path / name).replace(root / name)


if __name__ == "__main__":
    publish(Path(sys.argv[1]).resolve() / "textures/pbr_4k")
