# ADR-0024: Dawnbreak Isle v2 Grand Sky Sanctuary (160 m x 134 m) and Next-Gen Realism Engine

- **Status:** Accepted
- **Date:** 2026-12-19
- **Context Inputs:**
  - REA Side-by-Side Starter Study: `docs/design/STARTER_ISLAND_BENCHMARK_AND_EXPANSION_BLUEPRINT.md`
  - True Bevy 0.20 ECS & Mechanical Guardrails: `docs/adr/ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md`
  - Sensory Audio & Baked Terrain Atlases: `docs/adr/ADR-0023-dawnbreak-v2-audio-vfx-and-nature-realism.md`

## 1. Decision

Deliver **Dawnbreak Isle v2** in two clean, race-free engineering stages built on our ADR-0022 ECS + Event Bus architecture:

### Stage 1 (Parallel: Fleet 20A + Fleet 20C)
1. **Next-Gen Realism Engine (`crates/client-web/**`, Fleet 20C):**
   - **Realistic Translucent Water & Waterfall Shader:** Multi-octave animated normal ripples, Fresnel sky reflection, sunlit specular glints, depth-tinted translucency revealing riverbeds, scrolling bank foam, and energetic waterfall cascades.
   - **Soft PCF Shadows, Golden-Hour Lighting & Atmospheric Depth:** 9-tap smooth Poisson/PCF shadow filtering with slope-scaled bias, warm golden-hour key light + cool sky hemisphere bounce + rim lighting, gentle aerial haze, and sunlit volumetric sunbeam shafts.
   - **Expressive, Weighty Walking & Running Animation:** Natural sinusoidal hip bob & pelvis counter-tilt, grounded foot-roll stride (zero ice-skating), opposing arm/shoulder swing, forward sprint lean, idle breathing & subtle head motion, and stride-phase synchronized surface footsteps.
   - **Interactive Nature Effects:** Live `u_hero_pos` foliage/grass displacement so meadow grass, wildflowers, and reeds bend naturally as the hero walks past, plus Event-Bus triggered stone dust puffs, wet-bank ripple rings, and fluttering blossom bursts under trees.
2. **Grand `160 m x 134 m` 7-District Dawnbreak v2 Sculpt + Realistic Organic Botanical Kit (`tools/blender/` -> `assets/runtime/`, Fleet 20A):**
   - Replaces blocky geometric cone/blob trees with sculpted organic branching trunks, root flares, and layered multi-cluster leaf canopies (coral blossoms, cypress, ancient Dawn-Oaks, swaying wheat fields, cattails, ferns, wildflowers, mossy boulders).
   - Sculpts all **7 continuous districts** (`160 m x 134 m`, `320 x 268` cells at `0.5 m`, `27,880` connected walkable cells, `0` coplanar overlaps):
     1. **Sun-Bell Citadel & Awakening Dais**
     2. **Windmill Terraces & Sun-Dew Brook/Pond** (stone watermill + wheat terraces + cedar bridges)
     3. **Whispering Blossom Grove** (lush forest trail, fallen mossy logs, wild shrines)
     4. **Limestone Quarry & Artisan Forge Terrace** (tiered cliff ledges, ore veins, forge & crafting benches)
     5. **Resonance Amphitheater & Training Yard** (grand sunken 9x9 tactical arena + training dummies)
     6. **Sunken Cloister & Silent Crypt Courtyard** (overgrown moss colonnade + entrance to playable 3-room Silent Crypt)
     7. **Sky-Harbor Village, Cozy Inn & Dawn-Skiff Docks** (warm lantern-lit inn, market stalls, quest board, moored Dawn-Skiff)

### Stage 2 (Fleet 20B + 20D)
- Wire the exact `27,880`-cell `dawnbreak_v2_meta.json` geometry, `u64` 32-harvest-site bitset, `9` monster species, `10` NPCs, `7` workshops, `12` Dawnbreak quests (keeping the guided First Chime route at 8-10 minutes while rewarding exploration), the playable 3-room **Silent Crypt**, and Dawnbreak v2's 7-district Local Map cleanly across `sim-core`, `server-zone`, and `client-web`.
- **Autonomous Living Wildlife (100% independent of player movement):** Fix butterflies/wildlife so they live on world-anchored meadow, brook, and sky routes driven purely by continuous world time (butterflies & dragonflies fluttering flower-to-flower even while the hero stands completely still, soaring sky-birds circling cliffs/waterfalls, translucent-brook fish swimming beneath the water, and peaceful meadow critters).
- **Living, Breathing, Moving NPCs & Expressive Monsters:** Give all NPCs continuous idle breathing, smooth look-at toward nearby players, and living district work/stroll routines (Miller at the Windmill, Smith hammering the Forge, Innkeeper at Sky-Harbor, Elder Bellkeeper swaying his lantern-bell staff), and give every monster species distinct breathing, prowling, hovering, and idle-awareness animations plus upgraded organic Blender silhouettes.

## 2. Guardrails
- Every Rust file `<= 500` lines, every frontend file `<= 450` lines, every ECS struct `<= 14` fields, `0` zone leaks, `0` forbidden dashes, `0` coplanar overlaps across all runtime GLBs, raw WASM `<= 768 KiB`.
