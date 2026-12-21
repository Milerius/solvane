# ADR-0031: Native WebGPU, external WGSL and automatic WebGL2 fallback

Proposed on 2026-12-21 for Wave 30. This record defines the renderer contract. The running client still uses WebGL2.

```decision
status: proposed
```

Preserves [ADR-0001](ADR-0001-workspace-and-guardrails.md) and the [Dawnbreak realism targets](ADR-0024-dawnbreak-v2-grand-sanctuary-and-realism-engine.md). The reference implementation is `crates/client-web/src/render3d/`, especially `mod.rs`, `environment.rs`, `shadow.rs` and the GLSL sources.

## Decision and reach

Use browser-native WebGPU through a narrow Rust `web-sys` adapter. Keep WebGL2 as a fully supported backend with identical gameplay, camera and asset inputs. Reuse recorded commands for static geometry and move visibility tests and ambient motion to the GPU. The server still owns simulation and interest filtering. A culled hero remains in the same client snapshot.

Use this 2026 coverage matrix to choose test devices. Select the backend by probing capabilities on each boot.

| Family | WebGPU candidates | Coverage risk |
| --- | --- | --- |
| Chrome and Edge | Supported Windows, macOS and ChromeOS desktops. Probe Android 12+ on both. [Chrome shipped Android support in 121](https://developer.chrome.com/docs/web-platform/webgpu/overview) on selected Qualcomm and ARM GPUs. | Chromium versions, GPU drivers and Edge rollout differ. Linux support varies by GPU and browser. |
| Safari | [Safari 26+](https://webkit.org/blog/17333/webkit-features-in-safari-26-0/) on supported macOS and iOS/iPadOS 26+ | Keep older phones and tablets on WebGL2 when the probe fails. |
| Firefox | [Windows from 141](https://developer.chrome.com/docs/web-platform/webgpu/overview), [Apple Silicon macOS 26 from 145](https://www.firefox.com/en-US/firefox/145.0/releasenotes/), [other supported Apple Silicon macOS versions from 147](https://www.firefox.com/en-US/firefox/147.0/releasenotes/) | Include Intel Macs, Linux, mobile and blocked adapters in fallback tests. See [GPU compatibility data](https://github.com/mdn/browser-compat-data/blob/main/api/GPU.json). |

In a secure context, check `navigator.gpu` and await `navigator.gpu.requestAdapter()`. Require a usable hardware adapter, three bind groups, a 2048-square depth texture, the storage counts and sizes below, and 64 compute invocations along X. Check device limits against actual allocations. No optional feature is required. Request the device, subscribe to `device.lost` immediately, validate shader compilation info and error scopes, then await `createRenderPipelineAsync` and `createComputePipelineAsync` before publishing a ready backend. Keep the last working frame visible during preparation.

Missing capability, null adapter, rejection, shader fetch/compile failure, pipeline validation error or a 5 s startup deadline selects WebGL2. Use a generation token to ignore late promises. On unexpected device loss stop submissions, invalidate all device objects and bundles, then replay retained assets and the latest frame on WebGL2 once. Ignore intentional destruction of retired devices. A canvas retains its context kind. Prepare a **fresh canvas**, restore dimensions, input handlers and focus, then swap after the first successful frame. Pin fallback until reload. If both fail, expose a retry panel and keep HUD dismissal, socket heartbeats and reconnect independent of rendering.

## Raw WASM budget

`tooling/xtask/src/main.rs` checks file length after optimization despite the historical `wasm_gzip_kib_max` name. The hard ceiling is **786,432 bytes (768 KiB)**. The existing `dist/client_web_bg.wasm` measured 781,263 bytes on inspection, leaving 5,169 bytes. This is a local snapshot. All following backend sizes are planning estimates or gates, pending a clean build.

| Option | Cost and consequence |
| --- | --- |
| Thin direct bindings, selected | Estimate 45-85 KiB (46,080-87,040 bytes) for WebGPU glue, layouts and command encoding. Fetch `assets/shaders_wgsl/*.wgsl` as versioned text. Zero WGSL bytes in WASM. Adding even the low estimate to the snapshot overshoots by 40,911 bytes. |
| Split modules, contingency | Load `client_core.wasm` plus exactly one of `render_webgpu.wasm` or `render_webgl2.wasm` after the probe. Saves inactive renderer code at boot, costs a second ABI, JS glue, buffer transfer and another download on loss. |
| Browser `wgpu` and `naga`, rejected | The estimated 1.5-4+ MiB stack exceeds the whole client budget. Exclude both from browser dependencies. Reserve `wgpu` for an optional native desktop launcher. Offline Naga validation adds zero client bytes. |

First measure a single artifact with WebGL2 retained. Reserve **696,320 bytes (680 KiB)** for everything except the incremental WebGPU code. That requires saving 84,943 bytes from the snapshot before taking the full allocation. Record the optimized control build and the delta with identical flags. Gate the actual final file even when linker savings change attribution.

| Phase | Existing client including fallback | WebGPU allowance | Maximum raw bytes | Reserve to cap |
| --- | ---: | ---: | ---: | ---: |
| A | 696,320 | 61,440 | 757,760 | 28,672 |
| B | 696,320 | 81,920 | 778,240 | 8,192 |
| C | 696,320 | 87,040 | 783,360 | 3,072 |

If Phase A cannot meet the single-file target, use the split only after measuring extraction. Budget the same 696,320 bytes for core including bridge code, at most 61,440 bytes for WebGL2, and the table's WebGPU allowance. Pass versioned, length-checked typed arrays and opaque asset IDs through the host. Keep ECS and allocation ownership on the originating side. Count core plus the chosen module, including duplicated glue, against each phase total. On loss dispose the renderer before loading its replacement. Report cumulative failover downloads separately, since fetching both exceeds the one-path allowance. If neither layout fits, ship WebGL2 alone and keep the ceiling.

## Backend boundary

The boot factory owns async work. Each render call borrows one frozen presentation snapshot, never a mutable ECS world. Use backend-local objects behind this Rust interface within one module. The split bridge serializes the inputs, never a trait object or Rust pointer.

```rust
trait RenderBackend {
    fn resize(&mut self, extent: [u32; 2]) -> Result<(), RenderError>;
    fn upload(&mut self, asset: AssetView<'_>) -> Result<(), RenderError>;
    fn evict(&mut self, id: AssetId);
    fn render(&mut self, frame: FrameView<'_>) -> Result<FrameStats, RenderError>;
    fn shutdown(&mut self);
}
```

`AssetView` carries an ID, revision, geometry or decoded texture. `FrameView` carries camera, environment, visible candidates, poses, surface records and visual events. The host owns the replay cache, interpolation clock, UI and transport. Backend errors return to the supervisor. Skip zero-sized surfaces and rebuild size-dependent views on resize. No shader result changes movement, hit tests, equipment, weather authority or network intents.

## Shader and binding contract

Fetch the seven UTF-8 files from one immutable asset revision. Compile six modules as `common_frame.wgsl` + newline + one stage file each. The prelude has no entry point. Cache text by revision and pipelines by device generation, entry pair, layout, target formats and sample count. Use explicit layouts with the binding numbers below. Restrict each layout to resources statically used by its entry points, with empty intervening groups. This prevents a writable shadow attachment from also being bound as a sampled texture. See the [WGSL memory layout](https://www.w3.org/TR/WGSL/#memory-layouts) and [WebGPU resource usage rules](https://www.w3.org/TR/webgpu/#resource-usages).

### Group 0, frame data

Binding 0 is `FrameUniforms`, uniform, vertex/fragment/compute, **464 bytes**, 16-byte alignment. All values are little-endian f32. Use a ring stride rounded up to `minUniformBufferOffsetAlignment` (512 bytes at 256 alignment). Binding 1 is the independent botanical vertex uniform `player`, 16 bytes, feet XYZ and speed in m/s. Camera focus can diverge from player position.

| Offset | Field | Representation |
| ---: | --- | --- |
| 0 | `view_proj` | 64-byte column-major right-handed perspective matrix |
| 64 | `light_vp` | 64-byte texel-snapped orthographic matrix, near 0.1 m and far 50 m |
| 128 | `cam_pos` | Eye XYZ, zero |
| 144 | `cam_ray_inv_dist` | Normalized focus-to-eye XYZ, reciprocal positive distance |
| 160 | `climate` | Day permille, weather 0 clear / 1 petals / 2 mist / 3 Alpine Rain, intensity 0..1, lamps on |
| 176 | `biome` | Four weights in `environment::palette` order, W for interiors |
| 192 | `arena` | Center XYZ, mode 0 off / 1 active / 2 tactical |
| 208 | `arena_rows[8]` | Eight vec4 lanes, 16-byte stride. Two layers of 13 integer-valued row bitfields padded to 16. Union of walkable, pillar and pit bits starts at vector 0, pits at 4. |
| 336 | `lanterns[6]` | Six 16-byte `Lantern` records. Nearest fixture XYZ, CPU flicker `0.98 + 0.025 sin(3.2t+i) + 0.015 sin(5.1t+i)` in W, zero for unused slots. |
| 432 | `u_time` | Visual seconds, delta seconds capped at 0.05, wind seconds, portrait flag. Freeze visual clocks and set delta to zero for reduced motion. |
| 448 | `sun_dir` | Unit key direction from `environment::sun_axis` including moon transition, zero W |

Convert both OpenGL clip matrices once on the CPU with `z' = (z + w)/2`. Keep positive Y up in clip space. Texture projections invert Y once to address the top-left origin. Match the shadow camera and key axis. Host checks finite inputs, nonsingular transforms, positive focus distance and valid asset ranges before upload.

Preserve [Sun-Ink Couture](ADR-0008-sun-ink-couture-per-class-rigs.md) with geometric silhouette ink, normal-mapped cel bands, satin hair, warm rim and hit flash before ACES. The shader approximates periodic motion and gamma 2.2 with polynomials and uses repeated squaring for fixed specular exponents. Image parity needs the Phase C comparisons.

### Group 1, MaterialTextures

Fragment-only bindings. All color textures use filterable `texture_2d<f32>` views. Keep data maps linear. Supply neutral fallback texels while streaming. Preserve PNG row order, atlas gutters and a bounded mip chain per tile.

| Binding | Name | Format or sampler |
| ---: | --- | --- |
| 0 | `linear_repeat` | Filtering, repeat UV, linear min/mag/mipmap |
| 1 | `terrain_albedo` | rgba8unorm, shader decodes RGB, A coverage |
| 2 | `terrain_normal_ao` | rgba8unorm, tangent XY, AO, weight |
| 3 | `cloud_mist` | rgba8unorm, density in A |
| 4 | `bed` | Single-sample copy of opaque unorm color and encoded height |
| 5 | `shadow_depth` | `texture_depth_2d`, depth32float |
| 6 | `shadow_compare` | `sampler_comparison`, less-equal, linear min/mag, clamp-to-edge |
| 7 | `hero_albedo` | rgba8unorm-srgb, hardware decodes RGB |
| 8 | `hero_normal` | rgba8unorm, signed XY decoded from RG, positive Z in B |
| 9 | `hero_dye_mask` | rgba8unorm, skin/hair/primary/accent in RGBA |
| 10 | `botanical_atlas` | rgba8unorm, RGB and cutout alpha, UVs remapped at upload |

### Group 2, SoA instance and compute storage buffers (SSBOs)

V, F and C denote vertex, fragment and compute. Bind read-only storage except for the three compute outputs. Align subrange starts to `minStorageBufferOffsetAlignment`. Use exact logical binding sizes so `arrayLength` excludes allocator padding.

| Binding | Name | Stages | Payload and stride |
| ---: | --- | --- | --- |
| 0 | `transforms` | V | `array<vec4<f32>>`, four consecutive column planes of capacity N, column c at c*N+id, 64 bytes per instance |
| 1 | `spheres` | C | `array<vec4<f32>>`, world center XYZ and conservative animated radius, 16 bytes |
| 2 | `bones` | V | `array<mat4x4<f32>>`, 64 bytes per skin matrix, 24 per palette |
| 3 | `particles` | V | `array<Particle>`, 48 bytes per slot, same allocation as binding 6 in the later render pass |
| 4 | `instance_ids` | V/C | `array<u32>`, 4 bytes. Candidate IDs for compute or direct draws, compacted IDs for indirect color draws |
| 5 | `surfaces` | V/F | `array<Surface>`, 160 bytes per instance/material ID |
| 6 | `particle_state` | C | Read/write `array<Particle>`, one invocation per slot |
| 7 | `visible_ids` | C | Read/write `array<u32>`, separate from candidates, capacity at least candidate count |
| 8 | `args` | C | Read/write `DrawIndexedIndirectArgs`, exactly 20 bytes, STORAGE + INDIRECT + COPY_DST |

`Surface` consists of vec4s at 0 (linear color), 16 (roughness, metallic, material mode, flash), 32 (emission RGB, solid zone), 48 (bone base in matrices, jaw opening, local hinge YZ) and six linear dye vec4s starting at 64. Zone zero uses the existing four-channel mask. Values 1..6 select one solid material dye. Default slots 5 and 6 to white until authored. This preserves the four wire colors and supplies two local material overrides. Bind white albedo, flat normal and zero mask for colored cast meshes.

A nonnegative bone base selects weighted skinning with indices 0..23. A base of -1 selects rigid geometry. Only rigid head joint 5 with `JOINTS_0.y == 1` gets the local 12-degree jaw rotation. Use each pack's hinge. Both shadow and color call the same pose function. At 256 actors the palette occupies 393,216 bytes. Wave 29 mounts and dragons can share this buffer through independent 24-bone palettes. Partition larger rigs into remapped mesh batches at upload. This capacity does not increase server interest limits.

`Particle` packs position XYZ and normalized age at 0, velocity XYZ and lifetime seconds at 16, RGB tint and kind at 32. Seed positions and ages once. Use white tint for ambient slots, kinds 0 rain (0.60 s), 1 petals (7.69 s), 2 fireflies (looping). Kind 3 is a ballistic spell burst supplied by visual events. Nonpositive lifetime disables a slot. Recycle expired spell slots on the host.

## Submission order

**Pass 0, compute.** For each nonempty opaque mesh/material batch prepare `[indexCount, 0, firstIndex, baseVertex, 0]` as five 32-bit words. Only `baseVertex` is signed. Clear the atomic count at byte 4 before every dispatch, outside the compute pass. Keep firstInstance zero to avoid an optional feature. Give each batch independent argument and visible-ID ranges. Run `cull` from `cull_and_particles.wgsl` in `ceil(N/64)` workgroups. Six normalized planes test spheres against WebGPU clip space. Atomic append preserves source IDs, with unspecified order. Never use this order for blended draws. Run `step_particles` once per frame in `ceil(slots/64)` workgroups. Both entries use `@compute @workgroup_size(64)`. End compute before reading the results. Rebind 7 as 4 and 6 as 3, with separate read-only render layouts. No CPU readback in the frame loop.

**Pass 1, shadows.** Clear a 2048x2048 depth32float texture to 1, depth test less, writes enabled. Draw `world_shadow`, `hero_shadow` and `cast_shadow` without color or fragment stages. Pair `botanical_shadow` with `botanical_depth` for the identical wind, player bend and 0.45 leaf cutoff. Include off-camera casters using the full caster list or a separate light-frustum list. In color passes, use geometric normal and slope bias with nine rotated weighted `textureSampleCompare` taps and hardware PCF.

**Pass 2, forward color.** Split encoding around the copy. Use a single-sample unorm scene target matching the preferred canvas format, depth clear 1, scene clear (0,0,0,1). Keep the canvas opaque. The scene target needs RENDER_ATTACHMENT and COPY_SRC, the separate bed needs COPY_DST and TEXTURE_BINDING.

1. Execute pre-recorded `GPURenderBundle` draws for resident Dawnbreak and Continent chunks, then opaque heroes, NPCs and botanicals. Use `drawIndexedIndirect` with each batch's argument offset. Record stable buffer handles and offsets per frame slot. Re-record on asset revision, buffer/view replacement, pipeline, attachment format, sample count or device changes. Rebind state after `executeBundles`. Store color and depth.
2. End the render pass. Copy the full color target to `bed` via `copyTextureToTexture`. Opaque alpha holds `clamp(0.6 - 0.1 * worldY, 0, 1)`. Clear alpha 1 represents deep water. Resume with both attachments loaded. Draw depth-writing optical surfaces with blending off. Supply the sea mesh with the streamed tide-pool opening already cut out. Reject dry bilinear footprints, undo the film curve, apply Beer-Lambert absorption and Schlick reflection, add HDR glitter and rain rings, then tone-map once.
3. Sort cascades and spell emitters back to front, then draw ambient particles in stable slot order. All use depth tests with writes off. Use straight source alpha for RGB (src-alpha, one-minus-src-alpha) and multiply destination alpha by remaining transmittance (zero, one-minus-src-alpha). At uncovered sky pixels clear alpha started at 1. Draw `sky_vs`/`sky_fs` last, three vertices at depth 1, `depthCompare: "less-equal"`, no depth writes. Add sky RGB with factors (dst-alpha, one) and replace alpha with 1. This preserves streaks and sparks against the sky. Copy the scene to a COPY_DST canvas with `alphaMode: "opaque"`. Use a separate coverage target for portraits.

| Stage file | Color pipelines | Vertex inputs in location order |
| --- | --- | --- |
| `sky.wgsl` | `sky_vs / sky_fs` | Generated full-screen triangle |
| `world.wgsl` | `world_vs / world_fs` | Position, normal, pigment. Terrain mode 8 and wood 9 select relief. |
| `hero.wgsl` | `hero_vs / hero_fs` and `cast_vs / hero_fs` | Position, normal, tangent, UV, uint8x4 joints, unorm8x4 weights. Cast uses position, normal, pigment and joints at 4. |
| `botanical.wgsl` | `botanical_vs / botanical_fs` | Position, normal, pigment with bend weight in A, UV. Mode 1 selects cutout leaves. |
| `water_fx.wgsl` | `water_vs / water_fs` and `fx_vs / fx_fs` | Position and normal for water (4 sea, 11 brook, 12 cascade). FX uses four generated triangle-strip vertices per particle. |

## Three implementation phases and acceptance gates

| Phase | Work | Evidence required to advance |
| --- | --- | --- |
| A | Introduce `RenderBackend`, retain WebGL2 and add thin WebGPU pipelines for sky, world, shadows and hero/cast parity. Feed CPU-selected ID lists to direct draws. Keep WebGPU opt-in. | Meet A byte gate. Compile all pipelines without validation errors. Match fixed day/night camera, jaw, dyes, ink and shadow fixtures. Force missing adapter, rejected pipeline, loss and resize. Each fault must preserve the session and responsive HUD through fallback. |
| B | Record static bundles. Enable SoA instancing, indirect culling, particles, botanicals, water and FX. | Meet B byte gate. For 0, 1, 63, 64, 65 and 256 candidates compare unordered GPU IDs and counts with a CPU oracle on all six clip planes. Test consecutive all-visible and all-hidden frames, 256 palettes, animated bounds, offscreen casters, dry banks, zero delta and slot expiry. Require zero validation errors and no steady-state readback. |
| C | Compare WebGPU with WebGL2 on each browser family above and fallback-only hardware. Enable default selection only for passing cohorts. | Meet C byte gate. At 1440x900 replay identical frames for dawn, noon, moonlight, Alpine Rain, arena pits, dense leaves, water, jaw, flash and spells. Require mean absolute RGB error <= 3/255 and p99 <= 16/255 on fixed geometry, with separate review of moving edges and particle coverage. No missing actors, clipped shadows or cutout regressions. |

For C, warm up 120 frames and record three 600-frame runs per device and backend at fixed resolution. Log backend, fallback reason, startup time, p50/p95 frame and CPU submission times, draw counts, candidate counts, upload bytes and loss count. Use timestamp queries only when available. Gate p95 frame time at 16.7 ms desktop or 33.3 ms mobile and no more than 5% slower than paired WebGL2. Keep failing cohorts on WebGL2. A rollout switch must force the fallback without a client rebuild.

Run `python3 tools/wgsl/validate_wgsl.py` for structural and ABI checks. It also invokes Naga or Tint when available. Require a compiler run for promotion. Future client edits additionally require `just pr-ready`, `just check`, `just wasm-build`, `node --test crates/client-web/static/js/*.mjs` and the live browser matrix. These gates describe future integration. The foundation contains only external shaders, their validator and this proposal.
