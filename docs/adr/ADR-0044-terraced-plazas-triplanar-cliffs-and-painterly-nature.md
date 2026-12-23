# ADR-0044 - Terraced plazas, triplanar cliffs and painterly nature

Accepted on 2026-12-23 for Wave 39B, T-045. Extends
[Dawnbreak Isle](ADR-0024-dawnbreak-v2-grand-sanctuary-and-realism-engine.md),
[world materials](ADR-0034-sun-ink-world-materials.md) and the
[Grand Mainland](ADR-0043-grand-mainland-3d-world-expansion.md).

```decision
status: accepted
```

[Compare the Metal captures](../../assets/runtime/textures/wave39_realism_preview.png)
and [inspect the measurements](../tracker/t045-verification.txt).

## Context

On the east walk of Forge Terrace, a single course of flagstones ran up and
over the bank. The two lantern shoes are 3 m apart and differ in height by
101.9 mm. Flattening the whole avenue to either elevation would move the
other fixture and much of the walk surface. Smoothing the normals also made
an inclined triangle look level to the pavement shader.

## Decision

Keep the surveyed half-metre cells, fixtures, light positions and doorways.
Cut the stonework into the terrain in Blender. Choose the surface in the
fragment shader from the triangle plane, the lighting normal and the painted
ground cover. Both renderers use the same positions and material slots.

### Streets and stairs

- Replace the ground inside each flight with level treads and vertical
  risers. Clip the adjoining soil against the stair edges and close the
  retaining faces at every intersection with the old triangulation.
  Bevel the coping and leave openings at crossings. Keep tall curbs clear
  of walkable centres.
- Fit each tread to the midpoint of the highest and lowest millimetre
  samples it covers. Split a quarry course if the spread exceeds 38 mm.
  At the turn, set the two lamp landings to 4.0403 and 4.1422 m and divide
  the climb between them into three rises. The 50 survey points on the turn
  towards Sun-Dew Brook span 4.978 to 5.000 m. Cut that landing at 4.989 m.
  A recessed seat on the steep bank and a corbel on the island rim support
  the two most exposed lamps.
- Preserve the mainland's existing court levels. Cut bridge decks into
  half-metre courses at the measured centre heights. Keep the surveyed
  clearance of the old rail and outcrop footprints when rebuilding the
  atlas. Gaps between pieces of trim must never admit a rider.

### Surface response

The ground shader tests the cross product of the position derivatives.
Only upward, nearly horizontal ground can receive flagstones. The numerical
tolerance is 1.5 mm per metre along either horizontal axis. A neutral border
in the vertex pigments lets mortar give way to soil, grass and gravel.
Timber decks and interior floors keep their own material rules.

On steep banks the geometric grade limits the top projection even where
the lighting normal bends towards the sky. Blend the X, Y and Z charts with
normalized weights. A common dipping seam follows world height across
chart boundaries. Cinema can use the small atlas while its cliff maps load.
All atlas gradients are taken before wrapping.

| Scale | Visible cues |
| --- | --- |
| Town, about 14 m | Warm and cool stone, broad changes in turf colour |
| Building, about 1.6 m | Foot traffic, scuffs and moss or soil in sheltered joints |
| Foot, centimetres | Limestone pores, small chips, gravel edges and timber fibres |

Use the screen footprint from `fwidth` to fade fine detail. Darken wet banks
and reduce roughness around the coast, brook, pools and waterfall spray.
Keep the contact shade baked into the ground under trunks and lamp shoes.

### Stone, timber and foliage

The quarry generator cuts tilted courses into irregular rock outlines.
The fault closes towards one shoulder. Recessed beds carry baked occlusion
and exposed upper planes support patchy, muted moss. Place soil, smaller
stones, clover and fern leaves at the base. Lanterns use stepped ashlar,
dark lower joints, bronze collars, iron brackets and lengthwise oak grain.
The lantern glass remains at the surveyed light position.

Build crowns from tiers of closed lobes, folded shoots and hanging sprays.
Blend normals from each lobe and the enclosing crown to wrap sunlight over
the branches. The shader adds cool interior colour, olive or blossom tips
and backlit transmission. Both the depth and colour passes apply the leaf
cutout. This prevents a transparent corner in the colour pass from covering
a visible surface behind it. Cinema moves the original atlas sampler from
binding 0 in the depth pass to binding 33 in the material pass. Use that
same sampler in both passes. Sampling alpha with the anisotropic detail
sampler can reject the colour of an already accepted depth fragment,
leaving black pinholes. Flared roots meet shaded soil and low flowers.

The island nursery retains both scenes and all 1,209 instance transforms.
The rigid garden pack retains eight named meshes in runtime order, three
material slots per mesh and its embedded maps. Rebuild the tangent frames
after folding the leaves. Both exporters use the shipped kits as inputs.

## Publication and limits

Run these commands from the repository root with Blender 5.3.1.

```sh
blender -b --factory-startup --python-exit-code 1 -t 4 -P tools/blender/build_realistic_botanicals.py -- --mesh --reuse-atlas
blender -b --factory-startup --python-exit-code 1 -t 4 -P tools/blender/build_realistic_botanicals.py -- --nature
blender -b --factory-startup --python-exit-code 1 -t 4 -P tools/blender/build_dawnbreak_v2.py -- --mesh
blender -b --factory-startup --python-exit-code 1 -t 4 -P tools/blender/build_grand_mainland.py -- --art-only
```

The island exporter compares the complete regenerated metadata with the
shipped JSON, then probes the candidate GLB before replacing the live file.
It checks walking and interaction heights within 20 mm. The independent
230 mm footing check measures the depth of stone below the eight plinth
corners. The mainland exporter validates a staged atlas and entrance pack,
requires byte equality with both inputs and publishes only the three chunks.

Keep the 480-byte frame layout and invariant clip positions. Share GLSL
sampling functions to keep the unpacked source length below 100,000 bytes.
At six digits the current build script emits a Rust length literal that
fails the project's Clippy gate. The contact sheet is review material and
stays outside the web distribution.

The Belfry facade remains at `(7.25, 8.25, -23.25)` as specified in ADR-0043.
The client test at `render3d/scene/tests.rs:159` still expects the prior
world's location. The verification record includes the failure on the base
commit and the independent doorway and stand checks.
