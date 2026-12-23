# ADR-0041 - Signature 3D elemental spell VFX and combat SFX

Accepted on 2026-12-23 for Wave 36 Track 1, T-042. Extends
[ADR-0039](ADR-0039-tactical-hover-preview-breadcrumbs-and-combat-juice.md)
and [ADR-0037](ADR-0037-wakfu-fight-camera-and-dungeon-ux.md).

```decision
status: accepted
```

## Decision

Use one list of accepted spell contacts for WebGPU, WebGL2 and the Full
tactical overlay. Generate the geometry on the GPU. Schedule a short chord
of local WebAudio buffers on the same frame as the contact. The room still
owns every hit, displacement and status. This decision changes presentation
only. It adds no protocol field, Rust dependency, simulation clock or asset
request for spell sounds.

## From the receipt to the screen

A cast uses the existing wind-up and projectile clock. Its first contact
supplies the affinity. A movement or another cast ends that lookup. A
public Way has a spell ID and aim in the receipt. A local kit action has
the selected slot. A peer's ambiguous legacy spend gives a neutral hit.
After release, the tangent of the flight arc turns the comet, wind blade,
leaves or pearls toward the target. Each wake follows the same arc.

The field named `Burst.tint` carries the affinity plus one. The older
`Burst.element` records a reaction sampled before the target consumes its
status. Both travel to the shader so a dry Gale still reads as wind and a
wet Gale can also arc. Push and pull share the same event. Subtract the
confirmed start from the landing to recover the signed travel axis. A
subsequent collision has its own neutral contact.

For area spells, read the clipped rows from `sim_core::preview_cast` on
the previous snapshot. This is the same walkability and line-of-sight
calculation used for hover. A floor contact carries no damage and produces
no number. Each recipient still gets its own reaction. The queue keeps a
single 55 ms pause after the last contact of a heavy cast, including the
remaining floor cells. Damage, shield absorption, the existing lens lift
and audio start at landing. If a newer receipt overtakes a projectile,
finish the old contacts against the old poses first. On a room change,
drop any unplayed contacts before the next roster reuses those IDs.
A lethal hit or tick immediately followed by defeat on the same actor
shares one flare. Keep the two records for numbers, voices and audio.

## Bounded frame data

The two renderers borrow the same frame-local array. Keep up to two active
shots, then take the newest visible contacts up to 64 rows. VFX expire at
650 ms while the combat numbers retain their separate 1.1 second lifetime.
The seventh WebGPU submit slice is independent of the 480-byte
`FrameUniforms`. The `combat_fx` lane stays at byte 464.

| Instance byte offset | Four float32 values |
| --- | --- |
| 0 | Origin in metres, then age divided by 650 ms or flight progress |
| 16 | Direction or projectile destination, then an exact integer tag |

| Tag bits | Meaning |
| --- | --- |
| 0 to 3 | `Impact` in declaration order, 0 to 13. A flight uses 14. |
| 4 to 6 | Neutral 0, Solar 1, Tide 2, Gale 3, Root 4 |
| 7 | Heavy contact |
| 8 | Shield absorbed some of the hit |
| 9 to 11 | Reaction style, or the hostile marker for a flight |
| 12 | Reduced motion |

WebGPU checks the rows before uploading them to one lazily allocated
2,048-byte vertex buffer. Quality changes reuse it. Retirement destroys
it. Empty frames submit no draw. One instanced triangle list covers the
longest occupied range in the batch, up to 128 quads per row. Unused
parts degenerate to points. A batch of just floor marks needs six
vertices per row. A batch of flights needs 54.

The native test decodes all 2,240 combinations of kind, tint, reaction,
weight and absorption. The [Lean bit-vector proofs](../../testing/lean-spec/GamingProofs/ElementalContact.lean)
check the two word layouts, including the reduced motion bit. They also
show why replacing any single OR between adjacent fields with XOR leaves
the result unchanged.

WebGL2 reuses the 169-vector sprite uniform bank, with at most 128 vectors
for contacts. Mode 60 issues one instanced draw after the board's depth
bias is disabled. In the native path the opaque Full board would cover
the light underneath. The GL overlay uses
the same depth-tested coverage to attenuate its own color and alpha and
let that light through. It restores the previous blend factors immediately.
Other native views need no second spell draw. Device loss reuses the same
frame rows for visible GL rendering.

## Sun-Ink Cinema

Draw after opaque depth and crowns. Low uses straight alpha and the film
curve. Cinema blends premultiplied scene-linear radiance into H1 before
Kawase bloom and grading. Depth comparisons are less for Low and greater
for Cinema's reversed eye depth. All spell passes leave depth untouched.
The horizontal glyph fits inside a 0.48 m radius on a one metre cell.
High points, arcs and sparks have their own projected positions so bodies
and cover occlude them.

| Contact | Readable shape and motion |
| --- | --- |
| Solar | An amber pillar, rotating carved brass ring and rising coals |
| Gale | A directional ivory crescent and cyan coil, with travelling rings for displacement |
| Root | Five hooked, three-sided thorns with scored wood, jade tips, cracked soil and sap |
| Tide | A curled cerulean surface, foam, expanding caustics and ballistic pearls |
| Heavy, backstab or defeat | A crimson and gold flare that holds through hit-stop, forward chevrons and sparks |
| Guard or absorption | A faceted translucent hex shell with a travelling rim |
| Heal | Twin rising gold and green ribbons above a warm flower sigil |
| Blink | A fading upright echo at departure, then the arrival flash 260 ms later |
| Area and ticks | A cross on each covered cell, or flame, bubble, diamond and crossed marks for burn, poison, root and tackle |

The existing media-query listener suppresses flight and camera motion when
reduced motion is requested. Draw only the first quad of each contact,
freeze its geometry and rotation and envelope its opacity once. The same
stroke can carry a defensive hexagon or a directional chevron.

Keep the shared geometry and pigments in `assets/shaders_wgsl/spell_fx.wgsl`.
Run `python3 tools/wgsl/spell_glsl.py --write` after editing them. The
script replaces only the marked helper sections in `fx.vert` and `fx.frag`.
The native entry points own uniforms, instance indices and color output.
The shader gate checks the mirror, every position invariant and the frame
layout before compiling all assembled programs with Naga.

## Sound and lifetime

At a trusted gesture the existing mixer builds ten mono 24 kHz buffers.
They occupy 401,284 bytes. Casts pair a short rise with the element.
Contacts combine brass harmonics, filtered wind and a snap, staggered wood
cracks or a wave and rising drops with the matching tactile cue. A shield
rings, a heal arpeggiates, and a heavy hit starts a descending bass punch.

The impact word is a union of kinds in bits 0 to 13, affinity bits 14 to
18 and a heavy bit at 19. Absorption also sets Shield. This makes a cross
sound once while preserving a simultaneous heal and ward. A public blink
uses the cast cue from its wind-up. A standalone teleport plays it on
departure. Both play one arrival chord.

The mixer schedules all layers against one `currentTime`, without waiting
for the music catalog. When the sum of layer gains exceeds one, scale the
chord together to preserve the balance and leave headroom for the
transient. Each start has its own source and gain under the existing
16-voice cap. Mute, zero volume and teardown cancel pending recorded
cues and stop active sources.
Suspended contexts drop contacts. Older named cues still work.

Run `node tools/audio/preview_elemental.mjs` to hear a ten-second sequence
in `target/vfx/wave36_sfx_preview.wav`. It plays the four casts and their
impacts, then Shield, Heal, Heavy Backstab and Blink in sheet order.
The offline mix uses the production buffers, rates and effects bus gain.
It omits music, room ambience and device playback latency.

## Verification and limits

[Contact sheet](../../assets/runtime/textures/wave36_vfx_preview.png) |
[Gate receipts](../tracker/t042-verification.txt)

After `just wasm-build`, install the offscreen tools locally with
`npm install --prefix target/tools --ignore-scripts --no-save webgpu@0.6.2 pngjs@7`.
Run `node tools/wgsl/vfx_preview.mjs` on a Metal host with ImageMagick 7
and the macOS supplemental fonts. `VFX_TOOLS` can select an existing npm
prefix. Use `--verify-only` for full resolution checks without writing PNGs.
`--swap-sizes` checks Low at 4K and Cinema at 1080p without replacing
the sheet. `--quick` uses source WGSL and 720p targets for iteration.

The harness exercises the published render graph with a procedural slate
board, the shipped Aegis Warden and matched frame times. It samples scene
depth, HDR radiance, bloom and final color, then lays out the centre crops.
The sheet stays outside the release inventory.

Run `node tools/wgsl/vfx_preview.mjs --replay` to test the published WASM
against the recorded battle on Dawn Metal. It plays a heavy Solar cast,
waits for the last contact to fade, then repeats with reduced motion.
For each preset it starts three fresh games. One omits the spell draw
and two include it. Matching frame numbers keep the shadow cascades and
camera history in step. The check compares all seven input slices and
the depth attachment, measures visible color changes, verifies both
sound words and checks that the two lit frames agree.

The replay uses Low at 1080p and Cinema at 4K. The separate stage can
drive either renderer at either resolution. Live Low and WebGL2 retain
the existing four-million-pixel canvas budget. Cinema selects its own
output size from the viewport and device pixel ratio. Antigravity owns
live browser timing, compositing and audio listening on target devices.
