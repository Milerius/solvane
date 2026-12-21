# ADR-0013: Simultaneous Networked Player Bots, Living Town NPCs, Lush Nature & Live Network Telemetry

- **Status:** Accepted
- **Date:** 2026-12-18
- **Extends:** `ADR-0004` (Continuous 3-region continent), `ADR-0008` (Sun-Ink Couture), and `ADR-0012` (Living NPCs & scale proofs).

## Context

Solvane runs a deterministic multi-region server (`1.505 ms` p99 at 200 walkers + 50 battles) and a `120 FPS` WebGL2 client, but in single-tab testing the plazas only show 1 player, NPCs stand frozen, and Wave 1 terrain flora looks blocky compared to our smooth Sun-Ink Couture heroes and monsters.

## Decision

1. **Authoritative Simultaneous Player Bot Swarm (`sim-core`, `server-zone`, `proto` `world.v8`):**
   - Run `0..=60` (default `16`) real simulated players inside `FreeWorld` across all 3 regions (Valdoria, Solmere, Aethelwood), spanning all 6 Sun-Ink Couture classes, diverse 224-swatch dyes, diverse Couture equipment, real pathfinding across bridges and plazas, walk/run gait switching, and periodic emotes (`Wave`, `Greeting`).
   - Expose `GET /api/bots` and `POST /api/bots { count }` on `server-zone` so the live HUD can scale active server bots between `0`, `16`, `30`, and `60` in real time.
   - Include `server_tick_us: u16` and `total_online: u16` in `WorldServerEnvelope::Snapshot` while keeping `crates/proto/src/delta.rs` unchanged.
2. **Deterministic Living Town NPC Patrols (`sim-core`):**
   - Add pure `npc_pose(id, tick)` loops for `Npc_Bellkeeper` (Valdoria), `Npc_Ferrymaster` (Solmere), and `Npc_GroveArchivist` (Aethelwood) with smooth walking segments, scenic pauses, and periodic ambient lore speech bubbles.
3. **Lush, Realistic Sunlit Nature Overhaul (`nature_foliage_pack.glb` + WebGL2 World/Water Polish):**
   - Author 8 smooth UV-textured, normal-mapped Sun-Ink Couture nature meshes (`Nat_SunOak`, `Nat_Cypress`, `Nat_AmberMaple`, `Nat_FloweringShrub`, `Nat_WildGrassTuft`, `Nat_MossBoulder`, `Nat_WaterLilyCluster`, `Nat_ReedCluster`) with `0` Khronos errors and `0` coplanar overlaps, placed across all 3 regions with gentle GPU wind sway.
   - Upgrade `light.frag` world lighting with drifting dappled sunlit canopy shadows, dual-layer water caustics, shoreline foam, and Fresnel turquoise-emerald depth, plus ambient butterflies and drifting amber leaves in `fx.rs`.
4. **Crowd GPU Performance & Live Network Telemetry (`camera.rs`, `hero.rs`, `index.html`):**
   - Add view-frustum culling (`Camera::in_frustum`) and shadow distance culling for distant actors so `16` to `60` live server bots maintain `60-120 FPS`.
   - Display real-time `FPS`, `RTT ms`, `Downlink KB/s`, `Visible / Online Peers`, and `Server Tick ms` alongside live bot-count controls in the HUD.
