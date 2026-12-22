# ADR-0034 Sun-Ink world materials

Accepted on 2026-12-22 for Wave 31.5. Extends [the Cinema renderer](ADR-0032-sun-ink-cinema-4k-pbr-hdr-bloom-ssr-and-csm.md) and [the mount palette](ADR-0033-rideable-mounts-and-server-authoritative-saddle.md).

```decision
status: accepted
```

## Decision

Select a small group of materials per draw. Keep the original three bind groups, 464-byte frame, 160-byte surface record, 32-bone poses and four terrain indices. The frame carries no new fields. Low loads no optional maps. Balanced and Cinema can apply the new normals, pigments and roughness as soon as the first verified preview arrives.

[Compare Classic and Cinema on the same scenes](../../assets/runtime/textures/pbr_4k_world_preview.png). The panels use the same camera, geometry, pose and sun for each pair. The captures use the game shaders and runtime meshes on Dawn Metal.

## Material contract

Each 2048-square material has separate lossless 1024 and 512 levels. The original limestone cobbles still reach 4096. `pigment_xy.rg` encodes tangent normal XY with positive Y toward the top of the image. B and A weight the minor and major pigment vectors. Decode as straight, linear RGBA and convert the reconstructed pigment from sRGB. `ormh` carries occlusion, roughness, a material-specific channel and height.

| Index | Material | Placement and auxiliary channel |
|---:|---|---|
| 4 | `couture_twill` | Tunics, cloaks and cloth dye B. The B channel in ORMH selects raised gold embroidery. |
| 5 | `stitched_leather` | Belts, boots, saddle dye B and tack. A separate pore field in ORMH B controls bare skin and hide. |
| 6 | `hammered_metal` | Metal finish and trim dye A. Brushed highlights follow the grain and an oxide mask protects enamel. |
| 7 | `limestone_ashlar` | Dressed walls, arch blocks, pillars and bridge sides. |
| 8 | `sunlit_plaster_stucco` | Warm upper walls and tower faces. |
| 9 | `terracotta_slate_roof` | Pitched tiles. Cool roofs keep their slate color. |
| 10 | `furrowed_bark` | Trunks and branches, including the red mask on the mainland tree meshes. |
| 11 | `veined_leaf_blossom` | Original eight atlas cells, including petal veins. ORMH B controls transmission. |

The opaque shaders share up to four pairs in group 1. Pair bindings are `1/2`, `12/13`, `15/16` and `18/19`. Their material constants use `11`, `14`, `17` and `34`. Binding 35 identifies the family. Sampler 0 filters the final detail and 33 handles the height trace and existing atlases. Variants declare only the slots they need and stay within the 12 sampled texture floor. Animated actors use rest coordinates for the pattern and screen derivatives of deformed positions for the lighting frame. The depth and color vertices share an invariant clip position.

Mesh names and existing surface modes narrow the choices before shading. Building faces use orientation, elevation and pigment to distinguish blocks, stucco, tiles and cedar. Bridges retain paving and wooden decks retain `honey_cedar_planks`. Cinema traces up to eight height steps on nearby relief. Balanced uses a single height offset on new relief. Dew follows the leaf UVs and fades when the droplets fall below pixel size.

## Delivery and recovery

The publisher verifies the SHA-256 and length of each file, stages both immutable releases and replaces the pointer last. Its optional `world` member preserves older terrain URLs. Missing world data leaves the four terrain slots usable. The new release occupies 44,721,723 bytes including its manifest. The preview plus eight 512 pairs use 4,081,620 bytes. None is requested at Classic startup.

A worker starts with preset compilation and reads both manifests. It verifies the 349,504-byte preview before handing it to the renderer. Seven small writes populate the preview mip chain. Projected repeat size, available memory and frame cost govern further promotions. Keep the previous pair until both new planes are complete. A failed native starter retries the lossless WebPs. An unavailable higher level leaves the verified lower one bound. A high preset change adopts the worker, resident maps and rain state at the frame boundary.

At UHD the scene leaves 106,939,104 bytes for material textures. A broad terrain bound can include the camera during a portrait. Reserve space for close 4K paving and prefer the actor or building over secondary terrain when assigning the remaining high levels. Ignore bounds fully outside the perspective view, with padding for motion. When the subject changes, copy lower-priority 2K pairs down to their existing 1K tails only if enough space can be recovered for the complete replacement. Keep regular cooldowns for distant surfaces.

Cache repeated WebGPU draw commands separately for each uniform ring offset and pass. Mesh, index range, instance range, family, storage group and indirect argument buffer must still match. A target, asset or material generation change clears the commands. Updates to pose, camera, transforms and visibility continue every frame.

WebGL2 reserves unit 11 with one black texel. When WebGPU is unavailable and a high preset is selected, the Fast worker fills an 18-layer RGBA8 array with the eight pairs and cedar. The final AO texel signals a complete 512 pair. Unlock the 1024 level only after all nine pairs arrive. Low releases this array and restores the placeholder. The existing external GLSL bundle retains its wire format. Its build-time encoder uses indices wide enough for a source larger than 64 KiB.

The 448px equipment turntable uses WebGL2 even with the WebGPU world active. While visible in a high preset it requests only three 512 pairs in six array layers. Closing the turntable releases the array. Device loss switches it to the full Fast array.

## Reproduction

Use Blender 5.3.1 with the Wave 31 tools. Run the baker twice in separate output stages to compare payload hashes. The delivery check also rebuilds the native compression sources. CI can publish verified WebP alone with the last command.

```sh
blender -b --factory-startup --python-exit-code 1 -t 8 -P tools/blender/build_world_detail_pbr.py
blender -b --factory-startup --python-exit-code 1 -t 8 -P tools/blender/build_world_detail_pbr.py -- --verify-delivery
SOLVANE_PBR_BLOCKS=0 python3 tools/wgsl/publish_pbr.py target/pbr-webp
```

## Offscreen checks on 2026-12-22

The two Blender bakes agreed byte for byte. The world manifest SHA-256 is `06b941ba33a88aaa023270b37aa1dcc879412f1bc576d8db4a6ce510b4e3f637`. The unmodified terrain revision is `dd1ccbd60488de717443b583780724f00030bdae95fbc6b9df0de01a03ba533a`.

The [comparison sheet](../../assets/runtime/textures/pbr_4k_world_preview.png) uses nine matched pairs cropped from 3840x2160 Dawn Metal frames. All twelve Low captures matched the corresponding images from `171eef8` byte for byte. At native UHD, each character and saddle shot held all three 2K couture pairs alongside 4K paving. The tile close-up held all three 2K architecture pairs, and the botanical close-ups held both 2K tree pairs.

The same UHD hero, tile and oak views also ran with ASTC and with uncompressed RGBA8. ASTC held the same 2K subject maps as BC7. RGBA8 held the subjects at Fast 1K within the same GPU budget. Compared with BC7, mean absolute RGB differences were 0.13 to 0.28 levels for ASTC and 0.72 to 1.17 levels for RGBA8 on a 0 to 255 scale. The live server test separately loaded every level of all 12 chains in each format.

Separate native OpenGL checks exercised the WebGL2 draw calls with a desktop GLSL version header. Across four Low comparisons with `171eef8`, at most three of 3,888,000 RGB values per image changed by one level. The Fast array reached 1024 with all nine pairs. The 448px turntable returned to the original Low image after disposal. The GLSL ES programs also passed glslang link checks.

The timings below replay one 150-draw, 336-instance Dawnbreak frame on an Apple M5 Max. Dawn Metal ran the WebGPU passes with BC7 textures. Each result pools three 600-frame runs after at least 120 warm frames. Timestamps span visibility compute through the last color pass. The harness waited for GPU readback between submissions. The fixed-size runs held the scene at native scale. CPU submission and GPU execution overlap in play.

| Scene and preset | Wave 31 GPU p50 / p95 | Wave 31.5 GPU p50 / p95 | Wave 31.5 GPU p99 | Wave 31.5 CPU p50 / p95 |
|---|---:|---:|---:|---:|
| 1920x1080 Low | 2.16 / 4.46 ms | 2.16 / 11.34 ms | 42.99 ms | 4.58 / 28.34 ms |
| 1920x1080 Balanced | 4.85 / 10.22 ms | 6.03 / 27.85 ms | 58.46 ms | 7.22 / 59.26 ms |
| 1920x1080 Cinema | 6.55 / 21.37 ms | 6.03 / 17.24 ms | 61.15 ms | 6.92 / 53.70 ms |
| 2880x1620 Low | 3.67 / 6.62 ms | 2.88 / 5.18 ms | 6.29 ms | 3.96 / 5.48 ms |
| 2880x1620 Cinema | 8.32 / 12.26 ms | 9.57 / 15.53 ms | 18.55 ms | 4.91 / 8.87 ms |
| 3840x2160 Cinema | 12.65 / 27.33 ms | 13.11 / 21.04 ms | 49.74 ms | 8.12 / 19.69 ms |

With the normal guard at 3840x2160 output, 1,344 frames used 2880x1620 and 456 used 3120x1756. Cinema remained active for all 1,800 frames. GPU p50 / p95 was 13.89 / 17.63 ms.

The shared machine had variable load. The 1080p runs saw the most contention, including a 772 ms outlier on the unchanged Low path. The table includes all samples. The UHD runs exceeded the 16.6 ms GPU p95 target and the CPU target in ADR-0032. Live presentation and sustained 60 to 120 FPS still need separate GPU QA.

The baseline raw WASM was 782,248 bytes. The new build is 782,192 bytes with 4,240 bytes of headroom under 768 KiB. Shadow samplers use their linked default of unit 0. No map payload or new float formatting enters WASM.
