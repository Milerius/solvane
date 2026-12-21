---
name: ankama-cleanroom-study
description: Clean-room architectural, UI/UX, combat AI, class balance, world-ecosystem, and gameplay benchmark study of locally installed Ankama titles (Ankama Launcher 2, Wakfu, Waven, Dofus 3 Unity, Dofus Retro) using REA (/Users/s/orca/projects/rea) to inspire 100% original Solvane design and engineering.
---

# Ankama Clean-Room Study (with REA)

Use this skill whenever designing, auditing, or upgrading Solvane systems where studying proven Ankama craft accelerates quality: UI/UX ergonomics, color/contrast tokens, HUD density, paperdoll/inventory workflows, combat AI & monster behavior trees, class balance & stat scaling, continuous world ecosystems (Wakfu), spell-card readability (Waven), progression/economy curves (Dofus Retro / Dofus 3 Unity), or onboarding island pacing.

## Local Toolchain & Reference Installs (Read-Only)

- **REA (`morluto/rea`)**: `/Users/s/orca/projects/rea`
  - Electron/JS analyzer, bundle metadata inspection, CLI & evidence workflow (`docs/getting-started/cli.md`, `docs/reference/supported-targets.md`).
- **Ankama Launcher 2** (Electron): `/Applications/Ankama Launcher 2.app`
- **Wakfu** (Java + community-moddable `themes/`, continuous world ecosystem, HUD 2.1): `/Users/s/Library/Application Support/Ankama/Games/wakfu`
- **Dofus 3 Unity** (Unity UIElements/TSS, modular HUD, tactical combat & quests): `/Users/s/Library/Application Support/Ankama/Games/dofus`
- **Waven** (Unity spell cards, deck clarity, archipelago hub): `/Users/s/Library/Application Support/Ankama/Games/waven`
- **Dofus Retro** (classic RPG pacing, itemization, economy, class identity): `/Users/s/Library/Application Support/Ankama/Games/retro`
- **Canonical Benchmark Report**: `/Users/s/orca/projects/Gaming/docs/design/ANKAMA_UI_UX_BENCHMARK_STUDY.md`

## Non-Negotiable Clean-Room Rules

1. **Zero Asset or Code Copying**: NEVER copy, extract, embed, or redistribute any proprietary image, texture, sprite, 3D model, font, sound effect, music, lore text, localization string, or decompiled source code into Solvane (`/Users/s/orca/projects/Gaming`).
2. **Study Principles, Metrics & Patterns Only**: Extract abstract engineering and design insights:
   - Surface luminance/contrast ratios, rarity & element color semantics, 9-slice/bevel geometry, typography scale, spacing & grid cell ratios.
   - HUD screen-space budgets, out-of-combat vs. in-combat state switching, tooltip information hierarchy, shortcut ergonomics.
   - Monster/NPC AI decision priorities (line-of-sight, kite vs. rush, lock/dodge scoring, ally buffing, phase triggers).
   - Class balance budgets (AP/MP/LP curves, damage-per-AP ratios, elemental mastery vs. resistance curves, cooldown/range tradeoffs).
   - Continuous world design (Wakfu zone pacing, ecological loops, roaming mob ecology, starter island onboarding beats).
3. **100% Original Solvane Execution**: Every line of Rust/Bevy/WASM/HTML/CSS, every Blender 3D rig/prop, every SVG icon, and every lore beat authored for Solvane must be original to Solvane's universe.

## Recommended Study Workflow (Per Phase)

1. **Define the Design Question First**: Write down the exact subsystem question (e.g., *"How does Wakfu balance melee vs. ranged monster AI?"* or *"How does Dofus 3 Unity keep Inventory + Paperdoll tooltips scannable at 1440x900?"*).
2. **Select the Right Reference Title**:
   - **UI/UX, Modularity, Paperdoll, Tooltips**: Dofus 3 Unity (`tss_assets_all.bundle`, `uielements_assets_all.bundle`) + Wakfu (`themes/`) + Ankama Launcher 2.
   - **Continuous Living World, Ecosystem, Professions, Bottom Console**: Wakfu.
   - **Spell Cards, Elemental Clarity, Short Session Pacing**: Waven.
   - **Classic Drop Economy, Class Archetype Identity, Progression Curves**: Dofus Retro + Dofus 3 Unity.
3. **Inspect Read-Only via REA / Metadata Tools**: Run read-only analysis scripts outside `/Users/s/orca/projects/Gaming` (or via Codex with explicit read-only clean-room instructions). Record concrete measured findings in `docs/design/` (citing principles and measurements, never pasting proprietary content).
4. **Translate into Solvane ADR + Verification**: Lock a Solvane ADR (`docs/adr/ADR-XXXX-*.md`) and implement cleanly via Codex (`gpt-6.3-astra`, `xhigh`, `priority`) under Solvane's `ratchets.toml`, `just pr-ready`, formal proofs, and live GPU browser QA.
