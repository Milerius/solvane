# The eight Mystic-Medieval Orders

Valdoria's bridge has a broken rune on the west rail. An Aegiswarden hears a missing beat when they strike it. A Riftweaver sees the gap as a place to hang a star. A Hearthdruid finds a pocket of warm stone just wide enough for a bowl. The same place should invite eight different things to do.

This is the canonical design for the class picker, Blender 5.3.1 heroes, combat lessons and town greetings. It carries the tactics and numeric order of the [original kits](CODEX_CLASS_AND_CHARACTER_PROPOSAL.md) into the [three connected regions](../adr/ADR-0003-free-world-3d-poc.md). Valdoria is the Sun Sanctuary of Living Runes, Solmere holds the Drowned Abbeys and Emerald Terraces, and Aethelwood spans the Canopy Citadels and Amber Glades. Origin describes where an Order learned its craft. All eight can travel together.

| Class ID | Order | Calling | First decision | Original kit |
|---:|---|---|---|---|
| 0 | Aegiswarden | Runic Sentinel | Which way should the target bounce? | Keelbell |
| 1 | Riftweaver | Astral Cartographer | Who gets the first crossing? | Pleat |
| 2 | Hearthdruid | Sylvan Alchemist | Who should carry the last serving? | Saffron |
| 3 | Golemsmith | Runebound Sculptor | Which of two parallel steps should a wall stop? | Kilncall |
| 4 | Briarhex | Thorn Scribe | Dry the trap now or save the movement point? | Calico |
| 5 | Chronoseer | Sun-Dial Astromancer | Will anyone still be there at dawn? | Silverplate |
| 6 | Galeblade | Sylvan Duelist | Spend the thread on a strike or a way out? | Sheartail |
| 7 | Oathbroker | Covenant Inquisitor | Which action can the rival afford to skip? | Tollcrow |

The tables define the target kits. The [starter simulation](../../crates/sim-core/src/lib.rs) supplies the practice board and sight test. Its generic spells remain separate. Use the worked turns as scripted studio previews until their shared combat rules ship.

## How to play the lessons

- **Board.** Use a 7 by 7 grid with coordinates 0..6. East adds 1 to x, south adds 1 to y. Fixed pillars stand at (3,2), (2,4) and (4,4). Reset the board for each lesson. Place only the specified actors. Use 140 HP practice enemies, no starting shields, and no build modifiers.
- **Turn.** Refill to 6 action points (AP) and 3 movement points (MP). Pay both columns plus any resource named in the effect. Each slot 0..5 is local to its Order and usable once per turn unless specified. Choose one optional build path before combat. Its change applies to the base kit throughout the fight.
- **Aim.** Ranges include both ends and count Manhattan cells from the caster unless a different origin is given. Line requires the same row or column. Clear checks integer Bresenham line of sight (LoS) from that origin. Pillars block intervening cells. Units do not block sight. Arc ignores cover. Self requires no ray. A pillar targeted for removal is a legal endpoint.
- **Space.** Walk one open cardinal cell for 1 MP. Adjacent means four sides. A ring is the eight surrounding cells. A cross includes the center and its four neighbors. Clip areas at the board edge. Empty means walkable and free of units, props and floor effects. A mark for a future echo reserves no space.
- **Movement.** Pay only listed costs for spell movement. Push away and pull toward the origin along the cast line, one cell at a time. Units, solid props, pillars and edges stop movement. Resolve entry effects after every step, including forced steps. Swaps exchange positions atomically. Swaps and teleports check only landings. No entry effect can trigger itself again in the same movement.
- **Health.** Hit means raw damage to an enemy. Allies include self unless excluded. Shields add, absorb damage before HP and expire at the start of the recipient's next turn. Healing stops at maximum HP. Remove defeated units immediately. A destroyed target no longer moves. Resolve simultaneous targets in ascending unit ID.
- **Timing.** Start by expiring shields, applying refill changes, then firing due echoes. Net refill adjustments last one turn and clamp to plus or minus 1 AP and 2 MP. End-of-turn meals precede drying and expiry. A duration through your next turn ends after that turn's actions. Clear a defeated owner's persistent effects. Summons use their owner's turn boundaries.
- **Preview.** Draw costs, origins, occupied destinations, collisions and delayed cells before commitment. The server validates choices against the current board. Reject illegal casts without spending resources. Keep trigger symbols, direction arrows and remaining charges visible in grayscale.

## Character and town contracts

**Rig.** Follow the [Valdoria exporter](../../assets/blender/export_valdoria_runtime.py). Author in meters, with Z up in Blender and Y up in glTF. Put `Hero_<Order>` at the midpoint between the soles. Keep the chibi eyes near 0.88 m, shoulders at 0.68 m and hips at 0.40 m. Each listed prefix owns rigid `Head`, `Torso`, `ArmL`, `ArmR`, `LegL`, `LegR` and `Cloak` children. Pivot at the neck, waist, shoulders, hips and collar respectively. Side labels use the wearer's left and right. Additional pivots below are art targets. Keep the same footprint and signature prop in both body cuts, with or without headgear.

**Movement.** Use a 24-frame walk loop at 24 fps with opposite foot contacts at frames 0 and 12. Drive its phase from distance traveled, one cycle per 1.2 m. The simulation owns root translation and yaw. Keep greetings in place. Low-motion mode holds the contact pose and shows the same symbol and caption.

**Street play.** Greeting 3 at a named prop within 2 m starts that Order's interaction. A companion can answer with clap within 3 seconds at the same prop. The solo action always finishes. Paired flourishes need a deliberate response. Walking away cancels the pose. Use local lighting, foley and moving foliage only. Leave paths, inventories, combat resources and other players' movement unchanged.

## 0. Aegiswarden | Runic Sentinel

Valdoria's bridge keepers teach a recruit to turn a rolling stone before they let them carry the hammer.

**Silhouette and rig.** A squat, flat-topped helm sits behind a brass-edged kite shield, 0.36 m wide by 0.44 m tall. On `Hero_Aegiswarden`, turn `Aegis_ArmL` with its shield 35 degrees toward the chosen exit. Draw the hammer on `Aegis_ArmR` back 55 degrees. Strike on frame 8, recoil the torso 8 degrees on frame 10 and settle by frame 18. The two studs on the shield light in bounce order.

**Passive | Bank shot.** On the first obstruction of each push you cause, hit the pushed enemy for 8 more. Turn all unused steps, including the blocked step, 90 degrees left or right as chosen in the preview. A second obstruction ends the push without another hit. Show both exits even if one is blocked. Enemies can destroy a rune pillar with direct damaging attacks.

**Build paths**

- **Bellfounder** adds 8 damage to the first collision.
- **Bridge Guard** gives 12 shield to the nearest ally within 2 of the enemy's cell at impact. Lowest unit ID wins a tie.
- **Stone Circle** allows two rune pillars. A third replaces the oldest.

| Slot | Spell | AP | MP | Range | LoS | Resolution |
|---:|---|---:|---:|---|---|---|
| 0 | Raise Rune | 1 | 0 | 1..3 | Clear | Set a solid 12 HP rune pillar on empty ground through your next turn. Replace your previous pillar. |
| 1 | Shield Drive | 2 | 0 | 1..2 line | Clear | Hit for 16, then push 2. Choose the bank direction before the strike. |
| 2 | Hammer Hook | 2 | 1 | 2..4 line | Clear | Hit for 12 and pull 2. Pulling cannot bank. |
| 3 | Take the Watch | 2 | 0 | 1 | Clear | Swap with another ally and give them 18 shield. |
| 4 | Ring the Stone | 3 | 0 | 1..4 | Clear | Shatter one of your rune pillars. Hit enemies in its ring for 24 each. |
| 5 | Moss Lining | 1 | 1 | 0..2 | Clear | Give an ally 8 shield, or 16 if they are adjacent to your rune pillar. |

**Worked turn (6 AP / 3 MP).** From (0,5) walk via (0,4) and (0,3) to (1,3). Raise Rune at (4,3). Shield Drive the enemy at (2,3) east to (3,3). The second step strikes the rune. Bank south to (3,4), since north is solid. Ring the Stone catches the diagonal. Spend 1 + 2 + 3 AP and 3 walking MP. Deal 16 + 8 + 24 = **48 damage**.

**Street greeting | Sound the rail**

- **Valdoria.** Knock the west bridge rail twice. A clap supplies the missing third beat and wakes the carved fish under the rail.
- **Solmere.** Catch a falling abbey drip on the shield boss. A second beat sends two concentric ripples through the reflected windows.
- **Aethelwood.** Hold the shield under an amber oak. A falling acorn bounces into a hollow trunk where a squirrel taps back.

## 1. Riftweaver | Astral Cartographer

Valdoria's waystone cutters and Solmere's tide readers chart the same stars from opposite banks. Every crossing they draw works both ways.

**Silhouette and rig.** A pointed indigo hood leans away from three open rings above the left palm. On `Hero_Riftweaver`, center `Rift_Astrolabe` at 0.824 m, 0.367 m left of the root. Counter-rotate its 0.127 m and 0.099 m radius hoops once every 4 and 6 seconds. Tilt `Rift_ArmR` to sight along the forked staff. Snap both hoops into a single circle for 4 frames when a gate opens.

**Passive | Twin meridians.** Two anchors create public ley portals. Each acting turn permits one successful crossing per pair for either team. Enter either anchor to emerge on the other and end that movement. A blocked exit leaves the entrant on the near anchor and preserves the charge. Dim the connecting line after use. Both anchors expire at the end of the turn following pairing on the caster's own clock. Moving an anchor cannot refresh a spent crossing.

**Build paths**

- **Comet** adds 10 damage if Star Current sends its target through a portal.
- **Ferryman** gives a friendly traveler 14 shield on exit.
- **Surveyor** lets you move one anchor to an adjacent empty square for free at turn start, preserving separation and expiry.

| Slot | Spell | AP | MP | Range | LoS | Resolution |
|---:|---|---:|---:|---|---|---|
| 0 | Pin a Star | 1 | 0 | 1..4 | Arc | Place an anchor on empty ground at least 2 from the retained anchor. Twice per turn. Replace the oldest on a third placement. A lone anchor lasts through your next turn. |
| 1 | Star Current | 2 | 0 | 1..3 line | Clear | Hit for 14, then push 1. A portal checks entry before the target stops. |
| 2 | Zenith Seal | 2 | 0 | 0..1 from either anchor | Arc | Hit one enemy for 20 or give one ally 16 shield. Works with a spent crossing. |
| 3 | Pilgrim's Step | 2 | 1 | 0..3 | Clear | Move a willing ally onto an adjacent vacant anchor. Require an unused pair and an open exit. |
| 4 | North Ray | 3 | 0 | 1..3 line from an anchor | Clear | Fire along the selected axis. Hit the first enemy for 30. Stop at cover. |
| 5 | Close the Chart | 1 | 0 | 0 | Self | Remove your anchors. The last friendly traveler through them this turn gains 1 MP at next refill. Requires an anchor. |

**Worked turn (6 AP / 3 MP).** At (1,3), Pin a Star on (3,3) and (5,3). Star Current pushes the enemy from (2,3) through the first gate to (5,3). Cast Zenith Seal from the far anchor at range 0 for **14 + 20 = 34 damage**. Walk via (2,3) and (2,2) to (2,1) behind cover. Spend 1 + 1 + 2 + 2 AP and 3 walking MP. The rival can take the return gate on their turn.

**Street greeting | Send a star**

- **Valdoria.** Align the astrolabe with the rune arch. A point of light crosses the gap in the bridge inscription and returns through the rings.
- **Solmere.** Aim at a flooded cloister window. Its reflected stars rise to eye height. A clap joins them into a heron.
- **Aethelwood.** Hold two hoops beside a split canopy branch. A firefly enters one and blinks out of the other behind a leaf.

## 2. Hearthdruid | Sylvan Alchemist

Aethelwood's wild apple roots grow around Valdoria's old hearthstones. The druids graft a living handle onto each pot so it can choose a new pair of hands.

**Silhouette and rig.** A forked staff, 1.36 m tall, carries a copper cauldron 0.38 m across. Two shoots curl above its lid. Parent `Hearth_Staff` to `Hearth_ArmR` on `Hero_Hearthdruid`. Swing `Hearth_Bail` up to 12 degrees around its crossbar. Lift `Hearth_Lid` 0.04 m on the boil. Open one of three seed pods per serving. On a pass, swing the pot clear of the fork and attach its handle to the new carrier's back.

**Passive | Pass the hearth.** Start as carrier of one living cauldron with 3 servings, maximum 3. Once on their own turn, its carrier may hand it to an adjacent ally for free. A wounded carrier automatically consumes one available serving at their turn end to heal 12. The druid spends from the same pot wherever it goes. If a carrier falls, return the remaining servings to the living druid. The cauldron has no separate cell.

**Build paths**

- **Firecap** adds 6 damage per serving burned by Wild Boil.
- **Orchard** raises the end-of-turn meal from 12 to 20 healing.
- **Long Table** extends the free handoff to another ally within 2, ignoring cover.

| Slot | Spell | AP | MP | Range | LoS | Resolution |
|---:|---|---:|---:|---|---|---|
| 0 | Willow Ladle | 1 | 1 | 1..4 | Clear | Send the pot to an ally other than the carrier. Heal the former carrier for 8. |
| 1 | Root Broth | 2 | 0 | 0..3 | Clear | Spend 1 serving to heal the carrier for 22. Check range from the druid. |
| 2 | Steam Cloak | 2 | 0 | 0..2 from carrier | Arc | Spend 1 serving to give an ally 18 shield and 1 MP at next refill. |
| 3 | Crooked Bough | 2 | 0 | 1..3 line | Clear | Hit for 16, pull 1 and replenish 1 serving. |
| 4 | Wild Boil | 3 | 0 | 0 from carrier | Arc | Spend all servings, minimum 1. Hit each enemy in the carrier's ring for 12 plus 8 per serving. |
| 5 | Fine Chop | 1 | 0 | 1 | Clear | Hit for 10 and replenish 1 serving. |

**Worked turn (6 AP / 3 MP).** Start at (1,3) with 8 HP missing. Send Willow Ladle to an ally at (4,3) between enemies at (3,3) and (5,3). Recover 8 HP. Steam Cloak the carrier, leaving 2 servings. Wild Boil deals **12 + 2 × 8 = 28 damage to each enemy**. Walk via (1,4) to (1,5). Spend 1 + 2 + 3 AP and 1 + 2 MP. The ally has 18 shield, a pending MP and an empty pot.

**Street greeting | Share the steam**

- **Valdoria.** Set the pot in the west rail's hollow. A clap splits the rising steam into two little bowls that drift to the players' hands.
- **Solmere.** Dip the ladle at a terrace spring. Mint leaves on the water spiral inward, then open into a floating rosette.
- **Aethelwood.** Tap a wild apple root with the staff. A twig dips a tiny apple into the broth and fishes out a caramel-colored bubble.

## 3. Golemsmith | Runebound Sculptor

At the Aethelwood monoliths, apprentices practice walking two chalk lines at once. They carve one pair of feet for themselves and leave the other pair unfinished.

**Silhouette and rig.** A broad stone yoke frames the small head. A floating moss-and-stone familiar called Cairn has two oversized fists and a visible air gap beneath its belly. On `Hero_Golemsmith`, tip `Smith_Yoke` 6 degrees with the shoulders. Use a separate `Cairn_Root` for the 0.58 m familiar. Float its base 0.12 m above its cell. Separate `Cairn_Core`, `Cairn_FistL` and `Cairn_FistR` by 0.04 m. Swing the opposite fist on each copied step. On a blocked step, compress the gap for 4 frames without translating.

**Passive | Second stride.** Begin combat without Cairn. When raised, Cairn is an allied unit with 18 HP, one occupied cell and no independent turn. After each successful ordinary step by the smith, try the same cardinal direction from Cairn's current cell. Test occupancy after the smith moves. A blocked copy is lost. No extra MP, no copying swaps, pushes, pulls or portal jumps. The familiar can trigger floor effects and be attacked. In town it follows cosmetically.

**Build paths**

- **Granite** raises Cairn's maximum and starting HP to 34.
- **Long Reach** extends Knuckle Tap to range 1..2 from Cairn.
- **Cinder Moss** leaves a glowing footprint when Cairn breaks on vacant floor. It hits the first enemy entering for 16, then disappears. It expires at the end of the smith's next turn.

| Slot | Spell | AP | MP | Range | LoS | Resolution |
|---:|---|---:|---:|---|---|---|
| 0 | Wake Cairn | 2 | 0 | 1..3 | Clear | Raise Cairn on an empty cell. Requires the familiar to be absent. |
| 1 | Knuckle Tap | 1 | 0 | 1 from Cairn | Clear | Cairn hits for 14. |
| 2 | Turn the Yoke | 2 | 0 | 1..5 to Cairn | Arc | Swap with Cairn, even across a pillar. |
| 3 | Lichen Mantle | 2 | 0 | 0..2 from Cairn | Clear | Give an ally 14 shield. If the recipient differs from Cairn, also give Cairn 8 shield. |
| 4 | Fault Line | 3 | 0 | 1..6 to Cairn | Arc | Break Cairn and hit enemies in its ring for 28 each. |
| 5 | Paired Hammers | 3 | 0 | 1..4 | Clear | Hit for 20. Add 14 if Cairn is adjacent to that enemy at impact. |

**Worked turn (6 AP / 3 MP).** From (1,3) Wake Cairn at (3,3). Step east to (2,3). Cairn reaches (4,3). Knuckle Tap and Paired Hammers strike the enemy at (5,3) for **14 + 20 + 14 = 48 damage**. Walk north to (2,2), then west to (1,2). Cairn goes north to (4,2) and loses its west step against the pillar at (3,2). Spend 2 + 1 + 3 AP and 1 + 2 walking MP.

**Street greeting | Two sets of feet**

- **Valdoria.** Stamp on the shrine plaza's paired paving stones. Cairn copies the first two beats, then tries to stamp with both fists.
- **Solmere.** Strike a partly submerged bell. Cairn lowers its core until the reflection completes the missing half of the bell.
- **Aethelwood.** Trace a short rhythm on the standing stones. A clap wakes a tiny moss face on the oldest stone and Cairn bows to it.

## 4. Briarhex | Thorn Scribe

In Aethelwood's glades, ink comes from a vine that curls as it dries. The first lesson is to read a line without putting a foot through it.

**Silhouette and rig.** A horizontal thorn scroll 0.84 m wide projects past both sleeves. Its right finial forks like a bramble. On `Hero_Briarhex`, parent `Briar_Scroll` to `Briar_Torso` across the lower back. Rotate `Briar_SpoolL` and `Briar_SpoolR` in opposite directions by 120 degrees as `Briar_ArmL` draws out 0.32 m of vellum. Fold three rigid `Briar_Leaf` panels flat over 8 frames. Wet glyphs drip and have broken outlines. Dry glyphs show a closed border and raised thorns.

**Passive | Living ink.** Maintain at most two inscribed cells with at most two different layers each. Write on empty ground or add a different layer to your own unoccupied glyph. Reject a third cell or duplicate layer. Each new layer starts wet, dries at your turn end and expires at the end of your next turn. Adding ink never extends an older layer. The first enemy entering consumes all dry layers together. Wet layers survive. Standing on a layer as it dries does nothing. Show a thorn for damage and a hooked root for lost MP.

**Build paths**

- **Blackthorn** adds 8 damage when an enemy triggers both dry layers together.
- **Bindweed** applies the hooked root's MP penalty to enemies adjacent to the entrant as well.
- **Three Leaves** allows a third inscribed cell. The two-layer limit stays in force.

| Slot | Spell | AP | MP | Range | LoS | Resolution |
|---:|---|---:|---:|---|---|---|
| 0 | Thorn Script | 2 | 0 | 1..4 | Arc | Write a thorn layer. On entry hit for 22. |
| 1 | Root Script | 1 | 0 | 1..4 | Arc | Write a hooked root layer. The entrant loses 2 MP at next refill. |
| 2 | Sun Press | 1 | 1 | 1..3 | Clear | Dry every wet layer on one of your glyphs immediately. Requires a wet layer. |
| 3 | Bramble Rush | 2 | 0 | 1..2 line | Clear | Hit for 16 and push 1. Check the destination's dry layers. |
| 4 | Lift the Page | 1 | 0 | 1..4 to glyph | Arc | Shift your unoccupied glyph one cardinal step to empty ground. Keep each layer's state and expiry. |
| 5 | Crown of Thorns | 3 | 0 | 1..5 | Clear | Consume the dry layers of one glyph, minimum 1. Hit enemies in its ring for 14 per dry layer. Leave wet ink intact. |

**Worked turn (6 AP / 3 MP).** From (1,5) walk via (1,4) to (1,3). Write Thorn Script and Root Script on (3,3), then use Sun Press there. Bramble Rush sends the enemy from (2,3) onto both layers. Spend 2 + 1 + 1 + 2 AP and 2 + 1 MP. The target takes **16 + 22 = 38 damage** and refills to **1 MP**. Both marks disappear. Without Sun Press the push would leave the enemy standing on wet ink.

**Street greeting | Finish the border**

- **Valdoria.** Roll a vine across a shrine pennant. A clap adds a second line. Their overlap reveals a tiny gold fox.
- **Solmere.** Press a scroll against a wet terrace tile. The retreating water leaves an ink heron standing on one leg.
- **Aethelwood.** Hold vellum below a fern. A falling drop unfurls a printed frond that curls back as it dries.

## 5. Chronoseer | Sun-Dial Astromancer

Solmere's drowned abbeys still keep two shadows on each dial. One marks where the sun is. The other marks the last patch of dry stone before the tide returns.

**Silhouette and rig.** A solid 0.54 m brass sundial rises behind one shoulder like a half sun, with a triangular shadow pin above the hood. On `Hero_Chronoseer`, mount `Chrono_Dial` on the upper back at 1.04 m. Hinge `Chrono_Gnomon` out 65 degrees. Sweep `Chrono_Moon` across the face in 12 frames when recording. Keep the disk covered until the echo fires. The board shows a sword, a leaf or a cross inside the shadow and a single remaining tick.

**Passive | Eclipse echo.** Record the first spell marked Echo each turn, storing its cell, shape and effect. At the start of your next turn replay it once at half base strength against eligible occupants then present. Use the original area even if the caster moved or lost sight. A vacated cell can waste the echo. Another ally can claim the delayed heal. Firing early clears the record and leaves the turn's recording spent. Elimination cancels it.

**Build paths**

- **High Noon** raises the second Sun Lance from 16 to 24 damage.
- **Vespers** gives the recipient of the second Dawn Shelter 12 shield, even at full HP.
- **Long Shadow** lets Turn the Dial shift the record by up to two cardinal steps. Each destination must be legal.

| Slot | Spell | AP | MP | Range | LoS | Resolution |
|---:|---|---:|---:|---|---|---|
| 0 | Sun Lance | 3 | 0 | 1..5 | Clear | Echo. Hit an enemy on the chosen cell for 32. Repeat for 16. |
| 1 | Dawn Shelter | 2 | 0 | 0..4 | Clear | Echo. Heal an ally on the chosen cell for 20. Repeat for 10. |
| 2 | Broken Halo | 2 | 0 | 1..3 | Arc | Echo. Center a cross on walkable terrain. Hit enemies in it for 12 each. Repeat for 6 each. |
| 3 | Turn the Dial | 1 | 1 | 1 from echo | Arc | Move the pending center one cardinal step onto walkable terrain, occupied or vacant. Preserve shape and timing. |
| 4 | Lead Shadow | 2 | 0 | 1..4 | Clear | Hit for 12 and reduce the target's next refill by 2 MP. |
| 5 | Call the Eclipse | 1 | 0 | 0 | Self | Spend the pending echo. Resolve its repeat effect immediately and clear the marker. |

**Worked turn (6 AP / 3 MP).** At (1,3) cast Sun Lance and Lead Shadow at a runner on (4,3). Turn the Dial onto (5,3), then retreat through (1,4) to (1,5). Spend 3 + 2 + 1 AP and 1 + 2 MP. Deal **44 now**. The runner refills to 1 MP. If they step east and stay there, the echo deals 16 at your next turn start for **60 total**. Staying put avoids the repeat. A rescue uses the same rule with Dawn Shelter and an ally stepping onto its mark.

**Street greeting | Hold the sun**

- **Valdoria.** Align the dial with the shadow of the shrine spire. The shadow of a passing swallow hangs still on the dial for one beat.
- **Solmere.** Stand at an abbey tide mark. A brief reflection restores the lost roof. A clap rings the bell in the reflection.
- **Aethelwood.** Point the pin through a gap in the canopy. Two shadows of a falling leaf reunite when it touches the moss.

## 6. Galeblade | Sylvan Duelist

Aethelwood's canopy bridges turn sharply around living trunks. A duelist can loop wind around the trunk without ever crossing the gap beneath it.

**Silhouette and rig.** Two 0.48 m crescent blades trail low in a fork behind a forward-leaning hood. On `Hero_Galeblade`, hinge `Gale_BladeL` and `Gale_BladeR` at the wrists, 30 degrees apart at rest. Lean `Gale_Torso` 18 degrees into a bend. Open the blades to 80 degrees on the second footfall. A wind thread connects their tips to the tagged enemy. Close in 5 frames when the thread is cut. Leave the loop visible while guarding.

**Passive | Weave the corner.** Two consecutive perpendicular walking steps trace three corners of a unit square. An enemy occupying the fourth receives your wind thread. Keep one until turn end. A new tag replaces it. Check each consecutive pair in a longer walk. Casting, displacement or a portal jump breaks the step sequence but preserves an existing tag. Remove a tag if its target falls. The preview draws the unwalked corner so a rival can see which open cell to deny.

**Build paths**

- **Razor Leaf** adds 8 damage to a threaded Crescent Bite.
- **Slipstream** lets one willing ally adjacent to the takeoff cell follow Wind Release into that vacated cell if still open.
- **Forked Gale** keeps threads on two distinct enemies. A third replaces the oldest. Choose which thread to spend on Wind Release.

| Slot | Spell | AP | MP | Range | LoS | Resolution |
|---:|---|---:|---:|---|---|---|
| 0 | Crescent Bite | 3 | 0 | 1 | Clear | Hit for 24. Consume the target's thread if present for 16 more. |
| 1 | Draw the Wind | 2 | 0 | 1..3 line | Clear | Hit for 16. Pull a threaded target 1 and preserve its thread. |
| 2 | Wind Release | 1 | 0 | 1..3 | Arc | Spend 1 thread to leap onto an empty cell. Only the landing counts as entry. |
| 3 | Long Stride | 1 | 0 | 0 | Self | Restore 1 spent MP immediately, capped at 3. Requires missing MP. |
| 4 | Folded Wing | 1 | 1 | 0 | Self | Gain 10 shield, or 18 if a threaded enemy is adjacent. Keep the thread. |
| 5 | Split Canopy | 2 | 0 | 1 line | Clear | Hit for 16. Hit enemies on the two cells flanking the target perpendicular to the cast for 10 each. |

**Worked turn (6 AP / 3 MP).** From (1,3) walk north to (1,2), then east to (2,2). The unwalked corner at (2,3) holds the enemy. Use Folded Wing for **18 shield**, then Crescent Bite for 40. Split Canopy south hits the same enemy for 16 and a second one at (3,3) for 10. Spend 1 + 3 + 2 AP and 2 + 1 MP. The primary target takes **56 damage**. Biting first would leave only 10 shield.

**Street greeting | Cut the breeze**

- **Valdoria.** Flick the blades at the bridge windsock. A loose ribbon rounds a right angle and knots itself around the broken rune.
- **Solmere.** Sweep above a terrace channel. Two crescent ripples meet in a brief standing wave shaped like a fish tail.
- **Aethelwood.** Turn beside the canopy lookout. A thread catches two spinning seeds. A clap sends them off together like a pair of winged boats.

## 7. Oathbroker | Covenant Inquisitor

Solmere's cloister scribes hang every bargain where both parties can read it. Their lanterns have clear glass, right down to the last empty seal socket.

**Silhouette and rig.** A tall split collar and a square 0.31 m covenant lantern offset a fan of wax seals over the other shoulder. On `Hero_Oathbroker`, suspend `Oath_Lantern` from `Oath_ArmR` on a 0.16 m bail. Counter-rotate it against the arm swing. Turn `Oath_Seal1` and `Oath_Seal2` face out by 90 degrees when filled. Unfold `Oath_Seal3` only with the third socket path. A boot or a double quill above the target states the condition. A hollow lantern shows an outstanding loan.

**Passive | Witnessed oath.** Start with 0 seals, capacity 2. Once per turn post one visible condition on one enemy. Keep at most one active oath per broker through the target's next turn. On the first match, resolve the action, then collect 1 remaining AP immediately and gain 1 seal. The oath closes unpaid if no AP or socket remains. Never post with a full lantern. A target pays at most one broker each turn. Resolve simultaneous claims by ascending broker ID and close other matching claims unpaid. Avoid payment by skipping that action or spending the last AP on it.

**Build paths**

- **Iron Vow** hits the debtor for 8 when payment succeeds.
- **Almoner** gives 14 shield immediately to the recipient of Share the Light.
- **Third Witness** raises capacity to 3 seals and lets Final Writ spend 1 additional seal for 10 more damage.

| Slot | Spell | AP | MP | Range | LoS | Resolution |
|---:|---|---:|---:|---|---|---|
| 0 | Pilgrim's Oath | 1 | 0 | 1..4 | Clear | Post the boot on an enemy. It checks their first voluntary walking step. Forced movement never pays. |
| 1 | Scribe's Oath | 1 | 0 | 1..4 | Clear | Post the double quill on an enemy. It checks their second spell cast. Shares the posting limit with Pilgrim's Oath. |
| 2 | Wax Brand | 2 | 0 | 1..4 | Clear | Hit for 18, or 24 if the enemy bears your active oath. Leave the oath in place. |
| 3 | Borrowed Flame | 1 | 1 | 0 | Self | Gain 1 seal now and owe 1 AP at next refill. Requires a free socket and no unpaid loan. |
| 4 | Share the Light | 2 | 0 | 1..4 | Arc | Spend 1 seal. Give another ally 1 AP at their next refill. |
| 5 | Final Writ | 3 | 0 | 1..3 line | Clear | Spend 1 seal. Hit for 30 and push 2. Moving the enemy does not discharge a boot. |

**Worked turn (6 AP / 3 MP).** Start at (1,3) with no seals. Post Pilgrim's Oath on the enemy at (2,3). Wax Brand deals **24 damage**. Use Borrowed Flame, then spend that seal on Share the Light for the ally at (4,2), across the pillar. Retreat through (1,4) to (1,5). Spend 1 + 2 + 1 + 2 AP and 1 + 2 MP. The ally refills to **7 AP**, you refill to **5 AP**. If the enemy opens with a walk, they drop to 5 AP and refill one of your sockets. Staying put denies the seal and leaves your loan intact.

**Street greeting | Witness a wish**

- **Valdoria.** Close the lantern around the bridge rune's reflection. Open it again to release a wax moth that perches on the rail.
- **Solmere.** Hold the lantern to a cloister grille. A clap turns the two shadows into halves of a seal on the wall. The wax melts away after one bell note.
- **Aethelwood.** Set the lantern by a resin seam. Fireflies fill the empty sockets in sequence and scatter when the last one lights.

## Shared practice encounter

Place a 140 HP dummy at (2,3), Briarhex at (1,4), Aegiswarden at (1,3) and Hearthdruid at (3,5). Use base kits. Act in that order before the dummy. This lesson checks when a forced landing, collision and area attack take effect.

| Action | Board change | Dummy HP |
|---|---|---:|
| Briarhex writes both layers at (3,4) for 3 AP and ends the turn. | Arc clears (2,4). The glyph dries. | 140 |
| Aegiswarden spends 1 AP on Raise Rune at (4,3), then 2 AP on Shield Drive. | The dummy takes 16 at (2,3), then 8 at the blocked step from (3,3). | 116 |
| The bank turns south, using the blocked step. | Both layers fire at (3,4). Lose 22 HP now and 2 MP at refill. | 94 |
| Aegiswarden spends 3 AP on Ring the Stone. | The dummy is diagonal to (4,3) and takes 24. | 70 |
| Hearthdruid spends 3 AP on Wild Boil with all 3 servings. | The ring from (3,5) hits for 36. The empty pot cannot feed its carrier. | 34 |

On the next refill the dummy has 1 MP. Rehearse a north bank as the alternate branch. The second obstruction stops it at (3,3), outside the cauldron's ring. Ring the Stone still hits. The glyph remains dry, and the dummy keeps **92 HP and 3 MP**.

## CharacterAppearance and the four PBR dye zones

### The 12-byte record

Use the [kernel byte order](../../crates/kernel/src/lib.rs) for saves and [postcard fixtures](../../crates/proto/src/world/tests.rs). Each offset holds one unsigned byte. Ranges are inclusive. Reject the entire record on a bad length or out-of-range value. The skin limit is 31 even when the other three dye indices are 63.

| Byte | Field | Decimal IDs | Meaning |
|---:|---|---|---|
| 0 | `class.0` | 0..7 | Order in roster order |
| 1 | `body` | 0..1 | Compact, long |
| 2 | `face` | 0..5 | Face preset |
| 3 | `hair` | 0..7 | Hairstyle mesh, with 0 shaved |
| 4 | `headgear` | 0..3 | Headgear mesh, with 0 bare |
| 5 | `dyes.skin` | 0..31 | Skin swatch |
| 6 | `dyes.hair` | 0..63 | Hair swatch, retained even when hidden |
| 7 | `dyes.primary` | 0..63 | Primary Cloth swatch |
| 8 | `dyes.accent` | 0..63 | Accent/Rune Energy swatch |
| 9 | `pose.0` | 0..2 | Rest, Ready, Showboat |
| 10 | `voice` | 0..3 | Silent, hum, chirp, chuckle |
| 11 | `greeting` | 0..3 | Wave, bow, clap, Order greeting |

Keep mesh choices and dyes independent. A hat may hide hair without changing byte 3 or 6. The record carries no name, build path, region, combat state, color triples or padding. A set of 200 appearances occupies exactly 2,400 bytes before identity and framing.

### Material assignment

Use one zone per dyed surface. Swatches below are opaque sRGB midtones in `#RRGGBB`. Decode sRGB to linear RGB once to get C. For painted shadow, midtone and highlight use 0.62 × C, C and 0.84 × C + 0.16 × white respectively, before scene lighting. Keep authored normals and occlusion. The two accent surfaces share one index.

| Zone | Byte | Surfaces | Metallic | Roughness | Linear emission |
|---|---:|---|---:|---:|---|
| Skin | 5 | Face, ears, exposed hands | 0.00 | 0.58 | 0 |
| Hair | 6 | Hair, brows, beard | 0.00 | 0.46 | 0 |
| Primary Cloth | 7 | Tunic, cloak, class textile below | 0.00 | 0.83 | 0 |
| Accent/Rune Energy | 8 | Braids, piping, stitched motifs | 0.00 | 0.66 | 0 |
| Accent/Rune Energy | 8 | Rune inlays and spell cores | 0.06 | 0.25 | 0.35 × C at rest, 1.00 × C on activation |

Keep brass, leather, natural stone, living moss and fine facial details in their authored materials. Team borders, danger patterns, trigger icons and path previews use independent graphics. Show the swatch name and ID on focus. Preview each choice at noon, by lantern light and in grayscale.

### Swatch lookup

Read down the column selected by the byte offset. The IDs are decimal. A blank skin cell is invalid. All Orders can select any valid entry in each column.

| ID | Skin 0..31 | Hair 0..63 | Primary Cloth 0..63 | Accent/Rune Energy 0..63 |
|---:|---|---|---|---|
| 0 | Pearl #FFE5D9 | Ink #171524 | Coal #191D26 | Moonbeam #F3FAFF |
| 1 | Shell #FADBCF | Raven #232039 | Iron #353346 | Pearl light #FFF4DC |
| 2 | Dawn #FFDABD | Soot #302B30 | Slate #465364 | Mist #CFE7FF |
| 3 | Linen #F3D1BA | Chestnut bark #402C29 | Steel #50728B | Silver #BAD5DB |
| 4 | Rose sand #F2C5B5 | Walnut #51291F | Dove #839197 | Glacier #94CFFF |
| 5 | Wheat #F5C693 | Umber #633F34 | Pumice #B2B7AA | Starlight #C7C4FF |
| 6 | Apricot #F2B692 | Chestnut #824B34 | Flax #DED1AD | Opal #F3CDFF |
| 7 | Honey sand #EAB689 | Bronze #A75C28 | Cream #FFF0BD | Chalk #FFFEF0 |
| 8 | Almond #E6B097 | Auburn #792D25 | Oxide #632B29 | Ember #FF5538 |
| 9 | Warm clay #EBA57F | Copper #BF572E | Madder #963934 | Hearth #FF793F |
| 10 | Sienna rose #D99C89 | Fox #D66A31 | Rowan #C44D3F | Cinder #FF9662 |
| 11 | Golden oat #E8AD71 | Ginger #E78C44 | Saffron #C78523 | Amber #FFB13E |
| 12 | Desert rose #CF927E | Caramel #CA9054 | Ochre #A66126 | Sun gold #FFCA65 |
| 13 | Sun clay #EC9B62 | Honey #E1AD5D | Pollen #E2B639 | Marigold #FFE54D |
| 14 | Hazel #CA9467 | Straw #EFCA81 | Apricot silk #F1AC6A | Buttercup #FFEB91 |
| 15 | Amber earth #BD835D | Champagne #F8E1AF | Candlewick #FFE1A8 | Candle #FFF5AE |
| 16 | Fired clay #BA795B | Cedar ash #655348 | Pine #143F37 | Deep current #25CEAE |
| 17 | Chestnut #AC7359 | Driftwood #887363 | Spruce #20604C | Sea glass #55EDC0 |
| 18 | Bronze #AE7748 | Ash blond #A68F78 | Fern #397640 | Spring #58FF93 |
| 19 | Juniper bark #A16D54 | Sand #B79F83 | Moss #52852B | Dew #87FFD1 |
| 20 | Copper earth #985D42 | Flax #D0B99A | Bay #70982F | Glasswing #5BEEFF |
| 21 | Walnut #8D5946 | Pewter #9DA0AA | Sage #90AA70 | Ley ice #79FFFA |
| 22 | Russet #8C503C | Frost #CBD7DE | Reed #BCC67E | Foam #ACFFEE |
| 23 | Burnished oak #855936 | Snow #F4F2E9 | Bud #DDE1A1 | Frost bloom #DAFFFF |
| 24 | Mahogany #754536 | Spruce tip #193D39 | Fjord #123C50 | Firefly #B3FF43 |
| 25 | Dark umber #704734 | Ivy #285849 | Peacock #125D69 | Chartreuse #CEFF66 |
| 26 | Rosewood #683F38 | Moss curl #43673B | Sanctuary teal #04858A | Lime #E7FF74 |
| 27 | Dark cedar #603728 | Willow #78934C | Lagoon #159F9C | Sap #9AE94A |
| 28 | Loam #583832 | Reed green #9DB870 | Koi pool #52BDB5 | Fern tip #6ADF68 |
| 29 | Deep sienna #502E25 | Mint #8FDEC1 | Sea mist #9DDCD2 | Mint flame #57FFAD |
| 30 | Night bark #442B27 | Beryl #3AB09B | Blue spruce #264E5D | New leaf #D5FFA0 |
| 31 | Ebony #37221F | Viridian #117B72 | Kingfisher #207CA2 | Seed light #F3FFD2 |
| 32 | | Midnight #202541 | Abyss #161B3D | Reef #279AFF |
| 33 | | Blue ink #293762 | Navy #232E54 | Sky #48BFFF |
| 34 | | Cobalt #364D91 | Star chart #272257 | Rain #6FD5FF |
| 35 | | Cornflower #627CCD | Woad #364D88 | Horizon #87ADFF |
| 36 | | Lake #447AA7 | Larkspur #4B67BA | Bluebell #7C82FF |
| 37 | | Sky blue #80BDE1 | Periwinkle #7A8BD8 | Iris #9C88FF |
| 38 | | Mist blue #B3E3F8 | Cloud #B1C6EC | Wisteria #B999FF |
| 39 | | Storm #535B78 | Ice linen #DEEBFF | Lilac flame #DAB0FF |
| 40 | | Mulberry #462046 | Plum #45294E | Orchid #DB70FF |
| 41 | | Damson #643570 | Amethyst #643D8E | Crocus #F079FF |
| 42 | | Iris #7552A4 | Violet #8755AC | Foxglove #FF81CC |
| 43 | | Heather #9975BB | Heather #AD80C0 | Wild rose #FF68A4 |
| 44 | | Lilac #C1A5E6 | Lavender #D4B5DB | Raspberry #FF477A |
| 45 | | Wisteria #E7CDF5 | Elderberry #572447 | Cherry #FF4261 |
| 46 | | Velvet #562C5E | Blackberry #733764 | Blush #FFB0C7 |
| 47 | | Grape #85448A | Orchid #B35BA3 | Rose mist #FFD8E7 |
| 48 | | Black cherry #4D2331 | Claret #531D31 | Copper flame #FF864F |
| 49 | | Ruby #832D45 | Burgundy #722745 | Sunrise #FFA064 |
| 50 | | Wild rose #B44456 | Garnet #97324D | Nectar #FFBE71 |
| 51 | | Poppy #D85650 | Raspberry #B84364 | Peach #FFCF9B |
| 52 | | Coral #F37E69 | Rose #D56578 | Topaz #FFDA56 |
| 53 | | Peach #FFB18A | Petal #EE9DA5 | Straw light #FFE8A4 |
| 54 | | Blush #F9B8C6 | Rosewater #FAD1CB | Honey glow #FFEDC4 |
| 55 | | Petal pink #FCE1E3 | Alizarin #B53539 | Alabaster #FFF6E5 |
| 56 | | Ash #44434A | Bark #483329 | Jade #38E397 |
| 57 | | Granite #65646C | Leather brown #684332 | Grove #58F475 |
| 58 | | Silver #AEB4C1 | Chestnut #875137 | Phosphor #8AF27B |
| 59 | | Moonstone #DBE2EF | Clay #B16E47 | Willow spark #B5F897 |
| 60 | | Pearl #FFF8EE | Fawn #C48C58 | Aquamarine #40DDE8 |
| 61 | | Butter blond #F9D680 | Sand #D1AF7F | Waterfall #7FEAFF |
| 62 | | Pale gold #FFE6A5 | Oat #E6CE9F | Dawn star #E6D8FF |
| 63 | | Sunlit white #FFF5CB | Parchment #F6E8C8 | White fire #FFFFFF |

### Order presets and dye masks

Each starter look lists the decimal index followed by its exact swatch. Apply Skin and Hair to the shared surfaces above. The last column identifies the class textile for byte 7 and the signature energy mask for byte 8. A change to the energy index also updates the matching stitched trim.

| ID and Order | Skin | Hair | Primary Cloth | Accent/Rune Energy | Cloth and energy masks |
|---|---|---|---|---|---|
| 0 Aegiswarden | 13 #EC9B62 | 1 #232039 | 26 #04858A | 21 #79FFFA | Tabard and shield rune |
| 1 Riftweaver | 15 #BD835D | 63 #FFF5CB | 34 #272257 | 21 #79FFFA | Hood lining and astrolabe core |
| 2 Hearthdruid | 24 #754536 | 9 #BF572E | 18 #397640 | 12 #FFCA65 | Apron and serving pods |
| 3 Golemsmith | 20 #985D42 | 58 #AEB4C1 | 3 #50728B | 24 #B3FF43 | Yoke straps and Cairn's floating joints |
| 4 Briarhex | 6 #F2B692 | 12 #CA9054 | 25 #125D69 | 42 #FF81CC | Scroll sleeves and glyph veins |
| 5 Chronoseer | 29 #502E25 | 22 #CBD7DE | 35 #364D88 | 52 #FFDA56 | Shoulder sash and eclipse rim |
| 6 Galeblade | 10 #D99C89 | 31 #117B72 | 16 #143F37 | 19 #87FFD1 | Split scarf and wind thread |
| 7 Oathbroker | 27 #603728 | 60 #FFF8EE | 49 #722745 | 11 #FFB13E | Collar and lantern sockets |

**Round-trip checks.** The protocol fixture `01 00 02 07 03 0F 3F 22 15 01 03 02` in hexadecimal selects Riftweaver, compact body, face 2, hair mesh 7, headgear 3, the four Riftweaver swatches above, Ready, chuckle and clap. Encode the selections back to the same 12 bytes. Replacing byte 5 with hex `20` must fail. The upper-bound fixture `07 01 05 07 03 1F 3F 3F 3F 02 03 03` must pass.
