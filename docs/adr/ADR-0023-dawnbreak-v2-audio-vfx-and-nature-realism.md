# ADR-0023: Dawnbreak Isle v2 Sensory Upgrade (Original Music, Spatial Audio, Living VFX, and Baked Realistic Nature)

- **Status:** Accepted
- **Date:** 2026-12-19
- **Context Inputs:**
  - REA Side-by-Side Starter Study: `docs/design/STARTER_ISLAND_BENCHMARK_AND_EXPANSION_BLUEPRINT.md`
  - Bevy 0.20 ECS, Typed Event Bus & Mechanical Guardrails: `docs/adr/ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md`

## 1. Decision

Before expanding Dawnbreak Isle's footprint to `160 m x 134 m` (Phase 3), we upgrade Solvane's sensory foundation cleanly on top of our **ADR-0022 Bevy 0.20 Client ECS + Event Bus + `ZoneDescriptor`** architecture so the first 60 seconds feel lush, atmospheric, and alive:

### Phase 1: Original Composed Music, Spatial Ambience & Surface Foley (`0` WASM asset bytes)
1. **Reproducible Audio Foundry (`tools/audio/generate_solvane_audio.py` -> `assets/runtime/audio/`):**
   - Synthesizes warm, musical, seamless-looping original Solvane stems using physical-modeling acoustics (Karplus-Strong plucked Celtic harp & acoustic lute, breath-modulated wooden flute, warm bowed string pads, resonant bronze bell harmonics, filtered pink/brown noise waterfalls, resonant water droplets, woodland birdsong, forged anvil strikes, hearth crackle, and 4 crisp footstep surface sets: stone, grass, wood, shallow water) encoded via `ffmpeg` into compact browser-native Opus/OGG or MP3 streams (`<= 2.5 MiB` total under `assets/runtime/audio/` + `manifest.json`).
   - **Tracks & Stems:**
     - Music (`5` seamless loops + stinger): `music_dawnbreak_dais`, `music_dawnbreak_explore`, `music_valdoria_theme`, `music_combat_tactical`, `stinger_victory`
     - Spatial Ambience (`6` seamless loops): `amb_high_wind`, `amb_waterfall_roar`, `amb_brook_babble`, `amb_forest_birds`, `amb_forge_embers`, `amb_harbor_hearth`
     - Foley & UI (`16+` crisp one-shots): `step_stone_1..4`, `step_grass_1..4`, `step_wood_1..4`, `step_water_1..4`, `ui_parchment`, `ui_bell_confirm`, `ui_wood_deny`, `spell_cast`, `spell_impact`, `quest_complete`
2. **Modular Frontend Spatial Audio Engine (`crates/client-web/static/js/audio/`, every file `<= 450` lines):**
   - `manifest.js`: Loads `/assets/audio/manifest.json` cleanly with graceful fallback if muted or before user gesture.
   - `deck.js`: Dual-deck crossfading music player (`ZoneChanged` smooth `1.8 s` crossfade, `BattleStarted` crisp `0.4 s` tactical transition, `BattleEnded` victory stinger -> exploration fade, zero duplicate playback, clean mute/volume bus!).
   - `spatial.js`: Lightweight stereo distance-attenuated ambience mixer (`1.0` inside `3 m`, smooth inverse rolloff out to `28 m`, stereo pan clamped `[-0.75, +0.75]`, birds suppressed during combat, waterfall & brook anchored to Dawnbreak/Valdoria coordinates from `ZoneDescriptor`).
   - `foley.js`: Non-repeating surface footstep player (`stone`, `grass`, `wood`, `water`), UI parchment/bell/wood cues, and spell/quest stingers driven strictly via the frontend Event Bus (`bus.on(...)`).

### Phase 2: Baked Realistic Nature Atlases, WebGL2 Shaders & Pooled 128-Instance Living VFX
1. **Blender 5.3.1 Baked Nature & Strata Atlas Pack (`tools/blender/build_nature_textures.py` -> `assets/runtime/textures/`):**
   - `terrain_albedo.png` (`1024x1024` seamless 4-quadrant baked atlas: warm travertine limestone with mortar/chipped joints, lush painterly emerald-sage meadow grass with wildflower clover hints, stratified coastal cliff rock, and weathered cedar pier planks).
   - `terrain_normal_ao.png` (`1024x1024` packed tangent Normal XY + crisp micro-AO in B channel for realistic surface relief under sunlight!).
   - `cloud_mist.png` (`512x512` soft drifting cloud bank + waterfall mist ribbon sprite sheet).
   - `nature_v2_showcase.png`: Studio verification sheet inspecting all baked maps and a sunlit Dawnbreak meadow-cliff-brook slice!
2. **WebGL2 Realism & Pooled Living VFX (`crates/client-web/src/render3d/**`):**
   - World-projected / slope-aware terrain shader sampling `terrain_albedo` + `terrain_normal_ao` (horizontal limestone strata on steep slopes, rich grassy grain on flat meadow planes, micro-AO in crevices, zero UV seams!).
   - Vertex-weighted gentle **canopy wind sway** + scrolling **dappled cloud shadows** + animated **shoreline foam & wind-bent waterfall mist ribbons**.
   - **Two drifting parallax cloud layers** (`18 m` and `36 m` below Dawnbreak Isle) giving unmistakable floating-sky-island depth!
   - **Pooled `128`-Instance Living VFX System** (driven by `ClientEvent::VfxSpawn` & zone ambience preset): sun-pollen motes (`40`), tumbling coral blossom petals (`24`), waterfall spray (`24`), warm lantern halos & forge embers (`24`), banking sky-birds/butterflies (`8`), and brief damp footprints/splashes (`8`). Automatically capped at `32` in combat and `0` over the tactical grid (and `0` moving foreground cards in `[T]` Tactical Mode)!

## 2. Guardrails & Budgets
- Every Rust file strictly `<= 500` lines; every JS/CSS file strictly `<= 450` lines; every `Component`/`Resource` strictly `<= 14` fields; `0` zone leaks; `0` forbidden dashes.
- Raw WASM stays well below the user-approved `768 KiB` ceiling (all audio and texture assets live in `assets/runtime/{audio,textures}/` synced to `dist/assets/` by `tooling/xtask`, costing `0` WASM bytes!).
- Every runtime GLB remains `0` coplanar overlaps; live `1440x900` GPU QA confirms `0` console errors and `0` failed requests.
