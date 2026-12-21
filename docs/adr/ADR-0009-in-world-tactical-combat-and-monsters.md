# ADR-0009: Live In-World Tactical Turn-Based Combat, Roaming Sun-Ink Monsters & Progression

- **Status:** Accepted
- **Date:** 2026-12-18
- **Extends:** `ADR-0005` (World gameplay), `ADR-0008` (Sun-Ink Couture visual grammar), and `docs/design/WAKFU_RPG_SYSTEMS_BIBLE.md`.

## Context

Solvane now has a continuous 3-region sunlit 3D continent, 6 radically distinct adult Sun-Ink Couture classes, and 12 live bone-socket equipment pieces. The next core pillar of a Wakfu / Dofus / Waven tactical MMORPG is seamless in-world turn-based tactical combat triggered directly from roaming 3D monster groups with real AP/MP/LP resource management, directional facing bonuses, class-specific spell kits, and persistent progression rewards.

## Decision

1. **Roaming 3D Sun-Ink Couture Monster Pack (`assets/runtime/monsters_pack.glb`):**
   - Author 3 iconic, smooth Catmull-Clark subdivided, UV-textured (`1024x1024` `BaseColor`, `Normal`, `DyeMask`), MikkTSpace-tangent monster archetypes matching `Sunweave` / `Ormolu` / `Aether` materials (`0` Khronos errors, `0` coplanar overlaps):
     - `Mob_BellHound` (Valdoria): Cracked bone-china & black-lacquer quadruped hound with brass bell collar and glowing cyan spine runes.
     - `Mob_TideSentinel` (Solmere): Levitating drowned-abbey limestone & brass construct with orbiting bone-china shield plates and a cyan prism core.
     - `Mob_ThornWisp` (Aethelwood): Antlered porcelain forest spirit wrapped in floating briar ribbons and glowing amber-cyan runes.
   - Spawn 6 deterministic patrolling monster groups across the continent (2 per region, including 1 on Valdoria's eastern plaza near spawn) with `25s` respawn after defeat.

2. **Authoritative In-World Tactical Combat (`sim-math`, `sim-core`, `proto` `world.v6`, `server-zone`):**
   - Challenging a nearby roaming monster (`WorldClientIntent::ChallengeMob(mob_id)`) opens an authoritative `9x9` (`1.0 m` cell pitch) tactical battle arena right on the continent terrain around the encounter.
   - **Integer Facing Math (`sim-math` + Kani proof):** `facing_multiplier_permille(attacker, target, target_facing)` returns exact integer permille multipliers (`1000` Front, `1100` Flank, `1250` Backstab), verified alongside `apply_damage`, `spend_points`, and `transfer_kamas`.
   - **Class Spell Kits (`sim-core`):** Every one of the 6 playable Orders has 4 distinct spells (`Slot 0..3`) spanning direct damage, shield/heal, displacement (blink/push/dash), and AoE/ultimate (`AP`, `MP`, `LP` costs, exact Manhattan range, Bresenham LoS, and facing bonuses).
   - **Monster AI & Events:** On `CombatEndTurn`, surviving monsters advance using MP and cast attacks, returning structured `CombatEvent` logs (`Moved`, `Damaged`, `Shielded`, `Healed`, `Displaced`, `Defeated`, `Victory`) for 3D FX and floating damage numbers.
   - **Persistent Progression (`auth`):** Add backward-compatible `#[serde(default)]` `level`, `xp`, `kamas` (Sunmarks), and `seals: [u16; 3]` to `CharacterRecord`, awarded deterministically upon battle victory.

3. **WASM Budget & Client Architecture:**
   - Keep `dist/client_web_bg.wasm <= 400 KiB` raw by rendering the sunlit parchment Tactical Spell Bar, HP/AP/MP/LP orbs, floating damage text, and Victory Loot modal in `index.html` driven by compact state snapshots from WASM, while keeping 3D monster rendering, tactical grid tiles, range/AoE previews, and spell impact FX in WebGL2 (`render3d/fx.rs`, `render3d/hero.rs`).

## World.v6 integration

- Exterior snapshots carry the six groups in `ROAMING_MOBS` order. Offer a challenge on foot within `CHALLENGE_MM` (3,500 mm including elevation) when the group is alive and free. The server stops the character’s route and reserves the group. Other players see the reservation.
- The room sends `BattleUpdate` only to the challenger. Grid coordinates run from 0 through 8. Tile (0, 0) is centered at `origin`. Add 1,000 mm per column along +X and per row along +Z, then sample the exterior height there. Bit x of `walkable_mask[z]` describes terrain. Movement also checks occupied cells and the half-meter sample between adjacent tiles.
- Unit indices 0, 1 and 2 identify the hero, leader and companion throughout the fight. Use `class_spells(local.class)` for the four slots and `mob_name_key(mob_id)` for enemy labels. Self effects target the hero’s current tile. An accepted action replaces the event list. A reconnect restores the battle without replaying prior events for up to 30 seconds in the same room.
- A terminal snapshot has `hero_turn = false`. Victory includes an outcome with updated account totals. Defeat has no outcome. Retreat sends `BattleUpdate(None)`. The room commits a winning transition only after saving the reward. A failed save leaves the prior turn available for a new sequenced request.
- The client keeps patrols, the private encounter and saved totals in `world_state::State`. The localization build packs repeated UTF-8 sequences by referencing earlier bytes. First lookup expands the catalog once and subsequent lookups borrow slices from it.
