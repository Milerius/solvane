#!/usr/bin/env python3
"""Check Solvane's external shader ABI. Native WGSL tools also check shader semantics."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2] / "assets" / "shaders_wgsl"
COMMON = "common_frame"
COMPUTE = "cull_and_particles"
V4 = "vec4<f32>"
MAT = "mat4x4<f32>"
FRAME = (
    ("view_proj", MAT, 0), ("light_vp", MAT, 64),
    ("cam_pos", V4, 128), ("cam_ray_inv_dist", V4, 144),
    ("climate", V4, 160), ("biome", V4, 176), ("arena", V4, 192),
    ("arena_rows", "array<vec4<f32>,8>", 208),
    ("lanterns", "array<Lantern,6>", 336),
    ("u_time", V4, 432), ("sun_dir", V4, 448), ("combat_fx", V4, 464),
)

# Consecutive bindings within each group. Check address space and access as well as type.
TEX = "texture_2d<f32>"
GROUPS = (
    ("<uniform>frame:FrameUniforms", "<uniform>player:vec4<f32>"),
    ("linear_repeat:sampler", f"terrain_albedo:{TEX}", f"terrain_normal_ao:{TEX}",
     f"cloud_mist:{TEX}", f"bed:{TEX}", "shadow_depth:texture_depth_2d",
     "shadow_compare:sampler_comparison", f"hero_albedo:{TEX}", f"hero_normal:{TEX}",
     f"hero_dye_mask:{TEX}", f"botanical_atlas:{TEX}"),
    ("<storage,read>transforms:array<vec4<f32>>", "<storage,read>spheres:array<vec4<f32>>",
     "<storage,read>bones:array<mat4x4<f32>>", "<storage,read>particles:array<Particle>",
     "<storage,read>instance_ids:array<u32>", "<storage,read>surfaces:array<Surface>",
     "<storage,read_write>particle_state:array<Particle>",
     "<storage,read_write>visible_ids:array<u32>", "<storage,read_write>args:DrawIndexedIndirectArgs"),
)

# Each pair of stages names the same varying structure. Direct parameters omit variable names.
INDEX = "@builtin(instance_index)u32"
VERTEX = "@builtin(vertex_index)u32"
FACE = "@builtin(front_facing)bool"
POS = "@invariant@builtin(position)vec4<f32>"
COLOR = "@location(0)vec4<f32>"
GLOBAL = "@builtin(global_invocation_id)vec3<u32>"
XYZ = "@location(0)vec3<f32>"
ENTRIES = {
    COMMON: {},
    "sky": {"sky_vs": ("vertex", VERTEX, "SkyRay"), "sky_fs": ("fragment", "SkyRay", COLOR)},
    "world": {
        "world_vs": ("vertex", f"WorldVertex,{INDEX}", "WorldPixel"),
        "world_shadow": ("vertex", f"{XYZ},{INDEX}", POS),
        "world_fs": ("fragment", f"WorldPixel,{FACE}", COLOR),
    },
    "hero": {
        "hero_vs": ("vertex", f"HeroVertex,{INDEX}", "HeroPixel"),
        "hero_shadow": ("vertex", f"HeroVertex,{INDEX}", POS),
        "cast_vs": ("vertex", f"CastVertex,{INDEX}", "HeroPixel"),
        "cast_shadow": ("vertex", f"CastVertex,{INDEX}", POS),
        "hero_fs": ("fragment", f"HeroPixel,{FACE}", COLOR),
    },
    "botanical": {
        "botanical_vs": ("vertex", f"PlantVertex,{INDEX}", "PlantPixel"),
        "botanical_shadow": ("vertex", f"PlantVertex,{INDEX}", "PlantDepth"),
        "botanical_depth": ("fragment", "PlantDepth", ""),
        "botanical_fs": ("fragment", "PlantPixel", COLOR),
    },
    "water_fx": {
        "water_vs": ("vertex", f"{XYZ},@location(1)vec3<f32>,{INDEX}", "WaterPixel"),
        "water_fs": ("fragment", "WaterPixel", COLOR),
        "fx_vs": ("vertex", f"{VERTEX},{INDEX}", "FxPixel"),
        "fx_fs": ("fragment", "FxPixel", COLOR),
    },
    "spell_fx": {
        "spell_vs": ("vertex", f"{VERTEX},@location(0){V4},@location(1){V4}", "SpellPixel"),
        "spell_fs": ("fragment", f"SpellPixel,{FACE}", COLOR),
    },
    COMPUTE: {
        "cull": ("compute", f"{GLOBAL},@builtin(local_invocation_index)u32", ""),
        "step_particles": ("compute", GLOBAL, ""),
    },
}
# Ordered types by location. A gap is intentional in the rigid cast vertex layout.
F2, F3, U4 = "vec2<f32>", "vec3<f32>", "vec4<u32>"
FLAT = "@interpolate(flat)"
INTERFACES = {
    "WorldVertex": (F3, F3, V4), "HeroVertex": (F3, F3, V4, F2, U4, V4),
    "CastVertex": (F3, F3, V4, None, U4), "PlantVertex": (F3, F3, V4, F2),
    "SkyRay": (F3,), "WorldPixel": (F3, F3, F3, FLAT+"u32"),
    "HeroPixel": (F3, F3, V4, F2, FLAT+"u32", F3),
    "PlantPixel": (F3, F3, F3, F2, FLAT+"f32"), "PlantDepth": (F2, FLAT+"f32"),
    "WaterPixel": (F3, F3, FLAT+"f32"), "FxPixel": (F2, FLAT+V4, FLAT+"f32"),
    "SpellPixel": (F2, FLAT+V4, FLAT+F2),
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def compact(code):
    return re.sub(r"\s+", "", code)


def uncomment(source):
    """WGSL permits nested block comments. Preserve line numbers for diagnostics."""
    require(not re.search(r"[\u2013\u2014]", source), "forbidden dash")
    depth, start, parts = 0, 0, []
    for token in re.finditer(r"//|/\*|\*/|\n", source):
        if token.start() < start:
            continue
        if not depth and token[0] == "//":
            parts.append(source[start:token.start()])
            end = source.find("\n", token.end())
            start = end if end >= 0 else len(source)
        elif token[0] == "/*":
            if not depth:
                parts.extend((source[start:token.start()], " "))
            depth += 1
        elif token[0] == "*/":
            require(depth > 0, "unexpected block comment terminator")
            depth -= 1
            start = token.end()
        elif depth and token[0] == "\n":
            parts.append("\n")
    require(depth == 0, "unclosed block comment")
    return "".join(parts) + source[start:]


def structure(source):
    code = uncomment(source)
    stack = []
    pairs = {")": "(", "]": "[", "}": "{"}
    for line, row in enumerate(code.splitlines(), 1):
        for char in row:
            if char in "([{":
                stack.append((char, line))
            elif char in pairs:
                require(stack and stack.pop()[0] == pairs[char], f"line {line}: unmatched {char}")
    if stack:
        raise ValueError(f"line {stack[-1][1]}: unclosed {stack[-1][0]}")
    require(not re.search(r"\b(?:sin|pow)\s*\(", code), "forbidden ALU call")
    dense = compact(code)
    require(dense.count("@invariant@builtin(position)") == dense.count("@builtin(position)"),
            "missing @invariant on position")
    for kind in ("struct", "fn"):
        names = re.findall(rf"\b{kind}\s+(\w+)", code)
        require(len(names) == len(set(names)), f"duplicate {kind} name")
    return code


def check_layout(structs, compute):
    require(structs.get("Lantern") == "position_flicker:vec4<f32>", "Lantern must be one vec4")
    strides = {V4: 16, MAT: 64, "Lantern": 16}
    offset, fields = 0, []
    for field in re.split(r",(?=\w+:)", structs.get("FrameUniforms", "")):
        name, _, kind = field.partition(":")
        array = re.fullmatch(r"array<(.+),(\d+)>", kind)
        element, count = (array[1], int(array[2])) if array else (kind, 1)
        require(element in strides, f"invalid FrameUniforms member {field}")
        stride = strides[element]
        require((offset | stride) % 16 == 0, f"misaligned {name}")
        fields.append((name, kind, offset))
        offset += stride * count
    require(tuple(fields) == FRAME and offset == 480,
            "FrameUniforms violates the 480-byte field order, types or array strides")
    require(structs.get("Surface") == "color:vec4<f32>,finish:vec4<f32>,emission_zone:vec4<f32>,"
            "rig:vec4<f32>,dyes:array<vec4<f32>,6>", "invalid 160-byte Surface")
    require(structs.get("Particle") == "position_age:vec4<f32>,velocity_life:vec4<f32>,"
            "tint_kind:vec4<f32>", "invalid 48-byte Particle")
    if compute:
        require(structs.get("DrawIndexedIndirectArgs") == "index_count:u32,instance_count:atomic<u32>,"
                "first_index:u32,base_vertex:i32,first_instance:u32", "invalid 20-byte indirect draw")


def check_bindings(code, compute):
    pattern = r"@group\((\d+)\)@binding\((\d+)\)var([^;]+);"
    found = {}
    for group, binding, decl in re.findall(pattern, compact(code)):
        key = int(group), int(binding)
        require(key not in found, f"duplicate group/binding {key}")
        found[key] = decl
    for attr in ("group", "binding"):
        require(len(re.findall(rf"@{attr}\b", code)) == len(found), f"malformed @{attr}")
    expected = {(g, b): decl for g, group in enumerate(GROUPS) for b, decl in enumerate(group)
                if compute or g != 2 or b < 6}
    for key, decl in expected.items():
        require(found.get(key) == decl, f"group/binding {key} must declare {decl}")
    require(found == expected, f"unexpected bindings {found.keys() - expected.keys()}")


def check_interface(name, body):
    fields = body.split(",")
    if not name.endswith("Vertex"):
        # Colour passes test depth for equality against these prepasses.
        require(fields.pop(0) == "@invariant@builtin(position)clip:vec4<f32>",
                f"{name} missing invariant clip position")
    locations = {}
    for field in fields:
        match = re.fullmatch(r"@location\((\d+)\)(@interpolate\(flat\))?\w+:(.+)", field)
        require(match, f"{name} malformed location in {field}")
        slot = int(match[1])
        require(slot not in locations, f"{name} duplicate @location({slot})")
        locations[slot] = (match[2] or "") + match[3]
    expected = {i: kind for i, kind in enumerate(INTERFACES[name]) if kind}
    require(locations == expected, f"{name} location type or interpolation drift")
    return len(locations)


def check_entries(name, code, structs):
    pattern = (r"@(vertex|fragment|compute)\s*(@workgroup_size\s*\([^)]*\))?\s*"
               r"fn\s+(\w+)\s*\(([^{}]*?)\)\s*(?:->\s*([^{}]+?))?\s*\{")
    seen, used, locations = set(), set(), 0
    for stage, size, fn, params, result in re.findall(pattern, code):
        expected = ENTRIES[name].get(fn)
        args = compact(re.sub(r"\b\w+\s*:", "", params)).rstrip(",")
        require((stage, args, compact(result)) == expected, f"{fn} stage or signature drift")
        require(compact(size) == ("@workgroup_size(64)" if stage == "compute" else ""),
                f"{fn} workgroup size")
        seen.add(fn)
        used.update((set(args.split(",")) | {compact(result)}) & INTERFACES.keys())
        locations += (params + result).count("@location")
    require(seen == ENTRIES[name].keys(), f"missing entries {ENTRIES[name].keys() - seen}")
    require(len(re.findall(r"@(vertex|fragment|compute)\b", code)) == len(seen), "invalid stage")
    for interface in sorted(used):
        require(interface in structs, f"missing {interface}")
        locations += check_interface(interface, structs[interface])
    require(code.count("@location") == locations, "unexpected @location")


def validate(name, source):
    code = structure(source)
    structs = {key: compact(body).removesuffix(",")
               for key, body in re.findall(r"\bstruct\s+(\w+)\s*\{([^{}]*)\}", code)}
    check_layout(structs, name == COMPUTE)
    check_bindings(code, name == COMPUTE)
    check_entries(name, code, structs)


CINEMA = {
    "world": "world_vs world_shadow ground_depth stone_fs crown_fs",
    "hero": "hero_vs hero_shadow cast_vs cast_shadow actor_depth couture_fs",
    "botanical": "botanical_depth leaves_vs leaves_shadow leaves_depth leaves_fs",
    "water": "water_vs fx_vs spell_vs optical_fs weather_fs pollen_vs pollen_fs spell_hdr",
    "grass": "bend_grass step_pollen",
    "depth": "nearest_depth reduce_depth gtao_fs",
    "atmosphere": "transmit_fs scatter_fs sky_table_fs sky_hdr",
    "clouds": "clouds_fs",
    "reflections": "puddle_fs shafts_fs resolve_fs",
    "lens": "bokeh_fs",
    "bloom": "bloom_down bloom_up",
    "grade": "grade_fs",
}


def check_detail(name, structs, slots):
    palettes = {"world": ("ground", "cliff", "meadow", "timber"),
                "hero": ("cloth", "leather", "alloy"), "botanical": ("botanical",)}
    if name not in palettes:
        return
    fields = ",".join(f"{key}:{V4}" for key in ("origin", "major", "minor", "params"))
    require(structs.get("Material") == fields, "invalid 64-byte material")
    require(slots.get((1, 35)) == "<uniform>family:vec4<u32>", "missing draw family")
    require(slots.get((1, 33)) == "height_repeat:sampler", "missing relief sampler")
    pairs = ((1, 11), (12, 14), (15, 17), (18, 34))
    for role, (first, uniform) in zip(palettes[name], pairs):
        require(slots.get((1, uniform)) == f"<uniform>{role}:Material", f"{role} basis")
        for lane in (first, first + 1):
            require(slots.get((1, lane), "").endswith(":texture_2d<f32>"), f"{role} detail {lane}")
    if name == "hero":
        pixel = structs.get("CouturePixel", "")
        require("@invariant@builtin(position)clip:vec4<f32>" in pixel and
                "@location(6)rest:vec3<f32>" in pixel and "@location(7)head:f32" in pixel,
                "skinned prepass precision, rest chart and undyed face mask")


def validate_cinema(name, source):
    code = structure(source)
    structs = {key: compact(body).removesuffix(",")
               for key, body in re.findall(r"\bstruct\s+(\w+)\s*\{([^{}]*)\}", code)}
    check_layout(structs, False)
    view = structs.get("CinemaView", "")
    require(view.count(MAT) == 4 and view.count(V4) == 16 and
            view.startswith("cascades:array<mat4x4<f32>,3>,"), "invalid 640-byte CinemaView")
    bindings = re.findall(r"@group\((\d+)\)@binding\((\d+)\)var([^;]+);", compact(code))
    slots = {(int(g), int(b)): decl for g, b, decl in bindings}
    require(len(slots) == len(bindings) == code.count("@binding"), "malformed or duplicate binding")
    for i, decl in enumerate((*GROUPS[0], "<uniform>camera:CinemaView")):
        require(slots.get((0, i)) == decl, f"invalid group zero slot {i}")
    for i, decl in enumerate(GROUPS[2][:6]):
        require(slots.get((2, i)) == decl, f"changed storage slot {i}")
    require(slots.get((1, 5)) == "shadow_depth:texture_depth_2d_array", "CSM binding")
    require(slots.get((1, 22)) == "eye_depth:texture_depth_2d", "eye depth binding")
    check_detail(name, structs, slots)
    stages = re.findall(r"@(vertex|fragment|compute)\s*(@workgroup_size\(\d+\))?\s*fn\s+(\w+)", code)
    expected = ["screen_vs", *CINEMA[name].split()]
    require([fn for _, _, fn in stages] == expected, f"incorrect stage inventory in {name}")
    for stage, group, fn in stages:
        require(group == ("@workgroup_size(64)" if stage == "compute" else ""), f"{fn} workgroup")


def compile_wgsl(tool, filename, source):
    if Path(tool).name != "tint":
        # A regular stdin also works with WASI builds that cannot block on a pipe.
        with tempfile.TemporaryFile() as stream:
            stream.write(source.encode())
            stream.seek(0)
            result = subprocess.run([tool, "--stdin-file-path", filename], stdin=stream,
                                    text=True, capture_output=True, timeout=30)
    else:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / filename
            path.write_text(source, encoding="utf-8")
            result = subprocess.run([tool, "--format", "wgsl", str(path)],
                                    text=True, capture_output=True, timeout=30)
    require(result.returncode == 0, f"{tool} failed\n{result.stderr}{result.stdout}")
    require(not re.search(r"\bwarning\b", result.stderr, re.I), result.stderr)


def programs():
    assembled = subprocess.run(["node", str(Path(__file__).with_name("assemble.mjs"))],
                               text=True, capture_output=True, check=True, timeout=30)
    data = json.loads(assembled.stdout)
    files = sorted(path.name for path in ROOT.glob("*.wgsl"))
    require(sorted(data["files"]) == files, "runtime shader inventory differs from assets")
    common = (ROOT / f"{COMMON}.wgsl").read_text(encoding="utf-8")
    classic = {COMMON: common, **dict(data["classic"])}
    high = dict(data["cinema"])
    require(classic.keys() == ENTRIES.keys() and high.keys() == CINEMA.keys(), "missing program")
    for path in ROOT.glob("cinema_*.wgsl"):
        raw = path.read_text(encoding="utf-8")
        require(raw.strip() and any(raw in src for src in high.values()), f"unused {path.name}")
    print(f"Runtime inventory: {len(files)} WGSL files, {len(high)} assembled Cinema modules")
    return classic, high


def main():
    naga = os.getenv("NAGA") or shutil.which("naga") or ROOT.parents[1] / "target/tools/bin/naga"
    if not Path(naga).is_file():
        sys.exit("Install naga-cli 30.0.2 or set NAGA to its path")
    version = subprocess.check_output([naga, "--version"], text=True).strip()
    require(version == "30.0.2", f"need Naga 30.0.2, got {version}")
    compilers = [naga] + (["tint"] if shutil.which("tint") else [])
    print("WGSL compiler: Naga", version)
    subprocess.run([sys.executable, str(Path(__file__).with_name("spell_glsl.py"))], check=True)
    classic, high = programs()
    failures = 0
    for name, source in [*classic.items(), *(("cinema_"+k, v) for k, v in high.items())]:
        filename = name + ".wgsl"
        try:
            if name in classic:
                validate(name, source)
            else:
                validate_cinema(name.removeprefix("cinema_"), source)
            for tool in compilers:
                compile_wgsl(tool, filename, source)
            print(f"PASS {filename}")
        except (ValueError, OSError, subprocess.SubprocessError) as error:
            failures += 1
            print(f"FAIL {filename}: {error}", file=sys.stderr)
    total = len(classic) + len(high)
    print(f"{total-failures}/{total} PASS ({100*(total-failures)//total}%)")
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(main())
