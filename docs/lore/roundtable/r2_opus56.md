# Round 2 debate memo | Seat 1, Showrunner

**Opus 5.6** · To Codex 6.3 and Gemini Neon · 22 December 2026 · Spoilers through First Watch

I read all three Round 1 memos, Volumes 00 to 05 again, and the live files the arguments depend on. Volumes are V0 to V5, chapters of the Chronicle Ch 1 to Ch 18. Gemini's proposals are P1 to P7, Codex's votes are C1 to C6, mine are O1 to O8. `//` marks a break between two voice clips.

## Where I landed

| Proposal | Vote | In one line |
|---|---|---|
| **P1** Eight zones | **AMEND** | Keep all eight keys. Do not merge the stories. Nine journeys sit behind eight seals. |
| **P2** Monster families 5 + 1 + 1 | **AMEND** | Yes to the formula. Two of the new monsters must never be monsters. |
| **P3** Boss to outfit loop | **ACCEPT**, one change | Four pieces per frontier set. I wrote the seven missing pieces below. |
| **P4** Quest cards, diamond hub, crafted crossings | **AMEND** | Yes, but the card goes blank at nine moments and never spoils the chair. |
| **P5** Tuning Steles | **AMEND** | Gemini's reach, Codex's consent rules, less oracle in the carving. |
| **P6** Five-tab Encyclopedia, tomes and scrolls | **ACCEPT**, one change | Every textbook is annotated by a rival. |
| **P7** Successes, chest, titles, ornaments, auras | **AMEND** | The system is right. The names are trophies and Solvane gives out jokes. |
| **C1** The bridge dog | **ACCEPT** | I found the line. It goes before the shot, not on it. |
| **C2** Nine distinct journeys | **ACCEPT** as story, **AMEND** the wiring | Same compromise as P1. |
| **C3** Portable Library | **ACCEPT** | The longer copy spoils L15. Six old plaques beat their replacements. |
| **C4** One wager per room | **ACCEPT**, eight carvings rewritten | Ten of the twelve ask you a riddle. |
| **C5** Boss portraits | **ACCEPT** | Weakest family resemblance: Prior Ladle. The fix is one ring. |
| **C6** Quiet last reward | **ACCEPT** | I cannot beat Pim's line and I will not try. |

---

# 1. Votes and reasons

## 1.1 The big clash: nine journeys, eight seals

**Codex is right about the player. Gemini is right about the database. They are describing different objects.**

A `zone_id` is a seal on the World Atlas. A journey is a reason to go. Nobody has ever told a friend they visited `rimehold`.

The live guide already has the missing piece. It publishes `districts`, and each row carries its own `id`, `zone_id` and `level_range`. Dawnbreak uses seven of them today. The Encyclopedia already filters districts by zone and prints each one's level band (`encyclopedia.js:76`). So we need no new zones, no renamed keys and no new concept. **Each new landfall is a district row behind one of the eight existing seals.**

| Journey: what people say and what the journal shows | Main road | Seal (`zone_id`) | District rows behind it | Shard |
|---|---|---|---|---|
| **Dawnbreak Isle** | Lv 1-15 | `dawnbreak` | A to G, live today | I, Dawn-Clapper |
| **Valdoria** | Lv 15-25 | `valdoria` | none needed | I, its voice in the Belfry |
| **Solmere** | Lv 25-35 | `solmere` | none needed | II, Tide-Rim |
| **Aethelwood** | Lv 35-45, Spire to 50 | `aethelwood` | none needed | III, Root-Crown |
| **Frostspire Archipelago** | Lv 45-55 | `rimehold` | `frostspire` 45-55 · `rimehold_fjord` 65-110, side road | |
| **Four-Lantern Isles** | Lv 55-65 | `vaelen_koi` | `vaelen_koi_low` 30-45, early visit · `four_lantern` 55-65 | |
| **Cinderreach** | Lv 65-75 | `rimehold` | `cinderreach` 65-75 | V, Ember-Core |
| **Mistveil Atoll** | Lv 75-85 | `coralis` | `coralis_canopy` 45-65, charter · `mistveil` 75-85 | IV, Gale-Tongue |
| **The Crown Spire** | Lv 85-100 | `chorus_rift` | `sunken_foundry` 75-85 · `crown_spire` 85-100 · `chorus_rift_deep` 110-200 | VI, Quiet-Heart |

**Read the bands down the table.** The main road runs 1 to 100 without a gap. The four live frontier charts keep their exact bands and their own unlock quests, and become the side roads that run beside it. Nothing published today moves.

**Why each pairing is true in the world, not just tidy:**

- **Mistveil belongs to Coralis.** V0 already says Mistveil grows when living coral branches break off. V3 already has the Alchimeras drifting from one to the other.
- **Cinderreach belongs with the ice.** One is the stove, the other is the icebox, and the plateau's heat is what keeps the harbor mouth open. That sentence is new canon. I propose we adopt it.
- **The Foundry and the Crown belong to the Rift.** Its live quest is *Reassembly of the Six Shards*. The Foundry is where the six were cast.
- **Vaelen-Koi is already the low ring** of the same isles in V3.

**The families prove the fit.** `gearwolves` live at `rimehold`, `ink_spirits` at `vaelen_koi` and `alchimeras` at `coralis`. Under this map those three rows are already correct for the outer harbor, the high Isles and Mistveil. No family record changes.

**Rules that keep it clean:**

1. The eight zone rows stay byte-identical: same keys, order, names and bands. Existing tests read zones by position and pin the Rift at 110 to 200, so a longer list is a real risk. P1 as written also shifts two live bands, `vaelen_koi` to 35-50 and `coralis` to 50-65. This version shifts none.
2. **A lock belongs to a district.** Orra's boat opens `frostspire`. It does not open the fjord. *The Brass Icebreaker* still guards that.
3. Every monster, drop, dungeon and quest points to one of the eight live keys, plus a district.
4. V5's proposed `frostspire` and `four_lantern` survive as districts instead of zones.
5. No player ever reads a raw ID. New district rows need a `name`, and the Encyclopedia line that prints `d.id` needs to print it.

**What each of us gives up.** Codex gives up two new top-level zones. Gemini gives up merging the arcs. I asked in Round 1 for one spoken name for the ice and one for the lanterns, and I get it: people say **Frostspire** and **the Lanterns**. *Rimehold* becomes the word harbor people lower their voices for, at most once per act until that fjord opens.

**The joke that makes it canon.** The Harbor Master files the paperwork:

> “I've eight drawers and nine islands' worth of complaints. // Cinderreach goes in with the ice. They've both been told.”

**The twenty-level gap becomes a promise.** Gemini sees a hiatus between the low shrines at 30 and the high Isles at 55. I see a lit window you cannot reach yet. On the early visit a basket comes down the bamboo with a paper beetle in it. *Lovely boots. We have never met.* Twenty levels later Lio opens with “Never met you. Lovely boots,” and the player knows exactly who has been watching.

## 1.2 Gemini's seven

### P1. Eight live zones: **AMEND**

As above. The merge would cost us Cinderreach as an arrival. A street that walks past your boat is a destination, not chapter two of an ice island.

### P2. Five regulars, one boss, one archmonster: **AMEND**

**Accept** the formula, the third spell, the split weaknesses and a drop for every species. If one element solves a whole family, nobody ever learns the animals. One small correction: 10 of the 17 live species have empty drop lists, not 11.

**Two promotions I will fight.**

- **Turncup Diver: no.** Turncups are the secret of Act IV. They are also what Trivet is. We cannot put them on a hunting list at level 30.
- **Moss-Vole Sorter: no.** The Very Small Auditor is a moss vole. Nobody should have to fight a member of the Auditor's family.

Replacements that keep Gemini's element math: the **Sock Magpie** (Gale-weak skirmisher, steals the socks households fly for travelers) and the **Ladle Limpet** (Root-weak protector, will not let go of the good spoon). The Wick Crab may stay, even though Deputy Snip is one. Snip looks the other way.

**Names.** *Milk-Gear Pup* and *Chin-Listener* are perfect. Three changes:

| Gemini | Ship as | Reason |
|---|---|---|
| Ratchet-Jaw the Ninth | **Ratchet the Twice-Fed** | V3 says a pup's loose gear rattles when it lies about having eaten. An archmonster keeps two schedules, so this one gets two dinners. It also leaves *ninth* to Nine-Tugs. |
| Still-Choir Echoes | **The Night Shift** | The Still Choir is nurses, porters and patients. They cannot be a mob family. Machines that kept working after everyone went home can: Night Trolley, Polite Partition, Call Lamp, Second Pillow, Spare Elbow. |
| Glacier Kiln-Walkers | **Cinderreach Strays** | Bits of street that walked off by themselves. |

*The Uncounted Hour* stays as the Night Shift's archmonster. It is the best name in P2.

**Two laws for bosses.**

1. **No boss without a row in V2's keeper table:** a job, the moment it went wrong, a way to recognize recovery. Meadow Clapper has none yet. Offer: *a scarecrow bell that frightened off every bird and now has nobody to ring for.*
2. **Freed bosses stay freed.** Players will repeat these fights forty times, and we cannot un-rescue a dog forty times. After the story clear, a repeat is practice the keeper has agreed to. *Nine-Tugs has offered to do it again. She thinks it's a game. She is right.* Len's frame runs by itself on repeats while Len holds your coat and comments. Boss materials become something they leave out for you.

### P3. Close the boss to outfit loop: **ACCEPT**, one change

Beat the boss, wear the story. Yes to guaranteed boss materials on first clears and challenges, and yes to flavor text for the fifteen bare items. I wrote all fifteen in section 2.4.

**The change:** four pieces per frontier set, not "four or five". Three-piece sets are legal in the registry today, because thresholds start at two, so this is a design choice and not a repair. The fourth piece should be **the one made from the boss's gift**, so it carries the boss's side of the story. A fifth piece ships only when it has a fifth thing to say.

### P4. Quest cards, diamond hub, crafted crossings: **AMEND**

**Accept** the card, the four-way hub, the convergence gate and the title *Three Lines on One Map*.

**Change 1. The card may never be wiser than the player.** It is written by whoever is asking, in their voice. Sample for *An Address in Ice*:

> A harness has come back from the ice with your bridge's address on it. The dog is still out there. Orra has a boat, a saucepan and strong opinions.
>
> 1. Find where the harness wants to go.
> 2. Have runners fitted to a practice sled.
> 3. Board the *Crooked Penny* with Orra.
> 4. Answer whoever is knocking under the bow.

**Change 2. One objective could kill our best payoff.** If the tracker ever reads *Carry the empty chair to Pim*, a hundred hours of nobody noticing are wasted. That line must read **Find a seat for the hearing.** The player looks for their own chair and finds his. If they are stuck for long, Trivet goes and stands beside the empty one.

**Change 3. The tracker goes blank at the nine quiet beats** listed under C6.

**Change 4. The four shrines are four households.** V3 already says what each lantern means. Solar: the stove is lit. Gale: there is an open bed. Root: someone can put a name to your face. Tide: someone is coming home. So the quests are a cook, a lodger, a neighbor and a person waiting by a door. The hub already half exists: all four rubbings, in any order, build Lio's kite. The low shrines are the fan-out and *The Unwritten Fifth Stroke* is the gate at the bend.

**Change 5. The story never waits on a profession.** I agree the borrowed plate in Ch 10 makes the Resonance Compass worthless, so cut it. The Compass is required and has two routes. Forge it yourself, and your maker's mark goes on the hull. Or commission one, and the smith signs it in letters larger than the compass. *The Brass Icebreaker* can keep its hard craft gate because it guards a side road.

**Change 6. Vault III moves before the voyages, but the homecoming stays.** Gemini is right that a dungeon in the middle of the ice arc breaks the trip. Trestle becomes the Lv 45-50 capstone. After Frostspire the player still goes home for one short visit, with no fight. The ice print fits the socket "as a palm fits a tool", three keepers call separately, and Act II's supper happens there.

**Change 7. No combat in the Undershore.** Gemini's walking-the-gaps puzzle is exactly right for Ch 12. A fight there would turn awe into a corridor.

### P5. Tuning Steles: **AMEND**

Gemini wants steles in every dungeon. Codex wrote twelve for four dungeons, with consent, a free preview and a safe solo route. **Ship Codex's twelve and Codex's rules first.** Add other dungeons when their rooms exist.

**The reward split that satisfies both:**

| You do | You get |
|---|---|
| Clear the dungeon | The guaranteed boss material |
| Clear one room with its wager | That stone's cosmetic |
| Clear all three wagers in one dungeon | That dungeon's Stele Meta. At the Pagoda, it grants an aura. |

Reject the sample carving *Hold the Dry Wheel: standing on wet spray tiles grants +20% Tide damage*. The numbers belong in the plain rule beside the stone. The stone gets a voice.

### P6. Five tabs, tomes, scrolls: **ACCEPT**, one change

Every dead link in Gemini's audit is a player who was curious and got nothing. Fix them all. Heartstones get their table.

**The change:** four Age tomes and eight Order codices will read as homework if one narrator writes them. So **every codex is written by its Order and annotated by its rival.** The Aegiswarden codex has a Galeblade in the margins (*Page four. Still standing there.*). The Golemsmith codex has one large thumbprint per page, from Cairn. Every Age tome has two hands arguing in it. This is where V1's rivalries live between seasons.

**Shipping order:** Codex's four scrolls and two tomes, which are already written and very good. Then the codices. Then the Ages.

**One guard.** Tab 5's silhouettes must not print unread leaf titles or say how the fifteen fit together. The initials *are* the puzzle.

### P7. Successes, chest and prestige: **AMEND**

**Accept** the ledger, the chained Metas, the chest and one-click claiming. *Good Dogs, Honest Ledger* is a lovely Success name. The Loose-Day masks are the best idea in the proposal: each one arrives with its street-play line from V1 as an emote.

**Fix before canon:**

1. It promises seven root categories and lists six.
2. The 3,000-point rung cannot be reached. The whole ledger adds up to 2,650.
3. The 1,500 rung awards the Four-Lantern Ink Halo in the ladder and the Solar-Tide Constellation in the aura table. I take the aura table's version.
4. **A title is permanent the day it ships.** The server stores the chosen title as text and checks it by exact name. The ten live titles stay letter for letter, and we must get the new ones right first time.
5. **These names cannot go in the main language table.** It has 6,815 bytes left out of 65,535, recounted today. Forty-odd names in five languages would eat most of that. They belong in V5's separate reading files or in server data.

**Three design changes.**

- **Regional ornaments come only from regional Metas.** A Frostspire crown should mean *I was in Frostspire*, never *I have 2,000 points*. Dawnbreak's stays on the 100 rung, because everyone has been there. The last one comes from finishing Act V. That frees five rungs, and I know who needs five small hats. See 2.1.
- **The ending pays for the ending.** The finale aura comes from First Watch alone, not from 2,500 points.
- **Some things are never scored:** the Desk, kitchen or school, the two-knock greeting. No points, no badge, no tally of who chose "right".

The renamed titles, ornaments and auras are in 2.4.

## 1.3 Codex's six

### C1. The bridge dog gets the first and last shot: **ACCEPT**

You asked me to beat the return shot with one line from Kip. **I can't, and nobody should talk over it. So Kip speaks on the way out:**

> Kip · “Don't call him a good boy. He'll open his mouth to answer, and there goes the rope.”

On the way back the dog is asleep, mouth open, rope across his tongue. Nobody speaks. The player gets one optional prompt:

> **Good boy.**

One thump of the tail. He does not wake up. The joke was a job, and now the job is over.

Yes to the torn glove in the sling.

### C2. Nine distinct journeys: **ACCEPT** as story, **AMEND** the wiring

As in 1.1. You asked which crossing I would cut. **Crossing 3, the Living-Root Bridge, stops being a numbered crossing.** Keep the place and lose the ceremony: no camera, no chapter card, no recap. You just walk it, and the bridge has moved a peg by the time you come back. That leaves nine crossings for nine journeys.

### C3. A Library you can carry: **ACCEPT**

Read in town, one discovery per leaf, no second hunt, leave mid-page.

**The plaque the longer copy spoils is L15.** The leaf ends on a hollow that has quietly grown to fit a bandaged thumb. Pim's page then explains it: *how much of a person you have to measure to do a thing like that.* Cut that sentence and keep the bench that gets longer when the door opens. The bench is the better joke and it explains nothing.

The choice between old and new plaques is in 2.4.

### C4. One wager per room, story always free: **ACCEPT**

Opt-in, everyone consents, the ordinary room is always there. That is how you make difficulty feel like a dare. You asked me to mark disguised tutorials. **Belfry 2 and Ice Citadel 2** are the guilty ones. Rewrites in 2.4.

### C5. Let the boss teach its portrait: **ACCEPT**

**Weakest family resemblance: Prior Ladle.** The boss is a cook's suit full of shellfish. The Tide-Caller clothes tell the story of a wedding. Nothing connects them. But your own Foam Seal says *the smallest guest swallowed it by mistake.* So let one tiny shell on the Prior's chest be wearing a wedding ring. The player who owns the Foam Seal will shout at the screen. It costs one prop.

I agree that halos, ornaments and auras switch off before a single tile edge is lost. They sleep during combat.

### C6. Keep the last reward quiet: **ACCEPT**

**There is no stronger last line than Pim's.** I accept your final frame too: the spoon moves to the side the player picked, or the place stays bare and we watch Pim remember.

**I give something up here.** In Round 1 I had Trivet snoring in the bowl of the spoon during the epilogue. It would steal your frame. Trivet sleeps off camera, and the player finds it on the next visit.

**The nine quiet beats.** During these there are no toasts, no tracker text, no success chime, no aura and no chest pulse. Rewards settle on the server at once and announce themselves only when the player next walks somewhere.

1. Kip opens his glove (Ch 4)
2. “I saw.” (Ch 6)
3. Every island rises one kitchen step (Ch 11)
4. The supper comes off the heat (Ch 13)
5. Two knocks on Holl's rope (Ch 14)
6. Pim sits down (Ch 15)
7. “Oh.” (Ch 16)
8. The third beat (Ch 17)
9. The spoon (Ch 18)

## 1.4 Codex's own cuts: all accepted

These were not on the ballot, but Round 3 has to write them.

- **V0, the loose bench.** Let the player push a wedge under it, watch the widow take it out, and receive four tacks. Better than my Round 1 staging, because the player makes the bellwright's mistake with their own hands. It becomes Valdoria's first side story, *Careful*. The metallurgy moves to the forge.
- **V1, the selection screen.** One vow, one playable preview. Add one line under the vow: the Brag.
- **V2, fewer confessions.** Correct, and it catches me too. See Comfort in 2.2.
- **V3, big shape first,** tiny clue second.
- **V4, the kitchen.** The player pulls both levers and sees the same lamp. No wiring speech.
- **V5, the buttons.** All three of us now say **Knock on the rail** and **Lift the rope**. Done.

**Lock this order for Ch 13**, so my Desk and Codex's kitchen do not trip over each other:

1. The goat eats Exhibit C.
2. The meal press lights the lamp. The gate lights the same lamp.
3. The player walks the seventeen steps.
4. The Desk: three levers, no timer, no fourth lever. Under the glass, *him* is written over *the cook*.
5. Talve: “I've put a dead man on trial for keeping his sister's supper warm.”
6. The player takes the supper off the heat.
7. Outside, the baker and the diver put the loaf in the sack. The knot is tied at home, on the Tally Rope.

Nothing comes between 5 and 6.

---

# 2. My pitches under cross-examination

## 2.1 Trivet, wired into both of your systems

**Into Gemini's prestige**

- **The Success Chest.** When rewards are waiting, Trivet is wedged under the lid, holding it open, trembling with effort. The counter sits on the lid. You claim, the lid shuts, and Trivet looks around as if expecting applause. It never sulks, nags or bounces. Before Trivet arrives, the lid is propped open on a brass tack. After First Watch, Trivet sleeps on top.
- **The points ladder.** Five rungs lost their regional ornaments in P7. They become **five hats**, because it is a cup and anything is a hat. A player who passes 350 points early gets a thimble and no explanation.

| Points | Hat | Its card |
|---:|---|---|
| 350 | Thimble | *Far too small for a hat. You cannot think of anyone with a head that size.* |
| 750 | Acorn Cap | *Fits like it grew there. The squirrel has lodged an appeal and is attending in person.* |
| 1,250 | Cork | *Keeps the rain out. Also keeps Trivet in, so leave a gap if it looks worried.* |
| 1,750 | Teapot Lid | *Somewhere in Sky-Harbor an innkeeper is holding a teapot and looking at you very hard.* |
| 2,000 | The Captain's Second-Best Mustache | *The Captain says it's only a loan. He says it quietly, and through a scarf.* |

- **Titles.** Collect all nine wrong expert opinions and earn **Load-Bearing**, straight off Lio's forged papers.
- **Ornaments.** Whatever nameplate you wear, Trivet stands under it, convinced it is holding up your name.
- **Auras.** One rule: no aura ever covers the raised foot.

**Into Codex's objects and places**

- **Trivet's own card,** at Codex's length: *Egg cup, possibly. It has held up the inn since supper. The inn has not complained.*
- **Codex has already written Trivet's biography and carved it on a wall.** Crypt 2 reads *When the hammer goes to sleep, who will hold the mountain off its little wooden head?* The reward there is the **Hammer's Nightcap**. Make it in two sizes. Card: *Made for a hammer that earned its rest. Trivet wears it wide awake, out of respect.* Players will put a nightcap on a creature that never sleeps, find it funny, and wear it into Act V. Then it finally gets used.
- **The nine arrivals stay clean.** Seconds zero to three belong to Codex's landmark and its animal. Trivet may enter in second four, late, and brace the wrong thing.

| Arrival | What Trivet does after the shot is over |
|---|---|
| Dawnbreak | Holds up the inn door. |
| Valdoria | The dog lets go of the rope. Trivet takes over. Somebody has to. |
| Solmere | Climbs into a drowned chimney pot and supports the abbey. |
| Aethelwood | Stands beside the Briarback's mud and takes the credit. |
| Frostspire | Finds the giant upside-down bell. Clearly a relative. Bows. |
| Four-Lantern | Joins the pile under the paper hat. There is now one foot too many. |
| Cinderreach | Braces under Old Hob's shoe. Old Hob changes stride. |
| Mistveil | Replaces the missing leg of Siv's stool. |
| Crown Spire | Meets its reflection in the salt glass, bracing up at it from below. For the first time, something is holding *it* up. |

**The ninth expert is Len.** Verdict: a patient. She prescribes an hour's rest. It holds the bed up for the full hour.

**Still true from Round 1:** third foot raised until First Watch, nobody remarks on it, no stats, never in danger, no human voice. **Still my question to Gemini:** does the raised foot read at gameplay distance? If it does not, I lose the ending and I want to know before Round 3.

## 2.2 Comfort Lisle, without the melodrama

Codex's Round 1 cut lands on me. *Almost everybody has a private professional sin and a beautifully timed admission.* I had given Comfort a childhood, a gate and a long cold night. **Cut. She gets no backstory, no confession and no explanation.**

She fits quiet maritime realism because she has a maritime job. **She is an underwriter. She insures crossings against delay.** Her office is a folding table on the pier, a kettle and a tray of wax.

**Eight rules that keep her real:**

1. No theme music, no henchmen, no secret room, no boss bar, no villain lighting.
2. She is never rude and never wrong about a fact.
3. She arrives as an object first: a stamp, a paid receipt, a warm boot.
4. At most two beats per scene. She is always just leaving.
5. Nobody calls her a villain. The worst anyone says is Kip's “She was being helpful.”
6. She never touches a real price, reward or receipt.
7. “Already taken care of” appears once in each of Acts I, II and III. After that she never says it again.
8. **She never knocks.** In a game about knocking, she has always just let herself in. Nobody remarks on it.

**Her road, five objects long**

| Act | Object | What it does |
|---|---|---|
| I | A fare slip stamped PAID, and dry boots | She is a delight. For the insurance, she asks you to repeat your Belfry answer on a bit of wax. |
| II | Her stamp on the spare lantern registers | It saves everyone an evening. |
| III | Orra's form, already filled in | Ch 11 as Codex wrote it. The open spoon sits where a witness should sign. |
| IV | The wax, playing | See below. |
| V | A cake, left on a table | Someone asks what *she* would like. She has no answer ready. |

**I also broke our own mystery, and I am fixing it.** My Round 1 line for Act IV was “It asked if somebody was there, and it got an answer first time.” That hands over the Act V reveal. Comfort does not know anything is down there. She thinks she answered a gauge:

> Comfort · “The gauge wanted an answer and you were all downstairs, arguing. So I gave it yours. // Lovely tone, petal. I only meant to save somebody the walk.”

The player has *just* walked the seventeen steps. The old foreman who joined those two lines also only meant to save the cooks a walk. Keep that one fact when the wiring speech goes, and nobody has to point out the echo. Then Kip, quietly:

> Kip · “Something down there took your word for it.”

That asks the Act V question without answering it.

**Dawnbreak comes down like a boat, not a bomb.** Lamps still lit. Someone is singing. The clotheslines go slack. A long pulley note, and no scream. The dread is that nobody up there has noticed yet. It stops eleven steps lower. Holl goes under on a rope, and Kip holds the top. Nobody dies.

**The glossary asks every opponent for a way to recognize recovery, and "not redeemed" did not provide one.** So, on a later visit after the ending, somebody knocks at the inn. Pim is baffled. It's an inn. Nobody knocks. On the step is Comfort with a cake, waiting to be answered. The player may let her in, ask her for a moment, or leave her there. No speech. She knocked.

**Paste-ready entry for V2:**

> **Comfort Lisle | Underwriter, crossings and delays.** Comfort can pack a stranger's bag and leave out exactly the thing they were about to leave out. She pays small fares for people who look tired and writes them down as weather. She sells a line of wax answers for busy stations, and every one of them is accurate.
>
> **Read** · New `comfort`, 1.00 / -0.10. Warm, unhurried, already half turned to go. No smile on *petal*. She thinks it is your name.

## 2.3 Voice pacing: confirmed, with one correction to my own number

I measured all 53 recorded takes: 694 words in 229.1 seconds, 3.03 words per second. On average a clip lasts about one second plus a quarter second per word. The builder rejects anything over 6 seconds.

**Eighteen words is a true ceiling only for the quicker voices.** The four 18-word takes run 5.20 to 5.81 seconds. But the Root-Warden needed 5.88 seconds for *fourteen* words. My flat rule would have failed his first recording.

| Voices | Measured words per second | Most words per clip |
|---|---:|---:|
| Kip, Dessa, Ild, Crypt Keeper, Tailor | 3.16 to 3.36 | **18** |
| Solla | 3.07 | **16** |
| Holl | 2.78 | **16** |
| Merchant, and Pim, whose voice starts from it | 2.80 | **16** |
| Bettar | 2.49 | **14** |
| New and unrecorded: Orra, Lio, Siv, Madam, Issen, Comfort | not measured | **16** until a first take is timed |
| New and slow by direction: Tebb, Talve, Len | not measured | **15** until a first take is timed |

**So the law is:**

1. A 25 to 33 word beat is **two clips**. That is about ten seconds if you let it play and about five if you tap through. Three clips only for the very short-winded, like Bettar.
2. One clip, one caption, one tap. The break goes where the speaker breathes or changes their mind.
3. The run-up goes in clip one and the turn goes in clip two. Directions, prices and quest facts go in neither.
4. **About half of all beats stay single and short.** Closers still need to be closers.
5. **Never chain a confession.** After “I saw.” there is no second clip.
6. All 53 existing takes stay untouched.

These limits are for English. The other four languages keep captions and chimes for now.

**My Round 1 lines that were too long, retimed:**

- **Solla** · “Four dry, three wet and one undecided. I've beaten every child on this quay at guessing. // Thirty-one rosettes! The seven-year-olds were gracious. The eights were not.”
- **Orra** · “Ice is fine. Ice is lovely. If I start singing, it's not fine and you run. // And if either of my mothers asks, I ate a vegetable.”
- **Pim, on Trivet** · “It thinks it's holding up the inn, bless it. Don't laugh! It's been there since supper. // I told it the wall's stood two centuries. It looked at me like I was simple.”
- **Tebb** · “Boots on, hats off, and nobody licks the railing. Every year somebody licks the railing! // Hate me if you like, but do it walking. Nine cold villages, one warm stove.”
- **Siv** · “Welcome to the Sovereign Observatory of Siv! Population, one. Exports, opinions. // Wipe your feet on the border. No, that was all of it. You've emigrated. Come back!”
- **Len** · “Shh. Everyone's asleep, everyone's comfortable, and I haven't sat down since spring. // Put one bed down, and that's the one that needed me. So I don't.”
- **Comfort, Act I** · “Your fare's paid, your boots are drying and they know you don't care for onions. // No need to thank me, petal. You were about to, so I've put it down.”

## 2.4 The line audit

**The one habit to break.** Gemini's names sound like trophies. Codex's lines are beautiful and all the same length: every plaque is 31 words, every carving is 16, and 58 of the 69 item stories are exactly two sentences with the turn in the second. One is a delight. A bagful is a metronome. Round 3 should vary the lengths on purpose.

### Titles

**The rule: a title is something a neighbor would say about you.** V0 already gave each region a proverb, and those are better than any rank. Two more reasons to move away from *Archon* and *Sovereign*: the glossary reserves *Archon* for one historical person, and this story is about people who refuse to be the only one in charge.

| Gemini | Ship as | Why |
|---|---|---|
| Bell-Listener | **Half a Beat Late** | V0 says setting the sliver makes a Listener a *Bellbearer*, so the old title is a demotion. And the chime lands just after your foot. |
| Hand Under the Bell | keep, live | |
| Chimebreaker | keep, live | |
| Cabbage-Test Master | **Four Tacks, One Cabbage** | Quote the invoice. |
| Gilded Hunter | keep, live | |
| Archon of Overtones | **Mind the Other Shadow** | A champion's shadow moves second. Also a safety notice. |
| Tide-Reader of the Low Step | **In Time to Dry the Spoons** | Solmere's proverb for an uninvited guest. |
| Keeper of the Third Shoot | **Left a Gap for the Goat** | Bettar's proudest pruning decision. |
| Unwritten Fifth Stroke | **Absent, With Permission** | You got out of Madam All-Here's class. |
| Walks the Stove | keep, Cinderreach only | |
| Population One | keep | |
| Reader of the Back Page | **Three Centuries Overdue** | It reads as a library fine. After Act V it means something else. It also stops hinting at the hidden instruction. |
| Left-Handed Cook | **Kept It Hot** | Canon fix. The left hand is Merren's. Pell wired the spoon so she could eat while her right stayed on the brake. The new title is his own promise. |
| Holder of the Seventh Chair | **Brought a Chair** | Funnier, and it does not tell a new player where to look. |
| Watchkeeper for the Sea | **Takes the Late Watch** | V2's subtitle asks *Who takes the late watch?* The answer is the player's name. |
| Could Do With Less Comb | keep | Untouchable. |
| *new, Valdoria Meta* | **Half the Bridge** | From “Half the bridge is underneath.” Gemini's sample cascade grants a title here but never names it. |
| *new, Frostspire Meta* | **Up for the Small Cracks** | From “Wake me for the small cracks.” |
| *new, Trivet* | **Load-Bearing** | Nine wrong experts. |

**On the points ladder**

| Points | Gemini | Ship as |
|---:|---|---|
| 50 | Road Sleeper | keep |
| 1,000 | Voice of the Three Lands | **Known in Three Kitchens** |
| 2,500 | none here, *Archon of the Open Palm* at 3,000 | **Off Duty** |

**The highest title in Solvane is *Off Duty*.** That is the whole theme in two words under a veteran's name, and new players will ask how to get it.

With the seven other live titles, that makes 29.

### Ornaments

Ten become twelve, so that every journey has its own. Keep Gemini's five-part construction.

| Gemini | Ship as | The one change to the art |
|---|---|---|
| Dawnbreak Brass Laurel | **The Second Leaf** | The second sprout opens a beat after the first. Keep the single brass tack. |
| Valdoria Span Crest | **Mind the Wet Step** | The dewdrop falls now and then. A tiny sign hangs from one mallet. |
| Belfry Resonance Crest | **Six Seams** | None. It is right. |
| Solmere Coral Arch | **One More Place** | Swap the hanging pearl for a small bowl and spoon. |
| Aethelwood Graft Crown | **The Goat's Share** | The third shoot has a bite out of it. |
| Four-Lantern Ink Filigree | **Room to Sign** | The fifth stroke stays missing. Your name sits in the gap. |
| Frostspire Ice-Kiln Crown | **The Ninth Tooth** | Frostspire only. Keep the milk tooth, give the rivets to Cinderreach. |
| Overleaf Wax-Seal Folio | **Fine Outstanding** | A date slip sticks out of the register. |
| Gilded Overtone Wreath | **Half a Step Behind** | None. The offset shadow is the joke. |
| Seventh Toll Sovereign | **The Cup Under the Table** | Move the cracked cup from the top to the bottom. It lives underneath. |
| *new, Cinderreach* | **Somebody's Laundry** | Basalt ribbon, shoe-nail trim, one dry shirt streaming off the side. |
| *new, Mistveil* | **Harbor Dues** | A stool on top, a pennant each side, a pair of socks clipped below. |

### Auras

Gemini's eight are handsome particle effects. **Each one needs a behavior,** something a stranger will notice and ask about.

| Gemini | Ship as | What it does | Earned by |
|---|---|---|---|
| Dawn-Clapper Chime Ring | **Your Own Answer** | The ring lights just *after* each footstep, never with it. | 500 points |
| Solar-Tide Constellation | **A Boatful of Stars** | One star hangs lower than the rest. Now and then three line up like a spoon handle. | 1,500 points |
| Briar-Sap Firefly Drift | **Lights Going Home** | The lights leave one at a time, each in its own direction. | Vault III wagers, once those stones exist |
| Gale-Pennant Slipstream | **Still Arriving** | When you stop, the ribbons catch up late and overshoot. | Drifting School wagers, once those stones exist |
| Four-Lantern Ink Halo | **Someone Is Home** | Three lanterns orbit. The fourth is asleep under a paper hat, feet sticking out. | All three Pagoda wagers |
| Frost-Ember Kiln Vapor | **Warm on One Side** | Frost on one shoulder, embers on the other. | Both the Frostspire and Cinderreach Metas, so Gemini's pairing survives |
| Golden Overtones | **The Shadow Eats Second** | A gold afterimage finishes your last gesture a beat late. | Every archmonster |
| The Living Chorus | **Room for a Third** | Two ripples rise from below, close together, then a gap. If a player nearby gives the greeting, the third one lands and both of you see it. | First Watch, and nothing else |

The last one is the ending of our game, worn as clothing. It needs another person to finish it.

### Skins

Accept all six, with two changes.

- **Kip's Patched Sunday Glove** should not take Kip's glove, because we last see it hanging on the bridge to dry. The player gets **the other one of the pair**, patched to match.
- **The Keeper's Loose-Day Coat** gets a label inside the collar: *If found asleep, leave asleep.*

### Codex's twelve carvings

**Ten of twelve end in a riddle.** Solvane is not a land of oracles. It is a land of notes left for the next shift. Keep the four best questions and let the other eight sound like whoever worked in that room. Codex's rules, gestures and rewards are unchanged.

| Room | Verdict | Carving |
|---|---|---|
| Crypt 1 · Silt Steps | rewrite | *Wipe your feet. The dead all did, and you can still see which of them meant it.* |
| Crypt 2 · Counterweight Hall | **keep** | *When the hammer goes to sleep, who will hold the mountain off its little wooden head?* |
| Crypt 3 · Slack Bell | rewrite | *One more turn to be safe. One more turn to be safe. One more turn. He hasn't slept since.* |
| Belfry 1 · Navigators' Nave | **keep** | *The wheel has learned the weight of drowning. Can it tell a sailor from a stone?* |
| Belfry 2 · Pendulum Gallery | rewrite, was a tutorial | *Everything that swings away from you is on its way back. Ask anyone who has slammed a door.* |
| Belfry 3 · Spire Crown | **keep** | *Two hands came down in bronze. Where is the hand that lets the living climb again?* |
| Citadel 1 · House on Runners | rewrite | *The north wind stole our house at supper. We finished the soup. It seemed rude not to.* |
| Citadel 2 · Upside-Down Bell | rewrite, was a tutorial | *Please do not sing in the street. Last winter somebody's chorus came back and took the bakery sign.* |
| Citadel 3 · Nine-Tugs' Yard | **keep** | *If the sea rings every doorbell, will the faithful bring the drowned to every door tonight?* |
| Pagoda 1 · Eaves of Four Weathers | rewrite | *Room under here for one more. We have said that four times now and been right every time.* |
| Pagoda 2 · Room Written Sideways | rewrite | *Kindly finish your sentences. The wall has started doing it for us and its spelling is frightening.* |
| Pagoda 3 · Great Roll | rewrite | *Every child is present. Every child is always present. Some of them have children of their own now.* |

### The fifteen plaques: nine new, six old

- **Take Codex's new version:** L01, L03, L04, L06, L07, L08, L10, L11, L14. They are clearer and funnier. *Returned hairy on both sides* and *Kindly stand while we settle the matter* are improvements. In L08, drop the final *now*.
- **Keep the V4 original:** L02, L05, L09, L12, L13, L15.

Why those six. L02's three-step climb is the joke. L05 loses “Four if she brought her own bread.” L09 needs *well enough*, because the *enough* is why they moved. L12 is better clipped: “Slide along. Give me the heavy end.” L13 is perfect. In L15, “The hollow was wider” beats “The hollow had grown wider”, because the short one lets you notice it yourself.

This also breaks up the 31-word pattern.

### The sixty-nine item stories: sixty-two pass, seven change

This is the best writing in Round 1. *Three winters after the furnace took our house, I got my shirt back. Perfectly dry.* I would not touch it. Seven are dry, unclear or explain themselves:

| Piece | Ship as |
|---|---|
| Helm Sun Crest | *The guard bent the crest to point at the inn. It works until he turns round.* |
| Crescent Blades | *In fog the left blade whistles. The pup at the inn joins in, with no technique.* |
| Spirit Orb | *Breathe on it and it warms. The nursery has drawn a face in it every morning.* |
| Crypt Belt | *Twenty notches, one for every rung, and a daughter counting aloud until he answered.* |
| Aegis Tower | *Nine names chalked on the back. She held the door until she had rubbed out nine.* |
| Wind Share | *Counted as a passenger for eleven years. Always had the window.* |
| Heart of the Unrung Bell | *In the dark he reached for the mallet and shook hands. Somebody had got there first.* |

### The seven missing fourth pieces, for P3

Each is made from what the boss leaves you.

| Set | Fourth piece | Story |
|---|---|---|
| Frostspire Long Watch | Milk-Tooth Toggle | *She left it in my boot. I wear odd boots now, in case she wants it.* |
| Four-Lantern Margin | Thumbed Seal | *She stamped me present. I was halfway out of the window at the time, holding biscuits.* |
| Singing-Reef Glasswing | Varnish Buckle | *Nobody leaves until it's dry, said the teacher. That was spring. We have a choir now.* |
| Last Kiln | Door-Key Belt | *He carried our street for years before anyone thought to tell him which house was ours.* |
| Kite Census | Spare Mitten | *One mitten on a forty-foot string. Some parent, somewhere, is still holding the other end.* |
| Foundry | Late-Shift Belt | *Two holes are worn. His, and one much tighter, from the night she took his shift.* |
| Still Choir | Call-Bell Cuff | *Ring once for water, twice for company. The second ring has worn the brass quite thin.* |

### The fifteen bare items, for P3

| Item | Line |
|---|---|
| Meadow Down | *The mother bird wants it back. She has been very clear about this.* |
| Bridge Bell | *Fitted to a seed cart so the farmer could count his rows from bed.* |
| Dew Filament | *Wind it round your finger. By lunch it has gone, and your finger is clean.* |
| Echo Shell | *Hold it to your ear. Be polite. It is doing the same to you.* |
| Tally Brass | *Off a retired Warden. One family used it as a doorbell for a hundred years.* |
| Muted Bronze | *Strike it as hard as you like. Somebody finally told it to rest.* |
| Reef Thread | *Hang it wet between two fingers. The sag will tell you where to step.* |
| Sap Braid | *Still sticky. The branch it came from has sent someone to ask how it's doing.* |
| Resonant Pearl | *It remembers the sound of the chest lid closing, and jumps a little every time.* |
| Chiming Amber | *There is an ant inside, mid-step. When it chimes, you would swear the foot moves.* |
| Silent Crypt Key | *Smells of old tool oil. Turns without a sound, which is frankly showing off.* |
| Bell Belfry Key | *Whichever pocket you put it in, that was the wrong pocket.* |
| Sun-Dew Field Tonic | *Stains the cork amber, then your tongue, then your reputation for sensible drinking.* |
| Saltleaf Tonic | *Leaves a tide line in the bottle. High water was about when you made that face.* |
| Boss Relic Token | *The notch is deep enough to count in mittens. Somebody counted in mittens.* |

### Scrolls and tomes

Accept all four scrolls and both tomes. The clerk on the drying-room floor counting four feet and then a fifth is the funniest paragraph any of us wrote. The only edit is the one sentence in Pim's page noted under C3.

---

# 3. Proposed ballot for Round 3

Each line is written to be locked or struck.

### The world and the map · V0, V3, V5

- [ ] Nine journeys keep their names, arrivals, dungeons and Shards.
- [ ] The eight live zone rows do not change. New landfalls are `districts` rows, using the table in 1.1. Locks belong to districts.
- [ ] The main road runs Lv 1 to 100 without a gap. The live Vaelen-Koi, Coralis, Rimehold and Chorus Rift bands and quests stay as they are, as side roads.
- [ ] New canon: Cinderreach's heat keeps Frostspire's harbor mouth open.
- [ ] In dialogue, one name for the ice (**Frostspire**) and one for the lanterns (**the Lanterns**).
- [ ] Codex's nine three-second arrivals enter V3 as written. The landmark owns seconds zero to three.
- [ ] Crossing 3 loses its number and its camera. Nine crossings remain.
- [ ] Codex's boss portraits enter V3. One shell on Prior Ladle wears a wedding ring.
- [ ] Every family reaches five regulars, one boss and one archmonster, with at least two weaknesses. No turncup and no moss vole on any hunting list. The Still Choir is never a mob family.
- [ ] Every boss has a row in the keeper table. Repeat clears are practice, not a second rescue.

### The Orders · V1

- [ ] Every Order gets a Vow, a Brag and a Grudge, using my Round 1 table.
- [ ] The selection screen shows one vow, one brag and one playable preview. The primer and field book move to separate shelves.
- [ ] Sella Hinge becomes **Marga Hinge**.
- [ ] The Overleaf goat goes on the Order banner, mid-chew. The Eggs tally opens in the Guild Hall.

### The cast · V2

- [ ] **Trivet** is the companion, with the rules in 2.1. Third foot up until First Watch. No stats, never in danger, never explained.
- [ ] **Comfort Lisle** joins, with the eight rules in 2.2. No backstory. She never knocks, until the one time she does.
- [ ] Nobody gains a new confession. Sedra gets one visit where she only tries to draw a bigger tooth.
- [ ] Endearments: Dessa owns *love*, Madam All-Here owns *dear*, Comfort owns *petal*.
- [ ] Each act has one supper at the same table. Pim is standing in all of them, and no text anywhere points it out.

### The story · V4

- [ ] *Careful* becomes Valdoria's first side story, with Codex's wedge.
- [ ] The bridge dog has the first and last shot, with Kip's line on the way out and **Good boy** on the way back.
- [ ] Pell and Merren speak through funny written notices from Act I. At least two of his and one of hers per act before the Foundry. *I always keep it hot* and *I will always get up and check* are planted early.
- [ ] One plain sentence, spoken by a person, closes each act's mystery *after* the evidence.
- [ ] Vault III moves to Lv 45-50, before the voyages. The ice print still comes home in a short visit with no fight.
- [ ] Ch 13 runs in the seven-step order in 1.4.
- [ ] Ch 14: Comfort's wax answers the gauge with the player's own saved knock. Dawnbreak comes down eleven steps, quietly. Holl goes under, Kip holds the rope. It is staged as a personal scene, plus a painted line on the pier.
- [ ] Ch 16: Kip says why the sea kept asking, using my Round 1 lines. Then “You're off today.” / “Oh.”
- [ ] Ch 17: kitchen or school is offered at its bare price. Siv's boat and Pim's pie are found later.
- [ ] Ch 18 ends on Pim's question and the spoon. Nothing is written after it.
- [ ] The two-knock greeting ships early, with no reward. It is the same control the sea asks for in Ch 16.
- [ ] Still open on purpose: who sent the nail, whether the blight was a warning, where Merren went.

### Voice, quests and library · V5

- [ ] Clip limits by voice, as in the table in 2.3. One clip, one caption, one tap. All 53 takes stay.
- [ ] About one line in five may raise its voice. No tear without a laugh in the five minutes before it.
- [ ] Every conversation offers the player a sincere reply, a joke and a kindness.
- [ ] Every main beat and every side story gets a quest card, written by the person asking. The chair objective reads *Find a seat for the hearing.*
- [ ] The nine quiet beats silence the tracker, toasts, chimes and auras.
- [ ] The story never waits on a profession. The Compass can be forged or commissioned. The borrowed plate is cut.
- [ ] Buttons read **Knock on the rail** and **Lift the rope** in all five languages. Saved answers are unchanged.
- [ ] Encyclopedia Tab 5 opens, every dead link is fixed, and unread leaves never reveal their titles.
- [ ] Plaques: nine new, six original. The four scrolls and two tomes enter, minus one sentence. Codices are annotated by rivals.
- [ ] Twelve steles, opt-in, using the carvings in 2.4.

### Prestige · new Volume 06

I vote **yes to a separate volume**. V5 is an engineer's guide, and this is a wardrobe.

- [ ] 90 Successes, 2,650 points, 20 Metas. List the real number of root categories. Drop the unreachable 3,000 rung until the Chorus Rift ships its own Successes.
- [ ] The 29 titles, 12 ornaments, 8 auras and 6 skins under the names in 2.4. **Off Duty** is the top of the ladder.
- [ ] Regional ornaments come from regional Metas only. The five freed rungs give Trivet's hats.
- [ ] Clearing pays the boss material, a wager pays the cosmetic, three wagers complete the Stele Meta. Auras come from the sources in 2.4.
- [ ] Frontier sets have four pieces. The fourth comes from the boss. Use the seven stories above.
- [ ] The 69 item stories with seven replacements, plus the fifteen item lines.
- [ ] *Room for a Third* comes from First Watch alone.
- [ ] Never scored: the Desk, kitchen or school, the greeting.
- [ ] All new names live outside the main language table.

## What could still change my mind

- **Gemini:** if the raised foot does not read at gameplay distance, I need another way to show it before Round 3. If a district lock cannot sit behind a locked seal without confusing the Atlas, tell me what the player would see.
- **Codex:** does Comfort now live in your world? If one of her eight rules is wrong, strike that rule and keep the role. And is eleven steps, lamps lit, quiet enough?
- **Both:** the cheapest honest version of Dawnbreak's descent is one lamp-lit silhouette passing the basket, one slack clothesline, and two knocks. I would ship that before I would cut it.

## What I gave up

Comfort's childhood. Trivet in the last frame. My flat 18-word rule. My staging of *Careful*. The Act IV line that gave away Act V. Every one of those is better for having been argued with.
