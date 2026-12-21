# Solvane | The spellbook of the Six Orders

**Gilded Atelier · Worker 28-Spells · 21 December 2026 · Interaction and production proposal**

**Open on a decision the player can make.** As a Riftweaver, put Wet on one enemy with Astral Thread. Point Orbital Fault at the group. One enemy takes the bonus. The others still take the hit and can be Shocked. A new player should be able to explain that distinction in ten seconds.

The companion is [the interactive 1440 × 900 proposal](file:///Users/s/.gemini/antigravity/brain/496f9746-3e2f-49de-87fc-61c281e5f817/ui_proposals/proposal_wave28_spellbook_and_icons.html). Serve it with the project asset root mounted at `/assets/runtime/` for Dawnbreak Isle and the hero portrait. All art for the new spells, crests, passives, actors, and effects is procedural and embedded. Switch Orders across the top. Try the second mark, move the aim, place a pillar, change the preview level, assign a spell, then press K. The combat example compares the current Solvane motifs with the painted set in the same sockets. The draft stays in this page.

## Six measured findings

The study question was how to retain a spell's identity across a tiny command slot, a build decision and an impact on the field. The evidence below measures installed resources and authored layout records. It cannot establish the exact live screen composition, first-use comprehension, brush technique, motion, input latency or a ranking of the games.

| Finding | Local evidence | Solvane decision |
|---|---|---|
| 1. Give inspection more image detail | Dofus has two spell sets with 3,374 Sprite records each, one entirely 48 × 48 and one entirely 96 × 96. Waven's spells bundle contains 1,746 Sprite records. 1,744 rectangles are 156 × 156 and two are 176 × 176. Wakfu's 1,165 files under its nominal 64 spell family have 1,160 headers at 64 × 64 and five at 54 × 54. [D, V, W] | Our vector sheet already has 72 distinct drawings. Give their filled, individually lit successors a 128 px source, a 96 px inspection view and a 44 px recognition test. Source dimensions do not establish HUD dimensions. |
| 2. Separate choosing from reading | Of 695 Dofus visual trees, 25 have spell-related names, 13 of those contain grid markers and 10 level markers. One tree pairs 826 × 57 and 47 × 47 item dimensions. Another declares item size 35. These are authored units. [D] | The current 54 px medallion shares a row with a summary, power and special text. Show all twelve choices together and move those details to one stable inspector. [S] |
| 3. Couple a class with a move | Two Dofus trees have both class-family and role markers. One of them also has spell markers. Wakfu has 39 class portrait headers at 76 × 75 and 38 paired illustrations at 944 × 580. Waven's deity UI contains 12 square 144 px sprite rectangles and eight 500 × 1180 rectangles. [D, W, V] | Solvane has a role and lore string per Order. Use a persistent seal, a short playing instruction, five named axes and two playable examples. A crest must still work when the portrait is gone. |
| 4. Budget for states separately | Dofus separates 403 state sprites from its spell sets. In Wakfu's states family, 1,337 of 1,373 files are 64 × 64. In its elements family, 40 of 67 are 22 × 22. In Waven's passive modifiers, 59 of 62 sprite rectangles are 36 × 36. [D, W, V] | The current deck shows a shared star for both passives. Give each a named seal, use separate small state marks, and keep the two passive slots outside the ten actives. |
| 5. Show conditions beside the result | One of the 25 Dofus spell trees has six critical and four sight marker occurrences. Eight of the 59 tooltip-named trees contain a spell marker. These counts do not prove a toggle. [D] | Solvane already publishes sight, aim, center, area and ordered effects. Render those as a movable footprint and an explicit per-target calculation. Keep critical as an optional design experiment. |
| 6. Keep fight art consistent across contexts | Waven's fight bundle has 69 Sprite rectangles, all 72 × 72. Its separate skills bundle includes 128 rectangles at 100 × 100 and 27 at 296 × 216. Wakfu's spell inventory family has 17 files, all 136 × 188. [V, W] | Solvane uses one ten-slot layout and already paints cost, hotkey and cooldown. Keep one ID and one picture across contexts. Switch the secondary information from unlock level and placement to limits and legal targets. |

### Inspection receipt and limits

Read-only local measurements, run from the adjacent REA checkout. Only aggregate values and design deductions are reported. No games were run, no code was decompiled, no reference artwork was viewed or exported, and no commercial media, strings, programs, fonts or files were placed in either deliverable. This is a structure study. References to a class overview, spellbook or card describe design questions. The five axes and the interaction designs below are original proposals.

- **R.** REA 7.1.0, Node 22.22.0, TypeScript 5.9.3. Transpile the local `src/domain` modules in memory. `unityfsFormat.ts` verified ten version 8 headers and every declared size against disk. `zipEndOfCentralDirectory.ts`, `zip/zipCentralHeader.ts` and the binary reader walked all 22,940 GUI members to exactly 1,721,314 directory bytes. This was a source-module run. All install paths below are relative to `~/Library/Application Support/Ankama/Games/`.
- **D.** `dofus/Dofus.app/Contents/Resources/Data/StreamingAssets/aa/StandaloneOSX/uielements_assets_all.bundle`, 17,694,665 bytes and 624 blocks. Read intersecting blocks for the first 15,896,664-byte serialized file in memory with Python and local LZ4. Group class 114 records by script index, 695 trees and 1,183 style records. Case-fold layout metadata, distinguish record-name filters from body matches, and count a marker once per record unless occurrences are specified. The broad spell body scan returns 59 trees. Class-family counts use the breed marker. Numeric dimensions use length-prefixed attribute values. Substring hits can include nested references.
- **D, icon sizes.** Under `dofus/DofusContent/content/picto/spells/`, the 1x, 2x and state bundles measured 5,552,623 / 19,226,509 / 846,158 bytes. Their first serialized files measured 3,135,880 / 3,082,848 / 393,804 bytes. Class 213 Sprite and class 28 Texture2D counts agree within each file. The state rectangles split into 385 at 64 × 64, 16 at 48 × 64 and two at 66 × 66. Equal tier counts alone do not prove an ID pairing.
- **W.** `wakfu/contents/gui_jar/gui.jar`. Exclude directories, group by path family and read image header dimensions only. Spell, spell inventory, state, element, breed portrait and duo families were measured independently. These headers support a scale hierarchy. They do not prove any particular radar or in-game class screen.
- **V.** `waven/Waven.app/Contents/Resources/Data/StreamingAssets/AssetBundles/core/ui/`. REA byte counts for spells, skills, passive modifiers, fight, collection and gods were 32,576,121 / 854,046 / 47,012 / 442,734 / 140,477,921 / 19,947,638 respectively. Read the first serialized file in each bundle through its object table. Count class 213 rectangle widths and heights after the aligned name and two offsets. Spell texture count also equals 1,746. A rectangle need not represent a unique ability.
- **S.** [Rules](../../crates/sim-core/src/world/combat/ways.rs), [legacy kits](../../crates/sim-core/src/world/combat/spells.rs), [effects](../../crates/sim-core/src/world/combat/effects.rs), [passive triggers](../../crates/sim-core/src/world/combat/talents.rs), [passive text](../../crates/server-zone/src/auth_http/spells.rs), [deck constraints](../../crates/kernel/src/deck.rs), [client deck](../../crates/client-web/static/js/ui/deck.js), [current art](../../crates/client-web/static/css/ways.svg), [desktop CSS](../../crates/client-web/static/css/capstone.css) and the [selected workspace study](ANKAMA_COMPOSABLE_UI_CRAFT_STUDY.md). The static proposal pairs each current SVG title with the corresponding numeric rule. A running server may tune values.

## 1. Read the medallion before reading its name

The existing sheet is 1152 × 576 with 12 × 6 cells, five colored gradient pairs, a common rim and individual stroked symbols. Its 24-unit design scales the central path by 0.8. The 1.85-unit foreground becomes about 2.7 CSS px at 44 and 5.9 at 96. A repeated outline thickness and equal circular envelope leave small interior gaps doing most of the recognition work. A glance during movement is likely to lose those gaps first. Test this hypothesis against the same slots with labels hidden.

**At 44 × 44**, identify a single leaning, rising or expanding mass in silhouette. Leave dark wedges between lobes at least 3 px wide. Reserve a 27 to 32 px primary body, a narrow rim and one bright point. **At 96 × 96**, reveal the bevel, secondary cut, suspended motes, directional light and material. Keep the primary contour identical. Use the same ID in the bar, book, reaction strip, inspector and combat hover.

| Way | Color and moving light | Shape cue |
|---|---|---|
| Solar | `#ffb84d` molten gold, ember crimson shadows | Split sun rays, hot center, embers rise after impact |
| Tide | `#4fd8ff` azure, bioluminescent teal | Rounded water lens, low second ripple 100 ms later |
| Gale | `#b892ff` wind violet, `#7ef5d4` storm cyan | Cut feather, forked discharge with a fixed contact point |
| Root | `#6de27f` emerald, warm amber bark | Notched leaves, facets and climbing thorn tips |
| Utility / Order | `#f4d89e` gilded ivory, bronze | Enclosed crest, vertical chime and contained shell |

| Read at speed | Primary silhouette | Distinguishing example |
|---|---|---|
| Strike / Blade | One diagonal slash with an asymmetric cutting edge | Gleam Knife has a hilt, Kiln Arc has a broad trailing edge |
| Projectile / Bolt | A compressed head and narrowing directional arc | Astral Thread carries a drop, Glass Spark a shard |
| Area burst | Concentric shockwave, cross or radiating wedges | Orbital Fault has a broken star, Corona a closed sun |
| Shield / Ward | Broad hexagonal shoulder and pointed base | Stone Vow encloses an arch, Thorn Veil a leaf |
| Heal / Mending | Rising botanical cup or open bell and bright center | Rain Cup shows a vessel, Spring Table a bloom |
| Mobility / Push | Curved tail and open chevron, reversed hook for pulls | Crosswind Bash points out, Rebuff hooks back |

**Corner priority.** Keep the hotkey below left and amber star AP below right, then emerald wing MP and sapphire prism LP when nonzero. Give each number a solid backing. Remaining casts sit at the top as bright versus hollow pips. Use a frosted layer and central numeral only for a cooldown, × for a spent limit, and a lock plus level in the book. Never cover the whole face for a shortage of one resource. Highlight that cost and explain its deficit. Selection has a physical gold key at the top edge. Keep focus distinct in ivory.

## 2. Learn the Order in ten seconds

Read the crest and verb in seconds 0 to 2, the strongest two axes in 2 to 5, and a concrete two-spell route with costs and effect in 5 to 10. Radar numbers are editorial 1 to 5 ratings of the complete kit. They are independent of level and equipment. A three means an ordinary repeated option, a five a defining task. They are not win rates. Keep the text values readable without the polygon.

| Order and seal | First instruction | Damage | Protection | Placement | Support | Control |
|---|---|---:|---:|---:|---:|---:|
| Aegiswarden · star shield | Burn a foe to earn guard. Hold the line. | 3 | 5 | 4 | 3 | 4 |
| Riftweaver · split orbit | Mark with Tide. Fold space for a Gale detonation. | 5 | 2 | 5 | 2 | 3 |
| Hearthdruid · opening bloom | Save a wounded ally or turn a burn into recovery. | 3 | 3 | 2 | 5 | 3 |
| Golemsmith · arch hammer | Set a cairn and arrange who crosses it. | 4 | 4 | 4 | 3 | 4 |
| Briarhex · thorn and drop | Poison, siphon, then harvest two marks together. | 4 | 2 | 3 | 3 | 5 |
| Galeblade · forked feather | Blink behind the marked enemy and leave an exit. | 5 | 2 | 5 | 1 | 3 |

### The passive strip is a lesson in timing

Both earned passives apply automatically. The live preferred badge changes presentation only. In the proposal, selecting a passive takes the reader to a partner spell. A locked badge remains inspectable.

| Order | Level 4 | Level 12 | Try this route |
|---|---|---|---|
| Aegiswarden | Banked Heat gives 6 self shield on the first Burned application per turn | Counterweight gives Hasted on first shield absorption per round and pushes a living adjacent attacker 1 | Cinder Bell → Resonant Furnace for 6 AP, 2 LP. Spend Burned now or leave its ticks. |
| Riftweaver | Phase Shelter gives 8 shield on the first blink each turn | Afterimage returns 1 MP on first Wet spent per turn, cap 7 | Astral Thread → Orbital Fault costs 6 AP, 2 LP. Slip Horizon can fund protection on a positioning turn. |
| Hearthdruid | Nursery heals you 6 on the first effective heal of another hero per turn | Seed Coat gives the patient 10 shield on first allied Burned or Poisoned cleanse each turn | Rain Cup on a wounded burning ally can trigger both for 2 AP. Against an enemy, Ember Seed → Sun Cupping heals the caster. |
| Golemsmith | Iron Chorus gives 10 self shield on the first own cairn trigger per round | Hot Rivet burns a surviving foe on first direct hit within two of the live cairn each turn | Place Set Golem one tile beyond a foe, then Cairn Toss. Entry costs a foe 14 or grants an ally 18 shield. |
| Briarhex | Green Debt gives 5 shield on first Poisoned application each turn | Cinder Tax restores 1 LP after the first double spend on one enemy each turn, cap 6 | Thorn Lash → Sap Siphon spends poison. For Ash Harvest arrange both Burned and Poisoned with a teammate or successive turns. |
| Galeblade | Footwork grants 1 MP on first flank or rear hit per turn, cap 7 | Cold Steel gives 12 self shield on first rear hit per turn | Crescent Cut → Tempest Finish at the rear costs 6 AP, 2 LP. Use a prior blink or movement to align. |

### Explain the actual reaction before offering variants

Use the active program's explicit spend instructions, tested per affected target. **Wet + Orbital Fault (Gale) → +25% and Shocked.** Shocked is an independent apply operation. Burned as well as Wet on one recipient gives +50% total from two matches. Each adds one quarter of the same pre-resistance power. Gale Push instead spends Burned. A support spell clearing an ally's flags adds no damage. Ring centers can be empty. Show a separate mark count on each actual recipient.

| Badge | What its popover must answer |
|---|---|
| Burned | Two activation starts, base 8 Solar each, 10 with the matching gear bit. Scales from the source. Refresh or spend. |
| Wet | No tick. Lasts through the next activation unless consumed. Surface only actual consumers such as Binary Flare. |
| Shocked | No tick. Suppresses Lock through the next activation. |
| Rooted | No damage tick. Zero MP at the next refill after Hasted, with a protected refill window. |
| Guarded | Persists while shield remains. Show absorption before HP. |
| Hasted | One additional MP at the next activation, consumed at refill. |
| Weakened | The next damaging cast loses 25% across all recipients. Expires at the end of the next activation. |
| Poisoned | Two activation starts, base 7 Root each before scaling and resistance. Enables Sap Siphon or Ash Harvest. |

The prototype's **Concepts** tab isolates three requested experiments. Universal Wet + Gale → Shocked and +25% Chain would add triggers. Burned + Solar → Solar Flare and +30% Burst changes the multiplier. Rooted + Push → bonus Collision changes the collision predicate. None enter the displayed live formula. [Displacement](../../crates/sim-core/src/world/combat/forecast.rs) currently gives 8 on obstruction, 12 into a pit and Rooted on a surviving pit collision. Rooted alone grants no impact bonus. Front, Flank +10% and Backstab +25% are mutually exclusive. Preserve that distinction even in a short hover.

## 3. K opens a build workspace

| Surface | x, y · width × height in CSS pixels | Player decision |
|---|---|---|
| Order switcher | 266, 12 · 888 × 50 | Compare the six kits without changing a live character |
| Mastery | 18, 78 · 356 × 698 | Which route and which trigger? |
| Spellbook | 390, 78 · 580 × 698 | Which two spells do I leave out at level 18? |
| Anatomy | 986, 78 · 436 × 698 | Where will it land and what changes the number? |
| Direction A command console | 118, 796 · 1204 × 104 | Which key will I press under pressure? |

The companion reuses Proposal 1's actual Solvane frame declarations, 45 px handle, brushed metal gradient, mirrored lower spandrels, top crest, inset rails, 16 px gutters, typography and bottom console shell. The new interior trades bag rows for four lanes. Keep the Way order of the class, followed by Utility. Keep the first, middle and last techniques vertically aligned within each lane. The fourth lane has three utilities. The passive strip spans all four.

### Catalog and assignment

The active IDs are 32 through 103, twelve per playable row, separate from the 24 legacy actions in `spells.rs`. The row is the index in `ClassId::PLAYABLE`. Never use raw class ID arithmetic across the reserved gap. IDs 128 through 139 identify passives and 255 is an empty wire slot. The 72 × 21 numeric table contains **170 nonzero operations**.

| Operation | Count | Visual responsibility |
|---|---:|---|
| Damage / Heal / Shield | 48 / 7 / 15 | State the number and recipient. Split self recovery from enemy impact. |
| Push / Pull / Teleport | 6 / 6 / 8 | Draw the direction, destination and possible stop. |
| ApplyState / ConsumeState | 43 / 35 | Distinguish application, spending on a hit and support cleansing. |
| PlaceCairn | 2 | Empty tile, single entry, ally or enemy result. |

Keep ordered operations and the caster bit mask. For example, Keystone hits along a line and gives its caster 16 base shield once. Pale Bargain pulls and weakens foes on a ring and heals its caster once. The shorthand derived effect field alone loses this information.

1. Unlock the first three at level 1, then one each at 2, 3, 5, 7, 9, 11, 13, 15 and 18. Inspect any lock freely. Disable assignment and show the unlock level. Level preview has a separate local draft.
2. Select then click a destination, press 1 through 0 or drop onto a slot. Swap an existing ID. Replace only the destination for a new ID. Keep exactly the smaller of ten and the earned count, with no duplicates or foreign IDs. Retain a starter from the allowed zero-based offsets below. Undo a preset just like a slot change.
3. At level 18, preset buttons choose ten and order them. For earlier levels, discard locked entries and fill unused positions in unlock order. Keep the draft independent per Order and preview level. The sample never saves remotely. Production can pass one validated replacement via the existing deck writer and its session guards, then reconcile the returned character. Preserve the existing passive preference.

| Order | Required starter, at least one | Balanced Adventurer omits | Elemental Combo Burst omits | Frontline Guardian (Tank / Control) omits |
|---|---|---|---|---|
| Aegiswarden | 0 | 42, 43 | 35, 43 | 36, 38 |
| Riftweaver | 0, 1, 2 | 54, 55 | 47, 55 | 46, 50 |
| Hearthdruid | 0, 2 | 66, 67 | 59, 63 | 60, 61 |
| Golemsmith | 1, 2 | 78, 79 | 73, 79 | 72, 76 |
| Briarhex | 0, 1, 2 | 90, 91 | 87, 91 | 86, 90 |
| Galeblade | 0, 2 | 102, 103 | 95, 103 | 97, 98 |

The offset column is relative to each Order's first active. Omission columns are public IDs. Balanced preserves acquisition order. Burst brings primers next to consumers. Guardian prioritizes movement, wards and disruption within that Order's actual kit. These are starter suggestions, not claims about optimal builds.

### Inspect without losing the target

- Keep name, 96 px jewel, role, element, AP / MP / LP, turns to ready and casts per turn above the fold. Hover or focus a status to see its lifetime, tick and related techniques. Click to hold the popover and follow a link. Escape dismisses it. Render the same description on touch.
- Use Manhattan distance. Of 72 spells, 56 are free aim, 11 linear and five diagonal. Independently, 56 require sight. Linear means a shared row or column. Diagonal means equal nonzero absolute deltas, so range 2 to 5 admits distances 2 and 4. Distinguish enemy, ally, self, empty tile and ground. A ground attack still needs a living eligible enemy.
- The 7 × 7 grid shows aim candidates in teal, caster C, gold aim center, colored footprint and a striped pillar. Move the center with a click. **Far edge** moves the origin to the left to inspect distances through six. Always print the full count and any smaller visible count. Do not bend or shrink a radius to fit the window. An obscured candidate may still be hit by an area centered elsewhere. The sample models one pillar, no intervening bodies. Production uses the actual [board ray](../../crates/sim-core/src/board.rs) for sight and [arena](../../crates/sim-core/src/world/combat/arena.rs) for center legality and pillar clipping.

| Shape | Rows | Unobstructed mask relative to aim |
|---|---:|---|
| Single, including self-only Feint | 43 | Center only. Self is a targeting constraint. |
| Cross | 10 | Manhattan distance at most 1, five cells |
| Circle 2 | 6 | Distance at most 2, thirteen cells |
| Ring | 5 | Exactly 2, eight cells, empty center |
| Line-3 | 5 | Aim and two cells forward |
| Cone-3 | 3 | Forward depths 0, 1, 2 with widths 1, 3, 5 |

**Power preview.** Use integer floors after each stage. The rehearsal has zero universal power, resistance and guard, a mastery slider from 0 to 150, and a chosen facing. In live combat take the already scaled strike from `combat_spell` once. The [damage function](../../crates/sim-core/src/world/combat/units.rs) adds Power and matching mastery to the base percentage. Then apply Weakened if present, add 25% per matching flag, apply facing, resistance, shield and HP limits. [Integer scaling](../../crates/sim-math/src/lib.rs) makes 24 × 1.58 become **37**, then a rear hit becomes **46**. Rounding to 38 then 48 would overpromise. At Gale 58, Orbital Fault gives 31 → 48 → 60 with Wet or 72 with both marks. The latter is 90 from behind. Critically, a second enemy with neither mark stays at 48 from the front.

Elemental aid uses base times 100 plus half capped mastery, divided by 100, flooring both divisions. Utility aid stays flat. Actual healing caps at missing HP and shielding caps at half maximum HP less existing guard. **Critical ✦ is a 1.5× final-hit design preview** on damage only. No critical roll is present in the inspected path. Show the concept label whenever selected. Never ship this toggle as a promised result without an authoritative rule.

### Cast rehearsal

The right pane uses a local Canvas board and two original drawn pawns. A single clock advances charge (0 to 300 ms), flight (300 to 770), contact at 770, then a short floor signature and result. The number and state settle before the cycle resets at 2,540 ms. The grid and stage share one footprint function. Hold lightning endpoints steady, expand Tide ripples, lift Solar fragments, grow Root stems, close a ward around its recipient and break a blink trail in transit. Put the result on its recipient even when a self effect accompanies an attack. Keep the text result visible between cycles.

Replay starts a fresh cast. Pause freezes it. Reduced motion starts on the impact pose. Clear the frame callback on a selection change, hidden document, collapse, close or combat transition. Keep one bounded loop with a 32 ms paint interval. The stage illustrates a representative hit, open-lane displacement and fixed timing. It does not simulate enemy occupancy, collision destinations, lethal ordering, passive activation, gear, health caps or the live renderer. In production use frozen forecast recipients and consume each resolved event once. A decorative effect cannot change damage, timing or resources.

## 4. Take the lesson into combat

**Keep the keys in place.** Switch the console to a read-only battle bar. Show the actor, HP, AP, MP and LP at the same left anchor. The comparison sample has four practice enemies with separate flags. Hover, focus or select a spell. A primed unit receives a pale gold ellipse, electric edge, text and bonus. Reduced motion keeps a static rim. Toggle the current outline treatment and new medallions without changing slot order. Ready all removes example cooldown and limit overlays. The field example checks state compatibility only and labels it accordingly.

For example, hover Orbital Fault over a Wet enemy, a Burned enemy and a Rooted enemy. The first two receive separate +25% rings. The third receives none. Hover Slip Horizon, a Gale teleport, and all rings disappear. For a held target, show the selected spell, costs, reach, reason for any rejection, spend and remaining states. List shield absorbed, HP lost, displacement and collision separately. Keep the pointer free of the tooltip. Never spend the selected action on hover.

Use the current [combat controller](../../crates/client-web/static/js/ui/combat.js), [target inspector](../../crates/client-web/static/js/ui/targets.js) and [existing exports](../../crates/client-web/src/game_api.rs). On a revision change, cache unit side, authoritative HP, tile, facing and flags. Match active spend flags against living opponents. Remove the highlight on key release, departure, target change, cast failure, revision, teardown or disconnect. Keep spent and cooldown reasons accessible to focus. Promote a match to a legal hit only when the existing forecast confirms the recipient. **A tile ID is insufficient to place a screen-space rim.** Use an existing projected anchor where available or show the mark in the target row and tactical inset. A new camera export would fall outside this budget. Do not reverse-project the 3D world from a fixed screenshot.

## 5. Production blueprint with zero additional WASM bytes

### Art delivery

Target the installed Blender 5.3.1 with Cycles for a later art pass. This is a render specification. The proposal contains no generated PNG or Blender file.

1. Author six original crest families. Index 72 collections by public ID. Place the main silhouette at 70 to 76% of a square orthographic view. Model a carved body, polished inlay, separate rim, recessed enamel and a small directional effect. Keep all price, lock, hotkey, pip and text layers in DOM.
2. Use a 2.4-unit orthographic width, a 2-unit medallion, 0.06-unit relief and 0.025-unit bevels as initial art settings. Try a broad upper-left key, a cool right rim and restrained colored bounce. Compare highlights on a fixed exposure sheet. Hold the same camera axis across all Orders. Paint shadow breaks, edge wear and one focal glint by hand.
3. Render each master at 512 × 512, 96 samples, transparent surround. Keep a linear working master, composite once for sRGB, downsample in premultiplied color and inspect both target sizes. Reserve four final pixels per side for edge bleed. Avoid dark fringes and neighbor sampling at fractional scale.
4. Treat `spells_way_atlas.png` as a working contact sheet name. Ship a **single** `spells_72_atlas.png`, 1536 × 1024, 12 columns by eight rows at 128 × 128. Rows 0 to 5 hold the six kits in unlock order. Rows 6 and 7 stay transparent for compression and future use. The passive and crest vector marks live in the static UI. Do not ship duplicate per-Way sheets.
5. For `n = id - 32` use column `n % 12` and row `floor(n / 12)`. Set CSS background size to `1200% 800%` and position to `100 × column / 11` percent and `100 × row / 7` percent. The current SVG uses a different vertical denominator. Preserve the legacy 4 × 6 path and handle empty IDs separately. Preload, decode, then switch as one revision. Keep current art if decode fails.
6. Gate the PNG at **≤ 2.2 MiB**, at most 2,306,867 bytes. Decoded RGBA costs 6 MiB before additional copies. Check lossless compression first, then reduce unused alpha noise or palette complexity under visual review. Test all 72 at 44 and 96 px at 1× and 2×, in grayscale and with cost overlays. Record failures by ID. A 128 px source may soften at a 192-device-pixel inspection size. Compare before increasing the budget.

### Integration plan

Reuse the [Gilded Atelier manager contract](ANKAMA_COMPOSABLE_UI_CRAFT_STUDY.md). Keep a nonmodal window group with three independent grips and one K focus return. Use the existing 2 px surround and 45 px handle. Store position, pin and collapse under character, breakpoint and layout version in production. Keep the combat panel stack suspended until the result is dismissed. Escape must still dismiss a result offline. At narrow widths page between mastery, book and inspector while keeping the ten slots reachable in two rows of five. Preserve focus and the selected ID on reflow.

| Proposed ES module | Target lines, maximum 450 per file | Responsibility |
|---|---:|---|
| `ui/deck.js` | 240 | Preserve catalog caching, request guards, writer and passive preference |
| `ui/order-profile.js` | 180 | Roles, localizable identity, passive links and two coached routes |
| `ui/spell-art.js` | 120 | Atlas fallback, empty cell, cost, cooldown and pip layers |
| `ui/spellbook.js` | 320 | K, panel focus, level, keyboard, touch, drag, undo and presets |
| `ui/spell-inspector.js` | 270 | Ordered effects, popovers, scaled stages and support conditions |
| `ui/spell-grid.js` | 190 | Sample geometry, sight masks, clipped count and alternate origin |
| `ui/spell-rehearsal.js` | 300 | Local clock, replay, contact, reduced motion and cleanup |
| `ui/spell-priming.js` | 170 | Read-only state matching, forecast reconciliation and target marks |

The catalog [projection](../../crates/server-zone/src/content_reload/spells.rs) supplies effect descriptions as formatted strings including optional self targeting. Parse the known grammar once with a strict mapping. On unknown syntax, display the supplied summary and suppress inferred bonuses. Never interpret text as executable code. Bind UI to IDs and localized labels. Production requires schema coverage for every consumed JSON field, including optional and error responses, plus EN / FR / ES / PT / JA parity.

No Rust, dependencies, assets, data, build pipeline, protocol or WASM exports change here. The proposal adds **0 WASM bytes by construction**. Static download, decoded art, JS memory and composition still cost resources. The budget assumes browser-only presentation using existing exports. Neither a compiled binary comparison nor a shipping atlas size measurement has been performed. A failure painting a preview must leave the deck, close controls and client frame loop operational. No new combat rule or server writer is part of this proposal.

### Decision tests before production

- **Ten seconds.** Give a new player a random Order. Ask them to name its strength, pick an opener and predict what the second spell spends. Record all three answers, time and false positives. Proposed gate is at least eight of ten players per Order getting all three.
- **Recognition.** Randomize current and proposed 44 px slots with key labels hidden. Measure role and Way separately, then repeat at 96 px and with hue removed. Require a lower median decision time without higher error. Track confusion pairs such as pull versus push and cleanse versus spend.
- **Truth.** Cross-check every shape against engine forecasts with a pillar, living blocker, missing mark and double mark. Verify the empty ring center, caster-only riders and ultimate costs. Do not overstate a fixture as a live preview.
- **Resilience.** Check touch assignment, keyboard focus, 1 through 0, cancellation, reduced motion, narrow windows, missing images, saved layout recovery, delayed writes and offline dismissal. Capture first charge, contact, recovery and empty floor on actual hardware before claiming parity.

## Verification receipt

On 21 December 2026 a read-only `python3 -B -` verifier checked the two files, resolved study links, inspected local PNG headers and compared the embedded names and numeric rules to the current source rows. It parsed the HTML script boundaries and ran `node --check -` for each inline script and the combined program. The following output was recorded on exit 0.

~~~text
ANKAMA_SPELLBOOK_ICONS_AND_CLASS_IDENTITY_STUDY.md forbidden dashes 0
proposal_wave28_spellbook_and_icons.html forbidden dashes 0
21 study links resolve
/assets/runtime/textures/equipment_act1_ext_preview.png (2224, 1794) OK
/assets/runtime/world_dawnbreak_v2_preview.png (4404, 3132) OK
node --check OK individually and combined [154, 164, 172, 166, 220]
72 names and 72 x 21 rule fields match, 170 operations
OK
~~~

A separate Node harness used parse5, CSS Tree, jsdom and native Canvas backing surfaces in memory. It drove DOM actions, checked every default footprint and counted candidate cells across alternate views. It painted each spell at 10, 500, 1080 and 2250 ms. The candidate total includes repeated cells across fixtures. The 324 draft cases cover three presets at each of eighteen levels for six Orders. The harness exited 0.

~~~text
parse5 and CSS Tree OK
Mastery, facing, critical, state links, reaction stacking, LoS, deck, lock, drag, undo, panel controls and playback OK
Order 1 OK
Order 2 OK
Order 3 OK
Order 4 OK
Order 5 OK
Order 6 OK
72 actives, 12 passive links, 324 preset/level/Order cases, 288 cast frames, 4908 aim cells, 6 combat comparisons OK
~~~

I reviewed in-memory contact sheets of the original glyphs at both sizes and representative cast frames. The checks exercise script behavior and drawing. They do not establish browser layout, exact pixel parity, real pointing-device hit tests, speed on a GPU or a player's comprehension. No browser, client, server, build, repository gate or source-control write was run for these two design artifacts.
