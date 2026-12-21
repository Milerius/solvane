# Design Brief for Codex (`gpt-6.3-astra`, `xhigh`) - Class Variety, Character Creation, Spells & Free-World Proposal

## Context
Milestone M0 in `/Users/s/orca/projects/Gaming` is 100% green (`95.9 KiB` gzipped Bevy 0.20 WASM client, `30.58 us` p99 Room Actor, Stateright + Kani + Lean 4 verified, live browser play verified on `127.0.0.1:4200`).
Now the user wants to **focus on Character Creation, Class & Spell Variety, Gameplay Feel, Artistic Direction, and the Living Free World BEFORE expanding combat mechanics**.

## Your Role
Step up as **Lead Game Designer & Systems Architect** alongside Antigravity (Orchestrator). Do NOT edit Rust source code yet (this is a design proposition for user approval). Write a bold, creative, deeply playable proposal to:
`docs/design/CODEX_CLASS_AND_CHARACTER_PROPOSAL.md`

## What to Propose (Be Original, Concrete, and Exciting - Zero Generic Clichés!)

1. **Class Roster Variety - Propose 8 Truly Distinct Original Classes**
   - Inspired by the *tactical genius* of Ankama (Dofus, Wakfu, Waven - positioning, AP/MP/resource manipulation, glyphs, summons, traps, portals, pushback, healing/shielding, time tricks) while **100% original IP, fresh silhouettes, and memorable fantasy**.
   - For EACH of the 8 classes, specify:
     - **Name, Archetype & Silhouette Hook** (how you recognize them in 0.2s in the Free World and on a grid - tall/stout/agile, iconic headgear/cape/weapon/companion).
     - **Unique Class Mechanic (Passive / Core Gauge)** - every class must play fundamentally differently (no homogenized templates!).
     - **3 Build Paths / Elemental Flavors** (e.g., Melee Burst / Support-Control / Summon-Zone).
     - **Signature Spell Kit (5-6 concrete spells per class)** with AP/MP/resource cost, range, LoS rule, and tactical combo interaction (push/pull/swap/glyph/summon/AP-steal/shield/mark).
     - **Free-World Overworld Identity** - what makes playing this class FUN *outside* of combat in the Free World (signature idle pose, overworld pet/summon/prop following you, unique emote, world interaction perk or movement flavor!).

2. **Character Creation & Customization System (Dofus 3 Unity + Wakfu Bar)**
   - Propose the exact **step-by-step Character Creation flow** (Class Showcase -> Silhouette/Face/Hair/Headgear -> 4-Zone Dye Palette [Skin, Hair, Primary, Accent/Energy] -> Idle Pose & Voice/Emote -> Name & Starting District -> Live Spell/Animation Preview).
   - Propose the **exact compact Rust data model** (`CharacterAppearance`, `ClassId`, `DyePalette`, `PoseId`) that fits inside `crates/kernel` in `<= 24 bytes` on the wire so 200+ customized players render in a Free-World plaza with negligible bandwidth!
   - Propose **3 Concrete Character Creation UX Modes** (or one recommended flagship flow + 2 variations) explaining how to make it feel joyful, fast, and accessible in a browser.

3. **Free-World Gameplay Loop (Before Combat!)**
   - Propose what makes the **Living Free World** immediately addictive and social in M1/M2:
     - World structure trade-off: **Dofus-style screen-by-screen zoned isometric maps** vs. **Wakfu-style larger seamless districts** vs. **Waven-style shared Harbor City + sail-to-islands** (recommend the strongest fit for IT Hare $O(N)$ scaling + WASM!).
     - Overworld activities: walking & clicking/WASD smoothly, seeing customized friends live, **walkable building interiors**, **emotes & speech bubbles**, **gathering/harvesting nodes**, **hidden secrets/puzzles/collectibles**, **personal Haven room / Sanctuary**, and **drop-in social events**.
     - Exact IT Hare network budget for the Free World (e.g., 10 Hz quantized delta position updates, interest-managed per map/cell, exact bytes/sec for 100 players in town).

4. **3 Artistic & Rendering Pipeline Propositions for the Free World**
   - Give 3 concrete, honest options for how we build beautiful visuals in Rust + Bevy WASM with our installed studio tools (`Blender 5.3.1`, `resvg`, `ImageMagick`, `oxipng`/`cwebp`, painted texture atlases):
     - **Option 1: Painted 2.5D Isometric Worlds + Multi-Part Layered Animated 2D Paper-Doll Rigs** (classic Dofus 3 Unity crispness, easy 4-zone dye shaders, ultra-low WASM/GPU cost)
     - **Option 2: Stylized 3D Cel-Shaded Isometric Dioramas & Chibi Rigs (Blender `.glb` -> Rust WebGL2/WebGPU Toon Shader)** (Waven / Aetherfall dynamic lighting, camera rotation, real-time shadows)
     - **Option 3: Hybrid 2.5D Hand-Painted World Plates + Real-Time 3D Cel-Shaded Customizable Heroes & Interactive Props** (rich painterly environments + live 3D rotating characters in Character Creator & Free World)
   - Recommend ONE concrete path with clear technical & artistic justification.

## Style Rules
- Crisp, concrete, zero fluff, zero em-dashes (`U+2014`) or en-dashes (`U+2013`).
- Make every class and spell feel like something a Dofus/Wakfu/Waven veteran would immediately want to play!
