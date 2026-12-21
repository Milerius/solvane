# Act I | The Broken Chorus

*Solvane · Shard story · Levels 1 to 10 · English performance script and content registry*

[World canon](SOLVANE_LORE_BIBLE.md) · [Terminology and localization](LORE_STYLE_AND_CANON_GLOSSARY.md) · [Island staging](../design/DAWNBREAK_ISLE_LORE_AND_ONBOARDING.md) · [Boss contract](../adr/ADR-0019-combat-ux-tactical-mode-and-systems.md)

**Start with a question under the player's boots. End with the player holding a rope and waiting for somebody else to answer.** The finale releases the Dawn-Clapper's resonance and launches the second Shard act. The longer sanctuary story, The Missing Beat, remains active at the Guild Shrine.

## Quest & NPC registry

One row per settlement. Thirteen main quests, two Valdoria side quests and one optional crypt encounter. The three Belfry rooms share one reward. This is proposed content for `sim-core` and `server-db`. Existing guides, patrols, travel and item IDs keep their current meanings.

| quest_id | chapter | npc_id | region | milestone_id | prereq | xp_reward | kamas_reward | item_reward |
|---|---:|---|---|---|---|---:|---:|---|
| Q0.1 | 0 | Npc_ElderBellkeeper | Dawnbreak Isle | dawnbreak_talk_elder | none | 10 | 0 | story:loose_sliver |
| Q0.2 | 0 | Npc_ElderBellkeeper | Dawnbreak Isle | dawnbreak_gather_three | Q0.1 | 20 | 0 | samples:three |
| Q0.3 | 0 | Npc_ElderBellkeeper | Dawnbreak Isle | dawnbreak_win_ring | Q0.2 | 45 | 25 | gear:ring_choice |
| Q0.4 | 0 | Npc_ElderBellkeeper | Dawnbreak Isle | dawnbreak_forge_charm | Q0.3 | 25 | 0 | unlock:initiate_charm |
| Q0.5 | 0 | Npc_ElderBellkeeper | Dawnbreak Isle | dawnbreak_board_skiff | Q0.4 | 0 | 0 | none |
| Q0.C | 0 | Npc_ElderBellkeeper | Dawnbreak Isle | dawnbreak_crypt_knot | Q0.4 | 0 | 0 | cosmetic:knot |
| Q1.1 | 1 | Npc_Bellkeeper | Valdoria | span_read_map | Q0.5 | 200 | 0 | none |
| Q1.2 | 1 | Npc_Bellkeeper | Valdoria | span_clear_hounds | Q1.1 | 455 | 0 | none |
| Q1.3 | 1 | Npc_Bellkeeper | Valdoria | span_attune_arch | Q1.2 | 700 | 15 | seal:span |
| Q1.S1 | 1 | Npc_Bellkeeper | Valdoria | span_mend_glove | Q1.1 | 60 | 8 | none |
| Q1.S2 | 1 | Npc_Bellkeeper | Valdoria | span_feed_watch | Q1.2 | 90 | 12 | none |
| Q2.1 | 2 | Npc_Ferrymaster | Solmere | tide_land_abbey | Q1.3 | 400 | 10 | none |
| Q2.2 | 2 | Npc_TideCantor | Solmere | tide_return_fork | Q2.1 | 645 | 0 | seal:tide |
| Q2.3 | 2 | Npc_GroveArchivist | Aethelwood | root_read_growth | Q2.2 | 400 | 10 | none |
| Q2.4 | 2 | Npc_RootWarden | Aethelwood | root_quiet_wisps | Q2.3 | 535 | 0 | seal:root |
| Q3.1 | 3 | Npc_Bellkeeper | Valdoria | belfry_free_answer | Q2.4 | 900 | 40 | answer:dawn_clapper |

### Read and settle a row

- `quest_id` is a case-sensitive string. `chapter` is an unsigned byte. `prereq` names one settled quest or `none`. Resolve it through the same map as completion. Require the actual three seals at the Belfry. Levels are recommendations except for the crypt's stated entry floor.
- `npc_id` names the speaking guide. `region` names the destination context. Keep Dawnbreak Isle in its own story space without a regional seal index. Mainland region bytes are Valdoria 0, Solmere 1, Aethelwood 2.
- XP is an unsigned 32-bit grant. The eighth column is an unsigned 64-bit **Sunmark** grant. Show only Sunmarks to players. Costs are separate validated actions. The Q0.4 input is 20 Sunmarks, one each of `mat_ley_herb`, `mat_tide_pearl` and `mat_amber_shard`, and the bound sliver.
- `item_reward` is a tagged outcome. `story:loose_sliver` means Q0.1 settled and Q0.4 open. `samples:three` summarizes three earlier node receipts, with no second grant. `gear:ring_choice` resolves to exactly one catalog ID below. `unlock:initiate_charm` and `cosmetic:knot` derive from their milestones. Keep the island unlock outside the six regional recipes.
- `seal:span`, `seal:tide` and `seal:root` are impressions on the charm, derived respectively from Q1.3, Q2.2 and Q2.4. Read them as bits 1, 2 and 4. All three make the **three-seal key**. They never change the Vault Seal wallet. `answer:dawn_clapper` is a permanent story flag derived from Q3.1, with no gear slot. `none` means no additional quest item.
- Existing mainland patrols pay their own XP, Sunmarks, one local Vault Seal and one regional pick. Only Q1.2, Q2.2 and Q2.4 require such a win. Those grants sit outside this table. The Ring pays exclusively through Q0.3. The Belfry's one extra catalog pick settles with its boss victory as described in Room 3. No story encounter calls the generic patrol payout.

### Cast and line delivery

| NPC ID | Name key | Line label | Direction and availability |
|---|---|---|---|
| `Npc_ElderBellkeeper` | `npc_elder_bellkeeper` | Elder | New. A knot is always occupying one hand. Stays on the Dais. The sliver carries the voice after Talk. |
| `Npc_Bellkeeper` | `npc_bellkeeper` | Keeper | Existing Valdoria Bellkeeper, also called the Bridge-Keeper. The rescued apprentice wears the other half of the rope. A dry wit, a wet glove. |
| `Npc_Ferrymaster` | `npc_ferrymaster` | Ferry | Existing Solmere guide. Reads people by how they stand in a boat. A speaking tube carries the boarding line to the cove. |
| `Npc_TideCantor` | `npc_tide_cantor` | Cantor | New. Counts breaths on the fingers of one hand. Speaks at the upper abbey rail. |
| `Npc_GroveArchivist` | `npc_archivist` | Archivist | Existing Aethelwood guide. Measures history in growth rings. Gives directions from the spring. |
| `Npc_RootWarden` | `npc_root_warden` | Warden | New. Holds a thorn aside as if opening a door. Waits below the monoliths. |

Keep the three [regional guide records](../../crates/server-zone/src/auth_http.rs) available under local lore. Scene lines have their own triggers. The Keeper speaks from below through the rope in the last room. **Tender** labels the Bell-Archon. **Wax** labels the recorded Archon of Stillness. Neither is a quest giver.

**Text keys.** Take the title after the quest code in each heading. Use the first five stems `quest_fc01` through `quest_fc05`, then `quest_q0_c`, `quest_q1_1`, `quest_q1_s1` and so on by lowercasing and replacing the dot with an underscore. Append `_title` and `_desc` for the title and bold objective. In performance tables append the explicit beat suffix to the stem, for example `quest_fc03_elder` or `quest_q3_1_wax`. Each row is a separate caption. One line on the relevant event, optional transcript, no input delay. Show a single next action even when several checks remain.

### Island compatibility

Use the requested milestone names as public content IDs. Translate each to the [island brief's durable key](../design/DAWNBREAK_ISLE_LORE_AND_ONBOARDING.md) before reads and writes. Store one result per step. The short titles are cross-references for older scripts. Use the expanded headings below in the journal.

| Quest | Prior step and title | Content milestone | Durable milestone | First settlement |
|---|---|---|---|---|
| Q0.1 | FC01 · Two Knocks | `dawnbreak_talk_elder` | `dawnbreak_first_chime_01_heard` | Completed Talk |
| Q0.2 | FC02 · A Hinge of Dew | `dawnbreak_gather_three` | `dawnbreak_first_chime_02_gathered` | Third distinct sample |
| Q0.3 | FC03 · Catch the Echo | `dawnbreak_win_ring` | `dawnbreak_first_chime_03_won` | Both practice bells sounded |
| Q0.4 | FC04 · Room to Swing | `dawnbreak_forge_charm` | `dawnbreak_first_chime_04_attuned` | Successful craft after equip |
| Q0.5 | FC05 · The Hand Below | `dawnbreak_board_skiff` | `dawnbreak_first_chime_05_landed` | Confirmed mainland arrival |

## Chapter 0 | The First Chime

**Dawnbreak Isle · Levels 1 to 3 · Nine active minutes.** The guided path lands a fresh hero at level 2. The first mainland conversation and map reading bring them to 3. Keep the island open for return visits. Coordinates on the island are local walk cells. Combat coordinates are tiles.

### Q0.1 · Two Knocks on Limestone

**Walk to the Elder Bellkeeper and talk.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| elder | First control | Elder | “Feel those two knocks through your boots? Come put your hand here.” |
| hand | Talk confirmed | Elder | “There should be a third. I used to be much too quick about hearing it.” |

At 0:00 two floor rings rise underfoot at `(19,74)`. Leave a third socket empty. A drop hangs level with the player's nose. Movement pulls it toward the Elder at `(19,66)`. Show the selected Order's Dais response from the world bible. Let the player take control immediately. Use stand `(19,68)`. On Talk put a loose resonant bell-shard in the palm. The empty ring moves onto it. Leave the frayed wrist-rope visible as the hand opens.

### Q0.2 · Threads of the Morning

**Gather a Ley Herb, a Tide Pearl and an Amber Shard.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| elder | Sliver received | Elder | “We need a loop, a pivot and a dab of amber. Leave the roots their breakfast.” |
| pearl | Pearl lifted | Elder | “Dry feet, please. That brook goes all the way down.” |

At Sun-Dew Meadow & Brook, mark the nearest missing sample. Harvest once at each site in any order. Merge bits into `dawnbreak_sample_mask` by OR, grant the matching unit on a new bit and finish at 7. Reserve a place for each sample even with a full bag. Other travelers and rejoining cannot exhaust the garden.

| Node | Stand | Bit | ID | Change on success |
|---|---|---:|---|---|
| Ley Herb | `(18,43)` | 1 | `mat_ley_herb` | A second leaf uncurls. |
| Tide Pearl | `(22,38)` | 2 | `mat_tide_pearl` | A ripple passes under the bridge. Stay on the dry south bank. |
| Amber Shard | `(25,27)` | 4 | `mat_amber_shard` | Butterflies take the east path toward the Ring. |

### Q0.3 · The Faultless Echo

**Win a practice bout in the Resonance Ring.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| elder | Arrive at the Ring | Elder | “Hear the splash before the paw comes down? Ring both little bells and we'll put that right.” |
| cast | First legal cast | Elder | “That one was yours.” |
| win | Second bell sounds | Elder | “He's brought you a present. Check it for teeth marks.” |

From `(53,27)` offer Challenge. **Hollow Echo Wisp** is the afflicted Dew-Wisp (`mob_dew_wisp`). Use one body and one health bar for it. Its partner is the Training Bell-Pup (`mob_training_bell_pup`). Start a personal 9 by 9 fight on the open floor. Watchers cannot join. Hero placement defaults to `(2,4)` with alternatives `(1,4)`, `(2,3)` and `(2,5)`. Show Ready, then 6 AP, 3 MP, 6 LP. Preview the first spell on the pup two tiles away. Any alternate can restore that line with one step.

| Turn after hero | Partner | Tile | HP | Action before mitigation |
|---:|---|---|---:|---|
| 1 | Training Bell-Pup | `(4,4)` | 48 | Approach up to two tiles and tap for 6 at adjacency. |
| 2 | Hollow Echo Wisp | `(5,4)` | 36 | Stay still. Splash for 4 within four tiles in sight. |

Both are level 1 with neutral resistances and zero Lock. Pass if no strike is legal. Show End Turn after an action. Either order of victory counts, even within a single turn. At zero HP ring that partner's bell and clear the tile. The pup rolls over. The wisp lands on its nose. Retreat or defeat restores full health at the stand with the samples intact.

**One wearable.** Choose the first unowned piece for an empty socket, then first unowned overall. If all are owned, give another copy of the first unequipped one. If all four are worn, give another mantle and accept its explicit re-equip. Save `dawnbreak_drop_choice` with the victory. Reserve 20 of the 25 Sunmarks for the forge.

| Choice | ID | Name | Socket |
|---:|---|---|---|
| 1 | `cloak_warden_cape` | Warden Mantle | Cloak |
| 2 | `helm_sun_crest` | Sun-Crested Helm | Head |
| 3 | `offhand_aegis_tower` | Aegis Tower | Offhand |
| 4 | `weapon_bell_hammer` | Bell-Hammer | Weapon |

### Q0.4 · Your Own Answer

**Equip your drop and forge the Initiate Charm.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| elder | Reward strip | Elder | “Try it on. The brass lid makes a fair mirror if you stand very still.” |
| fit | Equip acknowledged | Elder | “Set the pearl in the loop. Leave the little fellow room to swing.” |
| chime | Craft committed | Elder | “One step, then a chime. Nobody else walks quite like you.” |

Offer comparison with the actual stat change. Any confirmed equip of the recorded drop after Q0.3 sets `dawnbreak_drop_equipped` to 1. Keep the old gear and accept changing back. At `(90,27)` show the Initiate Tally Forge, three shallow impressions and one deep one. Preview the spend and remaining five Sunmarks. Only Craft consumes the reserved inputs. Apply +5 maximum HP once and unlock passage. A third ring appears after the next footfall. A bridge lantern moves far below.

### Q0.5 · The Lantern Below

**Take the Dawn-Skiff to Valdoria.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| elder | Look down from the pier | Elder | “See that patched glove by the light? Ask what became of the other half of my rope.” |
| land | Landing confirmed | Keeper | “Mind the wet step. I painted it twice and it still gets everybody.” |

Leave the crypt to the east. Board deliberately at `(91,85)`. Set `dawnbreak_passage_pending`. Follow one droplet to a hand slipping the frayed loop off the lantern and onto a wrist. Offer Land now from the start. In reduced motion hold the lantern still. If the destination fails, keep the jetty and Retry. Only arrival on Valdoria's exterior medallion at `(-3.75,0.069,0.75)` settles Q0.5. Enable the free return to the jetty. Pin the moving Bellkeeper by the Guild Shrine door at `(5.25,0.088,-0.25)`. The Elder stays above.

### Q0.C · The Silent Crypt

**Step off the stripe and loosen Latchback's rope.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| gate | Inspect the Crypt Gate | Elder | “We buried our old tools with a bit of slack. Somebody keeps tidying up.” |
| knot | Shell opens | Elder | “Well, there's one hammock spoken for.” |

**Optional level 3 to 4 mini-boss preview.** The Silent Crypt is the challenge title at the Crypt Gate. The place retains its sign, **The Menders' Crypt**. Keep the original level 2 to 3 introduction available immediately at level 2 after Q0.4. Offer the return preview at levels 3 to 4 with the same fight and a Belfry lane caption. Older heroes can enter too. No key, ticket, party or departure condition.

Enter at `(98,58)`. On a separate 9 by 9 board start at `(4,7)` opposite **Latchback**, a brass tortoise at `(4,4)`. Step off test column 4 to open the shell, then refill MP. Latchback has 144 HP, neutral resistances, zero Lock and stays put. Before each hero turn mark the current column on odd rounds and row on even ones. Freeze the stripe. Show hatching, arrow and words. At turn end snap for 28 on the marked tiles. One sideways step clears it.

Victory unrolls a hammock for the pup. Grant the Mender's knot cosmetic once. All exits restore health at `(98,58)` and preserve passage. Practice, defeat and withdrawal pay nothing. This detour sits outside the nine minutes and confers no Vault progress.

## Chapter 1 | The Cracked Span

**Valdoria · Levels 3 to 6.** The player learns who answered the first chime. In a dry corner of the map, the same ink that marks a broken bridge marks a working brake.

### Q1.1 · The Other Half

**Meet the Bellkeeper and trace the west rail at the Guild Shrine Map Table.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| wrist | Talk by the shrine | Keeper | “You know this knot? The other half has been trying to teach me patience for years.” |
| rescue | Inspect the fray | Keeper | “The Elder heard two knocks come back and let go. A hound caught the line in its teeth.” |
| map | Touch the broken stroke | Keeper | “That blue line ought to go under the falls. Why's it curling back under my feet?” |

The **Valdoria Bridge-Keeper** is `Npc_Bellkeeper`, the rescued apprentice. Show paired cut ends beside the charm's image of the Elder's wrist. Their loops line up but a bite is missing. Confirm Talk on the shrine route, then let the player enter the Guild Shrine and trace the west rail by selecting the interrupted line. Offer the same single action on focus as on pointer input.

The long stroke leads toward the **Sunken Root-Cellar** and the **First Tuning Fork**. Pin **The Missing Beat** for later. The shorter curl lifts like a thread from the map and points to the west span. Settle on reading the fork in the line. Leave the Watch's spare bread on the table unless Q1.S2 is active.

### Q1.2 · Good Dogs, Wrong Bridge

**Clear the Bell Hounds and loosen the empty rescue line.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| call | Touch the west rail | Keeper | “They've heard somebody falling for three nights. Look where the rope ends.” |
| teeth | Patrol defeated | Keeper | “Easy, both of you. Nobody's on the end today.” |
| loop | Line released | Keeper | “Look at that. The bridge has been pulling its own alarm.” |

A loop rubs across the cracked rune with every turn of the water wheel. Interact at the rail to reveal the empty loop. Track the **Valdoria Waterfall Prowler** (`mob_waterfall_prowler`, patrol 1) from the broken rune-bridge to the falls. Its Alpha and Pup block the repair. Use their existing roaming fight. The Alpha closes first. Separate the pair or use Tide. A win as participant frees the rope in the player's story state even if the patrol respawns for others.

Return to the west rail and select Loosen. The loop falls away, the hounds drop their guard and the Alpha puts a paw on the Keeper's patched glove. Keep the patrol receipt across retreat from the area. Settle on release. The patrol pays 45 XP and 25 Sunmarks separately.

### Q1.3 · A Bell Underfoot

**Attune your charm at the Valdoria Waystone Arch and follow its reply to the Belfry.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| arch | Reach the arch | Keeper | “The arch knows where you live. Let it hear how you walk.” |
| down | Touch the sill | Keeper | “The Dawn-Clapper's up in the sky. What's its voice doing under the bridge?” |
| lock | Inspect the hatch | Keeper | “One seal for the span, one for the tide, one for the roots. I'll take the lower rope when you come back.” |

Use Attune at the Rune Archway. Valdoria starts travel-attuned, so listen for the deliberate charm interaction even if the travel bit is already set. Two engraved circles light together. The charm supplies a third after the player moves one step or selects Answer from a stationary stance. A trail returns to the hatch beneath the west rail. Highlight a rising and a falling water thread ending on the same drum.

Inspect the hatch. Its glass shows the **First Shard's resonance** sealed inside **The Sunken Belfry**. The first impression, a span, rises on the charm. Settle Q1.3 and show the two empty sockets. Keep the hatch inspectable. The physical Dawn-Clapper stays in Dawnbreak's keel.

### Q1.S1 · A Thumb for Sunday

**Gather three Ley Herbs and mend the Keeper's spare glove.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| offer | Inspect sewing basket after Q1.1 | Keeper | “I've patched every finger twice. I'd quite like a thumb for Sunday.” |
| patch | Fit the patch | Keeper | “A little long. Good, I can point farther.” |

Optional. Record three successful mainland Ley Herb harvests after accepting, from the shrine paths. Cap progress at three. The Keeper uses the discarded fibres, so the hero keeps the materials. At the shrine choose a round or square thumb patch. Both settle the quest and change the glove silhouette in the final shot. An untouched save shows the original worn glove. No island samples count.

### Q1.S2 · A Seat for the Watch

**Lay out breakfast for the two hounds and their keeper.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| offer | Inspect the bread after Q1.2 | Keeper | “Two bowls on the floor, one on the bench. That's the arrangement we keep discussing.” |
| settle | All three places set | Keeper | “I'll take the floor, then.” |

Optional. Take the covered tray at the Map Table. At the west rail select three place marks in any order, two paws and a glove. The Alpha always claims the bench. Save a three-bit place mask. All three settle the quest. During the descent a familiar nose holds the end of the line still. The scene uses props and never takes food from inventory.

### Existing Chronicles on the same walk

| Existing title | Authoritative credit | Relationship to this script |
|---|---|---|
| Echoes of the Bell | `bellkeeper` greater than zero | The real mainland Talk in Q1.1 counts. The Elder's voice cannot substitute. |
| Gather Living Dew | `harvest_total` at least three | Normal mainland gathers, including those in Q1.S1. |
| Trial of Sun-Ink | `battle_wins` greater than zero | A roaming patrol win such as Q1.2. |
| First Tally Forging | `charm_forged` greater than zero or a regional unlock | After Q1.2 offer the Valdoria Sun-Charm for one Valdoria Vault Seal and 20 Sunmarks. Preserve this status separately from the Initiate Charm. |

None of these counters authorizes an Act I payout. Keep both side quests available after departure. Existing Chronicle completions remain intact.

## Chapter 2 | Tide and Root

**Solmere and Aethelwood · Levels 6 to 9.** Show the itinerary on the Map Table. The first trip north reaches only the cove. The later march goes inland to the trees. The boat follows its [existing two-dock route](../adr/ADR-0004-continuous-continent-and-transport.md).

### Q2.1 · A Boatful of Stars

**Board the Suntide Skiff at Aethelwood's cove and disembark in Solmere.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| board | Speaking tube at the cove | Ferry | “Bring the pearl in your charm up to your ear. If you hear spoons, we're over the kitchen.” |
| water | Pass the drowned windows | Ferry | “The long note is the abbey. That little clink is somebody setting one more place.” |
| dock | Talk at Solmere quay | Ferry | “The Cantor lost a fork down there. Two Sentinels have been trying to tune a staircase with it.” |

From Valdoria cross the Living-Root Bridge to the cove turnoff, or use a previously attuned arch to reach it. Mark the Aethelwood pier until boarding is confirmed. On the inbound voyage, show a spoon shape in the pearl and the outline of a sunken cloister under the deck. Carry the clue as text in the log if the player misses it. Credit disembarkation at Solmere only after the cove boarding. Landing back at the cove leaves the step open. Talk to the Ferrymaster on the quay to settle. No extra pearl is required.

### Q2.2 · How Deep Is Supper?

**Recover the Tide-Cantor's tuning fork and sound the shallow step.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| ask | Talk at the abbey rail | Cantor | “Yesterday you needed a boat to reach that stair. Today you could go in slippers.” |
| fork | Retrieve the fork | Cantor | “Try the step with barnacles on just one side. That's where the water changed its mind.” |
| mark | Sound the correct step | Cantor | “Hear the gap? Somebody tried to lift the brake.” |

Follow the row of Sun-Bell lanterns down the Tidal Causeways. After the conversation win against **Solmere Quay Wardens** (`mob_quay_wardens`, patrol 3). The two Tide Sentinels prefer shots from two to four tiles. Get close or use Root. Record the participant victory for 55 XP and 35 Sunmarks from the patrol. A brass frame unclenches on the lowest reachable landing.

Pick up the fork from the exposed stair. Use a quest flag, with no random drop. Select one of three stair reliefs, labeled Dry, Half-wet and Submerged. Only Half-wet has barnacles on one edge. A wrong answer wets the slippers and keeps the fork. The correct one opens the shallow gate and plays a rasp between two equal strokes. Return the working fork to the Cantor for the wave impression and settlement. The tool stays in Solmere. The **First Tuning Fork** and the **Bell-Heart of Solmere** await their own Vaults.

### Q2.3 · The Nail in the Orchard

**Cross the ancient span north and read the growth rings at the Watchtower.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| road | Leave the abbey | Cantor | “Follow the stone road home. Take the north span when the planks turn green.” |
| spring | Talk at the spring | Archivist | “Our oldest tree swallowed a nail the day the stones went up. I've been waiting three hundred rings for it to spit.” |
| ring | Match the print | Archivist | “There's new wood over the head. Something was growing while the world stood still.” |

Walk west by the Stone Causeway or return to Valdoria by arch. Pin the south end of the Living-Root Bridge. Confirm the south marker and then the north marker in one crossing on foot. Re-entering from the north or arriving by boat points to the south marker. Earlier visits to the cove leave this task available.

Meet the Grove Archivist. At the spiral Watchtower place a supplied amber rubbing over the matching nail head on the growth chart. Offer Rotate and Fit with a raised notch as the alignment clue. Record the matched image in Chronicles. The ring crosses the head before a split in the bark. The next clue points down to the ancient thorn groves. This rubbing costs no material. Leave the Archivist's separate Amber Shard lead to the Hollow Canopy Spire intact.

### Q2.4 · Room for One More Ring

**Quiet the Thorn Wisps and give the oldest root room to grow.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| warn | Talk below the monoliths | Warden | “Those lights are carrying a warning. The tree got the message three centuries ago.” |
| peg | Win the grove fight | Warden | “The peg's in last year's hole. Move it out one notch.” |
| key | Free the root | Warden | “Look at the shape on your charm. Three hands can open what one hand closed.” |

Challenge **Aethelwood Glade Spirits** (`mob_glade_spirits`, patrol 4) after speaking with the Root-Warden. Two Thorn Wisps circle the wound. Cut off the retreat lane or use Solar. The patrol awards 65 XP and 45 Sunmarks. On victory the lights gather on a single peg. At the monolith choose Outward to move it one notch. Inward tightens the line, makes the lights crowd together and permits an immediate retry.

The wisps disperse to different trees. Settle as the root impression fills. The span, wave and root align into a three-seal key. Route home via the bridge or attuned arch. On the west rail the Keeper has tied a new loop with the knot facing down, ready to go underneath.

## Chapter 3 | The Belfry of the Bell-Archon

**Valdoria · Levels 9 to 10 · The Sunken Belfry.** A three-room story dungeon for one hero or two cooperating heroes. No Vault ticket or scaling selection. Opening the hatch checks all three impressions and never consumes them. These encounter numbers are initial tuning values for playtest.

### Q3.1 · The Hand Under the Bell

**Descend the Sunken Belfry, stop the Bell-Archon and answer the Keeper.**

| Beat | Trigger | Speaker | Line |
|---|---|---|---|
| door | Key turns | Keeper | “I'll go underneath. You'll have the heavy end.” |
| rail | First stripe appears | Keeper | “Water's pulling the rope sideways. Step clear of the stripe.” |
| anchor | Second room | Keeper | “See the brass eye on the wall? Give it a tap and watch the line go slack.” |
| hold | First Toll | Tender | “Span occupied. Holding for the hand below.” |
| double | Counterpoint | Tender | “Two knocks received. Two knocks returned.” |
| cross | Final Peal | Tender | “Hand below, please answer. Hand below, please answer.” |
| wax | Inspect the snapped cord | Wax | “It's growing round the nail. Let go of the brake!” |
| cut | Inspect the cut | Keeper | “The split runs right over the cut. The Archon tried to let go before the Bell broke.” |
| below | Two knocks rise from below | Keeper | “I'm still here.” |
| reply | The new answer reaches the Keeper | Keeper | “There it is. I can let go.” |
| after | Step back into the spray | Keeper | “I'll tell the Elder myself. You can hold the ladder.” |
| next | New mark on the pearl | Ferry | “A green shoot just came up through the abbey tiles. The nail in it has tomorrow's tide mark.” |

**Shared staging.** Each room uses its own 9 by 9 board with columns and rows 0 through 8, north at row 0. Unless specified, all cells are open. Hero starts are `(4,7)` and `(5,7)`. Require Ready. Draw the announced footprint on the actual ground and in tactical view. Show direction, shape, due turn and damage in text. Keep a safe return to the last cleared room. Restore health and fresh battle budgets between rooms. Retreat or defeat resets only the current encounter. No intermediate loot.

#### Room 1 | The Dry Wheel

**Lesson.** A moving rope declares where it will hit. The player can leave that place.

Two Bell Hounds, a leader at `(4,4)` and a pup at `(6,4)`, are circling a dry axle. Put solid posts at `(2,3)` and `(6,3)`. Use their Valdoria patrol profiles. At Ready the wheel marks column 4. Resolve after every living hero's first action turn, before the hounds act. Each later round alternate row and column through the first living hero in initiative order. A snapped rope deals 18 to each occupant once, including a hound. Use the same escape checks as the boss. Show a paw icon on any threatened hound.

Win when both bells sound at zero HP. The axle unwinds and the hounds nose a brass eye in the wall. Save room 1. The rope still tightens each time a recorded bark plays with nobody beside the wheel.

#### Room 2 | The Two Weights

**Lesson.** The player can change the warning itself. No class-specific spell is required.

Two counterweights hang over the walk. Set a solid central drum at `(4,4)`. Mark row 7 from a west anchor at `(0,7)` first, then column 6 from a north anchor at `(6,0)`. Use the shared anchor rules below. One weight active at a time. Show a 22 damage pulse at the next mechanism turn. Moving clear avoids the pulse. Striking or releasing the active anchor lowers that weight permanently. Until it falls, warn again on a fresh hero window. An unsafe pulse is skipped and its anchor stays usable. Travel and actions remain turn-based with no other enemies.

Clear both weights to reveal a wax cylinder in the dry drum. The first groove has been worn smooth by repetition. The second runs under a flake of fractured metal. Carry the cylinder as scene state into the next room. Save room 2.

#### Room 3 | The Brake House

**Encounter.** `Mob_BellArchon` · `mob_bell_archon` · **Bell-Archon**. A brass tender with one palm held open for a signature. The Archon of Stillness appears only as a recorded voice. Place the tender at `(4,3)` with solid posts at `(2,4)` and `(6,4)`. Start at 360 HP solo or 600 HP duo, neutral resistances, zero Lock, no passive strike. Keep maximum HP fixed from Ready. It can be displaced. Its only damage comes from warned pulses.

| Phase | Widened test on live HP H and starting maximum M | Pattern on activation | Hit and response |
|---|---|---|---|
| First Toll | `3H > 2M` | One row through the chosen hero, then one column on the next warning. Stop at hard cover. Show an edge anchor. | 28. Step off, break the anchor or displace the tender. |
| Counterpoint | `M < 3H <= 2M` | Alternate the primary axis. Try a second parallel lane two cells toward the board center, preferring the lower coordinate on a tie. Number both lanes in pulse order. | 36 per occupied lane. The pair shares one interrupt. Drop the second lane if the party cannot answer together. |
| Final Peal | `0 < 3H <= M` | Cross a row and column through the chosen hero. Hatch the intersection once with a heavy rim and a countdown. | 44 once per occupant, including at the crossing. Interrupt either arm at the shared anchor to cancel both. |

**Deterministic rulings for Phase C**

1. Resolve defeat first. Drain the action and its reactions, then advance to the highest reached phase. A hit can skip Counterpoint. Healing cannot reverse a phase. A change discards the old channel immediately. Start a fresh warning on the next eligible activation. Defeat at any time cancels all remaining pulses.
2. On an idle activation rotate living targets in initiative order, starting with the first. Extend the chosen lane in both directions from the target up to the board edge or hard cover. For a parallel lane start at the corresponding offset tile and drop it if blocked. Pick a reachable edge anchor by shortest legal approach, then row and column. The anchor sits on the rim beside its marked walkable tile and never blocks movement.
3. Publish the channel ID, exact cells, anchor, due activation, pulse order and eligible responders. Wait for a full turn opportunity for **each** living eligible hero. Consecutive automatic actions cannot start and resolve a warning together. At the due activation hit current hero occupants of the frozen footprint without retargeting. One resolution per channel. A resolved pulse spends the activation.
4. One legal direct damaging hit on the anchor, a successful displacement of the tender by at least one cell, or **Release** cancels the shared channel. Release is a universal interaction at the marked tile or an orthogonally adjacent tile, costs 1 AP and 0 LP and needs no spell. Give the interrupted mechanism a recovery activation with no pulse. Ignore stale or duplicate interrupts. Keep walking and striking the boss available during warnings.
5. Before publication find a **joint** legal response in turn order, including start ticks, remaining health, AP, MP, LP, Tackle, occupation, blockers, sight and status restrictions. Distinct safe endpoints must coexist, or one affordable interrupt must protect the party. Two heroes needing the same last safe tile fail this check. Try one lane, then the other axis, then skip the warning. Never convert failure to a free hit. Recheck if the only responder becomes ineligible before their opportunity. Voluntarily spending the response on damage still carries risk.
6. Reconnect restores the same visible channel, mask, countdown and remaining responders. Later implementation needs the Phase C safety proofs and state exploration specified in ADR-0019. Use solo boundaries 241, 240, 121, 120 and 0 HP and duo boundaries 401, 400, 201, 200 and 0 HP. Include a skipped phase, a push into a wall that moves zero cells, a double interrupt, a shared exit and a lethal start tick.

**Victory and reward.** At zero HP the tender sits down and opens its palm. Save the cleared room and award one Valdoria catalog pick with the first boss clear per eligible hero. Use the regional selection rule with the character's current battle-win count as the seed. Award no automatic patrol XP, Sunmarks, Vault Seal or patrol counter. The quest grant waits for the answer. Preserve the cleared chamber for a player who disconnects before giving it.

#### The third knock

Peel the flake off the cylinder. Play `_wax` with an image of the shoot curled round the nail. Show the snapped fibres trapped under the lip of the original fracture. The Archon ordered the hold, then tried to release it. The Bell-Archon kept accepting a perfect echo as evidence that the worker below was still asking for help.

Two knocks rise from under the boards. The tender lifts its own mallet. **Let the player take it from the open palm.** Leave the empty third socket from the Dais on the floor. Wait without a timer. Choose one answer. A single accessible action performs either gesture.

| Choice key | Button | Immediate result | Later memory |
|---|---|---|---|
| `quest_q3_1_knock` | Knock on the rail | A dry third tap travels along the brake. The Keeper opens the patched hand. | The west rail gains a small brass thumbprint. |
| `quest_q3_1_lift` | Lift the rope | The line takes the Keeper's weight. The charm swings once against the hook. | The lantern hangs from a new loose loop. |

Either choice gives the independent third beat. The Keeper answers by letting go. The brake releases, the tender lowers its mallet arm and an answering vibration runs up the waterfall. In a party, give each bearer a separate handline and personal response. The lift and way out stay available to each. Neither player chooses for the other. The glove patch and breakfast hound appear if earned.

Settle Q3.1 with the selected memory, the Dawn-Clapper's free resonance, 900 XP and 40 Sunmarks. Preserve the world piece, the island's height and all three silent Sanctuary Bells. The Elder sees the bridge lamp swing once, takes the frayed rope off one wrist and hangs it by the door.

**Act II handoff.** The pearl shows a new green shoot growing out of a wet brass nail. The Ferrymaster sends `_next`. Pin **Tomorrow's Waterline** (`quest_tomorrows_waterline_title`) at Solmere quay with the objective *Compare the nail with the Tide-Cantor's chart.* Show a second lead at the Watchtower, where a root has begun growing upward into empty air. The two trails lead to Tide-Rim and Root-Crown. Keep The Missing Beat in the sanctuary journal.

## Persistence and balance checks

### Authoritative settlement

Use the [character milestone store](../../crates/server-db/src/schema.rs) keyed by hero and durable ID. Missing or zero means open, one means settled for a completion key. Separate counters carry partial progress. The server verifies the owner, prerequisite and actual world event. The client sends an intent and displays the confirmed outcome. Story keys need server ownership before wiring rewards. An arbitrary client milestone write cannot serve as proof.

Apply each accepted event, its receipt, progress, applicable charges, inventory changes, XP, level points and balance together through the single writer. Check permanent state even after a receipt expires. On retries return the recorded result. A failed operation leaves its costs and flags untouched. Use [the existing level curve](../../crates/sim-math/src/lib.rs) for noncombat XP without calling the patrol reward handler. Keep island harvest, combat and crafting out of the three mainland counters.

| Scope | Proposed durable progress beyond completion | Resume on the first missing action |
|---|---|---|
| Island | `dawnbreak_sample_mask`, `dawnbreak_drop_choice`, `dawnbreak_drop_equipped`, `dawnbreak_passage_pending` | Restore reserved samples, fee and item choice. Pending counts only before a confirmed landing. |
| Span | `span_map_talk`, `span_line_seen`, `span_patrol_won`, `span_arch_answered` | Keep Talk, rail inspection, victory and arch reply independently. |
| Sides | `span_patch_count` 0 to 3, `span_patch_shape` 1 round or 2 square, `span_tray_taken`, `span_place_mask` 1 and 2 paws, 4 glove | Honor each real harvest once. Restore tray and filled places. |
| Sea | `tide_cove_boarded`, `tide_quay_arrived`, `tide_cantor_met`, `tide_patrol_won`, `tide_fork_taken`, `tide_step_sounded` | Associate the crossing with the same voyage. If interrupted before arrival and no voyage survives, resume at the cove. Derive fork possession until Q2.2. |
| Grove | `root_span_crossed`, `root_archivist_met`, `root_warden_met`, `root_patrol_won` | Confirm the complete crossing in the world before saving it. Restore the next guide, rubbing or peg. |
| Dungeon | `belfry_room_clear` 0 to 3, `belfry_wax_heard`, `belfry_reply` 1 knock or 2 lift | Rejoin a surviving encounter. Otherwise reopen the next room. At 3 resume the reveal without another pick. Record the choice with settlement. |

Use character-specific checkpoints. A party can start at the earliest unfinished room among eligible members. A helper can replay earlier rooms without rewards. Clear flags advance only for participants. A wipe keeps prior clears. Never require the same partner to resume.

**Direct passage and replay.** After a guided landing on the same account and realm a different hero can skip at the Dais or in Chronicles outside battle. Record `dawnbreak_skipped` and `dawnbreak_skip_from`, the first incomplete lesson. Settle only outstanding Q0.1 to Q0.4 inputs and grants, waiving equip and preserving the outfit. No invented harvest or victory statistics. Keep Q0.5 pending until real arrival. If only landing remains, offer Land now. A skipped landing cannot qualify an account. Full lesson replay uses loaned gear, temporary balances and a preview charm. Restore the original position and loadout. Real crypt access remains separate.

### Minimum progression fixture

A fresh hero starts with zero XP and zero Sunmarks. Take exactly the three named mainland patrol wins, no side rewards, spending only the island fee. Each mainland win below includes a separate local seal and pick. The optional regional charm purchase deducts 20 Sunmarks and one Valdoria Vault Seal if chosen.

| Through | Quest XP in segment | Patrol XP | Cumulative XP | Level reached | Sunmarks held |
|---|---:|---:|---:|---:|---:|
| Q0.5 | 100 | 0 | 100 | 2 | 5 |
| Q1.1 | 200 | 0 | 300 | 3 | 5 |
| Q1.3 | 1155 | 45 | 1500 | 6 | 45 |
| Q2.4 | 1980 | 120 | 3600 | 9 | 145 |
| Q3.1 | 900 | 0 | 4500 | 10 | 185 |

A guided landing, a qualifying skip and a reconnect during craft must converge on one wearable, one charm, zero island Vault Seals and five net Sunmarks. Test both dialogue endings, all six Orders, a full bag, a missed ferry, a repeated patrol receipt and a reconnect between boss defeat and reply. The credit for the last knock belongs to the hand that made it.
