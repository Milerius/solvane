# ADR-0019: Combat UX, Tactical Mode, and Next-Gen Fight Systems

- **Status:** Accepted (Ready for Phased Implementation)
- **Date:** 2026-12-19
- **Context Inputs:**
  - Clean-room offline REA study: `docs/design/ANKAMA_COMBAT_MECHANICS_DEEP_DIVE.md` (27 cross-verified tables across Dofus 3 Unity, Wakfu, and Waven)
  - Live reference visual study: 8 Dofus 3 Unity fight screens + 4 Wakfu fight screens
  - User's original Babylon.js tactical POC (`bottom-vs-top` arena framing, `event.code` AZERTY shortcuts, checkerboard tactical mode)

## 1. Context & Problem

Solvane already runs deterministic in-world tactical battles (`sim-core::ActiveBattle` + `client-web` Bevy WebGL2 + `server-zone` authoritative room) with `6 AP / 3 MP / 6 LP`, directional Lock/Dodge Tackle, and `24` Order spells across `6` playable Orders. However, compared to modern tactical MMORPG standards (Dofus 3 Unity and Wakfu), three combat craft gaps remain:

1. **Tactical Clarity & Camera Friction:** Combat inherits arbitrary world camera yaw (so heroes can start upside-down or behind trees), lacks a one-key high-contrast **Tactical Mode (`[T]`)** that clears occluding foliage, and lacks distinct visual layers for **Cast Range**, **Impact AoE**, **Push/Wall-Collision Ghost Landing**, and **Enemy Threat Outlines**.
2. **Input & Cancel Ergonomics:** Top-row spell keys must work identically on French **AZERTY** and English **QWERTY** layouts (`event.code` `Digit1..Digit4` / `Numpad1..Numpad4`), and clicking an empty/invalid cell, right-clicking, or pressing `Escape` must cleanly cancel an armed spell without ever sending spurious packets or triggering Retreat.
3. **Tactical Depth & Encounter Replayability:** Current fights need Wakfu-style **open-world arena bubble dimming** (keeping the continuous world alive around the perimeter), **Facing/Backstab (`Front 100% / Flank 110% / Rear 125%`)**, **In-Fight Challenges (`+25% XP / Loot`)**, **4-Archetype Utility AI**, and a multi-phase **Bell Archon** boss contract backed by Kani and Stateright proofs.

## 2. Architectural Decision (Dofus 3 Unity x Wakfu x Solvane Synthesis)

We adopt a three-phase delivery plan that keeps `sim-core` 100% deterministic, `client-web` strictly `<= 400 KiB` raw WASM, and `server-zone` single-writer authoritative through `DbReactor`:

### Phase A: Combat UX, Camera Framing, Tactical Mode & Dual Pre-Visualization (Immediate Next Wave)
1. **Bottom-vs-Top Auto-Framing & Wakfu Arena Bubble:**
   - Entering combat smoothly aligns the isometric camera so allies stand in the **foreground bottom** facing hostiles in the **upper background**, dimming the live continuous world outside the tactical perimeter with crisp boundary stones while keeping ambient weather and distant players visible.
   - Pre-fight overworld hover on any monster pack shows a compact dark-slate group tooltip (`Level`, `Expected XP`, monster roster).
2. **True Tactical Mode (`[T]` + Bottom Console Micro-Toggle):**
   - Toggles a crisp alternating high-contrast checkerboard tile palette (`#44596b` / `#607b86`), solid opaque raised LoS cover pillars, and suppresses occluding foreground foliage/canopies inside and near the arena. Zero network packets sent.
3. **Zero-Friction Input & Cancel State Machine:**
   - Check `event.code` (`Digit1..Digit4`, `Numpad1..Numpad4`) alongside `event.key` so AZERTY and QWERTY behave identically.
   - Left-click on an empty/out-of-range tile, right-click anywhere on the canvas, or `Escape` cleanly disarms the selected spell (zero network traffic, `Escape` never retreats).
   - `Space` confirms Ready during placement and Ends Turn during combat; bottom console auto-flips `Items -> Spells` and `Ready -> End Turn` in the exact same slot alongside the 5 micro toggles (`Lock`, `Help`, `Spectators`, `Tactical Mode`, `Forfeit`).
4. **3-Layer Pre-Visualization & Target Inspector:**
   - **No spell armed (Movement Mode):** Reachable tiles glow Emerald Green; hovering any reachable cell renders step-by-step breadcrumb dots, exact MP cost, and any Tackle AP/MP penalty computed by `sim-core` (100% forecast parity with `ActiveBattle::after_for`).
   - **Spell armed (Targeting Mode):** Clear-LoS castable tiles glow Royal Blue (blocked cells behind LoS pillars stay dark so sightlines read instantaneously). Hovering a target renders:
     - **Impact AoE highlight** (distinct from castable range)
     - **Floating Target HP Bar** with exact min-max + crit damage, shield break, and shaded/lethal projected HP loss
     - **Translucent Ghost Landing Silhouette** + **Wall-Collision Damage Marker** for push/pull/recoil effects
     - **Bottom Console Target Stat Inspector** swap on enemy hover (HP, AP/MP, Lock/Dodge, elemental resistances) without spawning an obstructive popup
   - **Enemy Hover Threat Outlines:** Hovering an enemy with no spell armed highlights its reachable next-turn threat perimeter in subtle crimson outline.
5. **Post-Fight Compact Victory Card + Golden Level-Up Toast:**
   - Wakfu-style compact Midnight-Teal victory card (duration, turns, damage/healing/blocked breakdown tab, XP bar, Kamas, and live SQLite **Loot Grid**) keeping the live world visible behind it.
   - Dofus 3 Unity-style **Level-Up Celebration Toast** displaying `+12 HP` and `+5 Characteristic Points` with a direct **`Characteristics`** button opening `[C]` stat allocation.

### Phase B: Composable `EffectOp` Pipeline, Facing/Backstab, 4-Archetype Utility AI & In-Fight Challenges
1. **Composable Effects & Independent State Vetoes (`sim-core`):**
   - Express all 24 existing Order spells as ordered immutable `EffectOp` lists with 100% replay parity before adding new ops (`Damage`, `Shield`, `Heal`, `Drain`, `Push/Pull/Swap/Teleport`, `AP/MP/LP/Range Mod`, `State`, `Glyph/Trap`, `Summon`).
   - Independent `StateFlag` capability vetoes (`cant_move`, `cant_push`, `cant_swap`, `invulnerable_melee`, `invulnerable_ranged`, `incurable`, `cant_tackle`, `cant_be_tackled`).
   - Bounded actor table (up to `12` actors, `32` persistent hazards, `256` events per root action) replacing fixed 4-slot arrays before summons enable.
2. **Directional Facing (`100%` Front / `110%` Flank / `125%` Rear):**
   - Deterministic dot-product facing check in `sim-core` + 4-way facing compass next to `End Turn` (optional orientation click before ending turn).
3. **Four Deterministic Utility AI Archetypes:**
   - Integer-scored (`0..=10` normalized features, deterministic tie-breakers): `Pursuer`, `Skirmisher`, `Protector`, `Controller`.
4. **In-Fight Tactical Challenges (`+25% XP` or `+25% Loot`):**
   - Server-seeded pre-Ready challenge (`Hold the Line`, `Clean Crossing`, `Silence the Bell`), top-left golden badge with hover violation warning, persisted once atomically via `DbReactor` encounter receipts.

### Phase C: Multi-Phase `Mob_BellArchon` Boss & Formal Verification
1. Three monotone HP-threshold phases (`> 2/3`, `<= 2/3`, `<= 1/3`) with telegraphed danger lanes, strikeable bell anchors, guaranteed joint-party fairness checks (no unavoidable free hits), and player-window response deferral.
2. Every new `EffectOp`, challenge payout, and boss transition paired with a `sim-math` Kani safety proof and bounded Stateright state-space model under `just verify-formal`.

## 3. Guardrails & Verification
- **WASM Budget:** `dist/client_web_bg.wasm <= 400 KiB` raw (`409,600 B`). Keep rich overlays/inspectors lightweight in `crates/client-web/index.html` and compact i18n keys across all 5 locales (`EN`, `FR`, `ES`, `PT`, `JA`).
- **Forecast Equivalence:** Extend `sim-core` all-cell preview tests across all 6 Orders, 4 slots, 81 cells verifying exact path, Tackle cost, landed cell, and HP/shield parity against `ActiveBattle::after_for`.
- **Clean-Room Rule:** 100% original Solvane code, formulas, UI layout, shaders, and lore; zero proprietary Ankama code or assets.
