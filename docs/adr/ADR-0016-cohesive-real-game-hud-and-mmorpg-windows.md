# ADR-0016: Cohesive Real-Game In-World HUD & MMORPG Windows

- **Status:** Accepted
- **Date:** 2026-12-19
- **Scope:** Phase 4 of the Real Game Slice (Wakfu / Dofus 3 Unity Warm Sun-Ink Parchment In-World HUD, Hero Portrait & HP/XP Frame, Docked Action Bar, Tabbed Chat Dock, Character & Equipment Paperdoll, Inventory, Spell Book, Active Quest Tracker & Journal, and MMORPG Menu Dock)

## Context

Phases 1 through 3 ([ADR-0014](ADR-0014-real-game-auth-realms-and-frontend-cleanup.md), [ADR-0015](ADR-0015-character-select-carousel-and-3d-creation-studio.md)) delivered the full five-screen real-game frontend (`Login -> Server Select -> Character Select Carousel <-> 3D Creation Studio -> In-World`). Once inside the world, however, the HUD still uses the early Wave 1 to Wave 9 proof-of-concept pill layout (wide top-left/top-right bars, bottom-right minimap, no vital bars, no character sheet/paperdoll, no spell book, no quest tracker, and a single flat world chat drawer).

## Decision

1. **Zero-Bloat WASM Discipline (`crates/i18n`, `crates/client-web/src`)**
   - Preserve every DOM binding expected by `crates/client-web/src/hud.rs` inside the redesigned HTML/CSS layout so raw optimized `client_web_bg.wasm` stays well below the `400 KiB` ratchet with zero new Rust DOM boilerplate.
   - Add a compact, symmetric set of Phase 4 localization keys across all 5 locales (`EN`, `FR`, `ES`, `PT`, `JA`) and standardize `world_title` to `Solvane`.

2. **Wakfu / Dofus 3 Unity Warm Sun-Ink Parchment In-World HUD (`crates/client-web/index.html`)**
   - **Top-Left Hero Frame**: Circular Sun-Ink Order Crest medallion with level badge, serif Hero Name & Order subtitle, live **HP bar** (base + forged charm bonus) and **XP bar**, plus subtle inline status (`Online · X ms`) and `[Shift]` Run/Walk pill. Clicking opens the Character & Equipment Paperdoll (`[C]`).
   - **Top-Right Minimap, Region Banner & Compact Utility Bar**: Single-row region name, surface indicator, Audio Mute, Language selector, and `Menu (ESC)` button docked cleanly above the framed **Minimap** (`#atlas`), with a collapsible **Active Quest Tracker** directly beneath.
   - **Bottom-Left Collapsible Tabbed Chat & Emotes Dock**: `World`, `Region`, and `Combat` tabs with collapsible toggle, quick compose input, and compact `1..4` emote buttons docked along the top edge.
   - **Bottom-Center Docked Action & Spell Bar**: Displays the hero's 4 real hand-painted Order spells (`spells_atlas.webp` + live `class_spell_previews` hover details) and quick Customize button; yields cleanly to the Tactical Combat HUD during combat.
   - **Bottom-Right MMORPG Icon Menu Dock**: Collision-free hotkeys (`[C]` Character & Equipment Paperdoll, `[I]` Inventory & Satchel, `[K]` Spell Book, `[J]` Quest Journal, `[M]` World Map / Zaap, `[ESC]` System Menu; never conflicting with `WASD` movement or `QE` camera rotation).

3. **Live Real-Game MMORPG Windows**
   - **Character & Equipment Paperdoll (`[C]`)**: Live computed characteristics (`Max HP`, `AP 6`, `MP 3`, `LP 6`, `Damage +%`, `Lock`, `Dodge` from `level` + owned Tally Altar charms), live 4-slot Equipment equipping (`Head`, `Weapon`, `Offhand`, `Back` persisted via `PUT /api/character` and updated immediately on the 3D hero sockets via `game.save`), and quick launch into the 3D Look & Dye studio.
   - **Inventory & Satchel (`[I]`)**: Sunmarks, regional Vault Seals, live gathered materials (`Herbs`, `Pearls`, `Shards`), and owned Forged Charms with bonuses.
   - **Spell Book (`[K]`)**: Large illustrated 4-spell Order grimoire powered directly by `class_spell_previews`, `class_spell_name_key`, and `spells_atlas.webp`.
   - **Quest Journal & Tracker (`[J]`)**: Four progressive Solvane Chronicle milestones (`Echoes of the Broken Bell`, `Gather the Living Dew`, `Trial of the Sun-Ink`, `First Tally Forging`) tracked automatically from real in-world actions (NPC dialogue, harvests, combat victory/XP, altar crafting).

## Guardrails & Verification

- Keep `just pr-ready`, `just check`, `just check-assets`, `just wasm-build` (`<= 400 KiB` raw WASM), and release `server-zone` green.
- Visually verify the redesigned In-World HUD and every MMORPG window (`[C]` Paperdoll live equip, `[I]` Inventory, `[K]` Spell Book, `[J]` Quest Journal, `[M]` Map, Tabbed Chat, and Combat HUD non-overlap) at `1440x900` with `0` console errors and `0` failed requests.
