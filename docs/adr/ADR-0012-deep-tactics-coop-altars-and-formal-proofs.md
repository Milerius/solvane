# ADR-0012: Deep Wakfu Tactics, Co-Op Battles, Tally Altar Crafting, Living NPCs & Formal Handoff Proofs

- **Status:** Accepted
- **Date:** 2026-12-18
- **Extends:** `ADR-0009` (In-world tactical combat), `ADR-0011` (Combat forecasts & choreography), and `ROADMAP.md` Milestones M2, M3, and M4.

## Context

With smooth 6-class Sun-Ink Couture characters and animated in-world tactical combat live at `120 FPS` (`341 KiB` raw WASM), our next milestone advances four parallel fronts from `ROADMAP.md`:
1. Deep Wakfu/Dofus tactical depth (Pre-Combat Placement, Lock/Dodge, 4-Element Resistances, Status Effects, and 2-Player Co-Op Battle Joining).
2. Living world presence (3 Regional Lore NPCs, Wakfu-style Tally Altars, floating Co-Op Battle Swords, and the Bell-Archon Boss).
3. Zero-dupe Tally Altar Crafting & Social Chat persistence (`auth` + HTTP API + 5-locale i18n).
4. Exhaustive formal verification (`stateright` zone handoff & crafting zero-dupe models, Lean 4.37 combat theorems, and 50-battle + 200-walker server benchmarks).

## Decision

1. **Deep Tactical Layer (`sim-math`, `sim-core`, `proto` `world.v7`, `server-zone`):**
   - **Pre-Combat Placement Phase:** Battles open in `BattlePhase::Placement` with 4 starting ally cells so challengers choose position before pressing `CombatReady` (`Space`). A second nearby player may send `WorldClientIntent::JoinBattle(mob_id)` during Placement to fight co-op on the same `9x9` arena.
   - **Lock & Dodge (Tacle / Fuite):** Pure `sim_math::lock_dodge_loss(dodge, lock) -> (ap_loss, mp_loss)` verified by Kani; walking away from an adjacent living enemy deducts escape AP/MP while `Teleport` cleanly bypasses Lock.
   - **4 Elements & Status Effects:** Every spell and monster carries `Element` (`Solar`, `Tide`, `Gale`, `Root`), elemental resistance (`-15%..+25%`), and turn-ticked status effects (`Burning`, `Poisoned`, `Rooted`).
2. **Sun-Ink Couture World NPCs, Altars & Boss (`assets/runtime/world_npcs_and_altars.glb`):**
   - 6 rigid `Layout::Textured` meshes (`Npc_Bellkeeper`, `Npc_Ferrymaster`, `Npc_GroveArchivist`, `Prop_TallyAltar`, `Prop_BattleSword`, `Mob_BellArchon`) sharing 3 `1024x1024` PNG atlases (`0` Khronos errors, `0` coplanar overlaps).
3. **Zero-Dupe Tally Altar Crafting & World Chat (`crates/auth`, `auth_http.rs`):**
   - Idempotent `POST /api/craft` spending persisted Vault Seals + Satchel resources + Sunmarks to unlock permanent character stat charms (`+MaxHP`, `+Damage %`, `+Dodge`, `+Lock`) with atomic disk writes and replay protection.
   - Lightweight room chat endpoint (`GET/POST /api/chat`) and regional NPC dialogue catalog (`/api/lore`).
4. **Formal Verification & Server Scale Proofs (`testing/protocol-models`, `testing/lean-spec`, `benches`):**
   - Exhaustive `stateright` `zone_handoff` model proving battle lease exclusivity and no double-reward credits across disconnects.
   - Lean 4.37 `CombatMath.lean` proofs of facing bounds, damage scaling monotonicity, and currency/seal conservation.
   - Server stress benchmark measuring 50 simultaneous active battles + 200 concurrent walkers p99 tick latency.
