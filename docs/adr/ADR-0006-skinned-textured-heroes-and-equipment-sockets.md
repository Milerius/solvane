# ADR-0006: Next-Gen Smooth Skinned & Textured 3D Heroes with Modular Bone-Socket Equipment

- **Status:** Accepted
- **Date:** 2026-12-18
- **Supersedes / Extends:** Extends `ADR-0003` and `ADR-0005` character pipeline without breaking existing world chunks.

## Context

Our Wave 1-3 character prototypes used flat-shaded low-poly primitives with per-vertex colors and rigid child-node pivots (`heroes_pack.glb`, starter heroes in `valdoria_runtime.glb`). While fast to prototype, characters showed visible polygonal faceting up close in the 3D Fitting Window and could not cleanly equip swappable visible items (helmets, weapons, shields/offhands, cloaks) on top of their outfits.

## Decision

Upgrade the custom Rust + WebGL2 client and Blender 5.3.1 asset pipeline to support full stylized-MMO character quality (Waven / Genshin / Kena smooth sculptural silhouette) while preserving our `<= 400 KiB` WASM code budget and 60-120 FPS performance:

1. **Unified Smooth Skinned & UV-Textured Base Hero (`assets/runtime/hero_nextgen.glb`):**
   - Authored in Blender 5.3.1 with Catmull-Clark subdivision (levels 2-3), smooth shading, weighted normals, sculpted stylized proportions (`~1.26 m` glTF Y-up height, soles at `Y = 0`, facing `+Z`), and ~`8,000-14,000` smooth triangles.
   - Rigged to a standard 24-30 bone glTF 2.0 `skin` (`JOINTS_0` `UNSIGNED_BYTE` VEC4, `WEIGHTS_0` `UNSIGNED_BYTE` normalized VEC4, `inverseBindMatrices` `MAT4`) with baked skeletal `animations` (`Idle`, `Walk`, `Run`, `Wave`).
   - Exposes 4 named equipment socket nodes parented directly to skeleton bones:
     - `Socket_Head` (child of `Head`)
     - `Socket_HandR` (child of `HandR`)
     - `Socket_HandL` (child of `HandL`)
     - `Socket_Back` (child of `Chest`)
   - Embeds `1024x1024` glTF 2.0 PNG textures decoded by the browser's native `createImageBitmap` (zero Rust PNG crate overhead in WASM):
     - `baseColorTexture` (hand-painted expressive eyes, eyebrows, blush, hair strand gradients, woven tunic, leather trim, baked soft AO).
     - `normalTexture` uses the Blender MikkTSpace `TANGENT` attribute shipped with both Wave 4B meshes. Skin the tangent with the normal, then reconstruct the bitangent using the exported handedness for the final UV orientation.
     - 4-zone RGBA `dyeMaskTexture` (R=Skin, G=Hair, B=Primary, A=Accent) enabling live 224-swatch Fitting Window tinting across textured surfaces.

2. **Modular Swappable 3D Equipment Pack (`assets/runtime/equipment_pack.glb`):**
   - Smooth subdivided, UV-textured, normal-mapped PBR gear pieces centered at their socket origin `(0, 0, 0)` with `0` coplanar overlaps (`just check-assets`):
     - Helms (`Socket_Head`): `0` Bare (hair visible), `1` Valdoria Crested Steel Helm (`Equip_Helm_1`), `2` Solmere Astral Crown (`Equip_Helm_2`), `3` Aethelwood Ranger Hood (`Equip_Helm_3`).
     - Weapons (`Socket_HandR`): `0` Unarmed, `1` Runic Warhammer (`Equip_Weapon_1`), `2` Astral Crystal Staff (`Equip_Weapon_2`), `3` Wind-Etched Crescent Blade (`Equip_Weapon_3`).
     - Offhands (`Socket_HandL`): `0` None, `1` Carved Runic Kite Shield (`Equip_Offhand_1`), `2` Spinning Brass Astrolabe (`Equip_Offhand_2`), `3` Steaming Copper Cauldron (`Equip_Offhand_3`).
     - Cloaks (`Socket_Back`): `0` None, `1` Short Scout Cape (`Equip_Cloak_1`), `2` Embroidered Guild Mantle (`Equip_Cloak_2`), `3` Artisan Rune Pack (`Equip_Cloak_3`).
   - All 6 playable orders share the smooth skinned base rig with distinct default equipment presets, while Golemsmith retains its hovering `Golem_Cairn` companion.

3. **Equipment Loadout Domain Model & Replication:**
   - Add `EquipmentLoadout { helm: u8, weapon: u8, offhand: u8, cloak: u8 }` (`[u8; 4]`, each `0..=3`) in `crates/kernel`, bounded in `crates/sim-math` (`is_valid_equipment_bytes` with a Kani proof), persisted with backward-compatible `#[serde(default)]` in `crates/auth`, and replicated in static join/appearance snapshots in `crates/proto` without modifying the 6-byte movement delta wire record.

4. **WASM Code Budget Discipline:**
   - Keep `ratchets.toml` untouched (`wasm_gzip_kib_max = 400`, enforced on raw optimized WASM bytes by `tooling/xtask`).
   - Reclaim raw WASM headroom via `[profile.web] strip = true` and removing redundant `format!` formatting paths in `crates/client-web/src/hud.rs`.

## Consequences

- Characters gain smooth organic silhouettes, expressive painted faces, skeletal animations, normal-mapped material depth, and live swappable 3D gear on top of outfits.
- World chunks (`valdoria_runtime.glb`, `solmere_chunk.glb`, `aethelwood_chunk.glb`, `transit_and_interior.glb`) remain 100% compatible through the non-skinned rigid mesh path.
- Any future artist-sculpted or externally authored glTF 2.0 character matching the socket naming convention drops directly into the engine with zero shader rewrites.
