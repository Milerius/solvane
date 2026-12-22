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


def sha(data):
    return hashlib.sha256(data).hexdigest()


def checked(path, record):
    if path.is_symlink() or not path.is_file() or path.stat().st_size != record["bytes"]:
        raise ValueError(f"Missing or incomplete PBR object {path.name}")
    if sha(path.read_bytes()) != record["sha256"]:
        raise ValueError(f"PBR digest mismatch {path.name}")


def files(doc):
    if doc["schema"] != "solvane.pbr.v1" or [m["id"] for m in doc["materials"]] != list(IDS):
        raise ValueError("Unsupported PBR release")
    for material in doc["materials"]:
        key = material["id"]
        sizes = [512, 1024, 2048] + ([4096] if key == IDS[0] else [])
        for size in sizes:
            tier = material["tiers"][str(size)]
            suffix = "512" if size == 512 else f"{size//1024}k"
            ext = "ktx2" if size == 1024 else "webp"
            roles = ("pigment_xy", "ormh") if ext == "ktx2" else ("albedo", "normal", "ormh")
            for role, record in zip(roles, tier[ext], strict=True):
                name = f"{key}_{suffix}_{role}.{ext}"
                if record["file"] != name:
                    raise ValueError(f"Unexpected PBR path for {name}")
                checked(PACK / name, record)
                yield name


def native_cache(revision):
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
                            "-t", "8", "--python", str(TRANSCODER), "--", str(output)],
                           check=True, timeout=600, cwd=ROOT,
                           env={**os.environ, "BLENDER_USER_RESOURCES": temp, "TMPDIR": temp})
        except (OSError, subprocess.SubprocessError) as error:
            if mode != "auto":
                raise
            print(f"Native blocks unavailable ({error}). Using WebP.", file=sys.stderr)
            return None
        output.rename(cache)
    return cache


def publish_blocks(directory, revision):
    cache = native_cache(revision)
    if cache is None:
        return None
    index = (cache / "index.json").read_bytes()
    if len(index) > 65536:
        raise ValueError("Oversized PBR block index")
    directory.mkdir()
    contents = json.loads(index)
    for fmt in ("bc7", "astc"):
        size = 0
        for key in IDS:
            for n in range(1, 4 if key == IDS[0] else 3):
                for role in ("pigment_xy", "ormh"):
                    name = f"{key}_{2**(n-1)}k_{role}.{fmt}.bin"
                    row = contents[fmt][name]
                    checked(cache / name, row)
                    size += row["bytes"]
                    shutil.copyfile(cache / name, directory / name)
        if size > 48 * 1024**2:
            raise ValueError(f"{fmt} wire budget exceeded")
        print(f"Cinema {fmt} blocks {size} B")
    (directory / "index.json").write_bytes(index)
    return sha(index)


def publish(root):
    manifest = (PACK / "manifest.json").read_bytes()
    doc = json.loads(manifest)
    revision = sha(manifest)
    names = list(files(doc))
    size = len(manifest) + sum((PACK / name).stat().st_size for name in names)
    if len(manifest) > 65536 or not size == doc["packBytes"] <= 29360128:
        raise ValueError("PBR pack budget mismatch")
    root.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=root) as temp:
        release = Path(temp) / revision
        release.mkdir()
        for name in names:
            shutil.copyfile(PACK / name, release / name)
        (release / "manifest.json").write_bytes(manifest)
        blocks = publish_blocks(release / "blocks", revision)
        pointer = {"revision": revision, "blocks": blocks}
        for name, data in [("manifest.json", manifest), ("release.json", json.dumps(pointer).encode())]:
            (Path(temp) / name).write_bytes(data)
        dest = root / revision
        if dest.exists():
            shutil.rmtree(dest)
        release.rename(dest)
        for name in ("manifest.json", "release.json"):
            (Path(temp) / name).replace(root / name)
    print(f"Optional PBR release {revision} ({len(names)} maps, {size} B)")


if __name__ == "__main__":
    publish(Path(sys.argv[1]).resolve() / "textures/pbr_4k")
