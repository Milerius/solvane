# ADR-0003: Valdoria 3D Free-World POC (Lean WebGL2, Shared Walk Grid, Procedural Web Audio)

- **Status:** Accepted
- **Date:** 2026-12-17
- **Deciders:** User (Product & Art Direction), Antigravity (Orchestrator / Architect), Codex (`gpt-6.3-astra`)

## Context

Milestone M0 proved our headless Bevy 0.20 ECS server, deterministic `sim-core`, `postcard` binary WebSocket wire, formal verification suite (`stateright`, `Kani`, `Lean 4`), and a `95.9 KiB` gzipped WASM client.

Following our art pipeline showdown and realistic-nature Blender 5.3.1 study (`T-008`), we locked:
1. **3D Stylized-Realistic Diorama Pipeline:** Blender 5.3.1 authored environments and articulated chibi heroes rendered in real-time WebGL2 (Waven / Aetherfall structure with Wakfu mystic-medieval fantasy and tactile lush nature).
2. **Unified Coexisting Regions:** `Valdoria` (Sun-Sanctuary of Living Runes, active starter sanctuary), `Solmere` (Drowned Abbeys & Emerald Terraces), and `Aethelwood` (Canopy Citadels & Amber Glades).
3. **Free-World Navigation First:** Before expanding tactical combat, we need a playable 3D Free-World POC where a player navigates `Valdoria` with click-to-move and camera-relative WASD, smooth follow camera, scroll zoom, quarter-turn and drag orbit rotation, living animated nature, and spatialized procedural nature/foley audio.

## Decision

### 1. Keep Lean Bevy ECS + Custom Rust WebGL2 Renderer (No `bevy_render` in WASM)
- `crates/client-web` continues to use `bevy_ecs = "=0.20.1"` + `bevy_math = "=0.20.1"` with a direct `web-sys` WebGL2 renderer and pure-Rust binary `.glb` loader.
- This keeps our compressed WASM bundle well below `wasm_gzip_kib_max = 400 KiB` in `ratchets.toml` while achieving sub-second startup and locked 60 fps.

### 2. Blender-Aligned Deterministic Walk & Height Grid (`crates/sim-core`)
- A dedicated Blender runtime exporter (`assets/blender/export_valdoria_runtime.py`) produces:
  - `assets/runtime/valdoria_runtime.glb`: game-ready stylized-realistic PBR asset (`< 45k` triangles, `< 2.5 MiB` raw, `0` glTF Validator errors) with named hierarchical scene & character nodes (`Env_*`, `Anim_Canopy`, `Anim_Waterfall`, `Anim_Pond`, `Anim_Koi_*`, `Anim_Runes`, `Anim_Lanterns`, `Hero_Aegiswarden`, `Hero_Riftweaver`).
  - `assets/runtime/valdoria_meta.json`: exact world bounds, walkability grid (`SurfaceKind`: `Grass`, `Stone`, `Bridge`, `Water`, `Blocked`), elevation heightmap (fixed-point millimeters), and points of interest (Waterfall audio emitter, Rune Archway waystone, Shrine door).
- `crates/sim-core` embeds the exact Valdoria walk/height grid deterministically (zero IO, zero wall-clock reads) and owns BFS click-to-move pathfinding, bounded WASD stepping, collision clamping, and surface queries.

### 3. Authoritative Free-World Room Actor (`/ws/world`) & Wire Contract
- Preserve M0's `/ws` combat arena route and tests with zero regressions.
- Add `WorldClientEnvelope` / `WorldServerEnvelope` in `crates/proto` (versioned `postcard`, rejecting trailing bytes) and a dedicated IT Hare single-writer `FreeWorldActor` in `crates/server-zone` mounted at `/ws/world` (bounded `mpsc(128)`, `10 Hz` authoritative tick, monotonic `last_seq` per session, multi-player peer broadcast).
- `crates/kernel` introduces `RegionId`, `ClassId`, `PoseId`, `DyePalette`, and the exact **12-byte `CharacterAppearance`** struct.

### 4. Procedural Web Audio Nature & Foley Engine
- Zero large `.mp3`/`.wav` assets. `crates/client-web` synthesizes spatialized waterfall rushing noise, woodland breeze, occasional forest bird chirps, ley-rune harmonic hum near the archway, and surface-aware footsteps (`Stone`/`Bridge` vs. `Grass`) in real time via `web-sys::AudioContext`, unlocked on the first user gesture with a mute/volume toggle.

## Consequences

- **Positive:** Players can immediately walk around a real Blender-authored 3D mystic-medieval Valdoria sanctuary in Chrome at 60 fps with authoritative server sync, multi-tab visibility, living nature, and spatialized audio, while preserving every M0 guardrail and formal proof.
- **Trade-off:** Runtime `.glb` uses lower-poly game geometry and real-time WebGL2 shaders rather than offline Cycles path-traced caustics; visual richness relies on careful vertex colors, specular water, rim lighting, volumetric sunbeam quads, and particle fireflies.
- **Follow-up (M1 -> M2):** Expand to full Fitting Window customization, Google OAuth persistence, and connected `Solmere` / `Aethelwood` sanctuaries.
