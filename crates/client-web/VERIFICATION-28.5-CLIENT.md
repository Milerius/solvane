# Solvane Wave 28.5 client verification

21 December 2026 UTC | Client v32 | Rust 1.100.0 | Node 22.22.0 | Binaryen 134 | glslang 16.7.0

## Measurements

| Measurement | Before | After |
| --- | ---: | ---: |
| Raw optimized WASM | 781,263 B | 774,518 B |
| Separate packed shader asset | 25,676 B | 27,553 B |
| WASM plus packed shader asset | 806,939 B | 802,071 B |
| GLSL power calls across 13 sources | 18 | 0 |
| GLSL sine and cosine call sites | 154 | 129 |
| GLSL normalize call sites | 30 | 21 |
| Lantern flicker sine evaluations | Up to 12 per fragment | 12 per lit frame on CPU |
| Recorded draws | 25,286 | 25,286 |
| WebGL state and uniform submissions | 97,920 | 64,044 |
| Uniform submissions | 70,296 | 37,524 |
| Base color | 7,536 | 528 |
| FX mode | 14,448 | 6,132 |
| Model matrix | 10,308 | 6,865 |
| Roughness and metalness | 13,008 | 11,568 |
| Emission | 13,008 | 8,323 |
| Foliage culling input per placement | 64 B matrix stride | 12 B XYZ |
| Native culling median per 1,209 placements | 12,923 ns | 3,597 ns |
| Foliage transfers for identical visible prefixes | 2,861,840 B | 1,848,208 B |
| Actor presentation passes | 3 | 1 |
| Native frame median with 32 idle peers | 6,267 ns | 5,017 ns |
| WASM HUD ID lookups after mounting | 504 | 0 |
| Stationary HUD operations over 60 frames | 590 | 0 |
| Unchanged spell card and floater operations over 60 frames | 2,100 | 0 |
| Nodes created for 60 repeated Successes filters | 4,620 | 0 |

The WASM saves **6,745 B** and leaves **11,914 B** below 768 KiB. The shader bundle grew by 1,877 B. The two artifacts together save 4,868 B. Server cache headers make versioned scripts and styles immutable for a year, so the HTML, imports, asset URLs and fixtures use v32.

## Scope of the checks

- The GLSL counts are source call sites with line comments removed. The field and hero programs share the six CPU flicker values. Both freeze the effect under reduced motion. A sight ray includes inverse distance. Terrain skips three explicit gradient samples on the board. The transfer tests evaluate 200,002 inputs per curve with single-precision rounding.
- All 103 published HTML, stylesheet and JS sources matched their input files byte for byte. The smoke test executes the published WASM in Node against an instrumented WebGL interface. It checks linked uniform names, types, lengths, binding ownership, camera and lamp equations and instance buffer ranges. The 108 studio, world and portrait traces retained the same ordered draw digest for programs, VAOs, draw arguments, culling, blending, depth writes and selected material and transform uniforms.
- The state total counts program, vertex array, enable, disable, depth mask and uniform calls. Program and VAO calls stayed at 612 and 24,612. The reduction came from uniform and capability changes. A separate two-frame cache test takes 768 candidate writes down to 52.
- The culling test compares all 77,376 decisions across 16 camera views and four radii. The middle variant with cached planes and matrix storage took 3,166 ns. Plane reuse supplied the speedup. The columns reduced the input footprint but took longer than the cached matrix scan in this native comparison. All timings are diagnostic on a shared arm64 host. Culling uses 25 samples of 128 passes. The idle peer test uses seven incoming and 35 final samples of 512 frames and asserts zero changes to settled peer components. One pass interpolates, updates gaze and extracts changed poses. A slot identity check handles rows swapped during departures. Caches and coverage added source lines despite the reduction in passes and binary size.
- Upload byte totals compare each changed batch with uploading its entire visible prefix in the same loopback run. Stable batches skip the call entirely. The unit test covers compaction, 60 stable frames, a 16-byte actor update and retained backing storage. Frame scratch storage is reused within capacity. The tests do not instrument every allocation in the runtime.
- The JS tests instrument lookups, selectors, text, attributes, style and property writes on mounted fixtures. They also verify movement, relabeling, cooldown changes, replacement nodes, and combat updates. The Successes and marker checks compare intermediate and final implementations. The marker trace went from 84 SVG transform reads to zero.
- Browser GPU timing and pixel comparisons remain with Antigravity. Shader linking, arithmetic tests and draw traces cannot establish pixel identity. The loopback server reported a Luau watchdog fallback to native behavior during verification.

## Gate receipts

Run the benchmark command five times to reproduce the culling and peer sample counts. The first run appears below. All commands ran from the workspace root with exit status 0. GLSLANG_VALIDATOR and GLSLANG pointed to glslangValidator 16.7.0. Both shader gates used its -l -q mode for GLSL ES 3.00.

~~~text
$ just pr-ready
pr-ready PASS (25744 ms)
- ratchets OK (AGENTS.md=3034B, bare_allow=0, prod_unwrap=0, test_sleep=0, long_just=0)
- client_web_max_ecs_struct_fields=14/14, client_web_zone_leak_matches_max=0/0, ecs_schedule_and_bus_required=1/1, forbidden_dashes_max=0/0, max_frontend_file_lines=450/450, max_rust_file_lines=496/500, sim_core_max_ecs_struct_fields=11/14, sim_core_max_file_lines=491/500, sim_core_zone_leak_matches_max=0/0
- workspace-laws OK (sim-math zero-dep, sim-core deterministic, client/server split)
- i18n OK (5 locales, 420 keys each)
- cargo fmt OK

$ cargo clippy -p client-web --all-targets -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 1.03s

$ just wasm-check
cargo clippy -p client-web --target wasm32-unknown-unknown -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 1.28s

$ cargo test -p client-web
test render3d::botanical::unchanged_stream_skips_upload_and_preserves_compacted_slots ... ok
test render3d::cache::tests::only_differences_cross_the_gl_boundary ... ok
test world_state::tests::entities::idle_peers_keep_the_same_names_and_poses_across_display_frames ... ok
test render3d::columns::tests::columns_match_original_clip_planes_and_visit_only_xyz ... ok
test render3d::shaders::tests::offline_shader_pairs_compile_and_link ... ok
test result: ok. 168 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.94s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo test -p client-web --lib -- resident_and_guide_components idle_peers_keep columns_match_original --nocapture --test-threads=1
test render3d::columns::tests::columns_match_original_clip_planes_and_visit_only_xyz ... 1209 placements, 124 visible, ns/pass (old, cached planes, cached planes + columns) [(13989, 5085, 4156), (14534, 3621, 4846), (14365, 6024, 3898), (15858, 5231, 4150), (14240, 3393, 3794)]
test world_state::tests::entities::idle_peers_keep_the_same_names_and_poses_across_display_frames ... 32 stationary peers, ns/frame [4939, 6029, 6605, 5704, 7660, 5549, 4948]
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 165 filtered out; finished in 0.05s

$ node --test crates/client-web/*_test.mjs
# toLinear max absolute error 0.000122902
# film max absolute error 0.000195323
# botanical film max absolute error 0.000228457
# linear22 max absolute error 0.0000141235
# bark max absolute error 0.0000664668
# 0 nodes created by 60 repeated filters
# tests 171
# pass 171
# fail 0
# skipped 0

$ just wasm-build
wasm-build OK (dist/client_web_bg.wasm = 774518 bytes <= 768 KiB)

$ cargo build -p server-zone
    Finished `dev` profile [optimized + debuginfo] target(s) in 0.62s

$ node --test --test-reporter=spec crates/client-web/test/live_contracts.mjs
ℹ pass 7
ℹ fail 0
ℹ skipped 0

$ LIVE_ZONE=1 node --experimental-default-type=module --test --test-reporter=spec crates/client-web/test/wasm_smoke.mjs
25286 draws, 64044 state and uniform calls
Draw state 2309878701fdee0a031a173390df274b6a61bec91557f5cb323621a5c28b8abf
0 WASM HUD lookups, 0 marker transform reads
108 draw traces, 8 shader program pairs, 774518 WASM bytes
Room sky, light matrix, flyover, speech mode, aperture and release OK
1103 botanical updates for 9492 instanced draws
1848208 bytes uploaded vs 2861840 for the same full prefixes
ℹ pass 2
ℹ fail 0
ℹ skipped 0

$ shasum -a 256 dist/client_web_bg.wasm dist/assets/shaders.bin
fe3107b814f2ebad470a99cca4f7c3b86549f776e463d9a998dc677defd70cdb  dist/client_web_bg.wasm
ed4eb4227d4a487c35e5f7cbcb838acc8261e8f2cce1e34fe21a9ce58b098ce6  dist/assets/shaders.bin
~~~
