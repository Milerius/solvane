# Starter island benchmark and expansion blueprint

**Dawnbreak Isle v2 | The Grand Sky Sanctuary**

19 December 2026 · Offline design study · Decision input for the follow-up to ADR-0022

**Design question.** How can a new player see the way home in the first minute, discover a world worth exploring for several visits and still reach Valdoria in nine active minutes?

## Executive decision

Keep the five guided quests and put the new challenges off the main path. **Build a 160 m x 134 m island with seven connected districts, a 60-second direct crossing and a 140-second scenic crossing.** These are targets. The current simulated spawn is about 30 seconds from the skiff by the shortest walking path.

| What the local data establishes | Decision for Solvane |
|---|---|
| Dawnbreak has 3,485 walkable cells. Stone occupies 77.0% of them. All three samples sit in the same meadow. | Target 27,880 walkable cells, exactly 8 times today's count. Put the first three samples on one safe brook walk. Give each optional profession its own landscape. |
| The level-filtered Unity sample contains 28 monster IDs, 27 quest starts and 13 workshop markers. Dawnbreak has one opponent, five guided quests and one forge interaction. | Build nine species, ten speaking NPCs and seven trade stations. Keep all extra combat and professional progression optional. |
| All 44 maps in Unity's largest sampled outdoor-style component have wind flags and particles. They share one music reference. Only three carry localized sound placements. | Give the island a recognizable score. Vary nearby sounds, silhouettes and ground motion more often than the music. |
| The Wakfu tutorial candidate separates into two terrain groups. The Astrub candidate is much larger. Retro packages a location-specific music cue separately from its map metadata. | Show the harbor early, reveal one profession at a time and reserve a new musical phrase for arrival at the docks. Keep a clear boundary between tutorial and mainland. |
| Both Dawnbreak GLBs together already occupy 5,611,492 bytes before transfer encoding. The current map and harvest representations cannot address the proposed expansion safely. | Replace and rebudget the packs. Gate the wider grid, node addressing and streaming path before full art production. Target 7.50 MiB total delivery and zero net WASM growth. |

**Status.** Sections 1 to 5 describe evidence, estimates and design readings. Sections 6 to 10 propose original Solvane work. The accepted [ADR-0022](../adr/ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md) already specifies ECS scheduling, typed messages and zone descriptors. Use it as the prerequisite. Reserve a new decision number at approval. This study changes no ADR, implementation, asset, tracker or build.

## 1. Evidence and limits

**Measured** means a local metadata count, file size, header, source inspection or reproducible join. **Proxy** means a measured subset selected by an explicit inference. **Model** means an estimate under stated assumptions. **Unknown** means the probe found no defensible local link. An unknown never contributes a zero to a comparison. No live playback, movement, quest availability, weather sequence or performance was observed.

The study inspected Solvane first, then used the local REA 7.1.0 source at `/Users/s/orca/projects/rea`. Node loaded the read-only UnityFS header, SWF signature and ZIP directory readers directly from `src/domain` with its compile cache disabled. No REA project, extraction or evidence export was created. REA's full compression import needed an unavailable ZIP dependency. Independent in-memory `python3 -B` probes used the installed LZ4 library, LZMA, zlib, archive indexes and field layouts to do the remaining counts. No dependency was fetched.

All reference paths below are relative to `/Users/s/Library/Application Support/Ankama/Games/`. Only numerical results and abstract categories are retained. No game, launcher, browser, remote service, game script or decompiler was run. No media was played or rendered. No reference content was written out.

| Evidence key | Local scope and reproducible selection | Check |
|---|---|---|
| U | `dofus/DofusContent/Content`, data roots and map data. App streaming version 3.8.4.9. | REA read 212 data bundle headers and eight selected world headers. All were UnityFS v8 with matching file lengths. |
| R | `retro/Dofus Retro.app/Contents/Resources/app/retroclient`, map, tutorial, clip and audio packages. | REA identified 9,310 compressed SWF map files and two compressed sound packages. All 9,310 numerical map IDs matched their filenames. |
| W | `wakfu/contents`, topology, environment, graphics, light, GUI, data, particles and sounds. | REA directory totals across 983 archives per map layer were 35,644 topology, 35,644 environment, 46,701 graphics and 34,661 light entries including archive overhead. |
| S | [Map metadata](../../assets/runtime/dawnbreak_meta.json), [Blender generator](../../tools/blender/build_dawnbreak_isle.py), [island brief](DAWNBREAK_ISLE_LORE_AND_ONBOARDING.md), [Act I](../lore/ACT_1_STORYLINE_AND_QUESTS.md), [ADR-0021](../adr/ADR-0021-playable-dawnbreak-isle-and-act-1-story.md), runtime GLBs, client and simulation. | Source and serialized assets were compared directly. On design and runtime disagreement, the implemented encounter and navigation rules define v1. |

For repeat identification, the local launcher manifests measured 36,725,017 bytes for U, 3,896,396 for R and 6,243,250 for W. File sizes are weak identifiers. No gameplay version was inferred from the Retro wrapper or Wakfu runtime.

## 2. World scale and content density

### Four openings in comparable columns

The comparison uses Unity's populated level 1 to 10 subset, a Retro audio association, and three separate Wakfu candidates in tutorial / Rhubarb / Astrub order. Only Solvane supplies meters. A map, a chunk, a district and a walk cell are different units.

| Metric | Dofus 3 Unity Incarnam | Dofus Retro Incarnam | Wakfu opening | Solvane Dawnbreak v1 |
|---|---|---|---|---|
| Districts or biomes | 15 parent rows, 11 in starter scope, 6 in largest connected sample | Unknown. Four background IDs in proxy | 3 candidate worlds, 1 / 1 / 9 ambience records. District total unknown | 5 compact landmarks on one island |
| Maps or footprints | 165 parent map IDs, 137 in scope, 94 on world map 2 at 51 distinct positions | 72 candidate map files, each 15 x 17 nominal dimensions | 38 / 11 / 521 topology chunks. Astrub includes the wider city region | 1 continuous 56 m x 48 m rectangle, 2,688 m² |
| Grid | 137 x 560 = 76,720 cell records, 23,794 movement flags set | Staggered geometry. Width times height would overstate usable cells | 2 / 1 / 1 connected chunk groups. No verified walkable tile count | 112 x 96 at 0.5 m, 10,752 slots, 3,485 connected walk cells, 871.25 m² walkable |
| Crossing model | 12 map edges, 72 to 120 s | Illustrative 8 transitions, 48 to 80 s. Span unknown | 7 / 6 / 41 chunk edges, 28 to 56 / 24 to 48 / 164 to 328 s | Direct 77.61 m, 29.85 s. Guided stands 84.36 m, 32.45 s of movement |
| Monster families and species | 8 race IDs, 28 monster IDs, grades level 1 to 11 | Unknown | Unknown | 1 opponent kind, Hollow Echo, 42 HP. No explicit monster level field. Player starts at 1 |
| Harvest types | 17 listed item IDs in 8 subareas, 5 distinct items matched to 5 gathering trades | Unknown. 38 job files install-wide | Tree and mineral tutorial topics. Local types unknown | 3 types, 3 personal nodes, one per type |
| Workshops | 13 distinct workshop markers on 10 map IDs | Unknown | Unknown | 1 Tally Forge interaction, no separate trade benches identified |
| NPCs | 11 distinct validated quest starters, total residents unknown | Unknown | Unknown. 25 NPC-related tutorial-area keys are text metadata | 1 speaking guide, Elder Bellkeeper |
| Quests | 27 starts, 27 steps, 136 objectives | Unknown. 115 tutorial files across install | Unknown. 32 area-tagged tutorial images | 5 guided quests plus 1 optional crypt registry hook |
| Achievements | 10 exploration + 6 quest + 5 dungeon = 21 distinct linked IDs | Unknown. 249 achievement SWFs across install | Unknown | No separate island achievement set verified |
| Mini-dungeon | 1 linked dungeon, 5 listed map stages, 1 boss ID at level 10 | Dungeon artwork present, room and boss counts unknown | Separate dungeon candidate has 14 topology chunks, room and boss counts unknown | 1 gate, 0 verified playable crypt rooms or bosses. The Ring is a 9 x 9 training board |

**The numeric gap.** Relative to v1, the filtered Unity catalog has 27 more monster IDs, 22 more quest starts versus guided quests and at least 10 more quest-giving characters. The corresponding ratios are 28x, 5.4x and at least 11x. Its 13 workshop markers exceed the single forge by 12, though a marker need not be an operable bench. The gathering comparison ranges from 5 matched items versus 3 to 17 listed versus 3. Movement flags total 6.83 times our walkable cells across many scenes. That ratio has no physical scale interpretation.

### U | How the starter subset was measured

Match the unique lowest recommended dungeon among 207 rows to its entrance map and parent area 45. Confirm the area by an in-memory exact name check. The parent lists 16 child IDs, 15 of which resolve in 590 subarea rows. One resolved row has no maps. Exclude it, two level-zero rows and a level-120 row. The excluded high-level row alone would move the monster maximum to 140. The full parent has 29 monster IDs in 9 races. The level filter defines this study sample. It cannot establish progression requirements.

| Abstract local function | Map IDs | Monster IDs | Listed harvest IDs | Quest starts |
|---|---:|---:|---:|---:|
| Lake | 19 | 3 | 14 | 1 |
| Forest | 14 | 3 | 6 | 1 |
| Fields | 21 | 4 | 6 | 7 |
| Pasture | 13 | 4 | 9 | 1 |
| Temple | 3 | 0 | 0 | 1 |
| Crypt district including variants | 13 | 6 | 0 | 0 |
| Inn | 3 | 0 | 0 | 0 |
| Cemetery | 12 | 4 | 6 | 1 |
| Main route | 18 | 4 | 9 | 12 |
| Additional cluster, ID 536 | 11 | 3 | 5 | 3 |
| Mine | 10 | 1 | 3 | 0 |
| Distinct union | 137 | 28 | 17 | 27 |

Read the embedded type trees, join subarea map IDs to map information, then match the numerical name suffix and ID in world bundles 311, 468, 583, 585, 587, 785, 849 and 921. All 137 resolved. Deduplicate monster IDs and race IDs across districts. The reverse monster-to-subarea join also returns 28. Take minimum and maximum across their grades. The five dungeon map IDs are a subset of the 13 crypt district maps. Entrance and exit share a map. Counting every variant as an extra fight would inflate the dungeon.

Join harvest IDs to the gathered item on skill rows. Ten matches reduce to five item and job pairs covering farming, herbalism, logging, mining and fishing. Leave the other 12 unclassified. Filter map hints to category 3 and verify workshop semantics. Those five disciplines plus smithing and tailoring are represented. Quest start maps give 13 distinct locations, 11 NPC catalog matches and 27 trackable starts. **19 of 27 starts sit in two districts.** This concentration makes a strong case for a pair of well-signposted social hubs. Achievement categories 39 and 53 match the island name under exploration and quests. Combine their entries with the dungeon's five verified achievement IDs. Other categories could contain additional achievements.

### R and W | What can be localized

**Retro proxy, lower confidence.** Numeric map ID 10287 occurs in a metadata block containing an island map label. Co-occurrence is a weak anchor. Its ambience and music pair is 17 and 129. Exactly 72 maps share the pair, all with IDs between 10258 and 10364. Music 129 alone reaches 92, including 20 with another ambience. The named starter cue in the music package has no verified numeric crosswalk to that music field. Treat 72 as a reproducible cluster for comparison. No reliable area membership, exit graph, local spawn, profession or quest table was established. No opaque map payload was decoded.

**Wakfu proxies.** Match world archive stems to the per-world ambience directories and, where possible, exact area labels in English world metadata. World 1361 has both the area name and a tutorial marker. World 527 has the city name and a center marker. World 528 has the only matching abbreviated Rhubarb stem and a cave association, with no confirming English world label. It is the weakest match. The local data does not establish a compulsory journey between the three. Keep older or parallel world candidates 1071, 1076 and the separately tagged dungeon 1073 outside the tutorial total.

| Candidate | Topology | Environment | Graphics | Light | Cardinal topology components and maximum shortest paths |
|---|---:|---:|---:|---:|---|
| Tutorial 1361 | 38 | 38 | 41 | 38 | 20 chunks spanning 7 edges and 18 spanning 6 |
| Rhubarb proxy 528 | 11 | 11 | 13 | 11 | 11 spanning 6 edges |
| Astrub region 527 | 521 | 521 | 602 | 521 | 521 spanning 41 edges |
| Separate dungeon 1073 | 14 | 14 | 18 | 14 | 14 spanning 6 edges |

Count only signed coordinate-pair members, excluding directory entries and manifests. Topology, environment and light keys coincide within each candidate. Graphics has its own coverage. The 114 numbered binary data archives did not supply a verified starter population join. The 32 tutorial image headers measure 220 x 150 pixels. The tutorial-area metadata also includes 28 ecosystem-related and 11 quest-related keys. None of those keys counts creatures, resources or missions.

### Traversal model and sensitivity

- **Unity.** On the 81 selected maps in world bundle 587, connect named neighbors when a movement-enabled cell carries the matching direction bit. Right, bottom, left and top use 1, 4, 16 and 64. All 152 directed edges reciprocate. Breadth-first search gives components of 44 and 6 maps with diameters of 12 and 4 edges, plus 31 isolated records. This excludes doors and scripted transfers. The largest component contains 14,599 movement flags. Apply a planning allowance of 6 to 10 seconds per transition including approach.
- **Retro.** The same allowance on a hypothetical compact 9 x 8 arrangement of 72 maps gives eight transitions along the long axis. This is a sensitivity example only. A 12 x 6 arrangement gives eleven and 66 to 110 seconds. Neither layout was recovered.
- **Wakfu.** Adjacent chunk keys give coverage, even when a seam is impassable. Apply an illustrative 4 to 8 seconds per chunk edge to the largest group in each world. The smaller tutorial group models 24 to 48 seconds. Never add the full Astrub span to a required tutorial time.
- **Solvane.** Recompute the eight-way path from simulation cell (19,69) to (91,85) using 10/14 costs, both corner checks, 260 mm rise limit and Euclidean segment lengths at 2.6 m/s. The guided estimate visits Elder, herb, pearl, shard, Ring, bowl and jetty in order. The JSON spawn (19,74) adds 2.5 m to that itinerary. Orthogonal movement from the JSON spawn reproduces the older 89.5 m figure. These estimates omit combat, dialogue, choice and loading.

The reference timing allowances are explicit design assumptions. No reference build supplied an authenticated walking speed or meter conversion. Use route length and the frequency of meaningful choices to plan Dawnbreak. Do not rank minute-by-minute pacing from the modeled ranges.

## 3. Nature, terrain and environmental effects

### Measured scene structure

| Layer | Unity | Retro | Wakfu | Dawnbreak v1 |
|---|---|---|---|---|
| Ground and depth | 6,134 background, 27,370 middle and 1,740 foreground merged groups in 137 maps | Four background IDs in the 72-map proxy. Map-bound presentation | Matching terrain, environment and lighting coordinates with overlapping graphics coverage | 26 world meshes, 74,856 triangles, 8 materials, 0 embedded images |
| Motion | 107 maps contain wind-flagged groups, 114 have a wind configuration reference. 1,136 animated entries on 114 maps | Timeline containers are measurable. No specific outdoor animation verified | Environment archives follow terrain. 4 seasonal lighting groups with 32 hourly nodes globally | Brook, falls and two crypt wicks bound to motion. Island trees, gardens and decorative wing group fall through to static geometry |
| Particles | 960 parameter entries on 134 maps, 30 distinct graphic IDs. Median 6 per map | No starter emitter count recovered | 9,830 effect definitions by extension and 4,856 texture entries in the global particle archive | Exploration submits 115 ambient instances. Non-tactical combat submits 44. Interior ember pass uses 38 |
| Light and water | Post-process references on 137 maps. No populated map-wave reference on these maps despite global wave resources | Background switching offers coarse distinctions. Water treatment unknown | Rain and cloud resource tags, distinct light archives and seasonal data | Four shadow comparisons, canopy modulation, procedural grain, caustic net, perturbed water normals, foam, mist and gradient sky |

The Unity counts measure authored groups and parameter records. They do not measure simultaneous particles, species, draw calls or visible materials. In the 44-map component the median composition is 48.5 background, 288 middle and 17 foreground groups, with 11 particle entries. By contrast the five dungeon stages have four particle entries each, no wind-flagged groups and one localized sound each. **Silence and stillness can describe an interior as clearly as decoration.**

### Visual interpretation

**Unity.** A field, pasture, forest, lake and mine are distinct in the data. Three depth bands, wind flags and animated placements support a reading of layered ground and moving edges. A useful translation is to show farming through a cut swath of grain, fence repairs, a turning mill and worn approaches to a bridge. A rock wall reads as geology when strata continue around corners and plants occupy damp joints. Wildflowers gather outside the trampled line. These are art-direction inferences. Static records alone do not identify a particular fence, cloud shadow, mill, reflective pond or foam treatment.

**Retro.** The clustered maps share dimensions and audio tags. A stable visual horizon, a repeated path width and one memorable landmark per exit would help a player navigate discrete screens. This is a wayfinding lesson, with no claim about the rendered foreground or number of props.

**Wakfu.** Adjacent isometric terrain chunks, separate light and environment layers, weather resources and ecosystem tutorial topics support a continuous-world design reading. Let grazed ground, shoots and full plants disclose harvest history. Transition from sun into rain through damp stone, quieter birds and darker soil. Neither a live planting cycle nor local weather frequency was observed.

**Dawnbreak.** The [world generator](../../tools/blender/build_dawnbreak_isle.py) already builds cliffs, ivy, planks, trees, tufts, flowers, falls, a vole and two decorative wing forms. The serialized mask has 2,685 stone, 672 grass, 32 bridge, 96 wood, 80 water and 7,187 blocked cells. Four ramps join the broad planes. The map lists 14 lamp positions. The cast pack adds 51,194 triangles across six meshes. Existing hero texture sampling is separate from the position, normal and color path used by scenery. The visual weakness is repeated material response over large facets and limited island-specific motion.

### Effect ledger

**Local** indicates starter-linked structure. **Global** indicates package support only. **Unknown** includes every effect that could not be tied to a specific emitter or material. Sound tags do not establish visible fauna or weather.

| Effect | Unity evidence | Retro evidence | Wakfu evidence | Solvane source evidence |
|---|---|---|---|---|
| Dust, pollen and blossom drift | Local particle systems, exact contents unknown | Unknown | Global effect archive, identity unknown | Motes and biome-weighted falling leaves. No island blossom emitter identified |
| Waterfall spray, foam and caustics | Global wave masks, local waterfall treatment unknown | Unknown | Global water ambience, visible treatment unknown | Brook and falls select water mode. Foam uses fixed bank and plunge coordinates that need island calibration |
| Reflections, moving cloud shade and sun | Local post-processing and wind. Reflection and cloud behavior unknown | Unknown | Global daylight and weather assets | Sky gradient, sun glow, moving canopy pattern, water highlights and fog. No below-island cloud deck identified |
| Lantern halos, fireflies and sparks | Global emissive resources. Exact particle labels unknown | Unknown | Global effects and fire sound tags | Two animated crypt lights. The ember pass belongs to the shrine interior |
| Birds, butterflies and fish | Global bird and water tags. Visual populations unknown | Unknown | Global fauna and fish tags. Visual populations unknown | First 12 ambient slots use fixed flower anchors. Koi bindings and hero foliage exist elsewhere. Island wing meshes are static |
| Footprints, landing rings and splashes | Global step bank and splash tags. Visible tracks unknown | Unknown | Global ground audio table. Visible tracks unknown | Surface foley, path markers and tactical marks. No tracked footprints or wet contact effect established |

Code anchors are [scene bindings](../../crates/client-web/src/render3d/scene.rs), [scene shaders](../../crates/client-web/src/render3d/shaders.rs), [lighting](../../crates/client-web/src/render3d/light.frag), [ambient vertex motion](../../crates/client-web/src/render3d/fx.vert), [effect submission](../../crates/client-web/src/render3d/fx.rs) and [regional planting](../../crates/client-web/src/render3d/hero/nature.rs). A submitted instance may be invisible or outside the active camera.

## 4. Music, ambience and foley

### Package measurements

| Audio question | Dofus 3 Unity | Dofus Retro | Wakfu | Solvane v1 |
|---|---|---|---|---|
| Packaging | 7,546 RIFF event banks, 2,156,223,842 bytes | 2 compressed audio SWFs, 118,495,728 bytes | 8 indexed packs, 622,343,328 bytes, plus 8 index pointers and a metadata JAR | Gesture-unlocked Web Audio graph. No recorded music loader identified in the audio module |
| Music | 675 sample entries in the music bank, 13 in a separate starter bank | 48 MP3 sound definitions, one island-labeled location cue | 332 music entries | Oscillator cues and a generated fanfare |
| Zone scoring | 6 music and 5 ambient references across 137 maps | 40 music field values and 18 ambience values across all maps, including zero | 1 / 1 / 9 local ambience records, plus playlist metadata | Biome weights and four world anchors. No dedicated island score specified in the inspected graph |
| Combat | 43 maps with a boss-playlist value, 2 distinct nonempty values. 21 player-fight banks hold 458 entries | 8 fight-group exports within the 48 music definitions | 2,948 fight-pack entries | Timed impacts and a victory cue. No sustained battle bed |
| Ambience and time | 850 global ambience and 554 localized bank entries. Water, wind, bird and waterfall metadata | Ambience index present. Exact loops and day/night logic unknown | 859 two-dimensional ambience entries. Day, night, wind, water, rain and fauna tags | Filtered noise, panning, bird tones, swell and intermittent hearth pops |
| Movement | 9 step-bank entries, surface tags in global metadata | No reliable step taxonomy recovered | 6,201 foley entries. 18 ground types, 18 walk and 18 run groups, 174 sound references | Grass, wood, bridge and stone branches. Water and blocked cells are silent |
| UI and spells | 117 UI entries. 96 effects banks contain 96 entries | 905 MP3 effect definitions, 754 generic effects-prefixed exports. Spell and UI split unknown | 160 GUI, 483 general effects, 4,011 in a separate APS pack and 4,631 voice entries | Synthetic bell, chime, door, harvest, emote, cast-like and impact sounds |

**Counting rules.** For U, inspect `Audio/Banks/Desktop` headers, locate sound chunks and read FSB5 counts and extents. There are 7,417 numerically named banks, 21 player combat, 96 effects and 12 others. The probe found 7,529 sample-bank headers totaling 80,595 entries. Eighteen files yielded none. No codec payload was played. A sample can serve multiple events. A single cue can use many samples. In particular, the starter bank's 13 entries cannot be called 13 compositions.

For R, count sound-definition tags, distinct definition IDs and export prefixes within `audio`. The music group splits into 24 location, 10 class, 8 fight and 6 profession associations. The two file sizes are 109,955,146 and 8,540,582 bytes. These group labels suggest context selection. No transition duration or map-to-export lookup was recovered.

For W, count the little-endian index records under `sounds`. Each declared index size equals four plus eight times its count. Offset and key counts are unique within each pack. The eight categories sum to 19,625 entries. The metadata JAR has 1,498 directory entries including folders and 742 per-world ambience libraries. It also separates playlists, ground foley, particle and animation sounds, distance rolloff, filtering and reverb. Ground metadata contains wood, water, sand, dirt, ice, snow and metal associations. The APS label is left uninterpreted.

**What switching can be inferred.** U exposes separate music, ambient and boss slots, plus 24 localized placements across 14 maps referencing nine events. The five dungeon stages each have a localized placement and empty boss slots, even though a boss is listed in the dungeon catalog. R has distinct location and fight families. W has global day/night terms and separate seasonal lighting. None demonstrates a particular crossfade, audible loop, dynamic score, dawn switch, footstep variant count per surface, or exact spell mix in the opening.

## 5. What v1 already does and where expansion breaks

[Audio](../../crates/client-web/src/audio.rs) generates a four-second, 48 kHz mono brown-noise buffer, filters and pans six buses, smooths master gain and places sounds relative to camera yaw and player position. Five buses use noise and one uses a chord. Combat impacts have distinct envelopes. A five-note fanfare doubles notes at the octave. A dock override makes stone sound like timber. Preserve mute, volume, source timing and the synthetic fallback while introducing recordings. Mainland anchors can sound misplaced on an island sharing local coordinates.

[Simulation](../../crates/sim-core/src/dawnbreak_map.rs), [patrol](../../crates/sim-core/src/world/combat/patrol.rs) and [quest registry](../../crates/server-zone/src/quests.rs) establish the current playable baseline. The older training-pup metadata and the Hollow Echo occupy one lesson. They do not establish two species. The optional Q0.C registry entry and the boss model in a cast pack do not prove a playable crypt. The Act I Belfry remains a separate mainland encounter.

| Constraint found in source | Consequence for the decision |
|---|---|
| [Navigation](../../crates/sim-core/src/world/navigation.rs) multiplies width and depth and computes row offsets before widening from 16 bits. Island plane bounds are 8-bit. | A 320 x 268 grid has 85,760 slots. Widen bounds and multiply in checked native-width arithmetic before allocation and indexing. Test (319,267) as index 85,759 and reject (320,267). |
| [Harvest ledger](../../crates/sim-core/src/world/gameplay.rs) shifts a 16-bit mask by site ID. Island sites occupy bits 12 to 14. The satchel has three counters. | Keep old sample bits and saved progression stable. Additional resources need a separate versioned representation. Simply adding node 16 is unsafe. |
| [Asset staging](../../tooling/xtask/src/main.rs) inspected here copies top-level GLB, JSON and WebP files. [Server](../../crates/server-zone/src/main.rs) serves the distribution directory. | Add a manifest-driven static packaging step for nested audio and shader resources. A directory in the source tree alone will not ship. |
| The WASM size gate reads raw file length despite the inspected configuration's gzip label. During this study the existing artifact changed from 408,352 to 369,833 bytes. | Both observations are below 409,600 bytes. Neither is a controlled build comparison. Freeze a like-for-like baseline before each phase. No size reduction is attributed to this report. |

## 6. Proposed v2 | The Grand Sky Sanctuary

**Arrival shot.** Two soft knocks come through the limestone. The player can see the Elder threading a cord through a broken bell. Through the Vista Arch, a skiff catches morning light below the moving clouds. A pale seam in the paving leads to the Elder. A gold line on the far rail points toward the same sail the player will board. Keep the hero, guide and sail readable with audio and motion disabled.

**Land contract.** Set the outer rectangle to 160 m x 134 m, origin (-80,-67) m, +X east and +Z south. At 0.5 m per cell, this gives 320 x 268 cells and 21,440 m², or 7.98 times v1's rectangle. Target 27,880 connected walk cells and 6,970 m² of playable surface. Walkable coverage moves only from 32.41% to 32.51%. The rest includes open sky, cliffs, water and obstructions. Shift the playable mix to 13,940 grass, 10,780 stone, 1,160 bridge and 2,000 wood cells. Wetness is a surface overlay. Keep deep water blocked.

### Seven districts, one continuous walk

Coordinates give approximate landmark centers in meters. Set the exact interaction cells during the navigation pass. Heights are relative to the harbor deck. Keep the count of logical sites independent of repeated props.

| District and center (X,Z) | Height | Walk cells | Scene and player action | Speaking roles | Nodes |
|---|---:|---:|---|---|---:|
| A. Sun-Bell Citadel & Awakening Dais (-64,42) | +8 m | 3,200 | Six Order shrines surround a clear plaza. The Vista Arch frames the cloud sea, sail and first knock. Talk and choose a bearing. | Elder Bellkeeper | 0 |
| B. Windmill Terraces & Sun-Dew Brook (-48,-4) | +5 m | 5,600 | A ridge windmill turns above golden wheat. A stone watermill feeds a clear pond, two wooden bridges and a spilling lip. Reach all three samples on dry land. | Miller, herbalist | 10 |
| C. Whispering Blossom Grove (-49,-48) | +6 m | 4,680 | Dense boughs give way to a fallen mossy log and a hidden shrine. Find timber and amber behind a safe path past Thorn-Sprouts and wild Bell-Hounds. | Forester | 6 |
| D. Limestone Quarry & Forge Terrace (47,-45) | +4 m | 3,920 | Follow cut strata to the mine mouth and ore veins. A shared yard holds the Tally Forge, smith's anvil and tailor's frame. Equip and craft. | Smith, tailor | 6 |
| E. Resonance Amphitheater & Training Yard (1,-13) | +1 m | 3,600 | Sunken seating, practice dummies, a clear Ring and Echo Wisps outside the rails. Win one private training fight. | Drill guide | 0 |
| F. Sunken Cloister & Silent Crypt Courtyard (58,2) | +2 m | 2,880 | Mist settles below weathered obelisks. Read the stripe lesson at the gate and choose the level 4 to 5 descent on a return visit. | Crypt Keeper | 4 |
| G. Sky-Harbor Village, Inn & Dawn-Skiff Docks (61,48) | 0 m | 4,000 | A warm inn hearth, merchant stall, board and hanging lamps lead onto the Sky-Pier. Board deliberately for Valdoria. | Innkeeper, merchant | 6 |
| Total | 8 m landmark relief | 27,880 | Seven districts, one exterior space | 10 | 32 |

The harbor merchant handles passage. The board and skiff are interaction points, with no extra invisible quest givers. Each district has a far silhouette, a near sound and one quiet area for reading. At the Grove fork, the Arena roof remains visible through two gaps in the canopy. At the Forge, a broad brass rail leads directly to the harbor. A narrow, unlit stair branches toward the Crypt.

### Route lengths and pacing

Proposed route lengths are centerline targets through interaction stands, including bends. Test them against exported navigation. They are longer than the straight chords. The rectangle's 208.7 m diagonal would take only 80.3 seconds at normal speed. The scenic walk needs deliberate turns and real destinations.

| Route | Segment lengths in meters | Total at 2.6 m/s | Purpose |
|---|---|---|---|
| A to G along the south rim | 156 | 156 m, 60 s | Accessible return path and quick passage for eligible players |
| A to B to E to D to G | 56 + 54 + 64 + 100 | 274 m, 105.4 s | Guided path through samples, fight, equip, forge and descent |
| A to B to C to E to D to F to G | 56 + 52 + 72 + 64 + 58 + 62 | 364 m, 140 s | Two minutes twenty seconds of scenic walking, without forced pauses |
| Optional Grove loop | 18 + 24 | 42 m, 16.2 s | Hidden shrine and log crossing. Rejoin before the Ring |

The scenic route averages one distinct reveal every 20 seconds. Never slow the avatar or add mandatory dialogue to manufacture travel time. Maintain 3 m clear on the main path, 2 m on side paths and 2.5 m across bridges. Reserve a 9 m square of unobstructed tactical tiles and a 2 m clear perimeter. Aim for at most 100 mm rise per half-meter on main ramps. Reject any traversable edge above 260 mm.

| First Chime milestone | Active time including travel | Required outcome |
|---|---:|---|
| Q0.1 | 55 s | Speak to the Elder. See the harbor before entering a menu. |
| Q0.2 | 120 s | Collect Ley Herb at a wet bank, Tide Pearl beside the footbridge and Amber Shard from a split log. Any order. |
| Q0.3 | 170 s | Practice placement and defeat the Hollow Echo. Keep all six Orders viable. |
| Q0.4 | 115 s | Equip the earned item and craft the Initiate Charm. Hear the second knock resolve. |
| Q0.5 | 80 s | Board, see the answering lantern and settle only on mainland arrival. |
| Total | 540 s | About 105 s of walking and 435 s for decisions, interaction, loading and combat. |

Preserve Chapter 0's one-time net 100 XP and 35 Sunmarks, level 2 arrival, free return and Q1.1 handoff. Preserve direct passage and replay parity as design requirements. Existing milestones survive renamed display text. A veteran landing, replay or reconnect must never duplicate gear, currency, a charm or credit.

### Monster and profession ecosystem

Target **four encounter families, nine species including one boss**. These are proposed encounter levels. The v1 opponent gains a design rating without a required stat increase. Cosmetic wildlife is outside the roster.

| Family | Species and level | Location and lesson |
|---|---|---|
| Resonant spirits | Hollow Echo 1, Echo Wisp 2 | Private Ring opponent and optional yard patrol. Read the facing arrow and bait a short retreat. |
| Rootlings | Thorn-Sprout 2, Briarback 3 | Grove edge and shade. A visibly rooted sprout punishes standing still. Leave a safe lane. |
| Bell-Hounds | Bell-Pup 1, wild Bell-Hound 3 | A playful meadow chase and an opt-in Grove patrol. Teach flanking without blocking harvests. |
| Brass wardens | Chalk Beetle 3, Cloister Sentinel 4, Latchback 5 | Quarry and crypt. Cover, striped danger, then alternating lanes. |

Allow at most eight visible groups in an interest region, with no forced aggro on the guided route. Keep the tutorial battle private. A defeated group returns on a server tick schedule only after its path is clear. Never make a first sample depend on clearing a patrol.

| District | Proposed placement ledger | Station |
|---|---|---|
| B | 3 Ley Herb, 3 sunwheat, 2 Tide Pearl, 1 Amber Shard, 1 skyfin | Herbalist still, farmer's mill |
| C | 4 windwood, 2 Amber Shard | Lumber bench |
| D | 4 dawn ore, 2 limestone | Miner's sorter, smith's anvil, tailor's frame |
| F | 2 Ley Herb, 2 limestone | No trade gate |
| G | 3 skyfin, 3 Tide Pearl | Fishing table |
| Total | 8 resource types, 32 sites including 3 protected samples | 7 trade stations plus the existing quest bowl |

Protect one site per original sample as a personal, non-depleting lesson until collected. The other 29 sites use server-owned states. Allow replanting at harvested wheat, herb and timber plots. A planted plot sprouts at 30 s and matures at 90 s of simulation time. An abandoned plot auto-recovers by 180 s. Mineral and water sites replenish at 120 s. Cap one pending action per player and plot. Resolve same-tick contention deterministically, return a clear retry response and never spend a seed twice. Start with cosmetic outputs such as wheat braid plus wood at the tailor and ore plus limestone at the anvil. Author new outputs separately from the starter charm economy.

**Quest and discovery budget.** Retain five required rows. Offer seven optional quests including Q0.C, for 12 total. Six new errands repair a mill vane, replant a bank, locate the Grove shrine, mend a quarry lift, finish a dummy drill and relight harbor lamps. List them at the mill and inn with local hand-ins. Award 12 one-time achievements across seven first visits, three profession milestones, one clean drill and one crypt clear. Use cosmetic recognition so completion never gates Valdoria.

**Three-room crypt.** Keep Q0.C's level 2 introduction and level 3 to 4 rehearsal available after the charm. A level 4 to 5 return route opens the full wing. The rehearsal is a simplified use of the final board, independent of the full clear.

| Room | Player decision | Success and recovery |
|---|---|---|
| 1. Silt Steps | Cross two marked lanes between stationary training chimes. | Read stripes by shape and caption. Reset at the entry without cost. |
| 2. Counterweight Hall | Pull one Sentinel past a pillar while a Chalk Beetle guards the short lane. | Choose cover or spend movement. Retry at the door with restored health. |
| 3. Slack Bell | Latchback freezes a column, then a row. Step aside to expose the shell. | Grant the Mender's knot once across both modes. Award full-clear recognition separately. Return to the Keeper. |

The courtyard remains a bypass. No key, ticket, group, mandatory grind or mainland boss reward belongs here. Keep the Bell-Archon in the Belfry.

## 7. Proposed audio production and browser delivery

### Compose for transitions

Develop the story's two knocks into an original rhythm, a short upward interval and a rest long enough for the environment to answer. Record a felted bronze bell, small bowed ensemble, breathy flute and close wooden percussion. Leave the first knock dry. Let the second acquire the space of the district. At departure, let the island's last phrase become the mainland's first pickup. Commission original recordings and keep production masters out of the web distribution.

| Cue | Arrangement and trigger | Delivery target at 96 BPM, 4/4 |
|---|---|---|
| Dawnbreak Sanctuary Theme | Bell and bowed strings at the Dais. Leave space under the Elder. | 16 bars, 40 s stereo at 80 kbit/s |
| Dawnbreak Exploration | Flute carries the answer from the mill. Use the same bed across connected outdoor districts. | 24 bars, 60 s stereo at 80 kbit/s |
| Tactical Combat Theme | Low strings enter on confirmed battle start. Add a matched percussion stem for pressure. | 16 bars, 40 s stereo at 80 kbit/s plus 40 s mono at 48 kbit/s |
| Victory Fanfare | Bell and brass resolve only on confirmed victory. No victory cue on retreat. | 2 bars, 5 s stereo at 96 kbit/s |

Nominal encoded payload is 1,700,000 bytes before container overhead and rate variation. Use 48 kHz masters, aligned downbeats, exact loop sample counts and rendered reverb tails. At that rate one bar is 120,000 samples. Audition seams over 20 cycles. Budget a 1,792 KiB ceiling for all five files together.

### Browser signal path

1. **Stage by manifest.** Publish content-hashed, same-origin files under `dist/assets/audio/` in music, ambience and foley directories. Use Ogg/Opus as the costed set. A WebM/Opus rendition can replace a cue after support tests. Include cue ID, URL, MIME, byte cap, channel count, downbeat, loop samples, loudness trim and fallback ID. Serve the appropriate audio content type, range requests for long tracks and immutable caching for hashed files. Revalidate the small manifest. Test a real seek and a partial response. Never inline media in Rust, HTML, JSON or WASM.
2. **Unlock once.** A browser-side ES module owns the sampled mix. Resume from a user gesture, apply saved mute first, then fetch the current bed. Probe playability and handle actual decode failure. Unsupported, offline or denied playback leaves controls usable and the existing synthetic route available. Suppress the matching synth voice only once its replacement is ready. Ensure one listener and one effective volume control.
3. **Choose the right clock.** Stream long independent beds on two alternating media decks through gain nodes. Preload the next deck near a district boundary. Crossfade over two bars with equal power, using a 2 s residence test and 4 m exit margin to avoid retriggers. Allow free-running fades between unrelated beds. For tight synchronization, fetch the two combat stems lazily near the Ring or crypt, decode a bounded pair and schedule both against one audio clock at the same sample offset. Do not rely on two independent media players staying phase-locked.
4. **React to outcomes.** On battle start, duck exploration by 8 dB over 120 ms and play a short pickup immediately. Start the aligned pair at the next beat if ready. Otherwise maintain the bed until ready. Fade percussion in at a bar boundary. On victory, release combat over 250 ms, play the fanfare once and resume exploration under its tail. Retreat skips the fanfare. Clear stale loads on zone change. Persist mute and level through suspend, reconnect and device change.
5. **Protect headroom.** Route music, ambience, world foley, combat and UI through separate gains into a master limiter. Target music near -18 LUFS integrated, ambient bed about 10 dB below it and final peak at or below -1 dBTP. Duck music 4 dB for critical feedback. Cap simultaneous voices at 24 including two music decks, four ambience loops and reserved action and UI slots. Discard distant incidental voices first. Provide independent sliders, subtitles or visual cues, reduced dynamics and mono checks.

**Event contract.** Follow the ADR-0022 client bus. Zone and battle messages select presets. An audio cue carries an event ID increasing within the session, space revision, cue kind, optional source position and material, outcome and local tick. Forward batches through the existing frontend boundary where possible. Update listener XZ and camera yaw at 20 Hz with smoothed gain. Never scrape translated HUD text. If position, contact or outcome is missing, budget the bridge explicitly and offset its raw bytes before release. A repeated snapshot must never replay a reward. Release previous-zone loops, reject old revision events and bound deduplication to the current session.

**Day and weather.** Keep the opening fixed at dawn until the Elder answers. On return visits, use the zone's presentation clock to trade day birds for evening insects and attenuate the upper register of the exploration bed by 3 dB over two bars. Reuse the same score. Weather, shelter and time affect the mix independently of battle state. If time data is absent, use dawn. A muted player gets the same directional information through the visible sail, wind streamers and lanterns.

### Spatial staging and detail

| Place | Bed and source | Proposed mix rule |
|---|---|---|
| Dais and exposed rim | High-altitude breeze and distant bronze | Broad stereo wind. Reduce by 6 dB behind the shrine wall and leave the mentor audible. |
| Terraces and pond | Bird phrases, mill axle, stream, waterfall at the drop | Attach babble to the nearest brook segment and roar to the fall lip. Full level inside 3 m, half amplitude at 6 m, fade to silence by 28 m. |
| Grove | Leaves, scattered birds, hollow log taps | Use three perches with irregular 7 to 17 s gaps. Suppress birds during combat. |
| Quarry and Cloister | Hammer, bellows, forge embers, then isolated drips | Time the hammer to contact. Low-pass behind the mine lip. Leave one beat of silence before the crypt warning. |
| Harbor and inn | Rigging, timber strain, tavern crackle, distant skiff bell | Fade hearth from 2 to 10 m. Crossfade the wind at the threshold. Give the jetty bell priority over crowd detail. |

For a point emitter, hold gain at one to the near radius, then use near radius divided by distance with a smooth outer fade. Pan by the projection onto camera right, clamped to 0.75 each side. Smooth position changes over 80 ms. Use authored portal attenuation at doors. This is a lightweight stereo proposal with no acoustic ray tracing.

**Foley list.** Record four variations each for stone, grass, hollow planks and shallow water. Vary heel and toe by speed and avoid immediate repeats. Bridge boards add cable creak. Use the wet layer only on tagged puddles or a wading edge. Give UI focus a parchment tick, acceptance a damped bell and failure a soft wood stop. Separate spell preparation, release, travel and material impact. Predict only inexpensive local motion cues. Authoritative hit, shield, heal, defeat and loot messages settle the impact. A cast, impact and reward should remain distinguishable on laptop speakers at low volume.

## 8. Proposed Blender 5.3.1 and WebGL2 art direction

Prioritize the surfaces that fill the camera, then the moving silhouette, then transient effects. Maintain warm chalk faces, cooler fractured undersides, deep green leaf interiors and brass interaction points. Keep the highest contrast on the hero, objectives and danger tiles.

| Priority | Author in Blender | Runtime treatment and acceptance |
|---|---|---|
| 1. Ground and strata | Hand-paint large color masses over procedural slope, moisture and wear masks. Bake separate albedo, tangent normals and short-range AO. Use horizontal limestone bands, chipped ledges and moss only on damp recesses. | Reuse a 1,024² terrain atlas pair. Sample albedo as color, normal XY and AO as linear data. Reconstruct normal Z. Use a vertex blend mask for at most two materials at contact edges. Require continuous bands across chunk seams. |
| 2. Canopy and shade | Sculpt three to five uneven bough clusters per hero tree with dark branch forks and lit outer tips. Add a few cutout leaf cards only at open edges. Pin roots and paint tip weights. | Instance shared crown variants. Drive tip sway from world position, gust phase and branch weight. Match the shadow silhouette or use an opaque proxy. Multiply slow cloud shade by fine dapple under crowns. Keep paths visible through cutaway. |
| 3. Ground contact | Paint pale gravel down track centers, crushed grass at edges, moss under logs, wildflower islands beside fences and worn plank grain along travel. Place cut stalks behind the mill and repair patches on rails. | Instance small opaque clumps near the player. Replace distant blades with atlas color. Align scatter to surface normal and remove it from stand cells, rails and tactical masks. |
| 4. Water and falls | Bake a bank-distance mask, depth tint, flow direction and dark wet line. Shape a clean crest where the pond spills. | Reuse the caustic function. Distort an authored sky reflection with two scrolling ripples. Add broken foam where the bank mask meets flow and two wind-bent mist ribbons at the plunge. No second scene render. |
| 5. Atmospheric depth | Open three framed views of the island keel. Keep the sail clear of pale cloud silhouettes. | Use two slowly drifting cloud layers at 18 and 36 m below the harbor, with parallax, height fog and sparse sun shafts. This approximates volume with thin layers. Skip full-screen ray marching. |

**Implementation seam.** The current environment vertex path accepts position, normal and color. Hero material support does not automatically texture landscape meshes. Add an explicit scenery material binding or world-projected UVs with a consistent cliff basis. Use packed channels, padded atlas gutters, mipmaps, slope-aware projection and fade fine normals at distance. Keep baked AO off animated characters. Externalize new shader variants as static resources with a known fallback. Existing packed shader text still costs WASM bytes. Measure any binding changes.

### Living-world cue sheet

Give each district one slow motion, one intermittent action and one sound that predicts a place just outside the frame. Use a deterministic cosmetic seed per patch. It must never enter simulation state.

| Cue | Placement and behavior | Maximum visible instances |
|---|---|---:|
| Dust and pollen | Grazing light over the Dais and wheat. Fade at the patch edge. | 40 |
| Blossom petals | Shed from the leeward bough, tumble, settle and vanish in grass. | 24 |
| Spray and mist | Short ballistic droplets above the pond plus two soft ribbons at the plunge. | 24 |
| Lantern halos, warm fireflies and embers | Stable halo at the wick, slow fireflies in shade, short sparks at forge contacts. | 24 |
| Birds, butterflies and fish | Two banking birds, four wing pairs by flower clusters, two fish below the bridge. | 8 |
| Footprints and splashes | Brief damp marks on stone and shallow contact rings. Pool and reuse oldest first. | 8 |
| Total exploration allowance | Replaces the v1 ambient submission. Reserve spell effects separately. | 128 |

Cull by patch and camera before submission. Cap ambient effects at 32 during combat and zero over the tactical board. Hide moving foreground cards in tactical mode. Reduced motion freezes cloud drift and sway, removes petals and preserves static location and hazard markers. During a rain preset, trade pollen for droplets within the same cap, darken porous stone and crossfade birds into shelter. No rain-induced stat or movement changes.

## 9. Proposed delivery budgets and release gates

**One island visit, one complete asset set.** Count every unique delivered file in the release manifest once, including optional rooms, all music and the incremental browser module. Use file bytes before HTTP compression. No reliance on a warm cache or duplicate codec downloads. Existing shared engine, account UI and mainland assets are outside this island budget. Count anything newly required by the island, even when shared later.

| Cost center | First view cap, KiB | Full visit cap, KiB | Production constraint |
|---|---:|---:|---|
| Terrain, cliffs, architecture GLBs | 512 | 1,984 | Split by visibility and reuse modular shells. Include the three crypt rooms. |
| Nature and settlement props GLBs | 128 | 512 | Shared trees, mill, rails, workbenches, fauna and repeated trims |
| Cast, rigs and animation GLBs | 288 | 1,216 | Shared rigs, modular silhouettes and short clips. Keep the mainland boss out. |
| Albedo, normals and packed AO | 320 | 1,120 | Terrain pair 640, canopy and trim 320, cast accents 160 |
| Water, cloud and effect atlases | 32 | 128 | Shared masks and sprites |
| Original music | 0 | 1,792 | Five Opus assets. Presume the entire set is eventually requested. |
| Ambience | 0 | 512 | Six 12 s mono loops at 48 kbit/s use about 432,000 bytes. Reserve the rest for accents and overhead. |
| Foley, UI and spell one-shots | 0 | 256 | Up to 48 short clips, average packaged size at most 5.33 KiB |
| Zone manifest, JS and shader resources | 64 | 160 | Include descriptors and any new browser-side loading logic |
| Total | 1,344 | 7,680 | 7.50 MiB, 7,864,320 bytes. Leave 512 KiB below 8 MiB unallocated. |

First view means the resources needed to see the Dais and move. Request the first audible music bytes on unlock, outside the blocking path but inside the full cap. Stream the terrace approaching the arch. Prefetch one adjacent path branch, cancel stale requests and evict distant meshes after crossing. Keep a low-detail skyline resident. A missing chunk preserves the last safe view and offers retry. Do not silently drop navigation geometry.

**Repacking is mandatory for these numbers.** The current world and cast are 3,326,648 and 2,284,844 bytes. The entire proposed GLB allowance is 3,712 KiB or 3,801,088 bytes. That requires saving at least 1,810,404 bytes against v1 even as the island grows. Start with indexed shared meshes, fewer duplicated hard-edge vertices, compact attributes supported by the loader, modular reuse and lower-detail distant geometry. Test the Dais, one grove and one rig first. If measured extrapolation fails, cut geometry and unique variants before approving full production. Do not assume a new decoder fits the WASM gate.

**Zero-byte rule.** Music, samples, textures, schedules for presentation and zone art contain zero bytes embedded in WASM. Ship them as external data. For implementation changes, require final raw module size no larger than the frozen pre-phase module and no larger than 409,600 bytes. Keep the original program baseline as a cumulative ceiling too. A new event bridge, larger index, asset reader, shader binding or client prediction change can add code. Remove equivalent bytes, for example by moving matching synth or shader data out, and remeasure. Block the phase if net growth remains. The pure media swap should leave the module byte-identical. No result here demonstrates a future binary size.

### Frame and memory targets

At 120 Hz the deadline is 8.33 ms. Treat that as a target for a named reference device and resolution. Before sign-off record GPU, OS, browser, refresh rate, pixel ratio and thermal state. Use a 1,440 x 900 internal buffer on a 120 Hz or faster display. Avoid implying every browser or GPU will sustain that rate.

| Budget | Proposed pass condition |
|---|---|
| CPU | p95 main-thread work at most 4.0 ms including at most 0.4 ms for ambient scheduling. Defer expensive uploads during combat. |
| GPU | p95 at most 6.5 ms. Allocate 3.2 opaque, 1.2 shadow, 1.1 water and effects, 1.0 hero and UI. CPU and GPU overlap. |
| Frame delivery | After warm-up, measure three 120 s passes. Target p95 frame interval at most 8.5 ms, p99 at most 12 ms and no sustained missed refreshes. Record cold-stream stalls separately. |
| Scene | At most 120 visible submissions including shadows, 160,000 submitted triangles and one shadow map. Instance repeated detail, use visibility cells and two distance LODs. |
| Residency | Island GPU resources at most 64 MiB with mip levels. Decoded PCM at most 40 MiB. The combat pair alone uses about 22 MiB at 48 kHz float32. Evict idle buffers. |

Run the arch panorama, Grove-to-pond sprint, rain at the mill, crowded harbor and full-board fight with effects. On pressure, first drop distant alpha cards, then soften secondary cloud motion, reduce spray and step down shadow resolution. Preserve resolution of text, silhouettes, tile edges, targeting and hazard patterns. Supply a stable 60 Hz quality tier where the reference target is missed.

## 10. Phased decision and verification plan

**Architecture prerequisite.** Use the accepted descriptor and message boundaries once available. The zone descriptor selects local map, camera, environment, audio and emitter presets. The island opens its own radar first. Use a scale derived from zone bounds. Keep all seven districts in one exterior space. Use separate encounter instances for crypt boards. Change zones atomically and discard late messages from the prior space.

| Phase | Deliverable and responsibility | Evidence required to exit |
|---|---|---|
| 1. Music, audio and living effects | Audio and client teams build the manifest staging path, buses, trigger deduplication, streaming decks, combat pair and pooled emitters. Pilot the Dais, falls and Ring on v1. | Validate MIME, seek, cold start, gesture denial, blocked codec, mute, suspend, reconnect, rapid battle transitions and no duplicate synth. Verify 20 clean loop wraps and one victory cue. Check caps and no WASM growth. |
| 2. Nature, terrain and atmosphere | Environment and rendering teams deliver one representative slice from meadow through grove to cliff. Bake the material pair, animate canopy weights, replace hardcoded foam, add cloud depth and perform the pack-size trial. | Pass measured frame and memory budgets on the slice with worst-case overlaps. Confirm tactical clarity, shadow consistency, no atlas seams or floating props and an affordable whole-island projection. |
| 3. World, professions and encounters | Simulation and world teams widen the grid, migrate node state, lock the route graph, then build all seven districts, ten NPCs, nine species, seven stations, twelve quests and the three-room crypt. | Prove connected navigation and migration, verify site and quest totals, complete the guided path with all Orders, test contested harvests and retries, run final full-island performance, size and accessibility checks. |

### Simulation and migration checks

- Keep branded identifiers in `kernel` and scalar geometry in dependency-free `sim-math`. Use fixed-point positions and server ticks. Update proofs for new scalar functions. Keep the shared simulation deterministic and independent of browser, rendering, network and wall-clock APIs.
- Generate one authoritative, versioned set of planes, hazards, stand cells and landmarks. Match the spawn in simulation, camera, quest tests, radar and export. Use 16-bit axes and checked widened products. Compare every one of 85,760 samples, including blocked and water cells, against the offline export. Check the maximum valid index, corner cutting, negative edges and disconnected pockets. Profile the larger route scratch allocation under repeated clicks.
- Preserve the original three sample flags. Give the 29 extra plots stable zone-local IDs and a versioned readiness bitset with per-plot growth ticks on the server. Separate the eight-resource inventory from the legacy three-counter view. Negotiate the new snapshot format, reject out-of-range slots and test old character migration. Never shift a legacy mask by an expanded ID.
- Clients send typed intents only. The room validates space, distance, target, tool, ownership, cooldown, resource cost and battle state. Apply changes once, persist receipts through the database reactor and publish interest-filtered snapshots. A lost reply, duplicate request or reconnect cannot grow a second tree or grant a second reward.
- Run future implementation gates `just pr-ready`, `just check`, `just check-assets`, `just verify-formal` and `just wasm-build`. Record raw size before and after each phase. Check EN, FR, ES, PT and JA, including 130% text, motion reduction, sound off and non-color warnings. Run actual GPU and listening tests only during authorized implementation QA.

**Player acceptance.** With five first-time players, at least four should reach the Elder in 60 seconds and land in 8 to 10 active minutes without coaching. Time the 120 to 180 second scenic walk separately with no dialogue waits. Observe whether players can point to the harbor at the Dais, find the brook by sound or sight, return from the Grove without opening the atlas and leave after losing the optional boss. A longer mandatory tutorial is a failure even if total content rises.

**Study receipt.** Offline source and data checks only. The in-memory document check found 22 rectangular Markdown tables with 127 body rows, 21 resolving local links and zero U+2013 or U+2014 characters. The eight selected Unity bundles resolved all 137 scoped maps. Retro filenames matched 9,310 of 9,310 map IDs. Wakfu topology, environment and light keys matched for all four candidates including the separate dungeon. Dawnbreak flood fill reached 3,485 of 3,485 walk cells. No game, browser, build, listening test, timing capture or gameplay QA was run. All proposed sizes, route timings, appearance and performance remain acceptance targets.
