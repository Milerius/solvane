# Solvane Wave 28 client verification

21 December 2026 UTC | Client v31 | Rust 1.100.0 | Binaryen 134 | glslang 16.7.0

## Published client

- **U** opens Successes. Claim All snapshots every eligible row, serializes the individual server transactions and reconciles ambiguous responses. Equipping or clearing a title updates both the portrait and the character sheet. Family objectives stay unconfirmed until the server supplies evidence. The live achievement response grants no item drops. Reward art appears where the server supplies item IDs.
- **M** opens the Atlas. The six map and compass filters share state. World and island coordinates drive the quest beacon, compass, personal pin, distance, territory portraits and unlocked travel.
- **Dialogue** frames the speaker over 450 ms and returns over 300 ms. The four articulated cast rigs use a 12 degree jaw hinge and the 30 Hz envelope. Missing recordings can use chimes. Mute preserves mouth movement without emitting audio. Space and replay cannot accept a quest or spend a reward.
- **K** opens the six Order profiles, spell library and inspector. The 7 by 7 aim grid, mastery preview and Canvas stage share the selected spell. Presets need confirmation. Cross-Order and level previews stay local. The combat bar and book share the painted sheet and enamel fallback.
- **Arrival and weather** use a skippable four-second sweep with System replay, a 15-second world clock poll, F3 previews, regional particles, lamp and window lighting, tighter shadows and distinct Shift gaits. Reduced motion keeps the camera still during speech.

All interface code, audio scheduling, arrival scripting and controls live in ES modules, CSS and markup. The renderer exposes pose, sky and camera inputs. The previous four-spell preview exports remain available for native checks only. The client reads the full catalog from the public spells endpoint. The build shares the shader packer between the renderer and xtask and retains only smaller results from a second Binaryen pass over restructured loops.

## Budget

| Raw WASM | Bytes |
| --- | ---: |
| Incoming v30 | 778,635 |
| Published v31 | 781,263 |
| Net addition | 2,628 |
| Remaining under the 4,500 byte addition budget | 1,872 |
| Remaining under 785,000 | 3,737 |
| Remaining under 786,432 | 5,169 |

The release sizes come from `just wasm-build`. The incoming SHA-256 was `bd01c1b5369d401bcc34c7b847bf42a803c2a53ee2d7cde249cceee1713b8fa8`. The final digest is in the asset check below.

For attribution, four temporary client source copies used the same web-profile Rust compiler arguments, dependencies, path mappings, final shader checksum, wasm-bindgen and three Binaryen passes. Direct compiler builds differ in absolute size from the workspace command. Within that set, disabling the aperture export, jaw state, per-actor render modes and uploads saved **517 B**. Enabling the dialogue slice with the two legacy web exports retired reduced the original client by **103 B**. These comparison files were never published.

```text
full 780661 b292f2e5a8272064d38145a5a03dffd48fe6b50e85a03e63eecde0665dee5709
without_jaw 780144 b0046310e511c56cb0f12efec2f80ee09637b5cd5b490eac864ca7b747594b23
dialogue 777126 52b5751d00980b277837e5244f9b85a0ca59a6e8996e65ebb7ed6cc298004c31
original 777229 9350983ac0def7b4d324d6ce788b9c90131e69d64344bfddd950b94e5a0e5e5f
```

## Verification output

All commands exited 0 from the workspace root. The shader validator was provided through `GLSLANG_VALIDATOR` for the Rust test and `GLSLANG` for the WASM smoke tests. The native test compiled and linked all eight GLSL ES 3.00 program pairs, including both foliage variants. The smoke harness links each program encountered on the recorded path.

```text
$ just pr-ready
pr-ready PASS (2997 ms)
- ratchets OK (AGENTS.md=3034B, bare_allow=0, prod_unwrap=0, test_sleep=0, long_just=0)
- client_web_max_ecs_struct_fields=14/14, client_web_zone_leak_matches_max=0/0, ecs_schedule_and_bus_required=1/1, forbidden_dashes_max=0/0, max_frontend_file_lines=450/450, max_rust_file_lines=498/500, sim_core_max_ecs_struct_fields=11/14, sim_core_max_file_lines=498/500, sim_core_zone_leak_matches_max=0/0
- workspace-laws OK (sim-math zero-dep, sim-core deterministic, client/server split)
- i18n OK (5 locales, 420 keys each)
- cargo fmt OK

$ cargo clippy -p client-web --all-targets -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 4.37s

$ just wasm-check
cargo clippy -p client-web --target wasm32-unknown-unknown -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 5.09s

$ cargo test -p client-web
test render3d::shaders::tests::offline_shader_pairs_compile_and_link ... ok
test result: ok. 159 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.97s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo test --manifest-path tooling/xtask/Cargo.toml
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s

$ node --test crates/client-web/*_test.mjs
# tests 163
# pass 163
# fail 0
# cancelled 0
# skipped 0
# todo 0

$ just wasm-build
wasm-build OK (dist/client_web_bg.wasm = 781263 bytes <= 768 KiB)

$ node --test --test-reporter=spec crates/client-web/test/live_contracts.mjs
✔ real zone, catalog, 12 sockets, stat contract, equipment preview and quest fields (681.203584ms)
✔ real signed launcher exchange, six badges, guest upgrade, private wallet and password epoch (321.166542ms)
✔ Codex destinations resolve against real steps, stands and side-quest evidence (596.05725ms)
✔ live sky reports all four regions and acknowledges every F3 preset in development (224.313583ms)
✔ live guest claims two paid achievements, equips a title and clears it after a roster re-read (616.771667ms)
✔ all atlas layers resolve against the published habitats, workshops, actors and quest spaces (259.761625ms)
✔ live spell grammar and ten-slot deck receipts agree with the Order register and saved roster (443.20125ms)
ℹ pass 7
ℹ fail 0
ℹ skipped 0

$ LIVE_ZONE=1 node --experimental-default-type=module --test --test-reporter=spec crates/client-web/test/wasm_smoke.mjs
108 draw traces, 6 shader program pairs, 781263 WASM bytes
✔ published WASM mounts every signature on all rigs in the Studio, world and paperdoll (541.884042ms)
Room sky, light matrix, flyover, speech mode, aperture and release OK
✔ a server-confirmed guest keeps the mesh en route to the Elder and mounts each signature in combat (27314.452416ms)
ℹ pass 2
ℹ fail 0
ℹ skipped 0
```

## Independent checks

A disposable local server and database exercised real guest, title, deck, quest, climate and asset responses. Additional Node checks mounted the published templates with a synthetic DOM and drew 288 Canvas frames with a native 2D context. File comparisons used the release output, local runtime inputs, the packed Rust shader payload, SHA-256 and the platform audio inspector.

```text
Raw WASM 781263 delta 2628 reserve 5169 bytes
SHA256 b2fc8b51fc82a246b70078694e8a5fa96445ba3ff47b6b8bd8043eb2a4268d99
Shader payload matches compiled sources 25676 bytes
72 unique spell icons in (1536, 768)
75 dialogue aliases for 53 files
53 verified AAC clips at [32000] Hz with 30 Hz visemes, largest timing delta 0.656 ms
index.html and 103 published JS/CSS/HTML/SVG files match source, no stale v29/30 references
Served 164 matching files, voice range 206
.js text/javascript
.wasm application/wasm
.html text/html
.css text/css
.svg image/svg+xml
.bin application/octet-stream
.json application/json
.png image/png
.m4a audio/m4a
DOM 811 nodes with IDs, 73 ARIA references, 21 stylesheets, duplicate IDs [] broken refs []
Compact width selects each of the three pages and restores their shared desktop layout
Inspected all six Orders and all 72 mini-grids, paint painted
Equipped Skyfarer Skyfarer
Map pins 17 radar 1
Quest dialog Elder Bellkeeper Elder · 2 / 2 Turn In Quest
✔ DOM mounts every template and exercises each pillar against the local server (1996.628458ms)
288 native paints OK
```

No browser or GPU playtest was run. Actual GPU appearance and listening review remain for the requested 1440 by 900 playtest.
