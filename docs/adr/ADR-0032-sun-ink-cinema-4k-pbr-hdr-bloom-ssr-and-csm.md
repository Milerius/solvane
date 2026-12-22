# ADR-0032: Sun-Ink Cinema 4K for Dawnbreak Isle

Accepted on 2026-12-22 for Wave 31. The material foundry, [manifest](../../assets/runtime/textures/pbr_4k/manifest.json), [Cycles study](../../assets/runtime/textures/pbr_4k_preview.png), Blender AgX 33x33x33 LUT (`assets/runtime/textures/agx_medium_high.rgba16f`), `12` assembled Cinema WGSL modules (`19/19` Naga 30.0.2 PASS), streaming PBR Web Worker, and full Cinema 4K HDR WebGPU runtime are integrated and verified (`783,976 B` raw WASM, `0` WASM bloat, `13.63 ms` at `2880x1620` Metal WebGPU, `206/206` Node tests PASS).

```decision
status: accepted
```

Extends [ADR-0024](ADR-0024-dawnbreak-v2-grand-sanctuary-and-realism-engine.md) and [ADR-0031](ADR-0031-native-webgpu-backend-wgsl-and-webgl2-fallback.md). Preserve the geometric ink, cel bands and dyes in [ADR-0008](ADR-0008-sun-ink-couture-per-class-rigs.md) and the presentation boundary in [ADR-0022](ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md).

## Decision

Keep the existing terrain atlas and WebGL2 renderer available at first paint. After the first interactive frame, let players opt into real surface relief, accumulating rain and a scene-linear WebGPU camera. The Sun-Bell steps should show wet mortar before their high faces shine. A lamp should reflect in that water without bleaching a parchment quest window. Characters, spell telegraphs, pit edges and conversation choices must stay readable at every setting.

Consume the frozen `FrameView` and asset revisions from ADR-0031. Preserve its 464-byte frame uniform, 160-byte surface record, palette limits and three bind groups. Add a separate, optional pipeline layout for Cinema. Select precompiled variants by pass and resource limits. Keep bare Wave 30 parity available for comparison. Weather, walkable cells, server interest, footstep events and combat outcomes are independent of graphics quality.

**Hard boot contract.** This change adds 0 raw WASM bytes and 0 required boot bytes. The shipping file list in `tooling/xtask/src/publish.rs` is explicit. No pack file, preview, transcoder, grade, shader or camera override enters that list automatically. No `include_bytes!`, startup manifest request, service-worker precache or extra WASM module. Future integration loads versioned external WGSL and a JS renderer extension only after first input readiness. Use the existing host data boundary. If extending it requires extra code, recover the bytes first. Check the optimized active path against **786,432 raw bytes (768 KiB)** and the identical-flags control build. Time to first controllable frame must stay below 1 s on the reference boot fixture with the entire pack origin stalled.

## Texture contract

The [Blender baker](../../tools/blender/build_4k_pbr_materials.py) evaluates seeded periodic scalar fields, relief in metres and unlit pigment layers through Cycles. Each image repeats independently on both axes with no padding, atlas remap, baked lamp or painted sun shadow. Keep texture rows top first, local tangent +X right, +Y up, +Z out. For a conventional bottom-left UV use `(u, 1-v)` once, with correspondingly signed gradients. Preserve the tangent frame. The existing top-facing `(world.x, world.z)` projection already has +V tangent along -Z. Derive gradients in unwrapped world coordinates. Use consistent world scale across chunk edges and stable side projections on vertical rock.

| Manifest ID | Tile width and height | Physical relief span | 512 / 1K / 2K / 4K density in px/m | Maximum fill H |
|---|---:|---:|---|---:|
| `limestone_cobbles` | 2.4 m | 33 mm | 213.333 / 426.667 / 853.333 / 1706.667 | 0.640 |
| `mossy_cliff_strata` | 3.2 m | 114 mm | 160 / 320 / 640 / unavailable | 0.330 |
| `honey_cedar_planks` | 1.8 m | 19 mm | 284.444 / 568.889 / 1137.778 / unavailable | 0.550 |
| `sun_meadow_loam` | 1.6 m | 28 mm | 320 / 640 / 1280 / unavailable | 0.224 |

### Two material samples

Allocate two filterable linear UNORM textures per tile. The WebP interchange set has three files. The Worker converts those files into the same two views produced by the Basis path before drawing. Never sample the three interchange images directly in the terrain shader.

| GPU texture | R | G | B | A |
|---|---|---|---|---|
| `pigment_xy` | tangent X biased to [0,1] | tangent Y biased to [0,1] | secondary pigment weight | primary pigment weight |
| `ormh` | ambient occlusion, 1 is open | perceptual roughness | metallic, 1 on bronze | normalized height, low values fill first |

A separate RGB albedo plus XY and ORMH would require nine scalar lanes. Fit the unlit sRGB colors to two principal axes per material. The baker fixes the signs of both axes and records three RGB rows `basis = [origin, major, minor]` at the highest authored resolution. Use the same rows at every mip. On the fallback path project `C - origin` onto each axis, divide by that axis's squared length, saturate, and store major in A and minor in B. Quantize once at upload. This approximation sacrifices some hue precision. Reject tiles whose decoded UASTC mean absolute error reaches 8/255 for color, 10/255 for XY or 5/255 for ORMH. The manifest records the errors against the corresponding WebP-derived level.

```wgsl
let pigment = textureSampleGrad(pigment_xy, linear_repeat, uv, gx, gy);
let data = textureSampleGrad(ormh, linear_repeat, uv, gx, gy);
let albedo = to_linear(saturate(origin + pigment.a * major + pigment.b * minor));
let xy = 2.0 * pigment.rg - vec2<f32>(1.0);
let tangent_n = normalize(vec3<f32>(xy, sqrt(max(0.0, 1.0 - dot(xy, xy)))));
```

Use ADR-0031 group 1 bindings 1 and 2 for the new pair only in this variant. Binding 0 retains repeat sampling. Change binding 5 to `texture_depth_2d_array` for the CSM variant and use non-comparison `textureLoad` for its blocker search. Binding 6 still compares forward light depth. Keep the three basis rows and `(1/tileMetres, reliefMm/1000, maxWaterline, flags)` in a 64-byte material constant at group 1 binding 11. The old atlas shader keeps its original interpretation. Preselect one projection per face for the common path. Use the original world-aligned triplanar weights only at steep transitions where stretching is visible. Two reads versus six is a **3x reduction in base material sample instructions per projection**. POM taps, multi-axis blends, anisotropic footprints, cache behavior and other passes have separate costs. Measure actual memory traffic.

**Fallback encoding.** Use sRGB `albedo` WebP q92, linear `normal` WebP q92 with RG as the OpenGL normal and B as a convenience Z, and lossless straight RGBA `ormh` WebP. The scalar quantization denominators are 15, 23, 255 and 63 respectively. Normals come from the continuous height field before the coarser displacement filter. `orm` is RGB and `height_puddle` is A in the same file. Recover cavity depth by comparing A with the material waterline. Never interpret A as coverage. Decode without premultiplication, browser gamut conversion on data or a canvas round trip. If a browser cannot preserve straight channels use verified KTX2 or the existing atlas. An optional lossless PNG mirror must keep the same channel meanings, have its own byte count and hash, and pass the same budget before publication. This revision ships the complete WebP variant including all three 4096 maps.

## Streaming and residency

The source of truth is `assets/runtime/textures/pbr_4k/manifest.json`. Reject unknown schema versions and partial revisions. These are the fields of `solvane.pbr.v1`.

| JSON field | Loader rule |
|---|---|
| `materials[]` | Exactly the four IDs above. The array order also defines `budget.*.extents`. Check finite `tileMetres`, `reliefMm`, `maxWaterline` and a finite, independent `basis[3][3]`. |
| `tiers["512" \| "1024" \| "2048" \| "4096"]` | Key is width and height in px. `pxPerM` is density in both directions. An absent tier is unavailable. Never enlarge a tile and label it 4K. |
| `webp[]` or `ktx2[]` | Unique `role`, flat relative `file`, positive `bytes`, lowercase SHA-256 hex digest `sha256` and decoded `seam` metrics. Accept only the expected names for this ID and tier. Reject traversal, duplicate roles, invalid dimensions, unexpected transfer curves, excessive sizes and incomplete pairs. |
| `ktx2[].mipOffsets` | Absolute offsets in index order, largest image first. The physically smallest mip comes first in the payload. `mae8` compares decoded level zero to the corresponding source. |
| `ktx2[].prefix512` | Byte length `bytes == mipOffsets[0]` and SHA-256 `sha256` of that initial range. Verify the raw range before reindexing any levels. |
| `deliveryRecipe[]` | Validated 2K and 4K UASTC build receipts, one level per object. These have **no `file`**. Enable them only if a release index explicitly provides the matching digest. Without it, select WebP. |
| `budget`, `stream`, `sampler` | Cumulative `basisBytes` and `webpBytes` must fit `basisCapMiB` and `webpCapMiB`. Use `gpuBlockBytes` or `gpuRgba8Bytes` for the chosen extents. Throttle to the lower of `uploadBytesPerFrame` and `stream.uploadsPerFrameBytes`. `assetBytes` counts local maps. `packBytes` includes the manifest. `packLimitBytes` is 29,360,128. |

Publish an optional index under `/textures/pbr_4k/<revision>/manifest.json`. Make `revision` the SHA-256 of the manifest bytes. The external release pointer supplies that digest and a set of staged upper-level digests. Serve relative files beside that index. For a staged digest use `/textures/pbr_4k/<revision>/delivery/<id>_<2k|4k>_<role>.ktx2`. Publish all blobs before switching the pointer. The pointer and unversioned index revalidate with `Cache-Control: no-cache` and `If-None-Match`. Versioned responses use `Cache-Control: public, max-age=31536000, immutable`, strong `ETag: "<sha256>"`, exact `Content-Length`, `Accept-Ranges: bytes` and `image/ktx2`, `image/webp` or `application/json`. Disable HTTP content transformation on range objects. Keep the showcase outside the asset index.

1. **Start.** Never delay login, movement, prediction or the first frame. Retain the atlas while the optional manifest, pair pipelines and Worker load. Stop on save-data, background tabs or allocation pressure. Queue at most two range/blob requests with visible near surfaces first. Cap the manifest at 64 KiB.
2. **Fast 1K.** Read the first `mipOffsets[0]` bytes of each 1K KTX2 as a range (inclusive end one less). This prefix contains the header, DFD, level index and 512 through 1 mips. All eight prefixes total 2,360,424 bytes against a 2.5 MiB cap. Validate 206, `Content-Range`, offsets, the file ETag, total length, prefix digest and each frame's uncompressed block count. Decode complete levels individually or reindex 1 through 10 into a 512 KTX2 header with the same DFD and rebased offsets, as in `read_prefix`. A truncated prefix cannot be passed to a whole-file parser. A 200 response supplies the whole object once. Fetch the remaining 1024 level with `If-Range`, check the assembled digest, then expose the full chain. For a cross-origin deployment expose range, length and ETag response headers and validate the versioned origin. Otherwise use a same-origin immutable response. Discard mismatched data and preserve the last verified pair. The ordinary-image path starts with four independent 512 triples totaling 1,323,318 bytes.
3. **Promote.** Select the next level when projected density exceeds the resident density for 12 visible frames, with speaker and arrival shots prioritized. On a matching release load the 2048 top for each visible tile and then only the 4096 cobble top. A Worker inflates one independent Zstd level, transcodes Basis Universal UASTC to BC7 on supported desktops or ASTC 4x4 on supported mobile/Apple adapters, checks lengths, and transfers owned buffers. Keep decode and conversion off the main thread. Use a JS-only Worker or transcode offline with libktx and negotiate prebuilt block objects with separate hashes and budgets. A decoder requiring an additional WASM module is ineligible. Missing decoder, feature or verified variant selects WebP. Never request every encoding.
4. **Upload.** Probe and request `texture-compression-bc` or `texture-compression-astc` with the device. Prefer `bc7-rgba-unorm` or `astc-4x4-unorm` as appropriate. For WebGL2 check BPTC or ASTC extensions. Without block support use `rgba8unorm` / `RGBA8` at the affordable tier. Copy complete blocks in row stripes with at most 2 MiB per frame. Pad staging-buffer rows to 256 bytes. Use physical block extents for the 2x2 and 1x1 tail. Configure linear min, mag and mipmap filtering and repeat addressing with 8x anisotropy for Fast and Balanced, 16x for Cinema, clamped to device capabilities. Use trilinear filtering where the extension is absent. See the [WebGPU sampler and format rules](https://www.w3.org/TR/webgpu/#samplers) and [KTX2 level index](https://registry.khronos.org/KTX/specs/2.0/ktxspec.v2.html#_level_index).
5. **Commit a pair.** Hardware samples only initialized mip levels. Allocate the selected extent, with `TEXTURE_BINDING | COPY_DST | COPY_SRC`. To grow, allocate one larger pair, copy old levels down one index and upload the new top. Use a limited mip view until both maps match. Swap bind groups at a frame boundary and rebuild affected bundles. A narrower view does not release VRAM. Retire the old pair after its queue fence. For WebP build the tail off-thread by averaging linear color, renormalizing vectors, adding `0.42 * (1 - length(meanNormal))` to mean squared roughness before the square root, and averaging the other scalars. Never use an sRGB mip filter on packed data.
6. **Evict or recover.** Below 60% of resident texel density for 3 s, demote least-recently-visible high mips first. Use one promotion at a time with room for both allocations. On a timeout, invalid result, generation change, lost context or resize, cancel stale work, retain the last complete pair or the atlas and keep the frame loop alive. Ignore late replies by device, asset revision and request generation. Device loss follows the fresh-canvas WebGL2 replay in ADR-0031. Dismissal, heartbeat and reconnect stay independent.

### Exact budgets

The repository contains 27 WebPs, eight mipmapped KTX2 files and one manifest. The release builder can reproduce ten additional compressed top levels without committing duplicate high-resolution payloads. The numbers below count all four visible materials and every mip through 1x1. Transfer counts exclude the manifest, request headers and retries. The WebP column counts cumulative 512, then 2K, then 4K requests on a pure fallback path.

| Tier | Basis transfer / cap | WebP transfer / cap | BC7 or ASTC bytes | Equivalent RGBA8 bytes | Upload ceiling |
|---|---:|---:|---:|---:|---:|
| Fast 1K | 8,741,649 / 9 MiB | 1,323,318 / 1.5 MiB at 512 | 11,185,024 | 44,739,232 | 0.5 MiB/frame |
| Balanced 2K | 30,121,480 / 30 MiB | 12,797,356 / 13 MiB | 44,739,456 | 178,956,960 | 1 MiB/frame |
| Cinema 4K | 49,036,566 / 48 MiB | 20,134,870 / 20 MiB | 78,293,888 | 313,174,688 | 2 MiB/frame |

WebP totals can be smaller on the wire. The advantage of GPU blocks is residency and upload bandwidth. A 4x4 block is 16 bytes, 4x smaller than RGBA8 for complete blocks. For each of two textures sum `16 * max(1, ceil(n/4))²` bytes over square mip widths n. A full 4096 pair costs 44,739,296 bytes including tail rounding. Promoting it costs 33,554,432 new block bytes plus a GPU-local copy of the old chain. Reserve a further 11,184,864 bytes for the old cobble pair until retirement. The pure 512 fallback costs 11,184,800 bytes in RGBA8. Limit Worker staging to one 4096 RGBA plane plus one compressed input and stripe scratch (96 MiB). Decode the PNG/WebP fallback serially and drop to Balanced or Fast before exceeding memory limits. At 60 Hz the tier upload ceilings correspond to 30, 60 and 120 MiB/s. Pause uploads on an over-budget frame.

## WebGPU frame graph

Use a distinct pass layout and render-bundle cache key for each quality, depth convention, view generation, sample count and attachment tuple. Keep `FrameUniforms.view_proj` at offset 0. For the Cinema variant convert the original OpenGL camera clip coordinate on the CPU as `z' = (w - z)/2`. Do this exactly once. Perspective near maps to 1, far to 0. Convert the light matrices with ADR-0031's forward convention. Bind a separate group 0 binding 2 uniform with three light matrices, inverse current and previous camera transforms, positive split ends, viewport reciprocals, sun elevation, exposure, focus, wind and wetness. Never reinterpret the existing `light_vp` as an array. Keep matrices column-major, vec4 aligned and ring slices device-aligned.

All scene color is single-sample, scene-linear Rec.709/D65 `rgba16float` with `RENDER_ATTACHMENT | TEXTURE_BINDING`. Add `COPY_SRC` only for capture. Use different source and destination views for every neighborhood operation. Clamp negative radiance and nonfinite contributions before history. Preserve opaque canvas output in the preferred presentation format.

| Order | Attachments and work |
|---|---|
| 0 | Update camera uniforms and per-chunk wetness, dispatch visibility, particles and grass. End compute before indirect reads. |
| 1 | Update sun or moon CSM depth layers and optional single planar reflection. Exclude the puddle pass and reflected camera from each other. |
| 2 | Clear camera `depth32float` to 0. Draw front-to-back opaque depth with `greater` and writes enabled. Draw masked foliage separately with the identical cutoff and bend. Use the same skin, pose, arena cuts, viewport, projection and invariant vertex position as color. No albedo, POM or lighting for solid depth. |
| 3 | Resolve nearest visible depth with max in reverse-Z. Build half-size `r32float` Hi-Z then smaller mips. Keep the 0 sky sentinel. Reconstruct positive view metres with the matching inverse projection. Run half-resolution GTAO and near contact shadows here. |
| 4 | Load read-only depth, `equal`, writes off. Draw opaque color once into `H0` and `rgba8unorm` surface data (octahedral view normal RG, roughness B, horizontal water coverage A). Clip the same holes as depth. Draw the sky at depth 0 against untouched pixels. Keep `H0.a = clamp(0.6 - 0.1 * worldY, 0, 1)` for the water bed and 1 for sky. |
| 5 | Read immutable H0, depth, normals and masks for half-size SSR and light shafts. Resolve to `H1`. Replace the fallback reflection term by hit confidence, without adding the same lamp twice. The opaque H0 remains the linear refraction source at group 1 binding 4 for the Wave 30 sea and brook. |
| 6 | Draw optical water into H1 with loaded camera depth, `greater` and depth writes. Apply Beer-Lambert transmission directly to the linear bed. Keep dry bank rejection, cut the tide-pool opening once and preserve all arena masks. Draw transparent falls, breath, sparks and rain back to front with premultiplied `one / one-minus-src-alpha`, reverse-Z testing and no writes. |
| 7 | Gather optional depth of field, bloom the linear scene, resolve to presentation resolution and apply one AgX transform. Composite unblurred selection feedback, nameplates, portrait inset and DOM HUD at native pixel density. |

The opaque pre-pass targets zero *occluded expensive shading*. It cannot eliminate silhouette work, overlapping equal-depth faces, alpha rejection, transparent layers or all hardware overdraw. Keep opaque fragment shaders free of side effects, late depth outputs and avoidable discard. Cull occluded clusters conservatively. Do not offset POM depth. Reverse-Z improves distant precision. Remove coplanar faces at authoring time. Clouds are integrated to the opaque hit distance, never laid on a coincident depth plane.

### Common half-resolution rule

Use `ceil(width/2) x ceil(height/2)` of the **scaled** scene for bloom entry, GTAO, volumetric sun shafts and puddle SSR. At native 3840x2160 that is 1920x1080, a quarter of the pixels per pass. Use separate low-resolution views and a full-size four-neighbor gather. Multiply bilinear weights by `saturate(1 - abs(zTap-z)/max(0.06,0.015*z))²` in metres and `max(0,dot(n,nTap))⁴`. Reject different surface classes for occlusion and reflections. Ignore sky-to-foreground leaks. Renormalize surviving weights. On an empty gather use unoccluded indirect light, zero shafts or the local reflection fallback. For bloom allow up to 15% cross-edge spill around luminous sources. Never scatter HUD color. Discard history after cuts, resizing, teleports, lost devices and failed reprojection.

### Light, bloom and film

Evaluate GGX direct and sky light, sunlit ink bands, cloth rim, lanterns and emission in linear light. Convert material sRGB via the existing cubic `to_linear` in `common_frame.wgsl`. Remove the per-surface ACES and inverse-film steps in this variant. Compute exposure once per frame on the CPU, easing between bounded phase targets. Make a neutral diffuse patch read 0.18 at reference exposure and keep normal parchment and sunlit faces below the 1.15 bloom knee. Give lantern cores, high runes, spell impacts and Sky-Drake breath exposed luminances near 3, 2.4, 6 and 9 respectively. Never meter from a spell flash.

For exposed RGB, `Y = dot(rgb, vec3(0.2126,0.7152,0.0722))`. Threshold `T = 1.4`, knee `K = 0.25`. Set `q = clamp(Y-T+K,0,2*K)` and extract `rgb * max(Y-T,q*q/(4*K)) / max(Y,0.0001)`, limiting the source to 12 luminance units. This keeps chromatic highlights and rejects dark puddle noise. Stop bloom before UI composition.

Use a dual Kawase pyramid at 1/2, 1/4, 1/8, 1/16 and 1/32. In each down and up pass take six bilinear tent taps at `(±0.5,0)` with weight 2 each and `(±1,±1)` with weight 1 each, divided by 8. Rotate offsets 90 degrees on alternating levels using a component swap. Downsample in source texels, upsample with half that radius, and blend fine to coarse contributions with normalized weights `0.42, 0.26, 0.17, 0.10, 0.05`. Add at gain 0.055 in daylight or 0.085 at night. Balanced uses the first three levels renormalized. Preserve the same white point on every backend.

For the AgX grade, generate an external 33x33x33 `rgba16float` LUT offline using Blender 5.3.1's AgX, Medium High Contrast look, sRGB display, exposure 0 and gamma 1. Sample its display output back into **linear display** RGB. A grid coordinate `u` represents `16*u⁴` scene radiance. Index with `(32*sqrt(sqrt(clamp(rgb/16,0,1)))+0.5)/33`, trilinear clamp. Apply the display transfer once using an sRGB attachment or the validated polynomial for an unorm canvas. Compare a 21-stop neutral ramp and saturated fire against the reference transform before enabling it. This LUT costs 287,496 bytes before container overhead. Budget it separately from materials. If unavailable, keep the existing film path intact.

## Alpine Rain and optical surfaces

[World time](../../crates/sim-core/src/world_time.rs) owns `Weather::AlpineRain`, including the 15 s envelope. [The existing forecast reader](../../crates/client-web/static/js/ui/environment.js) validates `weather_by_zone[region].intensity_permille` and divides by 1000 once. Use `r = climate.y == 3 ? saturate(climate.z) : 0`. Keep `climate.w` authoritative for lamps. Do not invent a weather roll, extra network field or local clock phase. A photo-mode override never changes the room.

Track two bounded presentation values per exposed chunk. Let E be a world-stable exposure fraction and S the substrate's retention. Sheltered interiors set E to zero. Advance by elapsed authoritative ticks at 0.1 s per tick. Interpolate the displayed wetness between forecast polls without integrating a tick twice. Use the existing `sampleSky` blend for a change of kind. Ignore older snapshots, freeze incoming rain after one unanswered 15 s poll interval, then drain with `r = 0`. Reset on zone change or a long disconnect. For first entry set `film = r*E` and `pool = r*r*E*S` using the validated snapshot. Keep overrides in a separate presentation state.

```text
film = saturate(film + dt * (0.50*r*E*(1-film) - 0.035*(1-r*E)*film))
pool = saturate(pool + dt * (0.115*r*E*film*S - (0.016 + 0.025*(1-S))*(1-r*E)))
waterline = pool * maxWaterline
flat = smoothstep(0.91, 0.995, geometricNormal.y)
coverage = flat * allowed * smoothstep(0.03,0.12,pool)
         * (1 - smoothstep(waterline-0.023,waterline+0.038,H))
```

Use S of 1.0, 0.40, 0.70 and 0.26 in manifest order. Allow pools on exposed paving, broad shelves, closed planks and bare loam depressions only. Exclude open slits, nail metal, hanging moss, vertical walls, leaves, grass blades, portals and roofs. Choose eligibility from the geometry/material class, slope and the same painted ground cover used for placement. On porous solids multiply linear diffuse toward 0.57 for stone, 0.65 for wood or 0.49 for exposed soil with film amount. Leave metal reflectance intact. Reduce perceptual roughness toward 65% of dry under film, then toward **0.06** in pooled cells. Lerp the micro-normal toward the horizontal interface before adding small ripple slopes. Evaluate a dielectric layer with IOR 1.333 (normal-incidence Fresnel about 0.0204), Schlick falloff and energy-conserving base attenuation. Dry crowns retain grain as recessed joints flood.

**Waterline fixture.** On fully exposed horizontal 4096 cobbles the measured share of texels with `H < waterline` is 3.066%, 10.341%, 15.424% and 30.751% at one quarter, one half, three quarters and full pool. The 2048 tile reaches 30.752% at full pool. The decoded ASTC path measures 30.695% at 2048 and 30.694% at 4096. These counts precede the soft edge, slope and cover tests. On the 2048 planks 0.5641% of texels are bronze (`B > 127` in bytes). None of those texels is below the waterline. The baker checks the fill sequence and nail isolation after encoding.

**SSR.** At half resolution skip empty 8x8 tiles. Test only coverage above 0.12, roughness below 0.32 and positive depth. Bias a view-space ray 0.02 m along the normal. Traverse up to 24 hierarchical steps over at most 12 m using the reverse-Z max pyramid, then refine a front-to-back crossing three times. Compare linear depth with thickness `0.04 + 0.002*z` m. Reject self-hits, backfaces, behind-eye projections and offscreen samples. Fade the last 6% of the screen and uncertain long hits. Reproject static hit radiance only if depth and normal agree, clamp history to the current 3x3 range and give moving actors no stale history. Sample **H0**, with emissive lanterns already drawn, never the active H1 attachment.

**Miss path.** For the largest visible common paving plane, optionally render a clipped reflected camera at 0.5x with reversed winding, no SSR, no nested mirrors and no HUD. Refresh on movement or every fourth frame when still. Reuse its last valid result only on coplanar receivers within 0.04 m. Skip this pass before reducing world resolution. Blend low-confidence hits to that plane or the prefiltered sky and the nearest six existing lamp records. If neither geometry nor budget permits a plane, the sky and lamps alone remain stable. Keep sea and brook reflection rules independent of ground masks.

Spawn rings only on valid open water or actual pooled stone/wood with incoming rain or a surface contact. Fade 27-35 m and branch out beyond **35 m** before noise. Never modulate dry grass using elapsed rain time. Evaporation outlasts falling streaks. Reduced motion keeps static wetness and suppresses animated ripples.

## Shadows, surface relief and vegetation

### Cascades and contact

Use `depth32float`, 2048x2048 per layer of a 2D array, forward light depth clear 1, `less` for rendering and `less-equal` comparison. Keep this sampler independent of the reverse-Z eye. Select by positive view depth. Interpolate only inside the last 10% of each split. Fit each light-space slice with a stable bounding sphere, extend along light direction to include off-camera casters, snap XY origin in increments of `2*radius/2048` and include a filter guard band.

| Split | Who benefits | Refresh |
|---|---|---|
| 0-18 m | Hero boots, hoof contact, dialogue faces and cloth | Every frame with the same pose and camera cut |
| 18-55 m | Courtyard, bridges, trees, NPCs | Every second frame or immediately on a significant caster/light change |
| 55-140 m | Quarry shelves and far island cliffs | Cinema only, every fourth frame or on invalidation |

Balanced spends 32 MiB for two layers, fades the second to baked grounding over 50-55 m and uses the existing nine weighted PCF taps. Cinema spends 48 MiB. Low retains one Wave 30 shadow. Re-render invalidated layers before sampling. Blend only valid neighbors. Fade out over 126-140 m at the far end. Use slope bias plus a geometric normal offset of 0.75-2.0 world texels, scaled to the current light projection. Preserve leaf cutoff 0.45, skinning, jaw hinge and bend in shadow and color.

For Cinema PCSS, search eight stable rotated offsets for blockers in **linear light metres**. If none are found, return lit. For a directional light compute `radiusTexels = clamp((receiverDepth - meanBlockerDepth) * tanSunRadius / worldTexel, 1, 8)`. Precompute the angular tangent on the host. Compare 12 rotated Poisson taps at that radius, reduced to eight in the far cascade. Keep hard contact near the receiver. Use four short screen-space depth steps out to 0.28 m for boot, jaw and hoof gaps, fading by 18 m.

For half-size GTAO reconstruct the view normal from the shortest depth gradients. Integrate both directions on four azimuths, four increasing steps each, over a 0.65 m radius capped at 32 half-size pixels. Store visibility in `r8unorm`, filter bilaterally and fade by 35 m. Apply `min(bakedAO, mix(1, gtao, 0.75))` to indirect diffuse only. Avoid blackening a seam twice or tinting glowing runes.

### Near relief, transmission and grass

- **Steep parallax occlusion mapping.** Select cobbles, cliff strata and separately authored bark with height. Keep the existing bark atlas flat until its own height is present. Use actual eye-to-surface distance, including Skyrim-style NPC dialogue, independent of the hero pivot. Fade 16-22 m. Skip before any height fetch at `d² >= 484`, for backfaces, low detail mips, flat wet interfaces and near-grazing views. Step from 1 down to 0 in **eight** equal layers along `-viewTS.xy / max(viewTS.z,0.22) * (reliefMetres/tileMetres)`, cap displacement at 0.035 UV, stop at the first H crossing and linearly refine between the last two samples. Reuse gradients computed before branching via `textureSampleGrad`. Offset both maps together. Leave silhouettes, collision, picking and shadow depth unchanged.
- **Thin subsurface scattering.** For leaves, petals and cloaks use a thickness-weighted backlight term `max(0,dot(-N,L))²` modulated by a wrapped forward lobe, the light's shadow visibility and the pigment's transmission tint. Use authored thickness or class constants 0.35, 0.18 and 0.62. Reserve at most 22%, 30% and 9% respectively of available diffuse energy for transmission. Preserve ink contours, cloth opacity and dye masks. Opaque stone and metal have zero transmission.
- **Bendable grass.** Consume at most 32 visible contact records from interpolated hero feet and Wave 29 mount hooves, each two vec4s containing world XYZ/radius and horizontal velocity/impulse/age. Reserve group 2 bindings 9 and 10 for contacts and a 16-byte per-blade bend/velocity state. In a separate `@compute @workgroup_size(64)` pass dispatch `ceil(visibleBlades/64)` workgroups. Guard the tail and assign one writer per blade. Use local contact bins, radii 0.38 m for feet and 0.56 m for hooves, a squared falloff and a damped return to rest. Integrate in steps no larger than 1/60 s, clamp displacement to 45% of blade length, fix roots and weight tips quadratically. Rebind read-only before depth, CSM and color. Limit to 65,536 near blades (1 MiB state), fade to vertex wind at 24-32 m, and freeze secondary motion for reduced motion. WebGL2 uses the existing player bend and optional closest hoof uniforms. No readback and no simulation writes.

## Sky, cloud sea and camera

The server exposes **six** phase labels. Cover them with **five** continuous art profiles by sharing daylight between Morning and Noon. Keep the labels and per-mille boundaries from `EnvironmentState::phase`. Use signed solar elevation for atmosphere, since `environment::sun_axis` uses an absolute altitude floor and switches to the moon for lighting. Interpolate through midnight on the short arc and drive every sky lookup from the same world direction.

| Profile | Authoritative interval | Direction and detail |
|---|---|---|
| Dawn | Dawn 0-179 | Blue upper sky and thin amber horizon at sunrise. Lamps fade according to the server switch. |
| Daylight | Morning 180-359 and Noon 360-579 | Increase blue Rayleigh contribution with elevation, move sun shafts across the terraces and retain neutral limestone. |
| Sunset | Sunset 580-739 | Lengthen the optical path and warm the Mie lobe. Lamps become visible from 720. |
| Twilight | Twilight 740-839 | Cool the upper atmosphere, reduce direct sunlight and phase in stars by altitude. |
| Lantern Night | LanternNight 840-999 | Render a crisp world-locked starfield, a crescent from the difference of two antialiased discs, cool lunar scattering and warm fixtures. |

Use an Earth-like 6,360 km reference radius with a 100 km atmosphere. Start with Rayleigh scattering `(5.802,13.558,33.100) * 1e-6 /m`, exponential scale height 8 km, Mie scattering `3.996e-6 /m`, extinction `4.440e-6 /m`, scale height 1.2 km, asymmetry 0.8. Integrate optical depth into a 256x64 transmittance LUT and 32x32 multiple-scattering LUT. Update a 192x108 sky-view LUT when elevation changes by 0.25 degrees or haze by 0.02. Evaluate Rayleigh `3*(1+mu²)/(16*pi)` and normalized Henyey-Greenstein phase in the LUT pass, with `mu` the view-light dot product. Increase aerosol extinction under mist and rain. Attenuate the stars and crescent by clouds, rain and daylight. Draw stars after the low-resolution sky reconstruction and exclude them from broad bloom.

Render the cloud sea below the island's lowest visible rock. Use two world-space density layers 30-58 m and 85-170 m below its datum, with independent 0.38 and 0.13 m/s drift. Use a third thin high veil for weather. Clip rays at opaque depth. At half resolution take up to 12 front-to-back stratified steps through the near layer, six for the far layer and one coverage lookup for the veil. Terminate below 0.02 transmittance. Shade with atmosphere LUTs, sunward silver lining and three light samples. Reproject only consistent depths. Fade seams into aerial perspective. Take eight half-resolution, shadow-tested shaft samples along the camera ray. Suppress shafts facing away from the key and in heavy rain. Balanced substitutes two scrolling `cloud_mist` layers with four shaft samples. Low keeps the existing sky and textured clouds.

For dialogue focus on the active speaker's eyes, falling back to the head joint. During Arrival Flyover follow an authored focal target. Smooth the focus distance over 180 ms, reset on cuts and disable during movement control, combat, portraits and reduced motion. Derive a signed circle of confusion in **output pixels** from `gain*(z-focus)/max(z,0.1)`. Start at gain 5 for dialogue and 3 for arrival. Clamp foreground and background radii to 6 and 8 px respectively. Keep the focal plane and speaker mask sharp. Split foreground/background into half-size layers, dilate the near mask, apply a 12-tap aperture disc with bounded highlights and resolve using depth rejection. Return to pinhole focus before controls unlock. Draw dialogue typography, interaction outlines and tactical cells after the lens.

### Wave 28.5 arithmetic rules

No redundant `pow()` or per-fragment uniform trigonometry. Evaluate solar direction, wind axis, lamp flicker, exposure, light radius tangent, projection constants, shadow offsets and aperture taps once on the CPU. Share `to_linear`, the validated output polynomial, parabolic `wave`, squared distances and repeated squaring from `common_frame.wgsl`. Use multiplies for Schlick's fifth power. Evaluate expensive phase functions in LUT generation. Pull texture gradients outside nonuniform control flow. Return before out-of-range POM, ripple, contact, shadow and SSR work. Test a zero-length vector before normalization. Unused shader features compile out of each preset.

## Presets, ceilings and recovery

| Setting | Material and lighting | Expensive work |
|---|---|---|
| Low | Existing WebGL2 or Wave 30 LDR with one PCF map. Optional Fast 1K, with 512 WebP on restricted devices. | Vertex bend, baked AO and simple wet tint. No compute requirement, POM, SSR, bokeh, volumetrics or HDR targets. |
| Balanced | Fast rolling into Balanced 2K, 8x. Two 2048 CSM layers. WebGPU HDR and three-level bloom where supported. | Half-size GTAO and shafts, sky and lamp puddle fallback, near grass and thin transmission. No planar camera or full SSR. |
| Cinema 4K | Opt-in WebGPU. Three 2048 layers with PCSS, 16x and the real 4096 limestone over three 2048 materials. | Full HDR grade, five bloom levels, half-size effects, selective POM and SSR, optional plane, volumetric deck, grass and cutscene lens. |

WebGL2 maps Cinema to affordable Balanced materials with the existing forward camera depth, ACES, PCF, sky and water paths. Test for linear filtering, anisotropy, compressed formats and framebuffer completeness. A half-float extension alone is insufficient. Failure keeps Low and the existing atlas. Missing texture features never disable gameplay. Precompile asynchronously under error scopes. Do not select the new pipelines until their assets, shaders and device generation agree.

**60 FPS target.** Test Apple Silicon and a mid-tier discrete desktop GPU separately at 3840x2160 and at 1440x900 CSS pixels with DPR 2 (2880x1800, a distinct workload). A native UHD frame has 8,294,400 pixels. Budget GPU work as follows, with CPU submission p95 below 3.0 ms overlapping GPU work.

| GPU group | Maximum ms |
|---|---:|
| Culling, bends, particles | 0.65 |
| CSM and PCSS setup | 1.85 |
| Opaque depth and Hi-Z | 1.05 |
| Forward PBR, shadow filtering and POM | 4.40 |
| GTAO and contact | 1.15 |
| Reflections, water, rain and optical FX | 1.75 |
| Atmosphere, clouds and shafts | 1.30 |
| Bloom, optional lens, grade and upscale | 1.65 |
| Submission gaps, upload and presentation reserve | 2.80 |
| **Total** | **16.60** |

Budget one `rgba16float` UHD target at 66,355,200 bytes. Two HDR buffers plus depth and the wet record require 199,065,600 bytes. Cap half-size transient allocations at 96 MiB by reusing non-overlapping scratch for SSR, optional plane, DOF and the two bloom pyramids. Account for the 48 MiB CSM, 74.67 MiB compressed pack and temporary promotion. Cap the Cinema target, lighting and material pool at 448 MiB including scratch and a 16 MiB reserve for lookup, grass and promotion overhead beyond the old pair. Account for geometry, characters, presentation surfaces and driver allocations separately. Do not attempt the full graph with the 298.67 MiB uncompressed pack on that budget. Evict, shorten the graph or select a lower tier before allocation.

Measure nonblocking GPU timestamps when available. Otherwise use a moving CPU render interval with missed-presentation detection, discounting the fixed wait for vsync. Keep the HUD and swapchain at output resolution. Start internal scale s at 1.0. If the smoothed work time exceeds **16.6 ms** for three frames, decrease by 1/16 at the next boundary down to **0.75**. A missed budget above 25 ms can drop two steps. Reuse an allocation where possible, round viewports to even pixels, rebuild affected views, rescale texel offsets and reset histories. At minimum the two output workloads shade 2880x1620 and 2160x1350 respectively. Increase by 1/16 only after 120 consecutive frames below 14.0 ms. Suspend during a hidden tab or device transition.

At the floor, drop the reflected camera, reduce SSR steps, substitute flat clouds, then fall back to Balanced and Low if 30 further frames miss target. Keep UI, gameplay lighting cues and controls. Restore feature levels only with explicit user selection or a fresh successful capability test. Report native and dynamically scaled frames separately. A scaled 4K output does not certify native 4K throughput.

## Reproducibility and release gates

Run the following at the repository root with Blender 5.3.1, its bundled Cycles, NumPy, OpenImageIO and libktx bridge, plus libwebp 1.6.0 on PATH. The artist workstation uses Metal for the studio. The procedural fields, emission bake and codec settings are pinned. Expect byte-identical map payloads on that toolchain. Use visual acceptance for the denoised beauty render. Two Metal runs produced indistinguishable compositions with PNG sizes of 3,066,593 and 3,066,581 bytes. The 35 encoded material maps matched SHA-256 across the two bakes.

```sh
blender -b --factory-startup --python-exit-code 1 -t 10 --python tools/blender/build_4k_pbr_materials.py
blender -b --factory-startup --python-exit-code 1 -t 10 --python tools/blender/build_4k_pbr_materials.py -- --verify
blender -b --factory-startup --python-exit-code 1 -t 10 --python tools/blender/build_4k_pbr_materials.py -- --verify-delivery
```

The default build bakes at native resolution, verifies the staged files, photographs actual encoded surfaces twice at 3840x932 and combines the filtered exposures at 1920x1080. `--preview` relights existing verified sources. `--verify` decodes tracked files and recomputes their metadata. `--verify-delivery` also regenerates all ten external levels in temporary storage, verifies the receipts and discards them. For release assembly only, `--stage-cdn` retains that exact output under `pbr_4k/delivery/`. Move the staging directory to the release artifact before packaging the repository. No command publishes anything.

**Seam criterion.** The two edge texels are distinct neighbors across a periodic cut. For each decoded top level the manifest reports the mean absolute byte jump on U and V, all interior codec-block boundaries along each axis, all ordinary neighbors, and the 99th percentile and maximum wrap jumps. `score = 100 * (1 - max(Umean,Vmean)/255)`. High contrast can lower this descriptive score even on a continuous surface. Require each wrap mean to stay within `1.35 * matchedBoundaryMean + 1` and `3 * allNeighborMean + 1`. Check the compressed smaller mips down to 128 as well. Test the actual UASTC transcodes to BC7 and ASTC at every level, including the minimum block sizes. Check linear output formats, byte extents and offsets. Decode the ASTC blocks again and compare every channel with the RGBA reference. Independently reindex the first range and require its ten decoded RGBA images to equal levels 1 through 10 of the full file byte for byte. Check separate normal/height signs, metal isolation, pool fraction, illumination-free color, scalar preservation and native 4K detail. Review repeats at 1:1, distant mips, grazing light and reflected lanterns.

### Foundry verification, 2026-12-21

The native 4096 bake evaluated 16,777,216 texels per cobble layer. The largest linear error against the unlit layer blend was `1.1920928955078125e-07`. At 1:1, the wrapped edge and corner crops retained the bevel pits and chisel cuts, cliff fissures, cedar grain and clover veins without a visible cut. The wet study shows ring highlights and lantern reflections in the limestone hollows. The loam keeps its leaf relief. These are offline Cycles observations.

| Maps in the repository | Files | Payload bytes | Decoded seam scores out of 100 |
|---|---:|---:|---:|
| 512 WebP triples | 12 | 1,323,318 | 92.105 to 99.137 |
| 1024 KTX2 pairs, each with 11 levels | 8 | 8,741,649 | 94.362 to 99.474 |
| 2048 WebP triples | 12 | 11,474,038 | 95.844 to 99.738 |
| 4096 limestone WebP triple | 3 | 7,337,514 | 98.389 to 99.848 |

The manifest has SHA-256 `dd1ccbd60488de717443b583780724f00030bdae95fbc6b9df0de01a03ba533a`. It records sizes and hashes for 40,294,917 bytes of optional delivery output. Those payloads stay outside the repository. In-memory negative tests rejected inverted normal Y, a broken wrap, truncated KTX2, an invalid mip offset, a short range, flooded nails, flat cobbles and over-budget Basis, WebP and prefix transfers.

The Blender 5.3.1 `--verify` command above exited 0 with this output.

```text
Functions 126 longest 48 forbidden dashes 0
limestone_cobbles 2048 seams [98.822, 97.688, 99.704]
limestone_cobbles 4096 seams [99.125, 98.389, 99.848]
mossy_cliff_strata 2048 seams [98.142, 95.844, 99.537]
honey_cedar_planks 2048 seams [98.619, 98.459, 99.738]
sun_meadow_loam 2048 seams [97.625, 96.402, 99.623]
4K to 2K albedo MAE 1.5797 sub-texel MAE 1.134
Pack bytes 28917374 manifest 40855 headroom 442754
Showcase (1080, 1920, 3) 3066581 bytes
```

The `--verify-delivery` replay also exited 0. All ten rebuilt hashes matched. The two 4096 level records were as follows.

```text
limestone_cobbles_4k_pigment_xy.ktx2 14302021 bytes 1 levels
limestone_cobbles_4k_ormh.ktx2 4613065 bytes 1 levels
```

### Integration gate

First validate the host and WGSL separately, including no extra `pow`, uniform trig, read/write alias, compiler diagnostics or change in ABI. With Cinema disabled repeat ADR-0031 parity and loss fixtures. With Cinema enabled run both output sizes on Apple Silicon and a mid-tier desktop, with fixed camera paths from the steps through the quarry to the docks. Include sunrise, the daylight transition, sunset, twilight and Lantern Night with maximum Alpine Rain. Exercise mount contact, dialogue, Arrival Flyover, a dense crowd, spell impacts and Sky-Drake breath. Capture a dry control from the same camera. Check that grass never ripples, shadows stay aligned during cuts, pools drain in height order and UI pixels remain unchanged by the lens.

Warm 120 frames and measure three runs of 600 frames per configuration. Require sustained >=60 FPS and p95 rendering work <=16.6 ms at the claimed setting. Log native resolution, scale histogram, p50/p95/p99, GPU pass times where available, CPU time, resident/peak bytes, network bytes, peak uploads, overdraw and shader compilation stalls. Require zero material decode tasks on the main thread. Force range refusal, corrupt top mip, aborted promotion, alpha premultiplication, absent block compression, device loss, offline modal dismissal and a resize during a cut. All must retain playable fallback and a responsive HUD. Gate any future client rollout on `just pr-ready`, `just check`, `just wasm-build`, JS contract tests and the live renderer matrix. Until these runs pass, keep Cinema opt-in and retain a server-independent off switch.

