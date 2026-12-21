# ADR-0017: Midnight Teal & Gilded Ink Bottom Command Console, Slotted Paperdoll/Bag Workspace & Unified Combat HUD

- **Status:** Accepted
- **Date:** 2026-12-19
- **Scope:** Phase 4.5 Live UI/UX Rebuild (informed by [ANKAMA_UI_UX_BENCHMARK_STUDY.md](../design/ANKAMA_UI_UX_BENCHMARK_STUDY.md), Direction A Bottom Console, and Direction B Midnight Teal & Gilded Ink Paperdoll/Inventory)

## Context

Phase 4 ([ADR-0016](ADR-0016-cohesive-real-game-hud-and-mmorpg-windows.md)) introduced MMORPG panels, but its flat pale parchment boxes fought the bright 3D world, its Character Sheet relied on native HTML `<select>` dropdowns, its top HUD occupied too much viewport, and it displayed `120 HP` out of combat while the authoritative server started Level 1 heroes at `140 HP`.

Following our clean-room REA benchmark study across Ankama Launcher 2, Wakfu, Dofus 3 Unity, Waven, and Dofus Retro plus user approval of **Direction A's Unified Bottom Command Console** paired with **Direction B's Midnight Teal & Gilded Ink Paperdoll + Grid Inventory**, we are rebuilding the live in-world and combat UI/UX into a cohesive, next-gen browser MMORPG interface.

## Decision

1. **Authoritative Stat Truth (`140 HP` Base)**
   - Align out-of-combat hero vitality strictly with `sim_core`'s real combat HP (`140` base at Level 1, scaling with level + owned Tally Altar charm bonuses from `GET /api/recipes`). Never invent fake stats or fake item attributes client-side.

2. **Unified Direction A Bottom Command Console in Direction B Midnight Teal & Gilded Ink**
   - Anchor ONE cohesive dark-teal frosted glass (`#0b1820` to `#122633`, champagne-gold `#e8c26b` & aether-cyan `#3ee2cf` bevels) bottom command deck combining:
     - **Left Wing**: Collapsible translucent multi-channel Chat Console (`World | Region | Log`), auto-collapsing cleanly on combat entry while preserving draft & scroll.
     - **Center Core**: Circular Order Portrait (`Lv. X`) + **Break-Out Ruby Glass Heart** rising above the upper metallic bezel + **Golden AP Star (`6`)**, **Emerald Winged MP Boot (`3`)**, and **Cyan LP Crystal (`6`)**.
     - **Center-Right Deck**: Dual-row tactical shortcut bar keeping the 4 hand-painted `spells_atlas.webp` spell slots in stable pixel positions across Exploration and Combat, paired with Emote / Gait / Customize actions in exploration and `Ready / End Turn (Space)` + explicit `Retreat` in combat (`Escape` never triggers retreat).
     - **Right Wing**: Compact `2x3` Midnight-Teal & Gold Icon Matrix (`C`, `I`, `K`, `J`, `M`, `ESC`).
     - **Bottom Edge**: Full-width luminous gold-cyan XP progress ribbon.

3. **85% to 90% Open World Viewport**
   - Replace bulky top banners with a whisper-slim top-left Zone/Surface strip (diagnostics hidden under `F3` / `?dev=1`, connection dot only when online/warning), a compact top-right chamfered Radar Minimap (`Q E Reset + -` micro-controls + utility icons), and a borderless translucent `Chronicles` quest tracker.

4. **Zero-Dropdown Unified Slotted Paperdoll & Grid Inventory (`[C]` / `[I]`)**
   - Unify Character & Inventory into one Direction B Midnight-Teal & Gilded Ink 3-column workspace (`[C]` focuses Equipment/Characteristics, `[I]` focuses Bag/Materials/Charms; zero native `<select>` dropdowns for equipment in `[C]`, `[I]`, or `#fitting`!).
   - Left: Framed Hero Showcase surrounded by 4 octagonal recessed equipment sockets (`Helm`, `Weapon`, `Offhand`, `Cloak`) with live visual updates, `Remove`, Characteristics (`Max HP`, `AP`, `MP`, `LP`, `Damage +%`, `Lock`, `Dodge`), and Forged Charms strip.
   - Middle: Slotted Grid (`Gear` = all 12 valid Sun-Ink Couture pieces grouped by compatible socket with worn markers, `Materials` = live `#herbs`/`#pearls`/`#shards`, `Charms` = owned permanent bonuses + route to Altar) + Sunmarks & Regional Vault Seals strip.
   - Right: Pinned Details & Comparison panel (real look/socket preview or real Charm stat deltas `HP 140 -> 160`, explicit `Equip` / `Remove` confirmation committing cleanly via `PUT /api/character` + `game.save`).

5. **Cohesive Dark-Teal Game Windows & Combat Mode**
   - Restyle **Spell Grimoire (`[K]`)**, **Chronicles Journal (`[J]`)**, **Isometric Diamond World Atlas (`[M]`)**, **Tally Altar Crafting** (visual currency/seal cost tiles & stat delta previews), **NPC Lore**, **System Menu (`[ESC]`)**, and **Combat Timeline / Party / Opponent / Forecast / Victory Loot** into the unified Midnight Teal & Gilded Ink system while preserving all `hud.rs` DOM IDs and zero WASM growth (`395,506 B <= 400 KiB`).

## Verification

- `just pr-ready`, `just check`, `just check-assets`, `just wasm-build` (`<= 400 KiB`), `cargo test -p client-web --lib hud::tests`.
- Live GPU browser QA at `1440x900` verifying: Exploration HUD, Unified Paperdoll & Grid Inventory (`C` & `I` live equip + remove), Spell Book (`K`), Chronicles (`J`), Diamond World Atlas (`M`), Tabbed Chat, `F3` Dev Diagnostics, AND an active live Tactical Combat encounter (`Challenge Patrol -> Placement -> Spell Range & Forecast -> Cast -> End Turn`) with `0` console errors and `0` failed requests.
