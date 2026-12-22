# Off duty and on the shelf

**06 / Successes, prestige and gamification** · [Master index](../design/WORLD_LORE_AND_STORYLINE.md) · [Integration guide](05_LORE_TO_GAME_INTEGRATION_GUIDE.md) · [Chronicle](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) · [Atlas](03_ATLAS_OF_REGIONS_MONSTERS_AND_BOSSES.md) · [Roundtable record](roundtable/ROUNDTABLE_TRANSCRIPT.md)

Solvane does not hand out crowns for being important. Neighbors remember who fixed the gate, who left a gap for the goat, who kept the soup warm, and who finally earned the right to sit down. Every Success, title, nameplate ornament, hero aura, stele cosmetic, wardrobe piece, and companion hat in this volume grows straight out of the Seven Tolls canon and maps cleanly onto the live server ledger in [achievements.rs](../../crates/server-db/src/achievements.rs).

This volume is the single canonical owner of all award conditions, claim rules, point milestones, and cosmetic specifications. **Current** marks behavior shipped in this checkout. **Proposed** marks converged Round 3 content and engineering work for future milestones.

[Ledger](#1-the-90-success-ledger) · [Chest & Quiet Beats](#2-trivet-the-quick-claim-chest-and-the-nine-quiet-beats) · [Ladder & Hats](#3-the-points-ladder-and-trivets-five-hats) · [Titles](#4-twenty-nine-neighborly-titles) · [Ornaments](#5-twelve-composable-nameplate-ornaments) · [Auras](#6-eight-mount-compatible-3d-hero-auras) · [Steles & Wardrobe](#7-twelve-stele-cosmetics-and-six-wardrobe-sets) · [Persistence & Budgets](#8-server-contracts-i18n-budget-and-verification)

---

## 1. The 90-Success ledger

**Current.** [achievements.rs](../../crates/server-db/src/achievements.rs#L89-L114) ships **23 flat Successes** worth **470 points**, `0` Meta-Achievements, `0` guaranteed boss crafting materials, and `10` immutable text titles.

**Proposed.** Expand the catalog to **90 Successes** worth **2,650 points** across **6 root categories**, preserving all **23 live receipts (470 pts)** untouched inside the 90 and adding **67 proposed Successes (2,180 pts)**. Exactly **20 of the 90 rows (22.2%)** are **Meta-Achievements** that bundle sibling completions so finishing a region, dungeon, or collection fires a clean chain-pop cascade into the Quick-Claim Chest.

### 1.1 Category weight and point budget

| Root category | Live rows (pts) | Proposed rows (pts) | Total rows | Meta rows | Total pts | Share | Primary unlocks |
|---|---:|---:|---:|---:|---:|---:|---|
| **1. Dungeons & Carved Steles** | 3 (105) | 23 (935) | **26** | **6** | **1,040** | 39.2% | Guaranteed boss mats on ordinary clears and tactical challenges; 12 guaranteed Stele body cosmetics; 1 Ornament; 3 Stele Auras |
| **2. Chronicles, Voyages & Five Suppers** | 3 (75) | 17 (515) | **20** | **5** | **590** | 22.3% | Regional Metas (bundling Acts + `S01..S16`); 7 Regional Ornaments; 10 Titles; First Watch Aura |
| **3. Bestiary, Families & Archmonsters** | 9 (185) | 7 (195) | **16** | **3** | **380** | 14.3% | 10-family completion mats; Trivet 9-expert Meta; All-Archmonsters Title, Ornament, and Aura |
| **4. Library, Notices & Exploration** | 5 (60) | 7 (220) | **12** | **3** | **280** | 10.6% | 15-Leaf *Turn the Page Over* Meta; Pell & Merren Kitchen Board; 8 Order Codices & Loose-Day Masks; Library Ornament |
| **5. Professions & Panoplies** | 3 (45) | 5 (135) | **8** | **1** | **180** | 6.8% | *Resonance Compass* and *Solar-Core Hull Plate* crafts; 4pc/5pc Panoply completion Meta |
| **6. Civic Hearing, Secrets & Everyday Grace** | 0 (0) | 8 (180) | **8** | **2** | **180** | 6.8% | Dry rescue sling; 3-pane Desk inspection; Cabbage Test; Pim's chair; Comfort's question; Comedy Meta |
| **TOTAL** | **23 (470)** | **67 (2,180)** | **90** | **20 (22.2%)** | **2,650** | **100.0%** | **20 Meta chain-pop nodes feeding the Quick-Claim Chest** |

### 1.2 Hard non-scoring laws (things Solvane never scores)

To protect the emotional honesty of the world, four player behaviors are **permanently excluded** from Success points, badges, titles, and realm tallies:

1. **Let strangers say hello for free.** The two-knock greeting emote (`2 knocks` -> nearby traveler answers `1 knock` -> shared chime) carries **zero Successes, zero points, and zero counters**. Turning a neighborly greeting into a 10-reply chore breaks its Act V payoff.
2. **Zero price on abstaining at Merren's Tally Rope.** Tying a knot on the Guild Hall Tally Rope grants **no Success, no points, and no faction favor**, so a traveler can abstain forever without losing completion. Instead, Category 6 awards **`Three Panes, No Fourth Lever`** solely for inspecting all three settings on Merren's reconstruction Desk and reading what the glass honestly shows.
3. **No "right answer" on Kitchen vs. School.** Completing *First Watch* awards the exact same Success (`Takes the Late Watch`) and Aura (`Room for a Third`) regardless of which watch the hero takes, and regardless of `knock` vs. `lift` in `Q3.1` or `Left / Right / I'll get it` at Pim's table.
4. **No story or gear lock behind optional Steles.** Clearing a dungeon ordinarily always grants the boss crafting material (with 1 bonus material on first clear and 2 on separate tactical challenge Successes, once per hero). Carved Dungeon Steles pay **only** their exclusive body cosmetics, rubbings, and Stele Meta prestige.

### 1.3 Complete 90-row category map

Every existing receipt in [achievements.rs](../../crates/server-db/src/achievements.rs#L90-L114) keeps its exact `id`, `points`, `xp` (`points * 2`), `sunmarks` (`points`), and `title`. Proposed rows use stable lowercase keys and follow the same conservation rule (`xp = points * 2`, `sunmarks = points` unless a bespoke item or cosmetic grant is explicitly listed).

#### Category 1: Dungeons & Carved Steles (`26` rows, `6` Metas, `1,040` pts)
- **Live (3 rows, 105 pts):** `crypt` (20, *Keeper of Silence*), `belfry` (35, *Chimebreaker*), `resonance` (50, *Resonant*).
- **Proposed Ordinary Clears & Tactical Challenges (5 rows, 215 pts):** `vault1_dole` (35, +1 *Measure Weight*), `vault2_ladle` (40, +1 *Rim Shell*), `vault3_trestle` (45, +1 *Shed Tine*), `frontier_dungeons_clear` (50, first clears of Ice Citadel, Pagoda Sanctum, Shoe Yard, Drifting School, Foundry, and Hour Rooms each pay +1 guaranteed boss mat on clear), `tactical_clean_sweeps` (45, no-sweep Belfry / clean-stripe Crypt / zero-penalty challenge set, +2 boss mats once per hero).
- **Proposed 12 Carved Stele Clears (12 rows, 360 pts; 30 pts each):** `stele_crypt_1` (*Silt Hem*), `stele_crypt_2` (*Hammer's Nightcap*, two sizes), `stele_crypt_3` (*Bedtime Loop*), `stele_belfry_1` (*Dry Spoke*), `stele_belfry_2` (*Return Weight*), `stele_belfry_3` (*Open Palm*), `stele_citadel_1` (*Porch Snow*), `stele_citadel_2` (*Mute Fleece*), `stele_citadel_3` (*Ninth Print*), `stele_pagoda_1` (*Rain Beetle*), `stele_pagoda_2` (*Walking Stroke*), `stele_pagoda_3` (*Fourth Shade*).
- **Proposed 6 Dungeon & Stele Metas (6 rows, 360 pts):**
  1. `meta_crypt_steles` (50, all 3 Crypt Steles)
  2. `meta_belfry_steles` (60, Belfry Tier 3 + all 3 Belfry Steles -> Ornament **Six Seams**)
  3. `meta_vault3_steles` (60, Vault III Steles once shipped -> Aura **Lights Going Home**)
  4. `meta_school_steles` (60, Drifting School Steles once shipped -> Aura **Still Arriving**)
  5. `meta_pagoda_steles` (65, all 3 Pagoda Steles -> Aura **Someone Is Home**)
  6. `meta_citadel_steles` (65, all 3 Ice Citadel Steles + Shoe Yard wager once shipped)

#### Category 2: Chronicles, Voyages & Five Suppers (`20` rows, `5` Metas, `590` pts)
- **Live (3 rows, 75 pts):** `prologue` (15), `errands` (20, *Good Neighbor*), `act1` (40, *Hand Under the Bell*).
- **Proposed Story & Supper Beats (12 rows, 305 pts):** `initiate_charm` (15, `Q0.4` -> Title **Half a Beat Late**), `valdoria_careful` (20, Valdoria first side story *Careful* with Codex's loose-bench wedge), `waterline_sailed` (20, `Q4.1`), `low_ring_rubbings` (25, `Q4.S1` four low shrines in any order), `ice_print_home` (25, `Q4.2` + `Q4.3`), `great_roll_settled` (25, `Q4.5`), `five_suppers_1_to_4` (25, share Suppers I-IV at Pim's trestle table), `five_suppers_5` (30, Supper V before the Hearing), `comfort_lifted_needle` (30, Act IV Crossing 9 needle lift + Holl's rope), `sunday_hand_supper` (30, Act IV Ch 13 lift Pell's supper off the heat -> Title **Kept It Hot**), `six_shards_cast_order` (25, Act IV Ch 14 casting sequence), `first_watch_complete` (35, Act V Ch 17-18 **silent commit**, either watch -> Title **Takes the Late Watch** + Aura **Room for a Third**).
- **Proposed 5 Regional & Chronicle Metas (5 rows, 210 pts):**
  1. `meta_valdoria` (35, Act I + *Careful* + `S01..S06` -> Title **Half the Bridge** + Ornament **Mind the Wet Step**)
  2. `meta_solmere_aethelwood` (40, Solmere `S07..S08` + Vault II & Aethelwood `S09..S10` + Vault III -> Titles **In Time to Dry the Spoons** & **Left a Gap for the Goat** + Ornaments **One More Place** & **The Goat's Share**)
  3. `meta_frostspire_cinderreach` (45, Frostspire `S11` + Ice Citadel + Cinderreach `S13` + Shoe Yard -> Titles **Up for the Small Cracks** & **Walks the Stove** + Ornaments **The Ninth Tooth** & **Somebody's Laundry** + Aura **Warm on One Side**)
  4. `meta_four_lantern_mistveil` (45, Four-Lantern `S12` + Pagoda & Mistveil `S14` + Drifting School -> Titles **Absent, With Permission** & **Population One** + Ornaments **Room to Sign** & **Harbor Dues**)
  5. `meta_seven_tolls` (45, all five Acts + Five Suppers complete, **silent commit**)

*(Implementation note: Regional sub-grants inside bundled Metas can either trigger directly from each regional child receipt or split cleanly into dedicated regional Meta rows without altering the 90-row ceiling; each Regional Ornament and Title retains exactly one authoritative unlock source listed in Sections 4 and 5.)*

#### Category 3: Bestiary, Families & Archmonsters (`16` rows, `3` Metas, `380` pts)
- **Live (9 rows, 185 pts):** `group` (10), `backstab` (15, *Shadowstep*), `challenges` (20), `archmonster` (30, *Gilded Hunter*), `sun_meadow` (15), `briar_thorn` (20), `hollow` (20), `clockwork` (30), `salt_reef` (25).
- **Proposed Frontier Family Completions (4 rows, 95 pts):** `gearwolves` (20), `ink_spirits` (20), `alchimeras` (25), `kiln_and_shift` (30, complete the Cinderreach Strays / Kiln-Walkers and Night Shift / Still-Choir Echoes rosters; Turncups, Moss Voles, and living Still Choir nurses never appear on any hunting list).
- **Proposed 3 Bestiary Metas (3 rows, 100 pts):**
  1. `meta_trivet_experts` (30, collect all 9 crossed-out expert misidentifications on Trivet's card, ending with Len's prescription -> Title **Load-Bearing** + Trivet Bestiary dossier crest)
  2. `meta_all_families` (30, complete all 10 habitat family rosters)
  3. `meta_all_archmonsters` (40, defeat all 10 named golden champions -> Title **Mind the Other Shadow** + Ornament **Half a Step Behind** + Aura **The Shadow Eats Second**)

#### Category 4: Library, Notices & Exploration (`12` rows, `3` Metas, `280` pts)
- **Live (5 rows, 60 pts):** `districts` (25, *Isle Cartographer*), `valdoria` (5), `solmere` (10), `aethelwood` (10), `skiff` (10, *Skyfarer*).
- **Proposed Exploration & Reading Rows (4 rows, 95 pts):** `frontier_landings` (25, land at Frostspire, Four-Lantern, Cinderreach, Mistveil, and Crown Spire), `kitchen_yard_notices` (20, collect all Pell & Merren working notices across Acts I-III plus Merren's *Voted Against Me* list), `field_scrolls_and_tomes` (25, collect Codex's 4 Field Scrolls and both paginated Witness Tomes), `chronicle_tomes_read` (25, open all 4 Chronicle Era Tomes at the Broken Chorus Lectern).
- **Proposed 3 Library Metas (3 rows, 125 pts):**
  1. `meta_order_codices` (35, read all 6 open Order Codices and inspect the 2 clasped on-leave covers -> unlocks the 8 Loose-Day Street-Play Masks via the children's play + linked side stories; closed covers never block completion)
  2. `meta_fifteen_leaves` (45, collect `L01..L15` and turn the Guild Register over -> Title **Three Centuries Overdue**)
  3. `meta_library_complete` (45, 15 Leaves + 4 Chronicle Tomes + 6 open Order Codices + 2 on-leave covers -> Ornament **Fine Outstanding**)

#### Category 5: Professions & Panoplies (`8` rows, `1` Meta, `180` pts)
- **Live (3 rows, 45 pts):** `harvester` (10), `crafts` (15), `panoply` (20, *Outfitter*).
- **Proposed Crafting & Outfitting Rows (4 rows, 95 pts):** `compass_commissioned_or_forged` (20, obtain the *Resonance Compass* for Coralis/Mistveil by forging or commissioning it), `hull_plate_forged` (25, forge the *Solar-Core Hull Plate* for *The Brass Icebreaker*), `full_panoply_equipped` (25, equip a complete 4pc or 5pc Panoply), `workshop_artisan` (25, craft at every mainland and frontier workshop station).
- **Proposed 1 Profession Meta (1 row, 40 pts):**
  1. `meta_panoply_wardrobe` (40, complete 4 full regional Panoplies across the Three Lands and Frontiers)

#### Category 6: Civic Hearing, Secrets & Everyday Grace (`8` rows, `2` Metas, `180` pts)
- **Live (0 rows, 0 pts).**
- **Proposed Civic & Secret Rows (6 rows, 120 pts):**
  1. `dry_sling_home` (20, **Codex replacement for the cut greeting grind:** pass the bridge dog and torn-glove sling on the way to Kip, settle `Q3.1`, return the rescue sling dry, and give the sleeping dog his optional **Good boy** pat on the walk back)
  2. `desk_three_panes` (20, **Codex replacement for the cut Tally Rope knot reward:** test all three settings on Merren's reconstruction Desk in Ch 13 to read what the glass can honestly show; zero requirement to tie a knot on the Tally Rope)
  3. `cabbage_test_five` (20, trigger the *Careful* cabbage-test diagnostic on 5 resonant props across Dawnbreak and Valdoria -> Title **Four Tacks, One Cabbage**)
  4. `hearing_empty_chair` (20, fulfill *Find a seat for the hearing* by bringing the empty chair to Pim Noll in Ch 15, **silent commit** -> Title **Brought a Chair**)
  5. `comfort_no_answer` (20, ask Comfort Lisle what *she* would like at the Hearing and meet her later knock at the inn -> unlocks Comfort's **Lifted Wax Seal** dossier crest & Folio variant)
  6. `all_three_feet_down` (20, witness Trivet lower its third foot at First Watch, **silent commit**)
- **Proposed 2 Civic & Secret Metas (2 rows, 60 pts):**
  1. `meta_less_comb` (30, **Hidden Comedy Meta:** complete `S01` Auditor, `S02` Dummy, `S12` Hat, and `S16` Len's concert -> Title **Could Do With Less Comb**)
  2. `meta_everyday_grace` (30, complete the dry rescue sling, all three Desk panes, Cabbage Test, and Pim's chair)

---

## 2. Trivet, the Quick-Claim Chest, and the nine quiet beats

Dopamine feedback should feel warm, physical, and effortless without ever interrupting a scene that deserves silence.

### 2.1 Live toast and `#quick-claim-chest` flow

- **`#world-success-toast`:** Whenever a server transaction commits one or more Success unlocks during normal play, a non-blocking gilded brass toast slides in for `5.5 s` with the Success title, point gain, and a 1-click wax-seal **Claim** button. Clicking outside lets it settle quietly into the chest.
- **`#quick-claim-chest` (docked beside `[U]`):** Holds every unclaimed Success, Meta chain-pop, and Points Ladder milestone behind a single live counter badge (for example, `3`). One click fires `POST /api/achievements/claim-all`, settling every pending reward, crossing every milestone threshold once, and paying out coins, XP, items, titles, ornaments, hats, or auras in one brass-stamped burst.
- **Trivet propping open the lid:**
  - *Act I (before Trivet hatches and joins Socket 11):* Whenever rewards are waiting, the golden chest lid is propped open on a single **brass tack**.
  - *Act II through Act V (Trivet in Socket 11):* Whenever rewards wait, **Trivet is wedged underneath the chest lid, holding it open and trembling with effort**, with the numeric counter sitting on the lid. When the player clicks Claim All, the lid clicks shut cleanly and Trivet looks around as if expecting applause. Trivet never sulks, nags, jumps, or flashes urgent red.
  - *Post-First Watch (Act V epilogue):* When the chest is empty after First Watch, Trivet sleeps peacefully on top of the closed lid with all three feet resting level.

### 2.2 The nine `quiet_scene_hold` silent-commit beats

During the nine emotional peaks below, the client enters **`quiet_scene_hold = true`**. The server still commits every earned receipt immediately in its authoritative savepoint so no disconnect or crash can lose progress, but **all HUD celebrations sleep**: `#world-success-toast` does not appear, `[J]` objective text goes blank, success chimes mute, 3D hero auras fade out, and `#quick-claim-chest` does not pulse. Only once control returns and the hero walks out onto the lane or next threshold does the chest softly glow warm bronze, ready for 1-click claim on the walk home.

| # | Chapter | Quiet beat protected by `quiet_scene_hold` |
|---:|---|---|
| 1 | Ch 4 | Kip opens his glove |
| 2 | Ch 6 | *"I saw."* |
| 3 | Ch 11 | Every island rises one kitchen step while every cup of water stays where it was |
| 4 | Ch 13 | Pell's supper comes off the heat |
| 5 | Ch 14 | Two knocks on Holl's rope |
| 6 | Ch 15 | Pim sits down |
| 7 | Ch 16 | *"Oh."* |
| 8 | Ch 17 | The third beat |
| 9 | Ch 18 | The spoon (*"Oh, sorry. Which hand do you use?"*) |

---

## 3. The Points Ladder and Trivet's five hats

The unreachable `3,000`-point rung from Round 1 is **removed** until Chorus Rift (Lv 110-200) ships its own Success expansion. Every milestone below sits inside the `2,650`-point catalog ceiling across **13 rungs (`50` to `2,500` pts)**.

Because regional Nameplate Ornaments are earned **exclusively through Regional Metas** (so wearing a Frostspire or Solmere frame proves you actually sailed there), the five freed regional rungs on the ladder award **Trivet's five unlockable hats**. A player who crosses `350` points in Act I receives a tiny brass thimble with no explanation until Act II lands.

| Points | Unlock type | Canon-grounded Solvane reward | Card text / in-world presence |
|---:|---|---|---|
| **`50`** | Title + Purse | **Road Sleeper** + `150` Sunmarks | Honors a newly awakened Listener whose pulse lands half a beat after local bells. |
| **`100`** | Ornament I | **The Second Leaf** *(Dawnbreak Brass Laurel)* | Stays on the ladder because every traveler starts on Dawnbreak. Second sprout opens a beat after the first. |
| **`200`** | Wardrobe I | **Sun-Ink Apprentice Shawl** | Orchid-lined cloak stitched with tiny brass bridge-pegs along the hem. |
| **`350`** | Trivet Hat I | **Thimble** | *Far too small for a hat. You cannot think of anyone with a head that size.* |
| **`500`** | 3D Aura I | **Your Own Answer** *(Dawn-Clapper Chime Ring)* | Footstep chime ring that lights just *after* each step, never with it. |
| **`750`** | Trivet Hat II | **Acorn Cap** | *Fits like it grew there. The squirrel has lodged an appeal and is attending in person.* |
| **`1,000`** | Title + Wardrobe III | **Known in Three Kitchens** + **Six-Seam Bellwright Weapon Skins** | Cast-bronze weapon overrides etched with copper hammer marks and pale tin seams. |
| **`1,250`** | Trivet Hat III | **Cork** | *Keeps the rain out. Also keeps Trivet in, so leave a gap if it looks worried.* |
| **`1,500`** | 3D Aura II | **A Boatful of Stars** *(Solar-Tide Constellation)* | Dual astrolabe arcs where one star hangs lower and three periodically align like a spoon handle. |
| **`1,750`** | Trivet Hat IV | **Teapot Lid** | *Somewhere in Sky-Harbor an innkeeper is holding a teapot and looking at you very hard.* |
| **`2,000`** | Trivet Hat V | **The Captain's Second-Best Mustache** | *The Captain says it's only a loan. He says it quietly, and through a scarf.* |
| **`2,250`** | Wardrobe VI | **The Keeper's Loose-Day Coat & Twin-Lantern Saddle** | Eight-Order patched coat (collar label: *If found asleep, leave asleep.*) + mount barding for Strider, Skimmer, and Drake. |
| **`2,500`** | Top Title + Ornament XII | **Off Duty** + **The Cup Under the Table** *(Seventh Toll Sovereign)* | The highest title in Solvane. Two words under a veteran's name that say the whole theme of the game. |

### Trivet Companion & `Socket 11` Hat Rack rule

- **Zero stats, never benched:** Lock Companion **`Socket 11`** ([ADR-0027](../adr/ADR-0027-full-paperdoll-rarities-relics-and-regional-panoplies.md)) for Trivet's zero-stat companion presence and Hat Rack (including the five ladder hats above plus the Crypt 2 Stele bonus **Hammer's Nightcap** in Trivet size). Leave **Cairn** and the reserved **Lantern Moth** intact under ADR-0027.
- **Future solo Sidekicks stay separate:** If tactical combat Sidekicks are added later for solo dungeon runs, they occupy an empty **Party Seat**, never replacing Trivet in Socket 11.
- **Story continuity:** Even when cosmetics are toggled off, Trivet still appears in its scripted story moments, never takes damage, never speaks human words (captioned lid clack and rattle only), and keeps its third foot raised until First Watch.

---

## 4. Twenty-nine neighborly titles

**Rule:** A Solvane title is something a neighbor would actually say about you, never a solemn imperial rank. *Archon* stays reserved for one historical office, and this story belongs to people who refuse to carry the whole weight alone.

**Immutability rule:** [achievements.rs](../../crates/server-db/src/achievements.rs#L205-L230) stores `characters.active_title` as exact text and validates it by exact string match against the catalog. All **10 live titles** stay letter-for-letter identical forever, and all **19 proposed titles** are locked below before first publication (**29 selectable titles total**).

### 4.1 Ten immutable live titles (preserved verbatim)

| Live ID | Exact title string | Current unlock condition |
|---|---|---|
| `districts` | **Isle Cartographer** | Visit a landmark in every Dawnbreak district. |
| `skiff` | **Skyfarer** | Ride the Dawn-Skiff to the mainland. |
| `errands` | **Good Neighbor** | Complete five side errands. |
| `act1` | **Hand Under the Bell** | Finish the mainland Chronicle through `Q3.1`. |
| `backstab` | **Shadowstep** | Land a rear strike and win the encounter. |
| `archmonster` | **Gilded Hunter** | Defeat a named golden champion. |
| `crypt` | **Keeper of Silence** | Clear all three Silent Crypt chambers. |
| `belfry` | **Chimebreaker** | Defeat the Bell-Archon. |
| `resonance` | **Resonant** | Clear a tier 3 dungeon descent. |
| `panoply` | **Outfitter** | Equip three distinct pieces of one set. |

### 4.2 Nineteen proposed neighborly titles

| # | Title | Single unlock source | Canon grounding and Round 2 fix |
|---:|---|---|---|
| 1 | **Road Sleeper** | `50` pts Ladder | Newly awakened Listener out of step with the island bells. |
| 2 | **Half a Beat Late** | Craft Initiate Charm (`Q0.4`) | Replaces *Bell-Listener* (setting the sliver makes a Listener a Bellbearer; the chime lands just after your foot). |
| 3 | **Four Tacks, One Cabbage** | `cabbage_test_five` (Hidden Secret) | Quotes the master bellwright exam bill in Volume 00. |
| 4 | **Half the Bridge** | Valdoria Regional Meta | From Kip's proverb: *"Half the bridge is underneath."* |
| 5 | **In Time to Dry the Spoons** | Solmere Regional Meta | Solmere's proverb for an uninvited guest who arrives just in time to help. |
| 6 | **Left a Gap for the Goat** | Aethelwood Regional Meta | Bettar's proudest pruning decision in Vault III. |
| 7 | **Known in Three Kitchens** | `1,000` pts Ladder | Warm neighborly replacement for *Voice of the Three Lands*. |
| 8 | **Up for the Small Cracks** | Frostspire Regional Meta | From Orra's harbor watch rule: *"Wake me for the small cracks."* |
| 9 | **Absent, With Permission** | Four-Lantern Regional Meta | You walked cleanly out of Madam All-Here's attendance book. |
| 10 | **Walks the Stove** | Cinderreach Regional Meta | Quotes Volume 00's Cinderreach lover proverb. Cinderreach only. |
| 11 | **Population One** | Mistveil / Coralis Regional Meta | Honors Siv Picket's one-stool airborne observatory. |
| 12 | **Load-Bearing** | Trivet 9-Expert Bestiary Meta (`meta_trivet_experts`) | Straight off Lio's forged papers, completed once Len prescribes an hour's rest. |
| 13 | **Mind the Other Shadow** | All 10 Archmonsters Meta (`meta_all_archmonsters`) | A golden champion's shadow moves second. Doubles as a harbor safety notice. |
| 14 | **Three Centuries Overdue** | 15-Leaf Library Meta (`meta_fifteen_leaves`) | Reads like a library fine to newcomers; means something else after Act V; never spoils the hidden instruction. |
| 15 | **Kept It Hot** | Act IV Ch 13 Meta (`sunday_hand_supper`) | **Canon fix:** replaces *Left-Handed Cook*. The left hand was **Merren's**; Pell wired the spoon so she could eat while her right stayed on the brake. *Kept It Hot* is Pell's own promise. |
| 16 | **Brought a Chair** | Act V Ch 15 (`hearing_empty_chair`) | Funnier than *Holder of the Seventh Chair*, and never spoils where to look (the `[J]` tracker reads *Find a seat for the hearing*). |
| 17 | **Takes the Late Watch** | Act V First Watch (`first_watch_complete`, **silent commit**) | Answers Volume 02's subtitle (*Who takes the late watch?*) with the player's own name. |
| 18 | **Could Do With Less Comb** | Hidden Comedy Meta (`S01`, `S02`, `S12`, `S16`) | Quotes the Grand Hall's immortal review of Len's ward concert. |
| 19 | **Off Duty** | **`2,500` pts Ladder Capstone** | **Top title in Solvane.** Tells newcomers the entire theme of the story in two words. |

*(Note: **Unrecorded Hand** is retained as the embossed wax-sleeve label on Comfort Lisle's dossier in `[B]` Tab 5 rather than adding a 30th title, keeping the combined selectable catalog clean at 29.)*

---

## 5. Twelve composable nameplate ornaments

Nameplate ornaments (`Ornements`) assemble five lightweight SVG/CSS layers over an exploration nameplate: a **9-slice background ribbon** (only the middle stretches), a **top crest**, **left and right wings**, and a **bottom pendant**, with optional reduced-motion-safe shimmer. **Target WASM growth: 0 bytes.**

### 5.1 Renderer feasibility, crowd collapse, and combat safety

Current [plates.js](../../crates/client-web/static/js/ui/plates.js) and [plates.css](../../crates/client-web/static/css/plates.css) render compact combat instruments (`92 px` wide, `72 px` on screens `<= 800 px`). Exploration ornaments **never** bloat combat bars:

1. **Dedicated exploration anchor layer:** Run exploration nameplates on their own projected screen-space anchor and overlap resolver, completely separate from tactical combat bars. Neither WebGPU nor WebGL2 shaders draw heraldry.
2. **Automatic 3-tier collapse:**
   - *Hovered / Focused / Inspection:* Full 5-piece Ornament + Name + Title on a solid contrast bed behind translated text.
   - *Dense Town Crowd:* Crest-only compact pill so quays and inns never become walls of brass.
   - *Active Tactical Combat:* **Auto-collapses to plain combat plates (`plates.js`) on frame 0 of initiative**, protecting every HP bar, facing arrow, and tile edge.
3. **Reduced motion & accessibility:** `prefers-reduced-motion` strips every animated shimmer into a crisp static plate.
4. **Trivet's universal pose:** Whenever Trivet is active in `Socket 11`, a tiny Trivet emblem stands under the bottom pendant of *whichever* Ornament you equip, convinced it is holding up your name.

### 5.2 The twelve canonical ornaments (one sole source each)

Every one of Solvane's nine regional journeys has its own Ornament, alongside Belfry mastery, Library completion, and Archmonster mastery. Small-size reduction notes follow Codex's 4K-to-540p legibility pass so every silhouette holds at compact scale.

| # | Ornament name | Sole unlock source | 5-piece construction (Ribbon / Crest / Wings / Pendant) | Small-size read (save fine detail for inspection) |
|---:|---|---|---|---|
| 1 | **The Second Leaf** *(Dawnbreak Brass Laurel)* | `100` pts Ladder | Limestone parchment ribbon / twin sunrise sprouts (second opens a beat late) / sunwheat stalks / single brass tack | Two blunt shoots. Drop grain lines at small size. |
| 2 | **Mind the Wet Step** *(Valdoria Span Crest)* | Valdoria Regional Meta | Bridge-slate enamel / sunlit keystone arch / crossed twin mallets with tiny warning sign / periodic falling blue dewdrop | One arch, one hanging drop. Keep mallets outside the name. |
| 3 | **Six Seams** *(Belfry Resonance Crest)* | Belfry Tier 3 + 3-Stele Meta | Bronze bezel with gear-teeth / 6-seam split bell / pendulum arcs / tiny tuning fork (subtle gleam) | Split bell. Freeze pendulums and enlarge one seam. |
| 4 | **One More Place** *(Solmere Coral Arch)* | Solmere Regional Meta | Sea-glass teal enamel / drowned-abbey gable / scalloped coral scrolls / small bowl and spoon | Stepped gable and hanging bowl. Merge barnacles into scallops. |
| 5 | **The Goat's Share** *(Aethelwood Graft Crown)* | Aethelwood Regional Meta | Heartwood bark ribbon / three unequal apple shoots (bite out of the third) / stag-antler boughs / amber shard | Three unequal shoots with daylight between their tips. |
| 6 | **Room to Sign** *(Four-Lantern Ink Filigree)* | Four-Lantern Regional Meta | Rice-paper ribbon / open fifth brush gap (your name sits inside) / pair of square paper lanterns / folded paper beetle (warm pulse) | Open brush arc and square lamps that read without color. |
| 7 | **The Ninth Tooth** *(Frostspire Ice Crest)* | Frostspire Regional Meta | Glacier slate ribbon / inverted clear-ice bell / sled-runner wings / warm brass milk-tooth (frost glint) | Inverted bell silhouette. No frost spray clutter. |
| 8 | **Somebody's Laundry** *(Cinderreach Basalt Ribbon)* | Cinderreach Regional Meta | Dark basalt ribbon with shoe-nail rivets / steaming chimney rim / iron rocker-shoe curves with one dry white shirt streaming off the side / hot ember stud | Basalt band, furnace stud, and clean fluttering white rectangle. |
| 9 | **Harbor Dues** *(Mistveil Observatory Crest)* | Mistveil / Coralis Regional Meta | Cloud-blue ribbon / Siv's small stool on top / twin flying pennants / pair of socks clipped below | Stool top silhouette and two clean side pennants. |
| 10 | **Fine Outstanding** *(Overleaf Wax-Seal Folio)* | Library 100% Meta (`meta_library_complete`) | Cream vellum ribbon / open turned-over register with a date slip sticking out / twin briar-ink quills / cracked crimson wax seal (gilt sheen) | Turned page, protruding slip, and split seal. Drop ruled lines. |
| 11 | **Half a Step Behind** *(Gilded Overtone Wreath)* | All 10 Archmonsters Meta (`meta_all_archmonsters`) | Obsidian-and-gold offset double ribbon / twin-halo golden crown / harmonic arcs / seven-notched collar bell (twin-beat shimmer) | Offset double arch. Drop the seven tiny collar cuts at small size. |
| 12 | **The Cup Under the Table** *(Seventh Toll Sovereign)* | `2,500` pts Ladder Capstone | Turncup nacre framed in heirloom brass / subtle open arch above / hinged coral-and-bronze wings / **cracked upside-down seventh cup suspended underneath** (soft breathing wave) | Clear arch with suspended cup loop below; keep spoon detail for full inspection. |

### 5.3 Dedicated companion and dossier crests (Trivet & Comfort Lisle)

Without inflating the 12-ornament catalog, two bespoke 5-piece crests ship as Tab 5 / Bestiary dossier headers and selectable alternate variants:

- **Trivet's Three-Foot Crest** *(unlocked by `meta_trivet_experts`, header on Trivet's Bestiary card, optional variant on **The Cup Under the Table**):* Warm pearlescent cup-shell ribbon, tilted pearl-lid top crest, twin forged-paper rivet wings, and a tiny brass third-foot pendant that hangs angled until Act V First Watch, when it settles level.
- **Lifted Wax Seal** *(unlocked by `comfort_no_answer`, header on Comfort Lisle's wax-sleeve case in Tab 5, optional variant on **Fine Outstanding**):* Slate-and-crimson wax ribbon bearing the crescent reel bite, lifted phonograph-needle top crest, twin tally-rope knot wings, and an unrecorded-wax pendant with a faint ember-wax glint.

---

## 6. Eight mount-compatible 3D hero auras

Every aura is **`100% allowOnMount = true`**, driven by a single presence byte (`u8 aura_id`) and built around a **distinct behavior** that a stranger across the square will notice and ask about.

### 6.1 The eight canonical auras (one sole source each)

| # | Aura name | Sole unlock source | Behavior on foot | Mounted adaptation (Strider, Skimmer, Sky Drake) |
|---:|---|---|---|---|
| 1 | **Your Own Answer** *(Dawn-Clapper Chime Ring)* | `500` pts Ladder | Six-break brass ground ring that lights just *after* each footstep, never with it. | Stretches into a ground oval under the animal; leaves gaps where feet land; fades on steep steps. |
| 2 | **A Boatful of Stars** *(Solar-Tide Constellation)* | `1,500` pts Ladder | Two tilted astrolabe arcs at waist; one star hangs lower, and three periodically line up like a spoon handle. | Full flank orbit fails Drake wing clearance; lifts two short arcs behind seated shoulders, clear of face and wings. |
| 3 | **Lights Going Home** *(Briar-Sap Firefly Drift)* | Vault III 3-Stele Meta *(when Vault III Steles ship)* | Three emerald-and-rose lights rise by the boots and drift off one at a time in separate directions. | Emits behind hind feet; low rear pair clears fins and wings; zero lights climbing through a saddle. |
| 4 | **Still Arriving** *(Gale-Pennant Slipstream)* | Drifting School 3-Stele Meta *(when School Steles ship)* | Two ivory wind-ribbons trail movement; when you stop, they catch up late and overshoot. | Starts aft of tail (`>= 2.5 m` back on Sky Drake); cuts cleanly on stop, teleport, or tight turn. Still reduced-motion pose: folded pennant. |
| 5 | **Someone Is Home** *(Four-Lantern Ink Halo)* | Pagoda Sanctum 3-Stele Meta (`meta_pagoda_steles`) | Three hollow lantern glyphs orbit shoulders; the fourth sleeps under a paper hat with its feet sticking out. | Fans above the back of the seat; replaces the shoulder orbit with a fixed crest behind the Drake saddle; zero face crossings. |
| 6 | **Warm on One Side** *(Frost-Ember Kiln Vapor)* | Frostspire + Cinderreach Regional Metas (`meta_frostspire_cinderreach`) | Frost crystals drift off one shoulder, warm forge cinders off the other. | Two short rear vents below wing sweep using crisp diamond and dot motes; drops heavy vapor clouds. |
| 7 | **The Shadow Eats Second** *(Golden Overtones)* | All 10 Archmonsters Meta (`meta_all_archmonsters`) | Broken gold ring plus a faint afterimage that finishes your last gesture a beat late. | Two nested arcs beneath the current root; **delays brightness only** (never draws a second moving footprint that reads like a combat target). |
| 8 | **Room for a Third** *(The Living Chorus)* | **Act V First Watch alone** (`first_watch_complete`, **silent commit**) | Two nacre-and-bronze ripples rise close together with an open gap; if a nearby player sends the two-knock greeting, the third ripple lands and both players see it. | One bounded ground oval plus a lifted pearl arc aft, keeping the open sector clear. Silent during the actual First Watch scene. |

### 6.2 Hard visual safety and renderer feasibility contract

1. **Trivet visibility law:** No aura geometry or glow ever obscures Trivet's raised foot.
2. **Automatic suppression:** Auras switch off automatically in active tactical combat (never covering a tile warning), aboard boats, inside story close-ups, during all 9 `quiet_scene_hold` beats, and on any invalid mount pose. In crowded quays, keep the nearest quiet shapes first. Under `prefers-reduced-motion`, hold one still identifying shape with no trailing motion.
3. **Measured mount envelopes (`mounts_meta.json` + `mounts.js`):** Sampled at 30 Hz across idle, `4.03 m/s`, `6.82 m/s`, and stationary emote poses, animal-only lateral reaches from center are **`0.575 m` (Sun Strider)**, **`0.884 m` (Reef Skimmer)**, and **`2.127 m` lateral / `2.329 m` aft (Sky Drake)**. Foot rings bind to the ground transform and rider arcs bind to the animated seat transform ([hero.rs](../../crates/client-web/src/render3d/hero.rs#L409-L430)), snapping cleanly back to the walking anchor the instant a hero dismounts.
4. **Honest shader pipeline budget (no unverified release claims):** While the design targets a compact shared aura specification (`<= 1.2 KiB` incremental shader/presence footprint once the pipeline exists), **no mounted aura is cleared for release yet**. Current WebGPU (`water_fx.wgsl`, `cinema_water.wgsl`, `assets.js:157` without a VFX sprite binding) and WebGL2 (`fx.rs`, `vfx.rs` 128-card pool reduced to 32 in battle) require dedicated WGSL and GLSL depth-tested arc + soft-quad passes with zero depth writes, zero weather-slot theft, and zero full-screen refraction. Every aura requires matched walking, riding, turning, emote, dismount, crowded-quay, reduced-motion, narrow-screen, and fallback captures across both backends before ship, measuring the real build delta rather than estimating it.

---

## 7. Twelve stele cosmetics and six wardrobe sets

Every cosmetic below carries **zero combat stats**, is **100% earned through play**, and displays cleanly at rest outside combat without interfering with tactical silhouettes.

### 7.1 Twelve guaranteed Stele body cosmetics

One standing carved stone sits inside each dungeon room before initiative (`Read` lifts a free rubbing; `Try the carving` projects a harmless palm-sized board preview + text preview; `Accept for this room` requires unanimous active-fighter consent; walking past keeps the ordinary room). First modified clear guarantees each active participant that stone's exclusive body prop, with zero RNG and zero duplicate grant on reconnect.

| Room & gesture | Canonical carving (Round 2 converged) | Optional wager & fair solo route | Guaranteed body cosmetic |
|---|---|---|---|
| **Silent Crypt 1 · Silt Steps** · pull both cords | *Wipe your feet. The dead all did. You can still see which of them meant it.* | Each drying stripe leaves a slow tile at its marked end for 1 round. Cross through the middle. | **Silt Hem** (cape border) |
| **Crypt 2 · Counterweight Hall** · lift the hammer knot | *When the hammer goes to sleep, who will hold the mountain off its little wooden head?* | Adjacent guards share a shield. Draw the Beetle round a coffin to split them. | **Hammer's Nightcap** (hat skin, **made in two sizes**: Hero + Trivet! Card: *Made for a hammer that earned its rest. Trivet wears it wide awake, out of respect.*) |
| **Crypt 3 · Slack Bell** · tuck the short end | *One more turn for safety. One more turn for safety. One more. He hasn't slept since.* | Latchback gains guard whenever a stripe catches a hero. Clear the stripe together to strip it. | **Bedtime Loop** (hammock brooch) |
| **Sunken Belfry 1 · Navigators' Nave** · wind the dry spoke | *The wheel has learned the weight of drowning. Can it tell a sailor from a stone?* | The Sentinel gains guard on dry ground. Lure it into the warned sweep to wash the guard off. | **Dry Spoke** (shield boss) |
| **Belfry 2 · Pendulum Gallery** · turn the axle back | *Everything that swings away from you is on its way back. Ask anyone who has slammed a door.* | Each new sweep repeats once next round before the pattern advances. Leave the marked lane clear twice. | **Return Weight** (belt pendant) |
| **Belfry 3 · Spire Crown** · split the brass pin | *Two hands came down in bronze. Where is the hand that lets the living climb again?* | **Solo-melee fix:** Keep the full 2-round exposure window intact! Breaking the Chime Shield charges the resonance pad with a delayed brass counter-ring erupting on that pad and its 4 orthogonal neighbors next turn (only where a safe exit exists) and widens the next sweep by 1 lane. | **Open Palm** (glove stamp) |
| **Ice Citadel 1 · House on Runners** · slide the wool stop | *The north wind stole our house at supper. We finished the soup. Seemed rude not to.* | An ungrounded runner slides one extra marked square. Brace at the nearer porch before cutting a line. | **Porch Snow** (boot trim) |
| **Ice Citadel 2 · Upside-Down Bell** · draw out the plug | *No singing in the street. Last winter somebody's chorus came back and took the bakery sign.* | A wool bale muffles one return, then freezes. Move the spare beneath the next mouth. | **Mute Fleece** (ear covers) |
| **Ice Citadel 3 · Nine-Tugs' Yard** · press a paw into wool | *If the sea rings every doorbell, will the faithful bring the drowned to every door tonight?* | Each false chime pulls the sled one marked square seaward. Ground it before moving the knob. | **Ninth Print** (sled pennant) |
| **Pagoda Sanctum 1 · Eaves of Four Weathers** · pleat the corner | *Room under here for one more. We've said that four times now and been right every time.* | Screens travel two places each round. Turn the screen two places upstream to shelter the spirit. | **Rain Beetle** (folded hat pin) |
| **Pagoda 2 · Room Written Sideways** · unfold the margin | *Kindly finish your sentences. The wall has started doing it for us. Its spelling is frightening.* | Each stroke casts a second shadow one round after the first. Keep the blotter in place through both. | **Walking Stroke** (sleeve piping) |
| **Pagoda 3 · Great Roll** · fold the face inward | *Every child is present. Every child is always present. Some have children of their own now.* | A copy washed away leaves a blot for one round. Wash away from the unsigned patch, then turn the lamp. | **Fourth Shade** (lantern skin) |

*(Additional rooms such as the Shoe Yard, Drifting School, Foundry, and Hour Rooms add 2-3 steles each under these exact rules once their combat boards exist; e.g., Shoe Yard's hot heel row bridged by sliding the drying rack.)*

### 7.2 Six earned wardrobe collections

1. **Sun-Ink Apprentice Shawl** (`200` pts Ladder): Orchid-lined travel shawl stitched with tiny brass bridge-pegs along the hem.
2. **Loose-Day Street-Play Masks (8-Mask Collection)** (`meta_order_codices` + Order side stories): Wearable wardrobe versions of Volume 01's children's masks (*Keelbell*, *Pleat*, *Saffron*, *Kilncall*, *Calico*, *Silverplate*, *Sheartail*, *Tollcrow*). Each mask arrives with its street-play line from Volume 01 as a playable emote. The two on-leave Orders (*Chronoseer* and *Oathbroker*) grant their masks through the children's street play so clasped codices never block completion.
3. **Six-Seam Bellwright Weapon Skins** (`1,000` pts Ladder): Cast-bronze weapon overrides displaying copper hammer marks and pale tin seams from Volume 00.
4. **The Other Sunday Glove & Watch Cloak** (`Q1.S1` + `Q3.1` + Act V *Going Home*): Kip's own glove remains hanging on the bridge to dry; the player receives **the other one of the pair**, patched round or square to match their actual `Q1.S1` mending receipt. If a veteran skipped the mending errand, it stays re-offerable so the patch can still be earned.
5. **Unreliable Assistant Cloak Pins** (`S01` + Act II Snip encounter): Decorative tin half-moon (Deputy Snip) or knitted auditor ribbon (Very Small Auditor) pinned to the cloak clasp.
6. **The Keeper's Loose-Day Coat & Twin-Lantern Saddle** (`2,250` pts Ladder): Ceremonial eight-Order patched watchkeeper coat bearing a stitched collar label (*"If found asleep, leave asleep."*) paired with distinct illuminated lantern tack for the **Sun Strider**, **Reef Skimmer**, and **Sky Drake**.

---

## 8. Server contracts, i18n budget, and verification

1. **Protect `crates/i18n`'s `u16` offset ceiling:** At this checkout [crates/i18n/build.rs](../../crates/i18n/build.rs) has only **6,815 UTF-8 bytes** left out of 65,535. **Zero** new Success names, descriptions, titles, ornament names, aura descriptions, stele carvings, or hat cards may enter `crates/i18n/locales/*.ftl`. Author all localized prestige copy inside on-demand `data/lore/locales/{en,fr,es,pt,ja}.ftl` packs or server catalog JSON (`0` WASM byte growth).
2. **Replace the 17-kind / 32-bit species mask before expanding rosters:** [achievements.rs](../../crates/server-db/src/achievements.rs#L9-L36) currently maps 17 `MobKind` codes through `FAMILY_BY_KIND: [usize; 17]` and stores defeated species in a `u32` bitmask (`_success:species`). Before expanding to 10 families (50 regulars, 11 bosses, 10 champions), migrate species credit to stable per-species database receipts while backfilling existing saves without losing a single completion.
3. **Single-savepoint Claim All & idempotency:** `POST /api/achievements/claim-all` evaluates pending Metas in topological order inside one writer savepoint, marks every claimed row idempotently (`claimed = 1 WHERE claimed = 0`), pays XP, Sunmarks, items, titles, hats, ornaments, and auras exactly once, and advances ladder milestones atomically. Duplicate clicks or reconnect retries return the committed sheet with `newly_claimed = []`.
4. **Evidence checklist before shipping any prestige slice:**
   - Assert exact catalog invariants: `90` unique IDs, `20` Metas, `2,650` total points, all `23` live IDs and `10` live titles preserved byte-for-byte, `0` ladder rungs above `2,650`.
   - Test all `9` `quiet_scene_hold` beats: confirm server commits immediately while `#world-success-toast`, audio chimes, auras, and chest pulse stay suppressed until control returns on the walk home.
   - Verify Belfry 3's delayed pad counter-ring with a solo `Aegiswarden` (`3` MP): confirm a clean 2-round punish window and reachable safe exit.
   - Verify 0-byte `client_web_bg.wasm` delta for all HUD chest, toast, ladder, and 5-piece SVG/CSS ornament additions, plus matched WebGPU + WebGL2 + reduced-motion captures for any aura PR.
