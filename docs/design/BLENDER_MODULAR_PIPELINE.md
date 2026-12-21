# Solvane modular character pipeline

Use Blender 5.3.1 from the repository root. The kit is an importable authoring module. The gate starts fresh scenes, reads the existing Couture sources and assets, and writes scratch proofs only. Run it in a separate Blender process.

```sh
blender --background --factory-startup --python-exit-code 1 --python tools/blender/validate_rig_kit.py
```

Look for `PASS | both Solvane bodies`. The gate builds Agile first and Tall last. It checks each GLB on disk before reusing the path. Review the retained files in `/tmp`.

| File | Contents |
| --- | --- |
| `solvane_rig_kit_proof.glb` | Tall, upper fringe hidden, all 30 clips and six socket nodes |
| `solvane_rig_kit_Tall.png`, `solvane_rig_kit_Agile.png` | Eight angles at 45 degree intervals for idle, crouch, recoil, overhead cast, shield raise and sit |

**Keep the proof out of the live asset pack.** The current client expects four sockets, 29 nodes and four painted RGBA dye weights. The authoring GLB adds two anchors after `SunCourier` and uses an integer dye ID. Its first four clips retain the live order. Run uses 16 steps at 30 fps (0.533 s) to keep contact frames integral. The live clip lasts 0.55 s.

## Build and preview

Run this from the repository root for a new unskinned pilot. Use the same imports in a Blender Python driver under `tools/blender/`.

```sh
blender -b --factory-startup --python-exit-code 1 --python-expr '
import sys, bpy
sys.dont_write_bytecode = True
sys.path.insert(0, "tools/blender")
import solvane_rig_kit as kit
import validate_rig_kit as qa
bpy.ops.wm.read_factory_settings(use_empty=True)
rig = kit.build_rig("Agile")
qa.check_bind(rig)
actions = kit.attach_actions(rig)
wave = actions["Wave"]
qa.play(rig, wave, wave["event_markers"]["impact"])
print(rig["rig_revision"], len(actions), wave["event_markers"].to_dict())
'
```

For a skinned character, replace the lines after `qa.check_bind(rig)` with the following. The validator takes an unanimated rig and bakes the library itself. This example uses the existing Aegiswarden panels as a working template.

```python
obj, maps, panels = qa.make_body(rig)
actions = qa.validate_character(rig, obj, maps, panels, kit.COVERAGE["HAIR_UPPER"])
qa.turntable(rig, obj, actions)
```

- **Order, humanoid monster or Dawnbreak Isle NPC**. Replace `qa.make_body` with a builder returning the same three values. Use a triangulated mesh at identity, split UV and hard normal seams, three material slots in Sunweave, Ormolu, Aether order, an Armature modifier and one to four normalized bone weights per vertex. Supply bottom-up 1024 x 1024 byte arrays for BaseColor, Normal and DyeMask. Fit both pilots and rerun the gate on each assembly. Non-humanoid monsters need their own skeleton.
- **Equipment**. Model in socket space with the grip at the origin and applied transforms. Call `kit.attach_equipment(rig, piece, "Socket_HandR")` for a weapon. Use `Socket_HandL` for a shield, `Socket_Back` for a cloak, or `Socket_Head` for a hat. The shield row uses the real `Equip_Offhand_1` as a fit check. Attached props remain separate from the body GLB.
- **Hats**. Pass a dictionary of complete, disjoint vertex islands as `panels`. Use `HAIR_UPPER` (1), `HAIR_SIDE` (2) and `COLLAR` (4). The full pilot gate exercises all three. For a separate hair mesh, call `kit.tag_coverage(hair, panels)` once. Set `coverage_mask=3` on a hat to hide both hair groups. Combine equipped bits with OR and call `kit.set_coverage(hair, bits)`. Zero restores the mesh.
- **Dyes**. Pass a 2D integer array to `kit.bake_dye_mask(ids)`. For an existing painted atlas, `kit.zone_atlas(rgba, rectangles)` selects the strongest channel at a minimum of 128 and stamps padded `(zone, x, y, width, height)` rectangles. Read bytes with `qa.read_pixels(image)`. Use `kit.mask_node(material, image)` for a nearest-sampled data node. Wire it to the palette shader when previewing custom colors.

## Contract and review

`couture-24-v1` freezes Aegiswarden's joint order, parent links and Tall bind in `kit.BIND`. Use `kit.JOINTS` or `joint_index` for export. Blender traverses bones in a different order. Golemsmith and Hearthdruid also use an older order, and Briarhex parents the cloak to Hips. Retarget by name. Agile scales torso and limbs by 0.95 and preserves head size. Anchors are bone-parented empties. `kit.sockets(rig)` resolves the six logical IDs even when Blender suffixes names. Amulet follows Chest and Waist follows Hips.

Use metres, Blender +Z up and -Y forward. The existing glTF conversion maps `(x, y, z)` to `(x, z, -y)` with +Y up, camera looking down -Z and UV V flipped once. Inverse binds cancel joint translations at rest. The proof checks socket positions against Blender again at each clip's main cue.

DyeMask is linear RGBA8. Read red as the raw byte, green as 0 or 255 coverage, blue as 0 and alpha as 255. IDs 0 through 6 mean preserved ink and eyes, skin, hair, primary cloth, secondary cloth, trim and glow accent. Use nearest minification and magnification with no averaged mipmaps. The gate compares the decoded PNG with the Blender pixels.

Actions start at frame 0. Each has a muted NLA track for independent playback. `event_markers` contains anticipation, impact or release, audio_cue, vfx_spawn and recovery in 30 fps frames. Divide by 30 for seconds. Root stays fixed. Advance the actor by `stride_m` along forward per Walk or Run cycle to cancel stance travel. Other clips use local contacts. Check foot placement at authored frames and inspect the sheets for hand placement, clipping and silhouette. The overlap check covers exported rest triangles only.

## Independent geometry check

The checker CLI globs a directory. Giving it a single GLB path can silently scan zero files. Use the same parser and detector directly for a counted check.

```sh
python3 -B - <<'PY'
from pathlib import Path
from tooling import check_coplanar
path = Path("/tmp/solvane_rig_kit_proof.glb")
triangles = check_coplanar.parse_glb_triangles(path)
hits = check_coplanar.scan_triangles(triangles)
print(path.stat().st_size, "bytes,", len(triangles), "triangles,", sum(map(len, hits.values())), "pairs")
assert triangles and not hits
PY
```

## Verification receipt

On 2026-12-19, Blender 5.3.1 (6dba84d904e6) ran `blender --background --python tools/blender/validate_rig_kit.py` and exited 0. Both 2048 x 1728 sheets passed all 48 view checks. The independent single-file parser and directory CLI both found zero overlapping pairs on Tall.

```text
Roster | 6 shipped Order binds x 30 clips | ankle reach OK
Agile | 30 Actions, 30 NLA strips, 1921 planted foot samples, max drift 0.002264 mm
Agile | 2,145,664 bytes, 13,065 triangles, 0 coplanar overlapping pairs
Tall | 30 Actions, 30 NLA strips, 1921 planted foot samples, max drift 0.001957 mm
Tall | 2,145,660 bytes, 13,065 triangles, 0 coplanar overlapping pairs
PASS | both Solvane bodies | retained Tall proof at /tmp/solvane_rig_kit_proof.glb
```
