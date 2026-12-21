# Solvane 27B-UI verification

2026-12-21 UTC | Gilded Atelier | Client v30

## What changed

- C, I and J open stackable non-modal windows over the world. The tracker shares quest pins with the Codex. The per-character layout preserves position, pin, shade and stacking order. Combat suspends the workspace. Continue, Escape and Enter dismiss a terminal result even offline.
- The Characteristics dashboard clamps each request to the available allocation. Presets preview the effect locally. The Codex uses the zone's quest and destination data. Locate has a calculated 13.70 to 1 contrast ratio with `#fff7e2` on `#142b39`.
- Equipment uses 12 sockets, 44 gear icons, seven rarity filters, eight set checklists and versioned comparisons. Pods counts held units, including equipped items. The API supplies no capacity. In the Studio, sample items are previews. Equip and Unequip in the bag commit inventory changes.
- Provider discovery, sign-in, linking, password changes and wallet display use the zone API. Privy loads on demand. A session supplies the linked badges and verified address.
- All six hero rigs use the extension pack for Thistledown Cap, Amber Bough, Wake Silk, Eddy Crook, Canopy Maul and Bark Sun. Both headpieces suppress hair. The client's saved item IDs select the local meshes. Remote snapshots carry four shared model bytes, so remote heroes retain the appearance those bytes identify.
- Remote peers, residents and guides are Bevy entities. The schedule updates motion and gaze and extracts draw data. The build publishes a checked shader bundle with the WASM and requires the two extension assets. No ratchet changed.

## Gate output

All commands exited 0 at the workspace root. The following excerpts retain the test counts and ratchet values from the run.

```text
$ just pr-ready
pr-ready PASS (3508 ms)
- ratchets OK (AGENTS.md=3026B, bare_allow=0, prod_unwrap=0, test_sleep=0, long_just=0)
- client_web_max_ecs_struct_fields=14/14, client_web_zone_leak_matches_max=0/0, ecs_schedule_and_bus_required=1/1, forbidden_dashes_max=0/0, max_frontend_file_lines=450/450, max_rust_file_lines=497/500, sim_core_max_ecs_struct_fields=11/14, sim_core_max_file_lines=497/500, sim_core_zone_leak_matches_max=0/0
- workspace-laws OK (sim-math zero-dep, sim-core deterministic, client/server split)
- i18n OK (5 locales, 420 keys each)
- cargo fmt OK

$ cargo clippy -p client-web --all-targets -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 1.94s

$ cargo test -p client-web
test result: ok. 153 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ node --test crates/client-web/*.mjs
# tests 124
# suites 0
# pass 124
# fail 0
# cancelled 0
# skipped 0
# todo 0
# duration_ms 8729.110125

$ cargo test --manifest-path tooling/xtask/Cargo.toml
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

$ just wasm-build
wasm-build OK (dist/client_web_bg.wasm = 778635 bytes <= 768 KiB)
```

The final `just pr-ready` run after cleanup reported `pr-ready PASS (1950 ms)` with the same ratchet values. The published file hashes and reference counts also matched on recheck.

## Integration runs

The zone ran on loopback with temporary databases and test signing keys. The HTTP tests exercised actual handler contracts, guest conversion, session rotation and inventory writes. They supplied locally signed test proofs. No external OAuth account or real wallet was used.

The smoke test ran the published WASM with a WebGL call recorder. It matched mesh draws and checked transforms for six pieces on six rigs in the Studio, world and paperdoll. A real guest joined the zone, walked to the Elder and entered a Hollow Echo battle. The test switched the six render selections locally during combat. GLSLang 16.7.0 compiled and linked the published shader programs. The command below uses a glslang executable on PATH in place of the temporary local linker.

```text
$ cargo build -p server-zone --locked
    Finished `dev` profile [optimized + debuginfo] target(s) in 44.97s

$ node --test --test-reporter=spec crates/client-web/test/live_contracts.mjs
✔ real zone, catalog, 12 sockets, stat contract, equipment preview and quest fields (756.657083ms)
✔ real signed launcher exchange, six badges, guest upgrade, private wallet and password epoch (250.866125ms)
✔ Codex destinations resolve against real steps, stands and side-quest evidence (1308.79125ms)
ℹ tests 3
ℹ pass 3
ℹ fail 0

$ GLSLANG="$(command -v glslang)" LIVE_ZONE=1 node --experimental-default-type=module --test --test-reporter=spec crates/client-web/test/wasm_smoke.mjs
108 draw traces, 6 shader program pairs, 778635 WASM bytes
✔ published WASM mounts every signature on all rigs in the Studio, world and paperdoll (493.819417ms)
✔ a server-confirmed guest keeps the mesh en route to the Elder and mounts each signature in combat (27070.789375ms)
ℹ tests 2
ℹ pass 2
ℹ fail 0
```

## Publication

Compared the source and published extension assets, index, static scripts and styles. All matched. A separate GET sweep through server-zone checked the bytes and MIME types of the published frontend and the required renderer files.

```text
HTTP 200 and byte-for-byte match for 86 published files. HTML, JS, CSS, WebP and WASM MIME types verified.
97 frontend files, maximum (450, 'crates/client-web/hud_test.mjs')
v30 references resolved: 240
assets/equipment_act1_ext_pack.glb 1422640 ad74241def12eb1785804fa3c8913c27049f3f6f11810c1677173b460e71938b
assets/equipment_act1_ext_meta.json 8737 e1b236cdcb4a315636486c6104bb8056416e718e9bdc8363e235ee9c17c9aa17
assets/shaders.bin 22509 e3dd1d8944a5d28f724b4a9b9950decd91f4e73729748353ca040e460ef80211
client_web_bg.wasm 778635 bd01c1b5369d401bcc34c7b847bf42a803c2a53ee2d7cde249cceee1713b8fa8
WASM headroom 7797
```

The artifact rows give the path relative to `dist`, size in bytes and SHA-256. The raw ceiling is 786,432 bytes. The UI and sign-in logic remain in JavaScript and CSS.

## Deployment and visual checks

- Privy deployments need the production origin and the `/js/auth/return.html` callback allowed in the app. Facebook and Steam require corresponding custom OAuth providers where native options are unavailable. The UI explains disabled choices. The zone determines which providers appear on a verified session.
- The browser and GPU playtest belongs to Antigravity. At 1440 x 900 and 1280 x 800, inspect the chat tabs, concurrent panels, tracker and comparison placement. Rotate a helmet and cloak in the bag, enter combat with a pinned window, then dismiss the result offline. The checks above cover logic, draw submission and shader linking. They do not measure pixel output.
