# Dawnbreak Isle | The First Chime

**Solvane • Phase 5 narrative and encounter brief • 19 December 2026**

Two knocks come up through the soles of your boots. A drop of water lifts off the limestone and waits in front of your nose. Far below, on a bridge half hidden by waterfall spray, someone has lit a lantern for you.

**Promise to the player.** In nine minutes you will answer a stranger on the ground with a bell you made yourself. You can see the way down from where you wake. You choose when to take it.

## 1. Clean-room comparison | Incarnam and the road out

**Study question.** How little instruction can turn a safe first step into an independent decision to leave? In particular, what can the player learn from a place, a creature and a reward before needing a menu?

### Evidence from the three local installs

I inspected package structure, headers, numerical relationships and tutorial topic metadata in memory, read-only. Locations below are relative to `/Users/s/Library/Application Support/Ankama/Games/`. No game was run. No dialogue, translations, images, audio, scripts or decompiled code were used as writing material. Title and study-area identifiers stay in this comparison. Times elsewhere in this brief are proposed Solvane playtest targets.

| Reference | Measurement and scope | What the structure suggests |
|---|---|---|
| **Dofus 3 Unity** | Release 3.8.4.9. In `dofus/DofusContent/Content/Data/`, join dungeon entrances to subarea maps. Take the parent area of the unique lowest recommended dungeon, then quests with a start map there. This yields 15 subareas, 27 trackable quests with 11 distinct starting NPCs, 27 steps and 136 objectives. The area is a numerical proxy for the starter zone. | One small objective display can support a fairly large choice of local activities. Even a single recorded step can hide many errands. Count player decisions when budgeting a lesson. |
| **Wakfu** | In `wakfu/contents/gui_jar/gui.jar`, 32 starter-tagged tutorial entries share a 220 by 150 header size. In `wakfu/contents/data/data.jar`, the separate tutorial XML has 9 groups with 1 to 5 parts each, 21 enabled parts and 21 distinct event IDs. No one-to-one mapping between the two sets is established. | Small, consistent explanations can follow particular actions. A list of available topics gives no reason to present them all on entry. |
| **Dofus Retro** | Under `retro/Dofus Retro.app/Contents/Resources/app/retroclient/`, all 115 numbered tutorial files declare one root frame. There are 9,310 separate map files, 38 profession files, 966 spell files and 6,965 item files across the install. Dungeon map and boss indicator categories are present. | Discrete places and clearly separated activity families are a useful wayfinding model. A root frame can contain other timelines. Neither frame counts nor package boundaries measure interruptions. |

### Reading the beats

The first minute is a design lens. Static metadata cannot verify a wake-up shot, the first visible character, a particular marker, elapsed seconds, mandatory screens or actual player routes. The last column gives the resulting design decision.

| Beat | Unity | Wakfu | Retro | Dawnbreak decision |
|---|---|---|---|---|
| First 60 seconds | All 27 starts pair a character with a map and allow tracking. No evidence picks one as the opening mentor. | Separate world movement, interaction and quest direction topics support a sequence of look, walk, act. | Numbered lessons have no verified start order. Treat a single readable starting scene as a design hypothesis. | One safe plaza, one fixed mentor, one broken-circle marker. A line in the floor leads past the mentor toward daylight. |
| Movement and professions | Eight sampled subareas list harvestables. A recommended level 2 step already includes crafting. | World movement is distinct from battle movement. Tree and mineral topics give different objects their own lessons. | Profession and map packages are distinct. Their links to individual gathering sites remain unknown. | Walk to real objects. Take one sample of each kind on the way forward. |
| First tactical exchange | One recommended level 1 step lists discovery before two fight objectives. Its targets lie outside the sampled area, so it cannot date the first local fight. | Placement, readiness, sight, casting, facing and turn passing have separate topics. | Spell and challenge collections exist independently. Neither reveals the first adversary. | Keep the field in view. Offer a legal first cast, then reveal turn passing after an action. |
| Equipment and craft | Seven sampled steps include 17 craft objectives. One combines six crafts with six deliveries. Equipping order is unresolved. | Equipment, weapon use and post-fight experience are distinct topics. A separate three-part crafting group is not tied to this island. | Item and profession collections support distinct identities for finding and making. No first-drop guarantee is observable. | Give a wearable drop and show the one affordable recipe on the same journey. Leave deliveries out. |
| Mini-dungeon and boss | The lowest recommended dungeon is level 10 with five map references and one boss. Its area's dungeon quest lists discovery, combat and an NPC visit. | Three topics distinguish dungeon, key and boss. Their presence says nothing about compulsory entry. | Dungeon and boss cues exist. A starter boss requirement cannot be inferred. | Let the main path pass an open side door. The boss tests a familiar move and costs no key. |
| Departure | A separate level 10 step starts with a local NPC and ends at an NPC in another area. The means of transport is unknown. | A world map topic can support wider travel. No specific descent is established. | Separate map packaging leaves destination, load behavior and return access unresolved. | Show the landing lantern before boarding. Give the player a return route and one person to find below. |

**Friction to prevent.** A mandatory reading screen can hide the very landmark it describes. A repeated delivery can teach players to ignore the contents of their bags. A black frame at every boundary can erase their sense of direction. Treat these as risks to test across the genre. Keep a single changing objective, put all three ingredients along one crossing and carry the same camera across all five places.

The [Solvane pacing benchmark, section 7.8](ANKAMA_UI_UX_BENCHMARK_STUDY.md#8-pace-a-starter-island-around-one-earned-decision) counted from login and staged these lessons on the mainland. This proposal starts at first control on a new island. It keeps the benchmark's rhythm of one decision at a time.

## 2. The Broken Chorus

### What the bridge keepers know

Before there were bells in Valdoria, the people who mended its bridges worked in pairs. One went beneath the span with a mallet. One stood above with a hand against the stone. Two taps meant *Are you there?* A third, made by the other hand, meant *You can let go.*

On the oldest spans the answer came back a little different every morning. A spring tide in Solmere put a cool tremor in the rail. In Aethelwood, roots thickening after rain made the stone hum against the palm. Those exchanges were part of the **First Chorus**. The first great bell was cast at the falls so a keeper working alone could hear all three lands.

Three centuries ago, as blight took the trees of Aethelwood, the Archon of Stillness tried to hold the world on the last healthy note. For one breath every answering stroke arrived exactly with the first. Then the bell split. Bridge runes broke in Valdoria, the lower abbey of Solmere went under, and the monoliths of Aethelwood rose.

The **Shattered Bell** is the name the keepers give that broken instrument. The **Broken Chorus** is what people live with now. The Living Chorus survives wherever one living thing can change its answer. The Hollow Quiet is easiest to hear in perfect repetition. On an unsafe bridge, a keeper can knock twice and hear two faultless knocks back from an empty span.

### Why the island stays up

One piece of the bell stayed fused to a shelf of sunlit limestone. The force that lifted the distant monoliths took the shelf with it. Water from Valdoria's falls still climbs through the underside in silver threads. Moss catches it, a brook gathers it and the western lip spills it back into the spray. The water makes a round trip every morning. This is **Dawnbreak Isle**, the sky sanctuary where the Orders bring travelers to wake.

The **Elder Bellkeeper** once trusted a perfect echo and let go of a rope too soon. The rescued apprentice now keeps the lamp on Valdoria's bridge. The Elder has kept the rope, knotted and frayed, around one wrist. At the end of the lesson the player sees its other half wrapped around the lantern below. The Elder stays up here. The mainland Bellkeeper still walks the shrine route.

A sliver of the bell will repeat anything it hears. A traveler gives it room to swing by seating it in a loop of living fibre, with a pearl for a pivot and amber to hold the joint. The clean little sound it makes **after** the traveler moves is their first chime. The resulting **Initiate Charm** carries one personally attuned shard. It can call the Dawn-Skiff. The three silent sanctuary bells still await the work of the main story.

### Six ways to answer

The wider chronicle remembers eight Mystic Orders. Six Sun-Ink Orders currently teach here. Give the selected Order one small physical response on the Dais and echo it on the first successful cast. No class selection screen or extra skill is needed.

| Order | What the Elder has laid in the stone | First suggested spell | Slot 1 reach |
|---|---|---|---|
| Aegiswarden | A brass brace catches the vibration before the next tile cracks. | Bell-Strike | 1 to 2 |
| Riftweaver | A bead disappears into one seam and wells up two seams away. | Astral Bolt | 1 to 5 |
| Hearthdruid | Two torn ends of a moss stitch grow together. | Ember Toss | 1 to 4 |
| Golemsmith | Three loose pebbles stack themselves into a tiny listening cairn. | Forge Maul | 1 to 2 |
| Briarhex | A thorn draws a black stain out of the stone, drop by drop. | Thorn Lash | 1 to 4 |
| Galeblade | A ribbon whips round the back of a peg before the knot tightens. | Crescent Cut | 1 to 2 |

The first spell in each current kit costs 2 AP and 0 LP. Let a player discover their other spells freely. Teach Ley Points when an action actually needs them.

## 3. One island, five walkable places

### Sculpt sheet for Blender 5.3.1

**Target asset** `world_dawnbreak.glb`. This is a local island grid above Valdoria's waterfall, with its own height samples. Keep it separate from the continent grid, which has only one walk height at each horizontal location. The descent is the handoff. No interior, teleport, map swap or loading curtain separates the five outdoor beats.

```text
                               N  smaller r
                               ^
      [Meadow north] --> [Resonance Ring] --> [Tally Forge]
       == footbridge ==                            |
      [Meadow south]                               v
             ^                              [Pier court] -> Crypt
             |             open sky                |
      [Awakening Dais]  . . . view . . . . .       v
                                              [wood jetty]
                                              Dawn-Skiff
```

- Work in metres with unit scale 1. Blender axes are east, north, up. In glTF, east is +X, south is +Z, up is +Y. Use `(X, -Z, h/1000)` in Blender and `(X, h/1000, Z)` in glTF. Apply the axis conversion once.
- Use **112 columns by 96 rows**, 0.5 m per cell, northwest outer corner `(X,Z) = (-28,-24)`. Coordinates below are zero-based **(column c, row r)**. All ranges include both ends. Cell centres are `X = -27.75 + 0.5c`, `Z = -23.75 + 0.5r`. Cell edges lie 0.25 m either side. Elevation `h` is local millimetres above the sculpt datum.
- Begin with every cell Blocked. Paint the following rectangles, then apply the overrides. Rectangles define the traversable core. Let the rock flare and break into natural contours outside that mask.

| Place or connection | c | r | h at cell centres in mm | Surface |
|---|---|---|---|---|
| D. The Awakening Dais | 10..29 | 60..79 | 2400 | Stone |
| D to M, north | 16..23 | 50..59 | `1450 + 100*(r-50)` | Stone |
| M. Sun-Dew Meadow & Brook | 6..33 | 22..49 | 1400 | Grass |
| M to R, east | 34..43 | 24..31 | `1350 - 100*(c-34)` | Stone |
| R. The Resonance Ring | 44..71 | 14..41 | 400 | Stone |
| R to F, east | 72..81 | 24..31 | `450 + 100*(c-72)` | Stone |
| F. The Initiate Tally Forge | 82..103 | 18..39 | 1400 | Stone |
| F to P, south | 88..95 | 40..49 | `1350 - 100*(r-40)` | Stone |
| P. The Dawn-Skiff Sky-Pier & Crypt Gate | 78..105 | 50..75 | 400 | Stone |
| P. Jetty extension | 88..95 | 76..87 | 400 | Wood |

**Overrides in paint order.** Cut the brook across `c6..33 r34..37` as Water at 1200 mm. Lay Bridge over it at `c16..23 r34..37`, deck at 1400 mm. Block the Elder's standing stone `(19,66)`, altar plinth `c92..94 r26..28` and crypt sill `c100..102 r55..61`. Keep their bases on the parent planes. All other interactables are flush, overhead or outside the walk mask. Reserve 2.8 m of headroom on paths.

**Rock section.** Join each 4 m wide ramp to the two planes at their shared edges, 1 m rise or fall over 5 m with 50 mm half steps at either end of the sample sequence. Weld the limestone beneath all four links. Carry a 0.75 m blocked moss lip around exposed stone and grass, then pull the underside inward to a common keel under the Ring at `(X,Y,Z) = (0,-12,-10)`. Keep the southern cleft open to the falls. Suspend the timber jetty beyond the lip. Put rail posts, trees and arch piers outside the walk mask or inside the stated blockers. No collision from fluttering cloth or wildlife.

### Staging and interaction anchors

A stand is a reliable approach cell for pathfinding. Use horizontal distance to the target, in the same space, with an unobstructed approach. Allow 1.5 m for talk, harvesting, forge, gate and boarding, and 2.5 m for the challenge. Coordinates for pieces on a plinth use its base elevation. The player can wander ahead. Premature interactions point back to the outstanding task.

| Place | Target | Stand | Direction and payoff |
|---|---|---|---|
| D | Spawn `(19,74)`, Elder `(19,66)` | `(19,68)` | Face north. The Elder faces south, 4 m away at spawn. Two cyan ley-lines converge beneath the Elder's lifted wrist. |
| M | Ley Herb `(16,43)` | `(18,43)` | A cut stem unfurls a second leaf. Show the first material in the satchel. |
| M | Tide Pearl `(24,38)` | `(22,38)` | Glint on the dry south bank. A ripple passes under the bridge. The player never has to enter water. |
| M | Amber Shard `(25,29)` | `(25,27)` | A flake lifts from a fallen branch. Butterflies drift east into the Ring. |
| R | Training Bell-Pup `(57,27)`, Dew-Wisp `(59,27)` | `(53,27)` | The pup paws a bundle of gear. The wisp copies the sound one beat too early. Challenge is voluntary. |
| F | Tally bowl `(93,27)` | `(90,27)` | A carved sun throws three ingredient silhouettes onto the open bench. A polished brass lid reflects the equipped piece. |
| P | Crypt Gate `(101,58)` | `(98,58)` | An east-facing detour off the southbound path. A narrow, toothed arch frames a brass shell. |
| P | Boarding ring `(91,85)` | `(91,85)` | Wide pennant straight ahead. Moor the skiff broadside at `(91,89)`, deck height 400 mm. Boarding is explicit. |

**Art and sightlines.** Frame the Elder and the first stretch of path in the normal play camera. Across the southern gap the skiff's split sail is visible looking east from spawn. Keep that sightline clear of tall scenery. The mast stands 6 m above the deck. Use the same split shape on the boarding ring. Set the brook flowing west. Place a non-hostile moss vole at `(13,42)` nibbling fallen seed and a pair of butterflies over `(22,36)`. Neither has a target ring. The meadow is a teaching garden. The Ferrymaster sends pearl beds from Solmere and the Grove Archivist sends amber-bearing wood from Aethelwood. These samples do not move the mainland resource populations.

**Fight footprint.** Leave `c49..65 r19..35` flat and free of props, including all intervening half steps. The 9 by 9 tactical board has 1 m spacing. Tile `(u,v)` maps to `(49+2u,19+2v)` for `0..8` on both axes. The northwest centre is `(-3.25,0.40,-14.25)` in glTF. Use an inlaid circle and low perimeter seating beyond the board. The ground remains visible from placement through the final reward.

## 4. The First Chime | playable script

**Clock.** Start on the first controllable frame. Target 8 to 10 minutes for a new player, with a 9 minute reference run. Login, hero creation, optional crypt, idle time and network waits are outside this clock. No stage has a minimum duration. The four Valdoria Chronicles follow this prologue.

**First minute.** At 0:00 give control immediately. The two knocks produce two raised rings on the floor, followed by an empty socket. By 0:10 show the Elder's open-circle marker, name and a single objective. Movement pulls the suspended drop along the nearest groove. By 0:25 a player following it can see Talk. On contact the Elder tips the shard into the player's palm. The empty socket travels onto its face. By 0:55 the first leaf bends toward the brook. At 1:00 a player still at spawn gets a steady path outline and the same objective. Never open a dialog or move the player for them.

**Delivery.** The Elder speaks the first line in person. After the handoff the sliver carries the Elder's voice, with a short caption beside the objective and a transcript in Chronicles. Trigger each line once on entry to its step. A player can act during the line, hide help, or replay the line. The objective, shape changes and progress marks carry the same instructions with sound and motion off.

| Step and target | Durable character milestone | Elder Bellkeeper | Commit condition | One-time result and lesson |
|---|---|---|---|---|
| FC01 · Two Knocks · 0:00 to 0:55 | `dawnbreak_first_chime_01_heard` | “Feel those two taps under your boots? Come closer and hold out your hand.” | Enter talk range on foot and complete Talk with the Elder on the Dais. | +10 XP, 0 Sunmarks, one loose resonant bell-shard. Follow a landmark, approach and interact. |
| FC02 · A Hinge of Dew · 0:55 to 2:30 | `dawnbreak_first_chime_02_gathered` | “Pick a leaf, skim a pearl and lift one flake of amber. Leave the roots their breakfast.” | After FC01, confirm one harvest at each of the three named sites in any order. The third distinct receipt closes the step. | +20 XP, 0 Sunmarks. Keep the credited Ley Herb, Tide Pearl and Amber Shard, one each. Read a node and its satchel entry. |
| FC03 · Catch the Echo · 2:30 to 5:30 | `dawnbreak_first_chime_03_won` | “The pup's sitting on your kit again. Ring both practice bells and he'll bring it over.” | After FC02, win the Ring encounter as its participating hero. Both practice bells must sound. | +45 XP, +25 Sunmarks and one guaranteed wearable drop. Place, preview range, cast and pass the turn. |
| FC04 · Room to Swing · 5:30 to 7:30 | `dawnbreak_first_chime_04_attuned` | “Try on what he brought you. When you set the shard, leave it just enough room to swing.” | After FC03, confirm an equip of the recorded drop, then craft the Initiate Charm at the island forge. Commit on the successful craft. | +25 XP, spend 20 Sunmarks, bind the shard and consume one of each sample. Gain the permanent Initiate Charm, +5 maximum HP and passage. Learn ownership, socket comparison and a lasting unlock. |
| FC05 · The Hand Below · 7:30 to 9:00 | `dawnbreak_first_chime_05_landed` | “There, the lantern's moving! Take the Dawn-Skiff down and see who's holding the other end of my rope.” | After FC04, board at the jetty and receive confirmed arrival in Valdoria. Neither approaching the pier nor starting the ride counts. | 0 XP, 0 Sunmarks, no extra item. Unlock the return crossing and pin the mainland Bellkeeper. Choose a destination and recognize the way back. |

### How the five steps play

1. **Find a hand.** Accept click-to-move, direct movement and accessible action focus. Remove movement help on the first confirmed displacement. The talk action doubles as acceptance. A player who misses the gesture can inspect the loose shard in Chronicles. It is a bound story object, separate from an Amber Shard.
2. **Take a little.** Order the highlights by walking distance, with one active at a time. Show three distinct silhouettes and a count from 0/3 to 3/3. Snip, skim and lift all use Harvest. Each personal site pays once, even in a crowd. Show the remaining sprout immediately. This foreshadows Golden Bloom without awarding a regional blessing or requiring replanting. Reserve the samples for the charm. A full normal bag cannot strand this quest.
3. **Play a round.** The two level 1 partners wear small bells. The Elder uses them to teach the difference between a reply and an echo. At zero HP the pup rolls over and the wisp settles on its nose. They walk out together after the bout. Leave a compact reward strip with a direct route to the item and bench.
4. **Make the answer.** Offer the dropped item directly in a nonblocking comparison beside the bench. Select the compatible socket and equip. Keep the original gear owned. Preview the actual stat change, including any loss. A successful equip anywhere after victory counts, even if the player changes back. On Craft, the Elder's knot loosens and the shard swings through the gap. A third ring appears at the player's feet. Across the gap, the bridge lamp swings once in reply.
5. **Leave on purpose.** The straight path reaches the skiff. The smaller side arch remains optional. Hold the valley in view during the descent and let players shorten the ride immediately. If the destination is unavailable, keep the hero on the jetty with Retry. Bring local chat and the shrine marker into view on landing, with no new compulsory panel.

### Ring encounter and the first purchase

**Opening.** Use a personal training encounter on the shared floor. Others can watch without taking a turn or consuming the encounter. Offer four placement tiles, default `(2,4)`, alternatives `(1,4)`, `(2,3)` and `(2,5)`. The pup starts at `(4,4)`, the wisp at `(5,4)`. Mark the clear line from the default, two tiles to the pup. From any alternative one MP can restore that line. Show Ready, then the active hero's 6 AP and 3 MP. Keep the four spell positions fixed. Previewing a target spends nothing.

**Practice rules for Phase 5.** Give the pup 48 HP and the wisp 36 HP. Both have neutral resistances and zero Lock. They act in that order after the hero. The pup moves up to two tiles toward the hero and taps for 6 at adjacency. The wisp stays put and splashes for 4 within four tiles with clear sight. No valid strike means that partner passes. A small paw print or droplet marks the threat. Damage listed here is before protection. Respect actual shields, displacement and status effects.

**A sample turn.** From the default, two unmodified frontal Bell-Strikes spend 4 AP and exhaust the pup's 48 HP. Its tile clears. Step to `(3,4)` for 1 MP, inspect the wisp two tiles away, spend the last 2 AP or guard the approach, then End Turn. On the next turn the refreshed controls explain the reset. A faster win counts immediately. No checklist forces an extra turn. On retreat or defeat restore the hero at `(53,27)` with full health and the previous two milestones. Offer a fresh attempt and show the last blocked or unaffordable action, if any.

**Drop rule.** From the following ordered list, choose the first unowned item for an empty socket. If none fits an empty socket, choose the first unowned item overall. Record the chosen item with the victory. If a custom kit owns all four, credit one extra copy of the first unequipped item on the list. If all four are worn, credit another mantle and accept its explicit re-equip. Never substitute a material. Use the same item identity for the comparison, inventory and equip acknowledgement.

| Stored choice | Catalog item | Socket |
|---|---|---|
| 1 | `cloak_warden_cape` | Cloak |
| 2 | `helm_sun_crest` | Head |
| 3 | `offhand_aegis_tower` | Offhand |
| 4 | `weapon_bell_hammer` | Weapon |

**Tally.** The Tally Altar keeps a record of what a traveler has earned. On this terrace each of three shallow impressions holds one gathered sample. A fourth, deeper impression holds the loose shard. The three samples are `mat_ley_herb`, `mat_tide_pearl` and `mat_amber_shard`. The altar spends the samples, shard and 20 Sunmarks together. Reserve the fee from the Ring payout until craft. Show the cost, balance after purchase and permanent benefit before the single Craft action. The unequipped item remains in the bag. Closing the bench spends nothing.

| Fresh level 1 hero | Cumulative XP earned | Sunmarks held | Inventory change |
|---|---:|---:|---|
| FC01 | 10 | 0 | Loose shard |
| FC02 | 30 | 0 | Three reserved samples |
| FC03 | 75 | 25 | One gear drop |
| FC04 | 100 | 5 | Shard set and samples spent. Gear retained. One `initiate_charm` |
| FC05 | 100 | 5 | No further spend |

The level curve needs 100 XP, then 200. Attunement gives **level 2 with 0/200 XP**, opening the optional gate in time. Keep normal level benefits separate from the charm's +5 maximum HP. The island awards and consumes **zero Vault Seals**. Its special recipe leaves the Valdoria Sun-Charm, regional Tally Altar prices and first mainland purchase intact.

### A side door for levels 2 and 3

**The Menders' Crypt** lies beneath the east parapet. Bridge keepers once buried worn tools with a length of slack rope so the tools could rest. A little brass tortoise called **Latchback** still goes from grave to grave, winding every loose strand tight. It learned its job the morning the bell broke.

- **Entry.** Require FC04 and level 2 or higher. Advertise levels 2 to 3. Older heroes can return. No ticket, separate key, party or sixth quest step. Use a short optional encounter beyond the gate, outside the nine-minute budget. Leave the jetty available before and after every attempt.
- **Room.** Allow 2 to 3 minutes. Use a separate flat 9 by 9 board. Start the hero at `(4,7)` and Latchback at `(4,4)`. Show a test stripe down column 4 in the entry mosaic. The first move off it opens the shell for combat. Return all MP for the first combat turn. Permit withdrawal from the start.
- **Fight.** Give Latchback 144 HP, neutral resistances and zero Lock. It stays in the centre. Before each hero turn mark the hero's current column on odd rounds and row on even rounds. At turn end the rope snaps along the marked cells for 28 damage, then goes slack. The stripe stays fixed if the hero moves. A single sideways step avoids it. Show the stripe with diagonal hatching, a direction arrow and words. The hero can attack every turn.
- **Resolution.** On victory, the shell opens and a length of rope uncoils into a hammock. The pup climbs in. Grant a single cosmetic rope knot on the charm, no stats or currency, keyed by `dawnbreak_crypt_knot`. Return to `(98,58)` on win, retreat or defeat, restore health and retain passage. Repeat for practice without paying out again.

### The descent and Act I

Start the crossing only when the player boards. The updraft lifts droplets past the rail. The camera follows one down to the waiting lantern, where a hand in a patched glove loosens the rope. For reduced motion hold the lantern in frame and change the surrounding landscape at arrival. Avoid a black transition. Transport operates on demand both ways.

Use the existing Valdoria exterior spawn `(-3.75,0.069,0.75)` in glTF metres for arrival. Place a return signal on the same landing medallion. The outbound destination is the island jetty `(91,85)`. Point to the moving Bellkeeper by the Guild Shrine, with the shrine door at `(5.25,0.088,-0.25)` as the fixed landmark. At the Guild Shrine Map Table the player can trace the cracked bridge rune into **The Missing Beat**. One cyan stroke stops short of the waterfall. That is the first clue to the Sunken Root-Cellar, still Vault I at level 20.

Keep the **Dawn-Skiff** on this short vertical run. The **Suntide Skiff** still sails the later sea route. The starter crypt confers no Vault completion, Harmonic Depth or Echo Attunement. The Drowned Bell-Crypt remains Solmere's level 35 Vault.

## 5. Save, skip and replay contract

These are proposed content rules for the [existing persistence direction](../adr/ADR-0018-ithare-db-reactor-inventory-and-authoritative-stats.md). The island, encounters and grants require Phase 5 implementation.

- **Save by hero.** Use the five exact milestone IDs in section 4 under `character_milestones` for the owning character. Missing or 0 means unfinished and 1 means settled. Save each authoritative outcome, inventory and balance changes, and its transaction receipt together. A retried action returns the existing result. Check the permanent milestone even if an old receipt has expired. Only validated world events may advance these keys.
- **Resume precisely.** Persist `dawnbreak_sample_mask` with herb bit 1, pearl bit 2 and amber bit 4. Merge by bitwise OR. Grant each material once, with its bit. Store `dawnbreak_drop_choice` as 1 to 4, `dawnbreak_drop_equipped` as 0 or 1 and `dawnbreak_passage_pending` as 1 when boarding. Treat passage as pending only while FC05 is absent. Keep the loose shard as the story state between FC01 and FC04. Restore the first unfinished objective and its nearest safe stand. Rejoin a surviving battle, otherwise return to its entrance. Resume pending passage against the same arrival receipt.
- **Separate the two stories.** Use island-specific harvest, sparring and crafting credit. Avoid firing mainland rewards or the generic harvest counter. Only the mainland Bellkeeper, mainland gathering, a roaming patrol victory and a regional Tally unlock count toward the four existing Chronicles. Wallet balance, level and charm count are unreliable as substitutes for these events.
- **Skip on an alt.** After a full guided landing by one hero, offer other heroes on that account and realm a direct passage action at the Dais and in Chronicles outside combat. Show the result inline before activation. Set `dawnbreak_skipped` to 1. Settle only unfinished FC01 through FC04 grants and costs together, including the same gear selection and attuned charm. Leave the current outfit on. Waive the equip demonstration and record no fictitious harvest or victory statistics. Set the pending travel flag and go straight to the arrival handoff. FC05 still needs landing. Label waived lessons as skipped from `dawnbreak_skip_from` (the first unfinished step before skipping) through FC04. If only FC05 remains, offer Land now on the skiff instead. Only a landing with no skip flag qualifies the account. A partial skip preserves prior receipts.
- **Replay.** The landing signal returns a traveler to the pier for free exploration or the real optional crypt. Chronicles also offers the entire guided chain from the Dais, including after a skip. For replay use temporary samples, loan gear, a practice wallet and a preview charm. Restore the original loadout and location when leaving practice. No permanent rewards, costs, milestone changes or new travel unlocks. Hide or restore guidance independently of replay.

## 6. Five-language key seed

Add the same keys to **en.ftl, fr.ftl, es.ftl, pt.ftl and ja.ftl** in Phase 5. The names below are draft terminology. The simulation should identify the step and outcome, with the client resolving the matching line in the selected locale. Keep database keys out of displayed text.

| New key | EN | FR | ES | PT | JA |
|---|---|---|---|---|---|
| `region_dawnbreak` | Dawnbreak Isle | Île de l’Aube | Isla del Alba | Ilha da Alvorada | 暁の島 |
| `quest_first_chime_title` | The First Chime | Le premier tintement | El primer tañido | O primeiro toque | 初めての鐘の音 |
| `npc_elder_bellkeeper` | Elder Bellkeeper | Doyen des gardiens de la cloche | Guardián mayor de la campana | Guardião ancião do sino | 鐘守の長老 |
| `item_resonant_bell_shard` | Resonant bell-shard | Éclat de cloche résonant | Fragmento de campana resonante | Fragmento de sino ressonante | 共鳴する鐘のかけら |
| `recipe_initiate_charm` | Initiate Charm | Talisman d’initié | Amuleto de iniciado | Amuleto de iniciante | 新人のお守り |
| `dawn_skiff_title` | Dawn-Skiff | Barque de l’Aube | Esquife del Alba | Bote da Alvorada | 暁の小舟 |

**Quest keys.** Take each title and spoken line verbatim from the corresponding original FC row above for the English seed. Localize the full objective as a sentence. The three progress icons own the count.

| Step | Title key | Dialogue key | Objective key | English objective |
|---|---|---|---|---|
| FC01 | `quest_fc01_title` | `quest_fc01_elder` | `quest_fc01_desc` | Walk to the Elder Bellkeeper and talk. |
| FC02 | `quest_fc02_title` | `quest_fc02_elder` | `quest_fc02_desc` | Gather a Ley Herb, a Tide Pearl and an Amber Shard. |
| FC03 | `quest_fc03_title` | `quest_fc03_elder` | `quest_fc03_desc` | Win a practice bout in the Resonance Ring. |
| FC04 | `quest_fc04_title` | `quest_fc04_elder` | `quest_fc04_desc` | Equip your drop and forge the Initiate Charm. |
| FC05 | `quest_fc05_title` | `quest_fc05_elder` | `quest_fc05_desc` | Take the Dawn-Skiff to Valdoria. |

**Additional new keys and English seeds.** Show only the hint for the next legal action. Present rewards as quantities beside existing localized units.

```text
poi_dawn_dais = The Awakening Dais
poi_dawn_meadow = Sun-Dew Meadow & Brook
poi_dawn_ring = The Resonance Ring
poi_dawn_forge = The Initiate Tally Forge
poi_dawn_pier = The Dawn-Skiff Sky-Pier & Crypt Gate
poi_dawn_crypt = The Menders' Crypt
mob_training_bell_pup = Training Bell-Pup
mob_dew_wisp = Dew-Wisp
mob_latchback = Latchback
dawn_knot = Mender's knot
dawn_hint_pup = Try your first spell on the pup.
dawn_hint_equip = Equip the piece the pup brought you.
action_equip = Equip
item_cloak_warden_cape = Warden Mantle
item_helm_sun_crest = Sun-Crested Helm
item_offhand_aegis_tower = Aegis Tower
item_weapon_bell_hammer = Bell-Hammer
dawn_hint_forge = Set the shard at the forge.
dawn_charm_effect = Permanently gain 5 maximum HP and passage to Valdoria.
dawn_reserved = Set aside for the Initiate Charm.
dawn_attune_first = Finish your charm at the forge first.
dawn_gate = Optional boss for levels 2 and 3
dawn_enter_crypt = Enter the crypt
dawn_avoid_column = Step out of the striped column.
dawn_avoid_row = Step out of the striped row.
dawn_board = Board the Dawn-Skiff
dawn_land_now = Land now
dawn_return = Return to Dawnbreak Isle
dawn_retry = Try again
dawn_skip = Skip to Valdoria
dawn_skip_result = Keep the same rewards and your current outfit. You can replay the lessons later.
dawn_skipped = Skipped
dawn_replay = Replay The First Chime
dawn_practice = Practice uses loaned gear and gives no extra rewards.
dawn_exit_practice = Leave practice
dawn_hide_help = Hide guidance
dawn_show_help = Show guidance
dawn_repeat_line = Hear the Elder again
```

**Reuse across the five catalogs.** `controls_hint`, `action_talk`, `action_harvest`, `harvest_herb`, `harvest_pearl`, `harvest_shard`, `satchel_label`, `action_challenge`, `combat_placement_hint`, `combat_ready`, `combat_ap`, `combat_mp`, `combat_lp`, `combat_end_turn`, `combat_retreat`, `combat_xp`, `combat_kamas`, `hud_inventory`, `hud_equip_applied`, `altar_craft`, `region_valdoria`, `npc_bellkeeper` and `poi_shrine_title`. Use existing Order spell keys. Keep the two skiff labels separate. Resolve the drop by catalog ID. Use the four new item names consistently in the reward strip, bag and socket comparison. Existing appearance labels describe the visual variants.

## 7. Handoff checks

**Design references.** [World and storyline](WORLD_LORE_AND_STORYLINE.md), [English catalog](../../crates/i18n/locales/en.ftl), [world navigation](../../crates/sim-core/src/world/navigation.rs), [tactical board](../../crates/sim-core/src/world/combat/arena.rs), [spell kits](../../crates/sim-core/src/world/combat/spells.rs), [item catalog](../../crates/auth/src/items.rs), [level curve](../../crates/sim-math/src/lib.rs) and [continent anchors](../../assets/runtime/continent_meta.json).

**Static checks on the proposal.** The listed stands in story order with no crypt visit give an orthogonal path of 89.5 m, about 34.4 seconds at 2.6 m/s. The maximum measured rise between adjacent cells is below the 260 mm walk limit. Most of the time budget belongs to decisions. Mesh clearance, camera framing and completion time still need playtesting.

Read-only `python3 -B` checks on the written tables, game catalogs and navigation mask produced the following results on 19 December 2026. The vocabulary check covers the authored material outside the comparison. The clean-room safeguard was to exclude all reference prose and localization payloads from the writing process.

```text
Markdown | links & tables OK | U+2013=0 U+2014=0
Clean room | 0 reference title, area or legacy vocabulary hits in authored content | 0 media embeds
Quest | 5 steps | 540 s | [(10, 0), (30, 0), (75, 25), (100, 5), (100, 5)]
i18n | 59 distinct new keys | 23 reused in all 5 | 0 collisions
First fight | 6 legal 2 AP, 0 LP openers at range 2 | 4 valid catalog IDs
Valdoria | both handoff coordinates match
Ground | 3485 connected walk cells | 100 mm max rise | 89.5 m | 8 stands in range | 81 tiles clear
Sample mask | 6 orders with repeat contacts OK
```

The quest pairs give cumulative XP earned and Sunmarks held after each step.

### Playtest checklist

| Phase 5 test | Pass condition |
|---|---|
| First visit with five new players | At least four reach the Elder in a minute and land in 8 to 10 active minutes without coaching. Record where anyone stops. No required popup, forced wait or black frame between biomes. |
| All six Orders, sound off and reduced motion | Each can cast from the default, recover from an alternate placement, recognize the reply and find the skiff without relying on color, movement or hearing. |
| Two heroes reaching the same leaf and Ring | Neither can take the other's sample, turn or gear. A failed fight preserves FC02. |
| Reconnect after two samples, after equip, during craft and during travel | Resume the missing action. Repeating any successful request leaves exactly one drop, one charge, one charm and one landing. Mainland progress starts independently. |
| Direct passage, full replay and optional crypt | Compare with a guided hero. Same net progression on first arrival, unchanged balances after practice, one knot at most. A lost boss fight never blocks boarding. |
| EN, FR, ES, PT and JA | All new keys present once per locale. Titles and objectives wrap at 130% text, the gear preview remains actionable and both travel services have distinct labels. |
