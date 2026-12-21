# ADR-0008: Sun-Ink Couture (Direction 1 x Direction 4) & Per-Class Distinct 3D Hero Rigs

- **Status:** Accepted
- **Date:** 2026-12-18
- **Extends:** `ADR-0006` (GPU skeletal skinning & bone sockets) and `ADR-0007` (equipment loadout persistence).

## Context

Visual validation of Wave 4 (`3.2`-head chibi base rig shared by all classes) confirmed two mandatory creative upgrades:
1. Characters must never look childish or toy-like (`5.8` to `6.8` head mature athletic silhouettes with sharp angular facial craft, expressive narrow eyes, and iconic fantasy presence).
2. Classes must be radically distinct in build, height, silhouette, anatomy, and posture (in the original spirit of Wakfu, Dofus 3 Unity, and Waven), rather than one cloned body wearing different hats.

Following visual review of [SOLVANE_ART_DIRECTION_SHOWDOWN.md](file:///Users/s/.gemini/antigravity/brain/496f9746-3e2f-49de-87fc-61c281e5f817/SOLVANE_ART_DIRECTION_SHOWDOWN.md), the user locked in a fusion of **Direction 1 (The Third Knock: French Bande Dessinee Sun-Ink)** and **Direction 4 (The Held Note: Ceremonial Neo-Anime Couture)**, named **Sun-Ink Couture**.

## Decision

1. **Sun-Ink Couture Visual & WebGL2 Shader Grammar:**
   - **Tapered Inner Ink Contour (Dir 1):** `1px` `fwidth`-antialiased dark-indigo (`#202040`) silhouette rim driven by the skinned geometric normal (`0` extra draw passes).
   - **Graphic 2-Tone Cel-Painterly Lighting (Dir 1):** Sharp shadow terminator transitioning from warm plum fill (`#633656`) into sunlit saffron daylight with crisp warm bounce.
   - **Ceremonial Couture Material Contrast (Dir 4):** Deep aubergine matte tailoring (`#21152F`), glossy black lacquer (`#101521`), stark displaced bone-china porcelain (`#FFF5EB`), orchid coat linings (`#CB327E`), hairline glacial-cyan `Aether` rune cracks (`#74EDFF`), and an anisotropic satin hair highlight ribbon driven by MikkTSpace tangent + `DyeMask.g` (`0` extra texture samplers).

2. **Six Radically Distinct Per-Class 3D Rigs on One Shared Binary Contract:**
   Each playable Order ships as its own sculpted adult-proportioned glTF 2.0 skinned GLB conforming strictly to `crates/client-web/src/glb/rig.rs` (`24` bones `0..23`, `4` bone-parented sockets `Socket_Head`/`Socket_HandR`/`Socket_HandL`/`Socket_Back` at `24..27`, `1` skinned mesh `SunCourier` at `28`, `3` embedded `1024x1024` PNGs `BaseColor`/`Normal`/`DyeMask`, `3` materials `Sunweave`/`Ormolu`/`Aether`, `4` clips `Idle`/`Walk`/`Run`/`Wave`, `0` Khronos errors, `0` coplanar overlaps):
   - `hero_aegiswarden.glb` (`1.56 m`, `6.0` heads): Broad towering bastion paladin, stepped lacquer-and-brass bell-pauldron, displaced bone-china half-mask, cropped white hair, crimson/orchid scarf, planted stance.
   - `hero_riftweaver.glb` (`1.54 m`, `6.5` heads): Tall slender hooded astromancer, bronze-and-porcelain celestial mask with glowing cyan eyes, floating fractured bone-china shoulder halo, starry constellation coat, high orchid collar.
   - `hero_briarhex.glb` (`1.52 m` body / `1.76 m` with antlers, `6.4` heads): Haunting slender spirit-oracle, sculpted branching antlers, cracked bone-china Stag-Mask with glowing cyan eyes, asymmetric vine-and-orchid mantle, levitating rune shards.
   - `hero_galeblade.glb` (`1.42 m` coiled, `6.2` heads): Lean agile storm duelist, sharp black wedge bob, swept lacquer half-hood + crimson scarf-mask over fierce narrowed eyes, snapping wind-pennant, slit orchid-lined coat.
   - `hero_golemsmith.glb` (`1.38 m`, `5.6` heads broad stocky): Broad-chested powerhouse artificer, glowing engraved runic forearms, heavy riveted leather-and-lacquer apron, brass furnace goggles, fierce bearded jaw, paired in-engine with hovering `Golem_Cairn`.
   - `hero_hearthdruid.glb` (`1.48 m`, `6.0` heads): Grounded broad-cloaked sylvan alchemist, sculpted oak-and-brass crescent crown, layered botanical-couture mantle, herbalist bandolier with glowing vials.

3. **Couture Adult-Scale Modular Equipment Pack (`assets/runtime/equipment_pack.glb`):**
   - Rescaled and restyled to Sun-Ink Couture aesthetics (notched black-lacquer & bone-china kite shield with cyan cracks, heavy obsidian-brass clapper hammer, forked astral staff, floating open cyan rings, twin porcelain-backed crescents, flat lacquer knight helm with displaced visor, broken-halo astral crown, swept storm hood, sweeping orchid-lined guild mantle) aligned cleanly to the adult sockets.

4. **Client Streaming & WASM Budget:**
   - Extend `crates/client-web/src/render3d/hero.rs` from one shared body to `bodies: [Option<(Rig, Pack)>; 8]`, loading the active player's class GLB + `equipment_pack.glb` on Frame 1 and streaming the other 5 class GLBs in the background (`dist/client_web_bg.wasm <= 400 KiB` raw).
