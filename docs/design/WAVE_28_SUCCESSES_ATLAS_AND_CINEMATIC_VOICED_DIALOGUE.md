# Wave 28 | Gilded Successes, the Atlas and the speaking cast

**Solvane · Gilded Atelier · Worker 28-Design · 21 December 2026**  
**Decision requested** Approve 28A for the shared windows and navigation, then gate 28B on one Elder conversation, a measured binary delta and a voice with suitable distribution rights.

Give a player three connected experiences. Claim a victory and wear its title. Find the next encounter without losing the trail. Hear why the person at the end of that trail cares. Carry the same brass relief, portrait scale, confirmation seal and reward order through all three.

## Try the 1440 × 900 plate

The companion file is `proposal_wave28_successes_map_dialogue.html` in the external `ui_proposals` directory. Serve that file as the index on `127.0.0.1:4205` and map its five root-relative image URLs to the project root. Opening a local file directly will resolve those URLs against the filesystem root. No remote font, audio download, library, authentication or live game connection is required. The world and cast sheets live directly in `/assets/runtime/` on this checkout. Only the three atlases live in `/assets/runtime/textures/`. The plate uses these actual locations.

| View | First experiment | What should change |
|---|---|---|
| U · Gilded Successes | Claim Silence the Bell-Archon. Select Archon-Breaker. Open Monsters & Families, inspect the fourth check, then use Claim All. | 460 becomes 495, then 560. Three available seals become two, then zero. The equipped title stays visible at the upper right. |
| M · Cartographic Atlas | Zoom over the mill, drag, select a crimson paw and set a pin. Toggle territories. Try the violet Brook Waystone, then Valdoria and its sealed islands. | The pin keeps its ground position. The player and compass move together on travel. A locked stone offers a pin. A sealed island gives a reason and cannot move the player. |
| D · Elder Bellkeeper | Play Line or select Chimes. Ask why Lyra was chosen. Accept, ring the bells in the wrong order, ask for a hint, then answer high followed by low. | The Elder remembers the choice. Only a correct answer exposes Turn in quest. Replay, subtitle speed and listening time never grant an item. Escape leaves and Speak resumes. |

The showcase starts with a fictional score budget, ten sample cards, two independent map positions, illustrative travel and a new side tale, **The Unstruck Bell**. D is a showcase shortcut only. Reload resets the examples. The illustrated Elder is a clipped Cycles still with an original mouth aperture and eyelid overlays. The chime meter follows the scheduled notes. Local synthesis uses speech events and a procedural beat approximation because it has no decoded clip here. Production uses a real deforming mesh and an offline track. No animation, generated voice or camera change was added to the game.

## Clean-room evidence

**Question.** How can a player distinguish completion from collection, see what is worth crossing the map for, and resume the same journey after dialogue?

Read the [approved craft study](ANKAMA_COMPOSABLE_UI_CRAFT_STUDY.md) and [earlier benchmark](ANKAMA_UI_UX_BENCHMARK_STUDY.md). Inspected installed packages as files only. No reference client launch, screenshots, runtime hooks, source decompilation, extracted files, pixel sampling, proprietary strings, fonts or other reference media in either deliverable. The reference clients inform hierarchy and density only. The conversational reference is the feeling of turning from an open world to face a speaker. All writing, ornament, layout and interaction design here are original to Solvane.

### Inspection receipt and interpretation

Local paths below start at `~/Library/Application Support/Ankama/Games/`. REA 7.1.0 at `../rea` ran through its source modules in memory with Node 22.22.0 and TypeScript 5.9.3. No installer or analyzer export ran.

| Evidence | Measured result | Design consequence |
|---|---|---|
| D1 · Dofus 3 Unity, `dofus/Dofus.app/Contents/Resources/Data/StreamingAssets/aa/StandaloneOSX/uielements_assets_all.bundle` | REA `unityfsFormat.ts` returned UnityFS v8, 17,694,665 bytes matching disk, compressed block table 2,660 bytes, decoded 6,383. An in-memory LZ4 metadata reader counted 624 blocks, a first serialized file of 15,896,664 bytes, 695 visual-tree and 1,183 style records. | Measure structures separately from styles. Reuse one frame and distinct row templates. |
| D2 · Achievement layout family in D1 | Seven visual-tree names matched the achievement concept. Within those seven, point markers occurred in four records, trophy in two, reward in two, objective in two, progress in two, checkbox in three, search in three and filter in two. A 40,600-byte tree combines point, reward, objective, progress, checkbox, filter and list markers. | Put the trophy total outside the scrolling results. Keep objective state and reward state visible on the same card. |
| D3 · Navigation layout families in D1 | Seven map and eight cartography name matches, overlapping. A 70,436-byte tree has zoom, filter, category, tree, checkbox, quest and dungeon markers together. Three cartography records carry tooltip markers and one has a drag marker. Of two travel-family trees, one combines list, search, filter and teleport indicators. | Expose layers and eligible destinations together. Preserve transform on inspection. Keep travel separate from selecting a marker. |
| W1 · Wakfu, `wakfu/contents/gui_jar/gui.jar` | REA `zipEndOfCentralDirectory.ts`, `zip/zipCentralHeader.ts` and the binary reader walked 22,940 of 22,940 entries and exactly 1,721,314 directory bytes. Python read only image dimensions from the first 18 TGA or 24 PNG bytes. | Choose distinct source sizes for rewards, discovery emblems and compact indicators. |
| W2 · Achievement, characteristic and title families | Of 586 achievement TGA entries, 444 are 42 × 42, 113 are 752 × 206 and 15 are 303 × 48. Of 24 reward entries, 12 are 32 × 32 and nine are 64 × 64. Of 46 characteristic pictograms, 45 are 22 × 22. Title-related English and French filename matches include 64 × 64, 40 × 40, 137 × 58 and three narrow slices. | Use a readable title chip next to a small mastery emblem. Reserve large decorated art for a feat or a named opponent. |
| W3 · Compass and minimap families | Nineteen compass TGA entries include eight 34 × 34 and seven 48 × 48. Five minimap entries include two 32 × 32, one 8 × 8, one 351 × 166 and one 20 × 240. | Separate the clickable control, the radar dot and the decorative surround. A dot never has to carry an entire portrait. |

Counts use case-insensitive name families, then count a marker at most once per record. Families can overlap. A substring may be incidental. In D2 the explicit category and claim probes both scored zero. The map zoom match and drag match need not represent the same control. The Dofus trees do not establish the U binding, claim semantics, territory visibility, precise marker interactions or off-screen compass behavior. Wakfu filename and theme probes for mastery, its unaccented French equivalent and badge returned zero direct matches. Characteristic and title sizes are proxies only. The mastery treatment, tree, bulk claiming, panning rules, beacon and compass geometry below are design decisions. No native interaction or active theme is inferred from package contents.

## Shared Atelier construction

Follow Proposal 1 in [the workspace study](ANKAMA_COMPOSABLE_UI_CRAFT_STUDY.md). The full-screen plate uses its own switcher. Shipping inspection windows retain the existing command strip and window manager in `crates/client-web/static/js/ui/atelier_wm.js`. Extend registration for inspection panes, keep transactions blocking, and retain combat-result priority. Reuse the same event bus, item previews and read models. No second workspace or parallel writer.

| Surface | Construction at 1× |
|---|---|
| Metalwork | Fixed 45 px mirrored corner ornaments, 2 px specular rail, 3 px dark return, 1 px inner brass hairline. Stretch the intervening edges only. Add three fine diagonal highlights across the long rail. Use a single diamond joint at its midpoint. |
| Enamel | Matte `#0e222c` reading surface and `#06131c` recesses. Selections use `#185053` with a mint leading edge. Keep parchment on the chart. The backdrop may blur, the text well stays opaque. |
| Text | System Georgia or serif for 24 px names and 32 px showcase headings. Native sans at 14 to 16 px for controls and objectives, tabular figures, 11 px uppercase eyebrows. Ivory `#f8edda`, secondary `#b8ced0`, gold `#f6d18b`, mint `#8cf0d7`. The study computes 14.11, 9.95 and 11.23 to one respectively for ivory, secondary and gold on enamel. |
| Action | Outline secondary controls. Give irreversible confirmation a convex gold bar, stamped rosette and verb. A checked square, striped depletion bar, lock or dot always supplements hue. Focus is a solid 2 px ivory outline outside the visual edge. |
| Art | One recessed square per Cycles reward. Base sheet 4 × 4, equipment 4 × 8, monsters 4 × 6. Source cell 256 px. Scale background to columns × 100% and rows × 100%. Each position is index divided by count minus one, as a percentage. Use catalog cell metadata in production. Never stretch a whole atlas into a slot. |

### Carry the system into K, B and the workshop

Use 45 px handles in live windows, 16 px margins, 12 px gutters and 44 px touch targets. Hover or focus reveals detail, click pins it, Escape clears the top inspection before closing its parent. A second click never silently spends currency. Reflow below 1100 px into one indexed drawer and one detail page with Back. Respect reduced motion, keyboard navigation, locale expansion and game IME guards.

| Window | Exact composition and state |
|---|---|
| K · Spellbook | 1016 × 644. Within 984 px place 196 px for element and utility filters, 434 px for the learned kit and 330 px for detail. Three columns of 138 px with 10 px gaps hold twelve cards. Give a 48 px circular painting to each spell. Align AP, MP and LP costs beneath the name. Keep range, area, line of sight, cooldown, cast cap and combination in that order. Reuse `ui/deck.js` detail and selection. A numbered deck well shows the tentative swap. Only confirm applies it. |
| B · Encyclopedia | 1080 × 658. Use four 40 px high tabs for Bestiary, Items & Panoplies, Professions & Recipes, Zones & Dungeons. A 276 px searchable column feeds a 760 px dossier across a 12 px gutter. Pair 42 px portrait rows with one 116 px boss relief, level band, family progress, elemental symbols, drops and Locate. Reuse `ui/encyclopedia.js` and `ui/bestiary.js`. Unknown entries have a silhouette and discovery hint. Locate focuses a known habitat without walking. |
| Artisan Workshop | 980 × 626. Inside 948 px place job rail 200, recipes 360, order 364, separated by two 12 px gutters. Give profession rank a brass arc and MAX text. Reserve 48 px ingredient wells, an 80 px output and a pinned cost footer. Show owned, reserved, needed and remaining amounts next to the recipe. Preserve `ui/workshop.js` protection of Q0.4 samples. Disable the seal on shortfall, wrong station or an outstanding order. Refresh wallet and job only from a confirmed craft. |

These treatments require **0 extra WASM bytes** when built as HTML, CSS, JS and existing catalog art. Keep new production files under 450 lines each. The much larger standalone demonstration lives outside the repository. No Wave 27C source, tracker, asset, generated output or runtime file changes are part of this design.

## 28A | Successes

**Geometry.** At 1440 × 900 the plate starts at (112,106) and measures 1216 × 725. A 74 px ceremonial header spans a 326 px left rail and the card list. Keep the 200 px score medallion and title control stable. The right side fits three 173 px cards separated by 12 px before scrolling. The live variant uses the compact handle, keeps the console reachable and remembers category, filter and scroll independently.

1. **Read the ring.** Fill clockwise from north by confirmed points divided by the sum of available point values. Show the fraction and percentage. A zero denominator renders an empty ring and an unavailable label. Gold indicates collectable value. Mint checks indicate completed objectives. Neither changes the score until the receipt.
2. **Choose a title.** Start with Dawnbreak Initiate. Preview Archon-Breaker and Bell-Keeper’s Chosen as locked choices with their granting card. Unlock, then explicitly equip. Leave the current title alone on claim. A showcase change affects Lyra's nameplate only. Offer a local preference per character for self-display until an authenticated owner-checked cosmetic selection and public snapshot field exist.
3. **Filter without losing context.** All categories, Exploration, Monsters & Families, Dungeons, Professions and Act I Chronicles. Map the server keys `combat` and `chronicles` to Monsters & Families and Act I Chronicles respectively. A disclosure opens Claimable, In progress and Claimed counts. Label the gold dot for assistive technology. Count each achievement once. Claim All always names the global ready count, including other categories.
4. **Read a card.** Left, a cut brass circular frame with category engraving or boss portrait. Middle, category, plain-language feat, read-only objective checks, XP, Sunmarks, item art and title badge. Right, fixed point value and one of progress, Claim Reward, pending, retry or stamped receipt. Briar-Thorn Brood tracks Thorn-Wisp, Thorn Sprout, Briarback and Thorn Stalker, one distinct species per box. At 3/4 name the missing species and offer B or Locate when known.
5. **Confirm.** After a new receipt, depress the seal for 90 ms, stamp for 180 ms, then settle the ring over 650 ms. Keep focus on the next ready row or the active filter. Make one live announcement with totals and unlocked titles. Reduced motion swaps states immediately. Never play a second fanfare for a duplicate receipt.

**Live data boundary.** `crates/server-db/src/achievements.rs` defines 23 rows totaling 470 points, XP at twice the points and Sunmarks at parity. `crates/server-zone/src/auth_http/discovery.rs` totals claimed rows only. `ui/achievements.js` already reads the authenticated list and single-claim route. Use those values in production. The expanded cap, new titles and Cycles item drops are showcase content. The present achievement response has no per-species checklist or item grant. Render only supported evidence until a schema-tested extension supplies both objective IDs and progress, and a server transaction grants the advertised items. No fabrication from an inventory count.

**Claim All protocol.** Snapshot eligible IDs in catalog order where `unlocked_at != null && !claimed`. Capture character, visit and view revision. Feed one at a time through the existing character queue and `POST /api/achievements/claim` with character and achievement IDs. Validate the returned IDs, claimed flag and character sheet. Distinguish `newly_claimed` from an already-paid receipt. Serialize wallet updates. Re-read `GET /api/achievements?character_id=…` for the canonical total and titles instead of adding a duplicate. Stop at disconnect, session change or ambiguous response. Reconcile before resuming the outstanding set. Show confirmed and unresolved counts. Close cancels unsent work and never blocks on a write. Reopening pulls fresh data. This is a sequence of individually atomic claims.

## 28A | Cartographic Atlas and compass

**Composition.** The plate places a 1070 × 746 chart at (42,99) and a 262 px HUD column across a 24 px gap. The inner map is 1040 × 546. The island uses Solvane's elevated sky sanctuary crop, a quiet survey grid, an original compass rose and a dashed gold route. Valdoria uses an original ink coast, two surf contours, cedar and ridge marks, rivers and small roof symbols. Ring the coast with parchment seals for **Vaelen-Koi**, **Coralis Canopy**, **Rimehold** and **Chorus Rift**. Each bears a separate motif, respectively a fish, canopy, split peak and fissure. Seals explain the lock and never create a route.

**Two coordinate systems.** The demonstration uses authored illustration coordinates, 0.17 m per island pixel and 1.5 m per continent pixel. Treat those distances as samples. The production overlay uses the real terrain and projects every feature through the same transform as the player. Keep one world-space record per pin with space, zone, X and Z in metres. Use separate view transforms per chart. Never infer a route from a picture.

| Production source | Forward transform into authored chart units |
|---|---|
| Dawnbreak, `ui/island.js` and `zone_view.rs` | `u = 840 + 10x`, `v = 740 + 10z`. Use the 1680 × 1480 island viewBox and current terrain metadata. |
| Mainland, `ui/atlas.js` | `a = 540 + 30x`, `b = 1040 + 30z`. Then `u = 841 + 0.51a - 0.58b`, `v = -48 + 0.32a + 0.362b`. This last step is the enclosing atlas transform. Do it once. |
| Shrine, `ui/atlas.js` | `u = 1260 + 53x`, `v = 300 + 53z`. Keep the interior map isolated. Respect `readZone`, `local_map_id` and `shows_world_atlas_toggle`. |

For a mainland click subtract (841, -48), multiply by the inverse of the two-axis matrix with determinant 0.37022, then undo the offsets and scale. Alternatively use the inverse SVG screen CTM of the actual ground group, including CSS scale and letterboxing. Apply each inverse once. A quick test maps world (0,0) to (513.2,501.28) on the continent. Reject non-finite results. Report rounded planar distance `hypot(goalX - x, goalZ - z)` in metres in the same space. For another space, name the next reachable pier, arch or doorway. Never present straight-line distance as path cost.

**Gesture model.** Primary press records the map point. Beyond 5 CSS px capture and pan without setting a pin. Clear on cancel or lost capture. Let `p` be the cursor relative to the chart, `t` its translation and `s` its scale. Zoom about `p` by setting `t' = p - (p - t) × s'/s`. Limit from 1× to 3.8× with 1.25× steps and ease for 190 ms. Clamp translation to cover the viewport. Keep markers constant size. Offer plus, minus, reset, arrow-key panning and Enter at the crosshair. Provide two-finger pan and pinch on touch in production. Clicking blank ground sets or replaces the cyan pin. Set Waypoint does the same on a card. Clear removes only that pin. Neither command moves the character.

| Layer | Mark and behavior |
|---|---|
| Quests | Eight-point light around a gold star, 1.9 s expanding halo, solid outline with reduced motion. Locate reveals the layer and centers the objective. Read the selected journal target. Walking remains an explicit separate action through `ui/navigation.js`. |
| Waystones | Violet crystal, attunement, destination, lock reason or Fast Travel. Place the same authorized `warp0`, `warp1` or `warp2` action in the card. Preserve the existing handler and disabled state. |
| Workshops | Mint hammer, job, output preview and station requirement. Link to the recipe index without pretending the player is at the station. |
| NPCs | Gold bust, role and next available step. Locate from a distance. Talk only within interaction range in production. |
| Monster Territories | Translucent hatched crimson areas, dashed boundary, diamond pack mark. Card shows level band, family and up to four 48 px named portraits. Use published habitats and visible patrol positions only. Remove stale packs on zone change. |
| Dungeons | Bronze arch on plum, level band, prerequisite, group guidance, boss portrait and entrance. Separate entrance visibility from admission. |

Hover or focus previews a card on the opposite side of the pointer. Click or tap pins it until Escape, Close or replacement. Keep a bridge delay for crossing to the card. Never consume a blank-ground click under a control. Cluster crowded marks under a numbered disk at low zoom. Give the player and tracked star priority. Retain the last filters per local character. Restore focus to the originating marker or list row after inspection.

**Travel authority.** The plate gives the island two illustrative unlocked stones for testing. Live `world_state/travel.rs::can_warp` requires online mainland play, another attuned region, no pending trip and no boarding. `hud/map.rs` already exposes availability. Respect combat and overlay guards too. Keep the Dawn-Skiff at Sky-Pier for the island crossing, with the existing boarding flow. A locked stone explains discovery. A requested trip shows pending feedback until an authoritative transition. On rejection restore the previous center, focus and destination. Claiming, tracking and walking never smuggle in a travel intent.

### HUD instrument

Anchor the north-up octagon at top right. At 1× use 260 px across, a 212 px clipped aperture, dark undercut, brushed outer rim, thin inner highlight and four aqua corner jewels. Center the player at the origin. Draw a white direction pointer over a translucent facing cone. Place N, E, S and W outside the pip mask. The lower rail has M, minus, plus and quick filters. Quick filters edit the same set as the main layer bar. The radar radius changes independently of map zoom.

Use world deltas, with east +X and north -Z. Scale by pixels per metre to get `d = (dx, dz)`. For an octagon with usable apothem 89 px compute `r = max(abs(dx), abs(dz), (abs(dx) + abs(dz)) / sqrt(2))`. Draw ordinary pips only inside. For an outside tracked goal place the arrow at `center + d × 89/r` and rotate from north by `atan2(dx, -dz)`. At zero distance say Arrived. Avoid normalizing a zero vector. A cyan personal marker yields to the gold objective on overlap. Use an amber circle, teal square, crimson diamond and luminous star even in monochrome. Reduce motion removes the pulse. Keep a short textual bearing and metres next to Locate.

Reuse the player marker and current listener transform, with a single world-to-radar projection shared by player, visible packs, NPCs and goal. Update only transforms on motion, redraw static terrain on zone or radius changes, and suspend inspection work while hidden. Never run one timer per pip.

## 28B | Speaking to the Elder

**Direction.** Let the last note of the field music hang as the Elder turns. Sunlight catches the brim. His eyes settle before he speaks. Leave enough quiet after the line for the player to choose. The close framing and direct response evoke classic first-person RPG conversations while the island remains live.

### Camera and performance

1. **Enter.** `ui/dialogue.js` resolves the actor, beat and quest. Capture a conversation token, site, character, visit, zone, input owner and previous camera exactly once. Lock local locomotion and camera orbit. Keep snapshots, safety UI and the room clock running. The live `discovery.rs::focus_speaker` blends 65% toward the site. `camera.rs::dialogue` sets 5.1 m distance, 0.27 rad pitch and a 1.1 m lift. Retain this wider framing as fallback when no trustworthy face anchor exists.
2. **Frame.** Author eye midpoint, crown, chest, shoulder span, forward and prop extent for each cast rig. Aim the camera from the player's side, 22 to 30 degrees off the NPC forward axis, lens at eye height. Ease NPC torso toward the player along the shortest yaw, leaving the head to finish the last 8 degrees. Project eyes near (35%, 40%) and keep the shoulder silhouette clear of the right-hand choices. Use the existing 34 degree vertical FOV. A 1.08 m vertical crop gives `distance = 1.08 / (2 × tan(17°))`, about 1.77 m. Adjust for headwear, aspect and near-plane clearance. Offset projection to preserve the eye line. Check both shoulders and staff against the frustum.
3. **Move.** Sample once per render frame from the captured pose, with `t = clamp(elapsedMs / 450, 0, 1)` and `e = t³(10 - 15t + 6t²)`. Interpolate focus, distance, shortest yaw and screen offset. Snap to the exact endpoint at 450 ms. Suspend the existing exponential follow on the owned channels to prevent double easing. Sweep toward the target and shorten the arm if occluded. If the face or lantern clips, use the other shoulder, then the field view. A quiet CSS vignette darkens edges without a new full-screen render pass.
4. **Act.** Settle gaze by 300 ms. Give the initial greeting a 3 degree nod over 380 ms. Lift the brow 2 mm on a question, tilt 4 degrees toward the reply, close lids for 60 ms and reopen over 95 ms every 3.8 to 5.6 seconds using authored beat offsets. On emphasis pivot the staff with the right hand by at most 5 degrees. Keep the grip closed. Add these poses to idle after locomotion, then apply head and jaw in parent order. Never rotate server transforms or couple gameplay to speech.
5. **Leave.** On close, defeat, combat start, site loss, disconnect, new zone or logout, invalidate the token before awaiting anything, stop the voice, reset the jaw and release input. Existing release uses `focus_speaker(255)`. Release ownership even if battle now blocks ordinary focus changes. Restore the saved view over 300 ms only if the same camera owner and zone remain. Combat takes priority. Reduced motion keeps the field camera and removes head sway, vignette movement and automatic zoom.

### Blender 5.3.1 to WebGL2

The installed Blender application declares 5.3.1. A read-only GLB header and skin inspection found one 24-joint Elder skin in `dawnbreak_cast_pack.glb` and three 24-joint actor skins in `act1_cast_pack.glb`. Head is slot 5, HandR is 14 and CloakTip is 23. None has a Jaw. The latter pack contains Bridge-Keeper, Tide-Cantor and Root-Warden plus three enemies. Harbor Master, Forge Artisan and Cloister Archivist need explicit cast bindings and authored faces before 3D close-ups. The art sheet proves no extra rigs.

**Preferred production path.** Author a real Jaw in the Blender source and bake its rigid vertex membership to a spare component of the cast attribute. This leaves the standard 24-slot runtime hierarchy intact. The cast path in `glb.rs` reads rigid joint indices, and `render3d/world.vert` reads `a_joints.x`. The hero path in `render3d/hero.vert` uses four influences and a 24-matrix palette. Do not repurpose hero weights, append an unchecked 25th index, or overwrite a cloak bone.

1. Work at metre scale with applied mesh transforms and neutral head pose. In Edit Mode parent an unconnected deform bone named `Jaw` to `Head`. Put its head at the midpoint between the two jaw hinges below the ear line. Point the tail at the chin. Align the hinge to the left-right axis and lock translation and scale. Check local axis sign after converting Blender Z-up to the runtime Y-up, forward -Z convention.
2. Model a shallow dark mouth cavity under the moustache. Separate the lower lip, lower teeth, chin and short central beard tuft. Weight the rigid lower group 1.0 to Jaw. Keep upper teeth, upper lip, eyes, moustache, side beard and hat on Head. Hide the seam in the lip fold. Test closed, half and wide poses at 0, 6 and 12 degrees. Rigid visors can use a separate lower plate on the same hinge. Keep an unbroken rim at rest.
3. Export a staging GLB with transforms, normals, vertex colors, skin and custom anchor metadata. In the **cast-only** packer remap Jaw vertices to primary Head index 5. Store a binary jaw flag in the otherwise unused second joint lane with zero second weight. Preserve valid joint indices and normalized weights. Require the loader to preserve that byte and assert all other lanes are as expected. Keep source Jaw and hinge data in the authoring manifest. Validate named roots, mesh ordering, rigid staff and bind pose. If export or packing loses the bit, fail the asset test.
4. Use one `u_mouth_open` scalar clamped to [0,1] and the actor's rest-space hinge. Before the common head turn, rotate position about the hinge and rotate the normal by the same angle. For forward -Z, the column-major rotation in `stroll.glsl` gives `y′ = cos(a)y + sin(a)z` on the YZ pair. Use a positive angle to lower the front edge. Apply identical deformation in depth and color where the cast casts shadows. No CPU vertex writes, new animation clip per line, second portrait renderer or global mouth motion.

Illustrative shader fragment inside the cast branch. Here `h` is the exported hinge in model space and `swivel` is the existing 2D rotation helper. A test must check the sign and units on the exported mesh.

~~~glsl
if (joint == 5 && a_joints.y == 1.0) {
    mat2 r = swivel(0.20944 * clamp(u_mouth_open, 0.0, 1.0));
    p.yz = h.yz + r * (p.yz - h.yz);
    n.yz = r * n.yz;
}
~~~

**Binding.** `scene.rs` currently assigns Elder mode 16. Mainland actors in `scene/chambers.rs` use mode 7, also shared by enemies. Gate the shared deformation by the resolved talking draw, never all mode-7 models. Keep per-speaker hinge and expression cues in the static JS cast manifest. Pass a compact numeric pose to the existing frame boundary before drawing, no JSON or string work in Rust. Reuse an existing uniform upload shape where practical. Zero for every non-speaker and on every exit. Validate missing lanes, unsupported actors and a stale site by falling back to neutral. Budget the shader, bridge, active-actor check and reset together. The source length alone cannot establish the binary delta.

### English voice production

**Keep the voice master replaceable.** Lock each line to a stable speaker ID, quest or ambient node ID, beat, locale and text revision. Store pronunciation overrides separately from the visible subtitle. Direct the actor on intent and breath before processing. Save a dry master so retiming, language changes and mix revisions do not touch gameplay.

| Source | Strength | Limitation and decision |
|---|---|---|
| Installed macOS voice via `say` | Fast local scratch reads and consistent timing once a take is frozen. No runtime synthesis dependency. | Enumerate voices and audition the actual installed quality. Availability by name does not establish neural quality or permission to redistribute. Keep synthesized masters local until the voice and use are cleared. |
| Recorded or licensed neural performance | Direction, reliable names and retained line-specific timing. | Requires casting and rights review. Substitute before release wherever a system voice is unsuitable. Rebuild the clip and envelope together. |
| Runtime local speech synthesis | Immediate audition of the standalone story without an extra file. | Voice list, delivery and boundary events vary. Restrict demonstration to local English voices. Never rely on it for shipped timing. |
| Harmonic chimes | No language dependency or voiced download. | A musical performance of cadence, with localized text carrying meaning. Use for voice-off, missing or unsupported clips, and locales with no approved dub. Master mute always means silence. |

These are **audition settings**. The seven English voice names appeared in the local `say -v '?'` list. Select an installed enhanced or neural rendition where exposed and appropriate. Log the actual voice identifier, OS build, speaking rate and engine revision. Keep timbre adjustments restrained.

| Role | Starting voice and words/min | Pitch, warmth and space | Delivery cue |
|---|---|---|---|
| Elder Bellkeeper | Daniel · 142 | -1 semitone, +2 dB at 210 Hz, two quiet hall taps | Let the question breathe. Lower the staff before the answer. |
| Bridge-Keeper | Rishi · 158 | -0.5 semitone, +1 dB at 250 Hz, short stone reflection | Crisp count, then watch the crossing. |
| Tide-Cantor | Moira · 138 | +0.5 semitone, +1 dB at 300 Hz, soft 55/98 ms return | Hold a vowel through the turn toward water. |
| Root-Warden | Karen · 134 | -1 semitone, +2 dB at 190 Hz, dry grove | Pause before the name of a plant. |
| Harbor Master | Aman · 166 | 0 semitones, +1 dB at 230 Hz, open air | One breath per departure instruction. |
| Forge Artisan | Fred · 152 | -0.75 semitone, +1 dB at 180 Hz, 28 ms shop tap | Put the beat on the material. Mute hammer hits under the cost. |
| Cloister Archivist | Samantha · 146 | -0.5 semitone, +1 dB at 280 Hz, 42/84 ms return | Soft consonants, precise proper names. |

**Offline recipe for a future build host.** Check `say -v '?'`, `ffmpeg -version`, `ffmpeg -h encoder=libopus` and required filters first. On this Mac the Homebrew FFmpeg 8.1.1 executable failed before startup because it expects `libx265.216.dylib` and the installed library is revision 224. Use a matched, pinned toolchain for production. No package repair, voice export or Opus encode was attempted as part of this proposal. Encoder options and filter syntax were checked against [FFmpeg documentation](https://ffmpeg.org/ffmpeg-all.html) via Context7.

1. Process isolated UTF-8 lines from a controlled manifest. Feed the pronunciation copy as a file, with paths passed as arguments. Reject duplicate keys, missing locale text, unapproved voices and silent or clipped takes. Author short lines, usually 2 to 6 seconds, split at a breath before 8 seconds.
2. Downmix to mono at 48 kHz. Set the temporary rate to `round(48000 × 2^(semitones/12))`, resample to 48 kHz and compensate duration with `atempo = 48000 / temporaryRate`. High-pass at 75 Hz, add broad warmth, de-ess only if needed. Retain 50 ms lead and 100 ms tail as authored timing. Use the same time origin for the dry jaw analysis and wet output.
3. For the Elder, try two early reflections to suggest a stone chamber. Use a short original impulse response for a true diffuse hall if the taps sound discrete. Prefer one baked room treatment per line. Normalize the final mix in two passes toward -18 LUFS integrated, with peak ceiling -2 dBTP. Check the decoded result, consonants and perceived level beside music. Avoid normalizing each syllable.
4. Encode mono Ogg Opus at 20 kbps for brief directions and 24 kbps for story lines. Use a constrained variable rate, 20 ms frames, speech mode, clean metadata and versioned filenames. Pin the encoder, decoder and filter versions. Cache the approved PCM by digest because regenerating a system voice across OS releases is not deterministic.

Illustrative Elder processing in a staging directory. The first WAV is the dry articulation reference. The second is the mix input to the measured two-pass normalization described above, whose output is `elder.final.wav`.

~~~sh
say -v Daniel -r 142 -f elder.reading.txt -o elder.aiff
ffmpeg -i elder.aiff -ac 1 -af 'aresample=48000,asetrate=45306,aresample=48000,atempo=1.05946,highpass=f=75,equalizer=f=210:t=q:w=1:g=2' -ar 48000 -c:a pcm_s16le elder.dry.wav
ffmpeg -i elder.dry.wav -af 'aecho=0.90:0.88:43|79:0.085|0.045' -ar 48000 -c:a pcm_s24le elder.mix.wav
ffmpeg -i elder.final.wav -map_metadata -1 -ac 1 -ar 48000 -c:a libopus -application voip -b:a 24k -vbr constrained -frame_duration 20 -f ogg elder.ogg
ffmpeg -i elder.ogg -ac 1 -ar 48000 -f s16le elder.decoded.pcm
~~~

### Reproducible 30 Hz articulation

Define an aperture track, a single open or close degree of freedom. It cannot infer phoneme shapes or rounded lips. Add optional, reviewed closure keys for bilabial consonants. Keep richer phoneme acting as future authoring work.

- Time zero is the first presented decoded sample after container pre-skip. Count `N` mono samples from the decoded reference, including the tail. Compare the dry timeline to the decoded onset. Align any filter delay explicitly. Reject a mismatch over one 1,600-sample frame before publishing. Pad the aligned dry analysis signal with zeros for the reverb tail so a reflection never reopens the mouth.
- For each of `ceil(N / 1600)` bins of 1,600 signed 16-bit samples, pad the last with zeros. Compute `r = isqrt(sum(x²) div 1600)` in a wide accumulator. Floor at 260 and set `ceiling = max(1200, nearestRankP95(r))` across voiced bins above the floor. Reject no-voice input. Scale with `q = clamp(((r - 260) × 255 + (ceiling - 260) div 2) div (ceiling - 260), 0, 255)` using floor division.
- Starting at zero, attack with `(3q + prev + 2) div 4`, release with `(q + 2prev + 1) div 3`. Force zero after two consecutive silent bins. Apply authored closure keys last. Require silent lead and tail and zero endpoints. Freeze a versioned integer implementation and compare serialized bytes twice against one frozen master.
- Ship a UTF-8 JSON sidecar with schema version, line ID, audio digest, sample count, rate, frequency and values. For example, a **synthetic test vector** covering exactly 0.2 s has this shape.

~~~json
{"v":1,"id":"elder.test.en.1","audioDigest":"test-only","samples":9600,"rate":48000,"hz":30,"open":[0,74,164,92,18,0]}
~~~

At load, check identity, digest, length, finite integers in [0,255], endpoint silence and plausible duration. Cache as a byte array. A bad sidecar falls back to analysis of the already decoded mono buffer or a neutral face. A bad clip switches to the locale fallback. No downloaded envelope controls gameplay.

### Playback, choices and failure handling

Integrate in `static/js/audio/index.js`, `deck.js` and `manifest.js`. Reuse the trusted-gesture unlock, current listener and master gain. Add one speech bus. A mono buffer source feeds a gently spatialized panner at the actor's mouth, then voice gain, then the existing master. Keep the center intelligible during the camera move. Duck music by 4 dB and ambience by 2 dB over 90 ms. Release over 250 ms on stop or completion. Restore the user's latest gain settings. Disable a second hall send for baked reflections.

1. Snapshot the visit, actor, line revision, locale and a monotonically increasing playback token. Coalesce a fetch for the current line and at most one likely successor. Do not fetch an entire language pack. Hold only two decoded lines in a separate voice cache, outside the shared 32-clip effect cache. Cancel fetches and ignore stale decode promises on replacement.
2. Once unlocked, schedule a fresh one-shot source at `start = context.currentTime + 0.04`. At render time take `elapsed = max(0, context.currentTime - start + resumeOffset)`. With `f = elapsed × 30`, interpolate between clamped adjacent bytes at `floor(f)` and the next sample, divide by 255, and close immediately before start or after the last sample. Gate by active token and speaker. At slow frame rates jump to the current audio time. Never accumulate a 33 ms timer. Both replay and resume create a new source. Keep playback rate at 1.
3. With English voice disabled but audible effects enabled, or in FR, ES, PT and JA without an approved dub, use original harmonic chimes. Schedule a soft fundamental with partials at 2.004× and 3.01× from phrase stresses. Use 19 ms attack, 410 ms decay and pauses at punctuation. Drive aperture from that same schedule. If master muted, volume zero, explicit silent mode or audio unlock denied, show full subtitles and keep the jaw neutral. Never override mute. Provide Replay Line after a trusted gesture.
4. Space first reveals an unfinished subtitle, then advances only a linear beat. At a choice it moves focus without accepting. Enter or a deliberate click commits the focused response. Keep Instant, Measured and Brisk subtitle speeds separate from voice rate. Segment by locale-aware grapheme clusters. Expose one complete line to assistive technology. Auto-Advance waits until speech and reading time have both ended plus 700 ms and always stops at a choice. Replay resets audio, subtitle and pose, never an objective.
5. Present a question, a character-specific aside and an explicit quest action. Show the Cycles item, XP, Sunmarks, prerequisites and costs before the seal. The new island tale is illustrative. For existing quests, Accept activates tracking where the story already derives availability. Turn-In alone uses the current `quests/complete` character queue after server evidence. Preserve the special Q0.4 craft and Q0.5 arrival paths. Reconcile a lost response from the current character milestones. Never reward a replay, a timed advance or a stale visit.
6. On hide or interruption cancel advance and speech, detach the old ended handler, fade out, disconnect nodes, close the jaw and show the full line. Provide explicit replay on return. On close, restore input immediately even offline. Keep audio, pose update, UI and world rendering in independent error boundaries. No dialogue failure may stall the frame loop or prevent dismissing a combat result.

## Cost and delivery gates

The two design files add **0 WASM bytes** by construction. Below are engineering ceilings for the future implementation. The historical `wasm_gzip_kib_max` key in `ratchets.toml` measures **raw optimized WASM**. The full client must remain at or below 768 KiB, or 786,432 bytes.

| Increment | Raw optimized WASM allowance |
|---|---:|
| Successes, K, B, workshop, M, compass, UI state, audio, Opus decoding via browser, envelopes and viseme sampling in JS | 0 B |
| Active-speaker jaw scalar bridge and packed shader change, including reset | 384 B |
| Eye anchor, timing, framing and restoration changes | 896 B |
| Cast routing and small expression controls | 448 B |
| Contingency across the above | 256 B |
| **Maximum proposed total** | **1,984 B** |

The jaw line must measure **under 400 B**. Compare three clean equivalent builds on the same toolchain and content revision, first baseline, then jaw only, then all changes. Record raw post-`wasm-opt -Oz` lengths, deltas and hashes. Require the total increment to be below 2,048 B and the absolute cap to hold even with unrelated waves present. A small source snippet does not guarantee either. If there is no headroom, keep the current focus behavior and deliver the JS voice and text path while reducing the render change. No size ratchet increase.

**Voice budget.** At 20 to 24 kbps plan 2,500 to 3,000 bytes per second before container overhead. A 5 s line costs 12,500 to 15,000 B, plus 150 aperture values, up to 601 B for the compact JSON array and a small header. For planning only, 7 actors × 20 lines × 5 s gives 700 s and 1.75 to 2.10 MB of audio. Reserve 10% for framing and rate variation plus 1 KiB per JSON sidecar, about 2.46 MB at the high end. Check actual sizes including manifest and variable-rate outliers. Two 5 s mono float buffers at 48 kHz cost 1,920,000 B. Limit two 8 s lines to 3,072,000 B at that rate. Recalculate for the actual context rate. No voice payload on initial load. Ship optimized art in the game. The large Cycles preview sheets are for this external plate only.

| Phase | Implementation order | Exit evidence required during implementation |
|---|---|---|
| 28A · Read and navigate | Register the inspection frames after 27C lands. Bind canonical points and single claims, then sequential Claim All. Unify K, B and workshop. Connect map transforms, six layers, radar and existing travel guards. | Claim twice and reconnect mid-batch. Verify no second credit. Test 0/0, 3/4, full and empty filters. Check world-to-chart inversion, eight bearings, quest and pin overlap, locked island, rejected travel and a stale POI. Confirm 0 WASM delta. |
| 28B · Speak and return | Start with one Elder line, the rigid mask, camera and two choice outcomes. Check size before extending the cast. Add the remaining six voices, bind missing faces, author closures and validate the localized fallback. | At 30 and 60 fps confirm mouth onset within one 30 Hz bin on the reference timeline, silence at endpoints, neutral bystanders, clean pose at ±30 degrees and no camera jump. Test replay spam, delayed decode, no codec, silent mode, lost focus, interrupted quest, reduced motion and combat takeover. |

For a production change record the typed ADR for new contracts, schema-test every new JSON read, maintain locale parity across EN/FR/ES/PT/JA, and keep deterministic simulation untouched by presentation. Any economy or progression change needs the project's formal and mutation gates. Capture `just pr-ready`, `just check` and `just wasm-build` on that implementation, plus applicable formal receipts and actual GPU and listening review. None of those implementation gates has been run for this two-file proposal.

## Proposal verification receipt

21 December 2026. A read-only `python3 -B` harness parsed the external HTML, found each runtime PNG on disk under the Gaming root, checked its signature and dimensions, and piped the complete inline program to `node --check -`. An allowlisted temporary HTTP server on 127.0.0.1:4205 returned byte-identical copies of the plate and all five PNGs. The two previews are 4404 × 3132 and 3600 × 2520. Item, equipment and monster sheets are 1024 × 1024, 1024 × 2048 and 1024 × 1536.

~~~text
WAVE_28_SUCCESSES_ATLAS_AND_CINEMATIC_VOICED_DIALOGUE.md forbidden dashes 0
proposal_wave28_successes_map_dialogue.html forbidden dashes 0
node --check - OK · inline scripts 1/1
PNG assets resolved 5/5
local document links OK
HTML parse errors []
CSS/HTML errors 0 Cards 10 init errors 0
Successes OK · category, state, title, single, global, duplicate, empty
Atlas OK · six layers, radar, portraits, travel, locks, drag, inverse projection, pins, focus
Dialogue OK · branches, seals, replay, mock local voice and 78 oscillators, silence, cancellation, reentry
achievement catalog 23 rows 470 points
mainland projection round trips 289/289
octagon perimeter bearings 360/360
budget arithmetic OK
~~~

The additional checks used parse5, CSS Tree and jsdom in Node with no browser process. The harness supplied map dimensions, pointer capture and mock audio nodes. It checked the note schedule, state changes and cancellation. Visual composition, actual hit testing, audible quality, WebGL2 pose accuracy and the optimized client size still require implementation or in-game evaluation. No live credentials, gameplay writes, browser tools, commits or pushes were used.
