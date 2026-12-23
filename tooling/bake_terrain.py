"""Bake exported grids into lossless SOLT streams and regenerate the mainland tables.

Run `just bake-terrain` after replacing `continent_meta.json` or
`dawnbreak_v2_meta.json`. `--check` compares the committed streams instead.
The byte layout is documented in `crates/sim-math/src/terrain.rs` and ADR-0042.
"""
import json
import struct
import sys
from itertools import groupby
from pathlib import Path

import generate_continent_map

ROOT = Path(__file__).resolve().parents[1]
RUNTIME = ROOT / "assets/runtime"
OUT = RUNTIME / "terrain"
HEAD = struct.Struct("<4sBBHHiiH")  # Everything before the checksum.


def mm(value):
    return round(value * 1000)


def fnv(data):
    h = 2_166_136_261
    for byte in data:
        h = (h ^ byte) * 16_777_619 & 0xFFFFFFFF
    return h


def grid(meta):
    """Validate one export and return its header fields and cell layers."""
    w, d = meta["grid_width"], meta["grid_depth"]
    if not (0 < w <= 1024 and 0 < d <= 1024):
        raise ValueError(f"grid {w}x{d} is outside 1..=1024")
    layers = [meta["surfaces"], meta.get("regions"), meta["heights_mm"]]
    for layer, top in zip(layers, (5, 3, None)):
        if layer is None:
            continue
        if len(layer) != w * d:
            raise ValueError("layer length does not match the grid")
        low, high = (0, top) if top else (-(1 << 15), (1 << 15) - 1)
        if min(layer) < low or max(layer) > high:
            raise ValueError(f"cell value outside {low}..={high}")
    head = (w, d, mm(meta["origin_x"]), mm(meta["origin_z"]), mm(meta["cell_size"]))
    return head, layers


def encode(meta):
    head, (surfaces, regions, heights) = grid(meta)
    w = head[0]
    body = bytearray()
    for layer, shift in ((surfaces, 3), (regions, 2)):
        for value, run in groupby(layer or ()):
            code = (sum(1 for _ in run) - 1) << shift | value
            while code > 127:
                body.append(code & 127 | 128)
                code >>= 7
            body.append(code)

    bits = size = 0

    def put(value, count):
        nonlocal bits, size
        bits |= value << size
        size += count
        while size >= 8:
            body.append(bits & 255)
            bits >>= 8
            size -= 8

    # Predict from west + north - northwest. Flat ground and ramps leave zero.
    deltas = [
        h - (heights[i - 1] if i % w else 0) - (heights[i - w] if i >= w else 0)
        + (heights[i - w - 1] if i >= w and i % w else 0)
        for i, h in enumerate(heights)
    ]
    i = 0
    while i < len(deltas):
        delta = deltas[i]
        if delta == 0:
            end = i + 1
            while end < min(i + 256, len(deltas)) and deltas[end] == 0:
                end += 1
            if end - i > 5:
                put(3, 3)
                put(end - i - 1, 8)
                i = end
                continue
            put(0, 2)
        elif abs(delta) == 1:
            put(1, 2)
            put(int(delta < 0), 1)
        elif -128 <= delta < 128:
            put(2, 2)
            put(delta & 255, 8)
        else:
            put(7, 3)
            put(heights[i] & 0xFFFF, 16)
        i += 1
    put(0, 7)
    top = HEAD.pack(b"SOLT", 1, int(regions is not None), *head)
    return top + struct.pack("<I", fnv(top + body)) + bytes(body)


def decode(stream):
    """Independent reader for the round trip. Mirrors the Rust decoder."""
    magic, version, flags, w, d, *place = HEAD.unpack_from(stream)
    body = stream[24:]
    if (magic, version) != (b"SOLT", 1) or flags > 1:
        raise ValueError("not a SOLT v1 stream")
    if struct.unpack_from("<I", stream, 20)[0] != fnv(stream[:20] + body):
        raise ValueError("checksum mismatch")
    at = 0

    def layer(shift):
        nonlocal at
        cells = []
        while len(cells) < w * d:
            code = place7 = 0
            while True:
                byte = body[at]
                at += 1
                code |= (byte & 127) << place7
                place7 += 7
                if byte < 128:
                    break
            cells += [code & (1 << shift) - 1] * ((code >> shift) + 1)
        return cells

    surfaces = layer(3)
    regions = layer(2) if flags else None
    whole, cursor, bits, left = body[at:], 0, 0, 0

    def read(count):
        nonlocal bits, left, cursor
        while left < count:
            bits |= whole[cursor] << left
            cursor += 1
            left += 8
        value = bits & (1 << count) - 1
        bits >>= count
        left -= count
        return value

    heights, zeros = [], 0
    for i in range(w * d):
        flat = ((heights[i - 1] if i % w else 0) + (heights[i - w] if i >= w else 0)
                - (heights[i - w - 1] if i >= w and i % w else 0))
        if zeros:
            zeros -= 1
        else:
            kind = read(2)
            if kind == 1:
                flat += 1 - 2 * read(1)
            elif kind == 2:
                flat += (read(8) ^ 128) - 128
            elif kind == 3 and read(1):
                flat = (read(16) ^ 0x8000) - 0x8000
            elif kind == 3:
                zeros = read(8)
        heights.append(flat)
    if zeros or bits or cursor != len(whole):
        raise ValueError("trailing data")
    return (w, d, *place), [surfaces, regions, heights]


def exports(folder=RUNTIME):
    read = lambda name: json.loads((folder / name).read_text("utf-8"))
    continent = read("continent_meta.json")
    return continent, {
        "dawnbreak": read("dawnbreak_v2_meta.json"),
        "continent": continent,
        "shrine": continent["interior_shrine"],
    }


def main():
    check = "--check" in sys.argv[1:]
    continent, maps = exports()
    streams = {}
    for name, meta in maps.items():
        streams[name] = stream = encode(meta)
        head, layers = grid(meta)
        if decode(stream) != (head, layers):
            raise SystemExit(f"{name}: the stream does not reproduce every cell")
        print(f"{name} {head[0]}x{head[1]}, {len(stream)} bytes, every cell verified")
    if check:
        for name, stream in streams.items():
            path = OUT / f"{name}.terrain"
            if not path.is_file() or path.read_bytes() != stream:
                raise SystemExit(f"{path.name} is stale. Run `just bake-terrain`.")
        return
    # Validate the whole export before the first write. A rejected map leaves
    # the previous streams and landmarks in place.
    rust = generate_continent_map.source(continent)
    OUT.mkdir(exist_ok=True)
    for name, stream in streams.items():
        (OUT / f"{name}.terrain").write_bytes(stream)
    generate_continent_map.write(rust)


if __name__ == "__main__":
    main()
