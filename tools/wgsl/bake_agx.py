"""Bake the optional display LUT with OpenColorIO and Blender 5.3's config."""
import hashlib
import itertools
from math import floor, sqrt
from pathlib import Path
import struct
import sys

import PyOpenColorIO as ocio

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "assets/runtime/textures/agx_medium_high.rgba16f"
EDGE = 33


def renderer(config):
    space = "Linear Rec.709"
    transform = ocio.GroupTransform()
    transform.appendTransform(ocio.LookTransform(src=space, dst=space, looks="AgX - Medium High Contrast"))
    transform.appendTransform(ocio.DisplayViewTransform(src=space, display="sRGB", view="AgX"))
    return ocio.Config.CreateFromFile(config).getProcessor(transform).getDefaultCPUProcessor()


def linear(v):
    return min(1.0, ((v + 0.055) / 1.055)**2.4) if v > 0.04045 else max(0.0, v / 12.92)


def sample(data, rgb):
    xyz = [32 * sqrt(sqrt(min(1, v / 16))) for v in rgb]
    result = [0.0] * 3
    for bit in itertools.product(range(2), repeat=3):
        weight, index = 1.0, 0
        for axis, coord in enumerate(xyz):
            base = min(31, floor(coord))
            offset = bit[axis]
            weight *= 1 - abs(coord - (base + offset))
            index += (base + offset) * EDGE**axis
        color = struct.unpack_from("<3e", data, index * 8)
        for channel in range(3):
            result[channel] += weight * color[channel]
    return result


def error(cpu, data, rgb):
    expected = [linear(v) for v in cpu.applyRGB(rgb)]
    return max(abs(a - b) for a, b in zip(expected, sample(data, rgb), strict=True))


def bake(config):
    cpu = renderer(config)
    grid = [16 * (i / 32)**4 for i in range(EDGE)]
    data = bytearray()
    for b, g, r in itertools.product(grid, repeat=3):
        pixel = [linear(v) for v in cpu.applyRGB([r, g, b])]
        data.extend(struct.pack("<4e", *pixel, 1.0))
    ramp = max(error(cpu, data, [min(16, 0.18 * 2**i)] * 3) for i in range(-14, 7))
    fire = max(error(cpu, data, [i, 0.22 * i, 0.01 * i]) for i in (0.25, 1, 3, 6, 9, 12, 16))
    print(f"Max absolute linear RGB error vs OCIO: 21-stop neutral {ramp:.6f}, saturated fire {fire:.6f}")
    if max(ramp, fire) > 0.005 or len(data) != 287496:
        raise ValueError("AgX calibration failed")
    OUTPUT.write_bytes(data)
    print(f"{OUTPUT.name}: {len(data)} B sha256={hashlib.sha256(data).hexdigest()}")


if __name__ == "__main__":
    bake(sys.argv[1])
