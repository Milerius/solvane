# ADR-0004: Continuous 3-Region Continent, In-World Transport, Waystone Zaaps, and Instanced Interiors

- **Status:** Accepted
- **Date:** 2026-12-17
- **Deciders:** User (World Navigation & Transport Direction), Antigravity (Orchestrator / Architect), Codex (`gpt-6.3-astra`)

## Context

The live Valdoria 3D Free-World POC (`ADR-0003`) proved 120 FPS WebGL2 rendering, `141 KiB` gzipped WASM (`310.48 KiB` raw), deterministic `sim-core` walk/bridge physics, authoritative `/ws/world` sync, and spatialized Web Audio.

The user wants the exterior world to feel **continuous and freely walkable like Wakfu & Waven**:
- Walk or run seamlessly across **Valdoria**, **Solmere**, and **Aethelwood** without loading cuts.
- Ride living **in-world transport** (a moving wooden **Suntide Skiff** shuttling between Solmere's quay and Aethelwood's cove pier).
- Reserve discrete teleport/room transitions strictly for **Waystone Arches (Zaap fast-travel)** between attuned regions and **building doorways** (e.g., entering the **Valdoria Guild Shrine** interior).

## Decision

### 1. Seamless Continuous Exterior Coordinates + Instanced Interiors (`SpaceId`)
- `crates/kernel` adds `SpaceId` (`Exterior` | `ShrineInterior`), `PoiKind`, and `SkiffPhase` (`DockedSolmere`, `SailingToAethelwood`, `DockedAethelwood`, `SailingToSolmere`).
- The exterior continent shares one continuous glTF Y-up coordinate space spanning `Valdoria` (center `(0, 0)`), `Solmere` (center `(+24, +2)`, joined by an eastern stone cliff causeway), and `Aethelwood` (center `(-4, -22)`, joined by a northern woven root-and-timber canopy bridge).
- `SpaceId::ShrineInterior` is a separate instanced room coordinate space entered and exited cleanly through Valdoria's Guild Shrine doorway, preserving the player's exterior return anchor.

### 2. Chunked GLB Asset Streaming (Zero Startup Regression)
- Split environment geometry into independently streamable glTF 2.0 `.glb` chunks exported by `assets/blender/export_continent_runtime.py`:
  1. `valdoria_runtime.glb` (existing starter chunk + articulated heroes, loaded first for sub-second entry).
  2. `transit_and_interior.glb` (connecting bridges, rideable `Anim_Skiff`, and `Interior_Shrine` room).
  3. `solmere_chunk.glb` (Drowned Abbeys, bell-tower, lavender & cypress cliffs, sea-arch bridge, emerald tidewater, submerged columns, Solmere Waystone).
  4. `aethelwood_chunk.glb` (amber maple canopy citadel, timber-stone watchtower, spiral stairs, glowing crystal spring, hovering rune monoliths, mushrooms, Aethelwood Waystone).
- Each chunk keeps `0` Khronos glTF Validator errors and compact raw vertex colors + PBR materials so `client-web` reuses its zero-dep binary GLB decoder and stays `<= 400 KiB` raw WASM.

### 3. IT Hare Spatial Interest Buckets & Server-Authoritative Transport
- `crates/sim-core` partitions exterior players into `8 x 8` cell spatial hash buckets (`4 m x 4 m`). `crates/server-zone` filters each recipient's `10 Hz` `WorldSnapshot` to peers in the same `SpaceId` within the `3 x 3` bucket neighborhood (`O(N)` scaling).
- The **Suntide Skiff** runs deterministically inside `sim-core::step_free_world` (docking `4.0 s` at each pier, sailing smoothly across the emerald bay between Solmere and Aethelwood). Boarding/disembarking is validated server-side; riding passengers move deterministically with the skiff deck.
- **Waystone Zaaps:** Valdoria starts attuned; approaching Solmere's or Aethelwood's Waystone Arch attunes it automatically. Fast travel (`WarpWaystone(RegionId)`) is validated server-side against each player's attuned bitmask.

### 4. Continuous Biome Atmosphere & Spatial Audio Crossfade
- `crates/client-web` smoothly blends sky gradient, sun warmth, particle system (golden pollen / coastal sea mist / drifting autumn leaves / hearth embers), and procedural Web Audio (waterfall / ocean waves & gulls / singing forest canopy / crackling hearth fire) based on continuous hero position and `SpaceId`.

## Consequences

- **Positive:** Players experience a genuinely seamless 3-biome open fantasy world with walking, running, rideable boat transport, Zaap fast travel, and cozy interior entry, backed by $O(N)$ spatial interest management and Stateright-verified transitions.
- **Trade-off:** Combined downloaded geometry grows across 4 chunks (~6-8 MiB total streamed progressively), while initial boot still downloads only Valdoria first.
