# Ankama Clean-Room Study: Lore, Quest Coherence, Encyclopedia Cross-Linking & Successes Gamification

**Solvane | Clean-Room REA Structural Study & Upgrade Blueprint | 2026-12-22**

**Target Systems:** `docs/lore/` Master Lore Bible, In-Game Encyclopedia (`[B]`), Grand Guild Hall Library (`ShrineInterior`), Act I to Act II Questlines (Four-Lantern Isles & Frostspire Archipelago), and Real-Time Successes & Prestige Gamification (`[U]` + HUD Quick-Claim Chest + Nameplate Ornaments + 3D Hero Auras).

**Clean-Room Boundary:** Read-only structural analysis of locally installed Dofus 3 Unity and Wakfu packages using REA 7.1.0 container parsers and in-memory metadata readers. Neither client ran. No network calls, runtime hooks, source decompilation, copied text, copied proper nouns, or copied media appear anywhere in this study or in Solvane. Only abstract data schemas, graph topology, writing budgets, pacing ratios, and UI architecture carry over.

---

## 0. Clean-Room Measurement Boundary & REA 7.1.0 Receipt

All measurements were collected from `~/Library/Application Support/Ankama/Games/{dofus,wakfu}` using `/Users/s/orca/projects/rea` (v7.1.0) domain modules (`src/domain/unityfsFormat.ts`, `src/domain/zipEndOfCentralDirectory.ts`, `src/domain/zip/zipCentralHeader.ts`) under Node `v22.22.0` (`--experimental-transform-types`), paired with read-only in-memory Python `3.14.6` parsers for UnityFS v8 / SerializedFile v22 type trees, Dofus `I18n/en.bin` (7-bit LEB128 offset index), and Wakfu `i18n_en.jar` / `gui.jar` / `bdata/*.jar`. No extracted files or proprietary strings were written to disk.

| Reference Cohort | Files Validated | Stored Bytes | REA 7.1.0 Container Receipt |
|---|---:|---:|---|
| Dofus 3 Unity `DofusContent/Content/Data/*.bundle` | 212 / 212 | 5,772,398 | Complete UnityFS v8 headers, flags `579`, exact declared size match |
| Dofus 3 Unity `StreamingAssets/.../{uielements,ornaments}_assets_all.bundle` | 2 / 2 | 40,861,328 | Complete UnityFS v8 headers (`17,694,665` B UI + `23,166,663` B ornaments) |
| Dofus 3 Unity `DofusContent/Content/I18n/en.bin` | 1 | 25,940,107 | `346,594` numeric text-ID offset pairs parsed in memory |
| Wakfu `contents/bdata/*.jar` | 114 / 114 | 27,001,064 | Single-volume ZIPs, `114` walked entries (`61,773,031` B uncompressed) |
| Wakfu `contents/i18n/*.jar` | 4 / 4 | 23,103,514 | Single-volume ZIPs, `8` entries (`159,526` EN keys across `130` content namespaces) |
| Wakfu `contents/gui_jar/gui.jar` | 1 / 1 | 729,719,492 | Single-volume ZIP, `22,940 / 22,940` walked central-directory entries |
| Wakfu `contents/data/data.jar` | 1 / 1 | 6,518 | Single-volume ZIP, `8` entries |

Forty-three Dofus 3 Unity `DataRoot` tables were parsed through their SerializedFile v22 type trees with exact end-of-object byte verification, alongside `ornaments_assets_all.bundle` (`179` ornament records, `1,544` sprites, `908` textures) and `uielements_assets_all.bundle` (`1,885` named visual-tree and style records). Prior Solvane REA findings from `ANKAMA_ITEMS_RARITIES_AND_PANOPLIES_REA_STUDY.md` (`21,881` items, `961` sets, `534` noncosmetic sets) are cross-referenced where relevant to the item/set join.

---

## 1. Main Story & Region-Unlock Quest Graph Architecture

### 1.1 Macro World Progression Topology (Starter Island -> Mainland Hub -> Unlockable Iconic Islands)

Both Dofus 3 Unity and Wakfu anchor world progression on a **four-tier concentric spatial ladder** backed by explicit data hierarchies (`WorldMaps: 42` -> `SuperAreas: 10` -> `Areas: 70` -> `SubAreas: 590` -> `Dungeons: 207` -> `Waypoints: 63` in Dofus 3 Unity; `1,479` territory labels and `447` instance labels in Wakfu).

| Progression Tier | Structural Role | Dofus 3 Unity Measured Pattern | Wakfu Measured Pattern | Why It Keeps Players Hooked |
|---|---|---|---|---|
| **Tier 0: Starter Sky Sanctuary** | Safe mechanical onboarding, first class/craft taste, first mini-dungeon | Tutorial (`cid=24`: `5` quests, Lv `1-2`) + Starter Island (`cid=19`: `24` quests, Lv `2-10`, `1` dungeon quest, `62.5%` chained, median `5` objectives/quest) | Onboarding island (`376` i18n beats: `107` tutorial, `86` cinematic, `76` combat, `28` ecosystem) | Teaches combat, gathering, crafting, and dungeon rooms inside one self-contained floating island before dropping the player into the continent. |
| **Tier 1: First Mainland City & Plains** | Social hub, Guild/Market intro, branching faction & dungeon tour hooks | Starter City (`cid=23`: `25` non-repeatable quests, Lv `1-130`, `2` dungeon quests, `52.0%` chained) + Early Continent (`cid=3`: `52` quests, Lv `12-40`, `78.8%` chained) | Mainland city hub + Nation quests (`332` nation arc beats, multi-chapter cinematics like `73` beats in Ch. 4) | Deliberately mixes low-level arrival quests with long-horizon hooks (level `1` to `130` in the same city) so the player returns home repeatedly as they grow. |
| **Tier 2: Unlockable Iconic Islands** | Distinct biome identity, gated sea/bridge voyage, escalating chapter arcs | **Alchemist Island (`cid=7`)**: `18` story quests (Lv `40-80`, `94.4%` chained, `2` dungeons). **Elemental Island (`cid=11`)**: `55` quests (Lv `30-200`, `96.4%` chained, `10` dungeons). **Ice Archipelago (`cid=27`)**: `175` story + `53` repeatable quests (Lv `50-200`, `54` dungeon quests, `73.1%` chained) | Multi-island & endgame mountain progression (`394` mountain arc beats, `657` mist-island arc beats) with dungeon steles (`118` stele keys) | Islands are visible on the World Atlas early, gated by an earned **Crossing Quest** (boat, bridge, icebreaker), and subdivide into 3 to 5 thematic sub-zones culminating in multi-tier dungeons. |
| **Tier 3: Primordial Relic & World Tour Spine** | Overarching mythic questline tying every region and dungeon together | `DofusProgressionsDataRoot`: **`31` overarching progression arcs** (`6` Primordial Relic spines spanning Lv `40-200`, `2` seasonal, `23` secondary arcs) + World Dungeon Tour (`cid=4`: `145` quests, `77` dungeon quests, `94.5%` chained) | Unified Quest/Achievement ledger (`content.62`: `3,311` entries; `928` dungeon/boss, `681` monster/family, `515` story/quest, `209` environmental/ecology, `132` stele/relic) | Turns disparate regional zones into one cohesive pilgrimage: every dungeon clear and regional chapter advances an account-visible relic tracker. |

### 1.2 Quantified Level-Band Density Ladder (Dofus 3 Unity)

Subareas, dungeons, and quests maintain steady density across every level bracket so the player never hits a "content desert" where only mindless mob grinding remains:

| Level Bracket | SubAreas (`n=563` leveled) | Dungeons (`n=207`) | Quests (`n=1,998`) | Structural Takeaway |
|---|---:|---:|---:|---|
| `Lv 1 - 20` | 105 | 3 | 595 | Heavy quest guidance (30% of all quests) and safe subareas while only 3 entry dungeons keep early complexity low. |
| `Lv 21 - 50` | 70 | 25 | 200 | Sharp dungeon ramp (8x more dungeons) as players transition from starter city into continental & first island arcs. |
| `Lv 51 - 80` | 38 | 11 | 153 | Focused mid-game islands where tight chains (`94%+` chained) replace open sandbox roaming. |
| `Lv 81 - 110` | 54 | 19 | 194 | Expansion of multi-zone unlockable islands (e.g., first chapters of frozen or elemental archipelagos). |
| `Lv 111 - 150` | 57 | 24 | 234 | Mid-high dungeon & primordial relic convergence. |
| `Lv 151 - 180` | 55 | 27 | 211 | Escalating dungeon mechanics & cross-region investigations. |
| `Lv 181 - 200` | 184 | 98 | 411 | Deep endgame tail (47% of all dungeons) built on multi-wing regional expansions. |

**Fast-Travel Density:** `63` Waypoints (`WaypointsDataRoot`) serve `70` Areas and `330` of `590` SubAreas (`associatedZaapMapId`), yielding roughly **1 Waypoint per Area** (every `5` to `8` subareas). Players walk across a region once to attune its Waypoint, then never waste ten minutes backtracking on foot for later quest arcs.

### 1.3 Quest Graph Topology, Objective Beat Mix & Gating Patterns

Measured across `44` QuestCategories (`median 24`, `p25 10`, `p75 41` quests/category), `1,998` Quests, `2,249` QuestSteps, `15,729` QuestObjectives, `18` QuestObjectiveTypes, and `6,735` QuestStepRewards:

1. **Compact Single-Step Quests, Rich Multi-Beat Arcs:**
   - **Steps per quest:** `median = 1`, `mean = 1.13`, `p90 = 1`, `max = 22`. Rather than burying 40 objectives inside one bloated quest entry, Dofus breaks a chapter into **short, gratifying quests** (`median 4` objectives per quest, `p25 = 3`, `p75 = 11`, `mean = 7.87`) chained into a Directed Acyclic Graph (DAG).
   - **High Chaining Rate (`Qf=` DAG):** **`1,024 / 1,998` quests (`51.3%`)** require at least one specific completed prior quest (`Qf=`/`QF=`), and **`1,169 / 1,998` (`58.5%`)** carry any quest-state criterion (`Qf`/`Qa`/`Qc`/`Qo`). Exact `Qf=` dependency edges total **`1,201`** across **`168` root chains**, with chain depths of **`p25 = 3`, `median = 6`, `p75 = 12`, `p90 = 26`, `max = 70`**.
   - **Diamond & Hub-and-Spoke Topology:** The graph contains **`45` branching hub quests** (`out-degree >= 3`) that fan out into parallel regional investigations, and **`85` convergence gate quests** (`in-degree >= 2`, up to `35` prerequisites for endgame primordial climaxes) that pull parallel threads back together before a dungeon boss or island unlock.
   - **Followable Navigation:** **`1,997 / 1,998` quests (`99.95%`)** have `followable = true`, and **`11,394 / 15,729` objectives (`72.4%`)** carry an explicit `mapId` (with `100%` carrying coordinate structs) for compass/atlas pinning.

2. **Objective Beat Mix (Why Quests Never Feel Like Pure "Kill 10 Boars" Errands):**
   - **Distinct objective types per quest:** `p25 = 2`, **`median = 3`**, `p75 = 4`, `p90 = 5`. A single quest almost never repeats one verb; it interleaves conversation, exploration, world interaction, and targeted combat.
   - Measured distribution across all `15,729` objectives:
     - **Scripted Interactive / Puzzle / Story Beats (`typeId=0`):** `5,833` (**`37.08%`**): bespoke triggers (inspecting a clue, solving a tile/dial puzzle, triggering a local cutscene, activating a world prop).
     - **NPC Dialogue & Social Beats (`typeId=1, 2, 9`):** `5,349` (**`34.00%`**): talking, questioning witnesses, returning findings to an NPC.
     - **Delivery / Supply / Craft Proof (`typeId=3, 12, 17`):** `2,619` (**`16.65%`**): bringing crafted or regional items (`2,510` deliver, `109` craft).
     - **Targeted Combat & Dungeon Encounters (`typeId=6, 14, 16`):** `1,021` (**`6.49%`**), where **`878 / 1,021` (`86.0%`)** of explicit combat objectives are **single-fight / tactical encounter checks** (`typeId=6, 16`) rather than grinding dozens of identical trash kills.
     - **Map / Landmark Exploration (`typeId=4, 5`):** `881` (**`5.60%`**): physically discovering a subarea, vista, or secret room.
     - **Escort Beats (`typeId=10`):** `26` (**`0.17%`**): used sparingly so they remain memorable rather than tedious.

3. **How Prerequisite Gating Shapes World Believability (`startCriterion`):**
   - `100%` of quests evaluate a structured criterion DSL (`PL` player level: `1,526` checks; `Qf` finished quest: `1,437`; `Qa` active quest: `813`; `Ad` calendar/daily: `390`; `Pr`/`Ps`/`Pa` class/sex/alignment: `893`; `PO` owned item/key: `120`; `PJ`/`Pj` profession level: `77`; `OA` achievement completed: `28`).
   - **Cohesive Side-Quest Rule (Dofus + Wakfu):** Side quests are NOT disconnected "bring me 5 hides" chores because they bind to **three coherence anchors**:
     1. **Shared Regional Achievement Meta-Node:** Completing all 4 to 6 side quests of a zone unlocks that zone's **Meta-Achievement**, which grants a regional **Title or Ornament** and feeds the **Island Convergence Gate**.
     2. **Local Profession & Ecology Integration:** In Wakfu, `209` achievement/quest entries tie directly to **Environmental Quests** (dynamic zone ecology events: protecting saplings, repelling invasions, restoring monster balance) so side activities visibly change the living biome.
     3. **Shared NPC Cast & Scaled Rewards:** Side quests reuse the same regional artisans, innkeepers, and wardens who appear in the main story, and `6,735` quest-step reward rows include `5,588` item grants, `194` emotes, and level-scaled currency (`kamasScaleWithPlayerLevel` on `683` repeatable/evergreen steps) so side stories stay worth doing at any level.

---

## 2. Encyclopedia & Lore Cross-Linking Schema

### 2.1 The Closed-Loop Curiosity Web

The secret behind Ankama's addictive world cohesion is **zero dead-end inspection**: every game entity (Monster, Family, SubArea, Dungeon, Item, Panoply, Recipe, Lore Document, Achievement, Quest) sits inside a **strongly connected foreign-key graph**. Clicking *any* node in the Bestiary, Inventory, Crafting Workshop, Atlas, or Successes ledger pulls the player one click deeper into another system.

```mermaid
flowchart LR
    SubArea["Zone / SubArea (590): level, monsters, harvestables, dungeonId"]
    Family["Monster Family (274): superRaceId, med 2 subareas"]
    Monster["Monster Species (5,205): grades(5), spells(3), drops(5), arch(306)"]
    Dungeon["Dungeon (207): boss(1), maps(5), key, achievements(5)"]
    Item["Item / Resource (21,881): drop sources, recipe, set, 96.4% flavor"]
    Recipe["Craft Recipe (4,768): job, ingredients, 97.3% bosses feed craft"]
    Set["Equipment Panoply (534): 495/534 share 1 family across all pieces"]
    Ach["Achievement / Success (2,857): Points, Boss Mats, Titles, Ornaments"]
    Lore["Lore Books & Signs (650 + 347) & Steles (118)"]

    SubArea <--> Monster
    SubArea <--> Dungeon
    Family <--> Monster
    Monster <--> Dungeon
    Monster --> Item
    Dungeon --> Ach
    Monster --> Ach
    Item <--> Recipe
    Recipe --> Set
    Item <--> Set
    SubArea -.-> Lore
    Dungeon -.-> Lore
    Ach --> Item
```

### 2.2 Verified Cross-Link Density Metrics

| Join Edge | Measured Coverage (Dofus 3 Unity / Wakfu) | Player Loop Created |
|---|---|---|
| **Monster -> Family (`race`)** | `5,205 / 5,205` (**`100.0%`**) across `273` active families & `36` super-races | Every single creature has a biological/cultural lineage, never a one-off orphan mob. |
| **Monster -> Habitat (`subareas`)** | `1,746` overworld/dungeon species; `median = 1` subarea per monster (`p75 = 2`), `median = 2` subareas per family | Players can click **Locate on Atlas** from the Bestiary and get an exact, non-noisy hunting ground. |
| **Boss -> Crafting Economy (`drops ∩ ingredients`)** | **`142 / 146` dungeon bosses (`97.3%`)** drop resources consumed directly by crafting recipes | Defeating a boss is never just XP; its unique resource is the centerpiece ingredient of its regional Panoply. |
| **Panoply -> Monster Family** | **`495 / 534` noncosmetic sets (`92.7%`)** share at least one monster family across **every single piece's recipe** (Wave 25R) | Wearing a regional set visually and mechanically tells the story of which biome and boss you conquered. |
| **Dungeon -> Achievements** | `207` dungeons carry `median = 5` dedicated achievements each (`p75 = 6`, `787` total dungeon achievements = **`43.4%` of all Success Points!**) | Each dungeon has built-in replay hooks: First Clear, Tactical Challenge A, Tactical Challenge B, Duo Clear, and Meta-Mastery. |
| **Dungeon Achievement -> Guaranteed Boss Loot** | `762` dungeon achievement reward rows grant **guaranteed boss/family resources** | Eliminates RNG burnout: completing a tactical dungeon challenge guarantees the rare boss mat needed to craft the Panoply. |
| **Item -> Flavor Lore** | Wakfu `content.15 ∩ content.16`: **`19,685 / 20,422` items (`96.4%`)** carry bespoke flavor text (`median 16 words`) | Even a common herb or crab claw carries one witty or evocative sentence grounding it in regional culture. |
| **Encyclopedia UI Integration** | Dofus `uielements_assets_all.bundle`: `9` Bestiary trees (up to `68,620` B), `6` Encyclopedia trees, `10` Book trees (`11,168` B), `2` Document trees, `5` Guide trees. Wakfu `gui.jar`: `411` Guide files (`393` illustrations), `169` illustrated `backgroundDisplay` plates, `120` `monstersFamily` emblems, `198` `bossIllustrations`, `1,264` `monsterIllustrations`. | Encyclopedia, Bestiary, Recipes, Zones, and Lore Books share a single visual grammar and clickable item/monster hyperlinks. |

---

## 3. Environmental Storytelling, Monster Family Coherence & Boss Identity

### 3.1 The Golden Monster Family Anatomy

Measuring all `131` dungeon-bearing monster families in Dofus 3 Unity and `469` family labels / `120` family emblems in Wakfu reveals a remarkably disciplined formula:

1. **Roster Size (`5 + 1 + Arch`):**
   - Dungeon-bearing families have **`p25 = 5`, `median = 5`, `mean = 5.6`, `p75 = 6`** regular non-boss, non-archmonster species, led by **`1` Dungeon Boss** (`m_flags` bit 2: `146/146`, `median = 1` boss per dungeon) and shadowed in the overworld by named **Archmonsters** (`306` `MonsterMiniBosses`, `m_flags` bit 3: `306/306`, spanning `74` core overworld families).
   - Every regular species carries **`median = 3` spells** (`p25 = 2`, `p75 = 3`, `mean = 2.82`) defining one crisp tactical role (rusher, ranged debuffer, protector, placer, summoner), while the family's **Dungeon Boss** carries **`median = 4` spells** (`mean = 4.28`) plus a signature invulnerability/phase rule that synthesizes the family's core gimmick!
   - **Boss HP Scaling:** Across `141` dungeon bosses compared to their own family's median regular monster HP, bosses scale at **`p25 = 2.67x`, `median = 3.05x`, `p75 = 3.94x`** regular monster HP.

2. **Elemental Coherence Without Mono-Element Spam (`251` Families, `4,727` Regular Monsters):**
   - Across all monsters globally, elemental resistance standard deviation is **`29.2%` to `30.6%`**.
   - Within a single monster family, median intra-family resistance standard deviation drops by half to **`12.7%` to `15.5%`**. That means a frost family genuinely feels resistant to frost/water and a root family shares an earth/nature profile.
   - **Crucial Anti-Stagnation Twist:** In **`207 / 251` families (`82.5%`)**, sibling species inside the *same* family intentionally vary their **primary elemental weakness** across at least two different elements! Result: a zone feels elementally coherent, yet a player or party cannot brainlessly spam one element through the entire dungeon.

3. **Environmental Storytelling Props (Books, Scrolls, Plaques, Signs, Steles):**
   - **Dofus 3 Unity `DocumentsDataRoot` (`650` lore documents across `6` `DocumentTypes`) + `SignsDataRoot` (`347` world signs on `340` maps):**
     - `100%` (`650 / 650`) display a thematic background parchment/stone/tablet art plate (`showBackgroundImage`), `26.5%` (`172 / 650`) carry an in-world **Author attribution** (`authorId`), and `21.1%` (`137 / 650`) carry a subtitle.
     - **Three distinct reading formats** prevent walls of text:
       - **Type 1 (`198` Multi-Page Lore Tomes, `behavior=2`):** `p25 = 365`, **`median = 609`**, `p75 = 960`, `p90 = 1,484` words, paginated with `<pagefeed>` tags (`1,334` page breaks across `198` tomes = **`~7.7` pages per book**, averaging **`80` to `100` words per page**). Ideal for Library bookshelves!
       - **Type 2 (`391` Scrolls, Letters & Field Notes, `behavior=1`):** `p25 = 73`, **`median = 124`**, `p75 = 178`, `p90 = 249` words, enriched with `117` inline `<img>` illustrations. Ideal for quest clues and dungeon journals!
       - **Type 3 (`13` Plaques / Wanted Posters, `behavior=1`):** **`median = 31` words** (`p25 = 30`, `p75 = 36`, `max = 52`). Ideal for wall inscriptions and bounty boards!
       - **Types 4-6 (`48` Visual Plates / Maps / Emblems, `behavior=0`):** Pure illustrated diagrams/maps with zero or minimal caption text.
   - **Wakfu Environmental Lore & Dungeon Steles:**
     - `content.67` (`1,057` lore pages/background plaques): `median = 77` words (`454` chars), `p90 = 130` words (`735` chars).
     - `content.124` + `content.125` (`385` paired illustrated lore cards): `median = 32` words (`179` chars).
     - **`stele.*` (`118` Dungeon Steles, `median = 16` words):** Physical carved stone steles placed inside dungeons! Players interact with a stele to read a 1-sentence mythic warning and optionally activate a **thematic combat modifier** in exchange for exclusive cosmetic/relic loot. This turns dungeon lore from passive text into an active risk/reward mechanic.

### 3.2 Measured Writing Budgets, Tone Calibration & Recurring Cast Architecture

| Content Surface | Dofus 3 Unity Measured Budget | Wakfu Measured Budget | Recommended Solvane Budget |
|---|---|---|---|
| **NPC Spoken Dialogue Beat** | `n=55,910`: `p25=14`, **`med=29`**, `p75=48`, `p90=65` words (`155` chars med, `3` sentences); **`99.8%`** mood-tagged (`messageNpcMoodId`) | `n=4,742`: **`med=33`**, `p90=67` words (`188` chars med) | **12 to 32 words** (1 to 2 crisp voiced sentences per beat; `<= 180` chars for voiced subtitles) |
| **Player Dialogue Reply** | Compact branch responses (`med 5` replies/NPC) | `n=11,979`: **`med=7`**, `p90=17` words (`37` chars med) | **3 to 10 words** (active verb or pointed question) |
| **Quest Step Journal Summary** | `n=2,249`: `p25=14`, **`med=24`**, `p75=33`, `p90=40` words (`133` chars med, `2` sentences) | `n=1,857`: **`med=24`**, `p90=59` words (`136` chars med) | **18 to 30 words** (2 sentences: narrative why + stakes) |
| **Actionable Objective / Success Line** | `n=2,842` (Achievements): **`med=8`**, `p90=15` words (`60` chars med, `1` sentence) | `n=8,051` (Objectives): **`med=6`**, `p90=10` words (`36` chars med) | **5 to 10 words** (1 verb, 1 target, zero ambiguity) |
| **Item / Gear Flavor Text** | Present across catalog; linked via `en.bin` | `n=19,907` (`96.4%` coverage): **`med=16`**, `p90=28` words (`89` chars med) | **10 to 20 words** (1 sensory micro-vignette per item/material) |
| **Dungeon Plaque / Stele** | Type 3 plaques: **`med=31` words** | Steles: **`med=16` words**; Lore cards: **`med=32` words** | **15 to 35 words** (1 mythic observation + 1 mechanical hint) |
| **Field Scroll / Letter** | Type 2 scrolls (`391`): **`med=124` words** (`p25=73`, `p75=178`) | Background plates (`1,057`): **`med=77` words** | **80 to 150 words** (single scrollable parchment page) |
| **Library Tome (Multi-Page)** | Type 1 books (`198`): **`med=609` words** (`~7.7` pages, `80-100` words/page) | Multi-page chronicles | **300 to 600 words** split into **4 to 6 pages** (`70-100` words/page) |

**Humor-vs-Drama Tone Ratio:**
- Across both games, NPC dialogue maintains vibrant conversational cadence (`37.1%` exclamation marks and `27.0%` question marks in Dofus; `40.5%` `!` and `36.5%` `?` in Wakfu).
- Lexical cue probes across `55,910` Dofus NPC messages and `4,742` Wakfu NPC messages measure a remarkably consistent **~1:2 humor-to-drama ratio** (`3.27%` overt humor/banter lexical cues vs `5.94%` mythic/dramatic cues in Dofus; `2.93%` vs `7.47%` in Wakfu; `1.81%` vs `4.12%` in Wakfu item descriptions). Serious world-shaking stakes stay grounded because local craftspeople, ferrymen, and guards joke about wet boots, stubborn beasts, and lunch bills. This matches Solvane's existing `LORE_STYLE_AND_CANON_GLOSSARY.md` voice ("Give the joke to the person with the wet boots") to perfection.

**Recurring Cast Structure (`2,217` Quest-Linked NPCs in Dofus 3 Unity):**
- **`122` Regional Hubs** appear in `>= 5` quests (`p90 = 3` quests/NPC, `max = 374` for daily calendar anchor), and **`8` Super-Hubs** anchor `>= 15` quests.
- **`247` Cross-Arc Recurring Characters (`11.1%`)** reappear across `>= 2` distinct quest categories/regions, with **`20` flagship characters** spanning **`4` to `7` regional arcs**. Players form genuine emotional continuity when an apprentice or ferryman from Act I shows up in Act II's frozen harbor with updated dialogue remembering Act I choices.

---

## 4. Dofus 3 Unity & Wakfu Gamification and Successes UX

### 4.1 Real-Time Notification & 1-Click Quick-Claim Success Chest Pattern

A major reason Dofus 3 Unity and Wakfu's Successes system feels irresistibly rewarding is **zero-friction gratification**: players are celebrated *in the moment* and can validate pending rewards in **one click** without losing their place in the world.

Measured UI & data architecture:
- **Dofus 3 Unity `NotificationsDataRoot` (`73` system notification definitions across `8` `typeId` channels, `33` persistent `cantBeClosed` alerts)** + **`uielements_assets_all.bundle`**:
  - `7` dedicated Notification UI trees (`max 7,536` B), `26` Reward trees (`max 23,136` B, containing `popup`, `tooltip`, `tab`, `item` templates), `8` dedicated **Chest** UI trees (`max 17,856` B), and `12` Achievement trees (`max 40,600` B, carrying `chest`, `reward`, `point`, `progress`, `checkbox`, `pin` structural markers).
- **Wakfu `i18n_en.jar` & `gui.jar`**:
  - Dedicated `notification.achievementReward` channel (`158` total notification keys), `71` chest keys, `104` reward keys, `591` achievement UI assets (`444` icons at `42x42`, `113` wide toast/banner plates at `752x206`, `15` compact strips at `303x48`), plus `26` reward chest/gift graphics.

**The Two-Beat Real-Time Claim Loop:**
1. **Beat 1 (Immediate Celebratory Toast):** The instant a server transaction commits an achievement unlock (mid-walk, on zone entry, on craft, or right after combat result), a **non-blocking gilded banner** slides in with the icon, title, `+N pts` badge, and a direct **Claim** button (auto-dismissing gently after `5.5s` without stealing movement/combat focus).
2. **Beat 2 (Persistent Glowing Quick-Claim Success Chest on HUD):** If the player is busy fighting or ignores the toast, a **Glowing Golden Success Chest button** appears directly on the main HUD beside `[U]` displaying a live numeric badge (e.g., `3` pending successes).
   - **Hovering** shows a compact tooltip listing pending XP, Sunmarks, Items, and Success Points waiting inside.
   - **1-Click** either opens a streamlined **Quick-Claim Chest Popover** with **"Claim All (`3`)"** at the top OR directly claims the queued rewards in one click with a crisp brass-seal stamp sound and floating `+XP / +Sunmarks / +Pts` feedback, requiring **zero digging through category trees inside `[U]`**!

### 4.2 Success Categories, Meta-Achievements & Point Economy (Dofus 3 Unity)

Measured across **`2,857` Achievements (`23,784` total points)**, **`138` Categories (`16` root categories)**, **`9,173` Objectives**, and **`6,704` Reward rows**:

| Root Category | Subcategories | Achievements | Total Points | % of Points | Primary Reward Role |
|---|---:|---:|---:|---:|---|
| **Dungeons** (`root=3`) | 6 | 787 | 10,320 | **43.4%** | `762` guaranteed boss resource grants, `12` ornaments, `2` titles |
| **Quests** (`root=8`) | 31 | 294 | 4,771 | **20.1%** | **`43` ornaments** (#1 source), `79` titles, `208` items, `8` emotes |
| **Monsters** (`root=25`) | 21 | 244 | 2,741 | **11.5%** | `158` family resource grants, `5` ornaments |
| **Events / Seasonal** (`root=9`) | 5 | 152 | 1,732 | **7.3%** | **`102` titles** (#1 source), `137` items, `8` ornaments |
| **Breeding / Mounts** (`root=5`) | 4 | 38 | 1,211 | **5.1%** | `4` ornaments, `1` title |
| **Exploration** (`root=6`) | 25 | 264 | 606 | **2.5%** | Low-friction early dopamine (`1-5` pts/zone), `1` ornament |
| **General / Meta Points** (`root=15`) | 0 | 42 | 491 | **2.1%** | **`25` Prestige Point-Ladder Ornaments**, milestone cosmetics/mounts |
| **Other / Endgame / Guild / Profs / Feats** | 36 | 1,036 | 1,912 | **8.0%** | Seasonal points track (`754` item steps), endgame titles/ornaments |

**Key Structural Laws:**
- **Standard Point Quanta:** `10` pts is the canonical workhorse (`1,169` rows), flanked by `1-5` pts (`427` quick exploration/onboarding wins), `20` pts (`348` harder challenges), `30-50` pts (`75` regional capstones), and `100` pts (`13` legendary feats).
- **20.6% Meta-Achievements (`589 / 2,857`):** Over one-fifth of all achievements bundle child achievements (`OA=id` appears `2,217` times!). Finishing all 4 quests or all 5 dungeon challenges in a region automatically pops a **Meta-Achievement Crown**, creating exhilarating double-pop chain reactions ("Complete Quest -> Pop Zone Meta -> Cross Points Ladder Tier -> Unlock New Ornament!").

### 4.3 The Success Points Progression Ladder (`Oa>` Milestones)

Inspecting all **`62` `Oa>` score milestones** in `AchievementObjectivesDataRoot` plus **`20` `ProgressingAchievementSeasons` (`553` steps)** exposes an exact pacing curve engineered to prevent dead zones:

1. **Early Sprint (`50` to `1,000` pts):** Rewards every **`50` to `100` points** (`50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 1,000`), with milestone bonus chests at `500` and `1,000` (`1-2` exclusive cosmetic/companion items).
2. **Mid-Game Cadence (`1,000` to `10,000` pts):** Steady rewards every **`250` points** (`1,250, 1,500, ... 10,000`), punctuated by major bonus milestones at `2,000` and `3,000` (and a playful secret milestone at `1,337`).
3. **10-Tier Prestige Ornament Ladder (`4,000` to `22,000` pts):** Every **`2,000` points** (`4k, 6k, 8k, 10k, 12k, 14k, 16k, 18k, 20k, 22k`) permanently unlocks the next visually escalating **Nameplate Ornament** tier, visible to every player in the world.
4. **Cosmetic Pacing Ratio (`ProgressingAchievementSteps`):** Across major multi-step ladders (`progressId=2`: `95` steps / `19` cosmetic; `progressId=3`: `80` steps / `20` cosmetic; `progressId=4,5`: `69` steps / `18` cosmetic), exclusive cosmetics fire every **4 to 5 steps (`20%` to `26%` of tiers)** while intermediate steps deliver useful currency/consumables/tokens.

### 4.4 Prestige Identity Stack: Titles, 5-Piece Nameplate Ornaments & 3D Hero Auras

| Prestige Layer | Dofus 3 Unity / Wakfu Measured Schema | Visual & Social Impact in World |
|---|---|---|
| **1. Unique Titles** | Dofus: **`566` titles** across **`11` categories** (`nameMaleId`, `nameFemaleId`, `visible`, `categoryId`; `108` from achievements). Wakfu: **`946` title entries** (`content.34`, `med 3` words / `18` chars). | Displayed directly beneath or alongside the hero's name; signals specific feats (dungeon slayer, archmonster hunter, scholar, island pioneer). |
| **2. Nameplate Ornaments (`Ornements`)** | Dofus `OrnamentsDataRoot`: **`174` ornaments** (`174` unique `assetId`s; `118` from achievements). `ornaments_assets_all.bundle` (`179` MonoBehaviours, `1,544` sprites = **`~8.6` sprites/ornament**) uses a **5-Piece Modular Composable Schema**: `m_backgroundPath` + `m_backgroundPadding` (9-slice stretchable ribbon) + 4 independently anchored cardinal crests (`m_topElement`, `m_bottomElement`, `m_leftElement`, `m_rightElement`) + per-element color tint flags (`m_*Colorable`) + optional prestige shimmer (`m_isAnimated`, `m_animationStartDelay`, `m_animationDuration`). | Frames the character's Name + Title in the open world and guild hall! Because the backing stretches via padding while the 4 crests anchor cleanly to edges, any name length looks handcrafted and balanced. |
| **3. Visual 3D Hero Auras** | Dofus `EmoticonsDataRoot` (`327` entries): **`28` dedicated `aura=true` visual auras**, **`28 / 28` (`100%`) `allowOnMount=true`**! Plus `59` `HaloShape` ground/ring definitions and `39` bespoke idle stances (`IdlesDataRoot`). Wakfu also pairs persistent achievement/relic auras with `icons/emotes` (`314`) and ground VFX. | Persistent, toggleable visual prestige around the 3D hero (floating petals, harmonic brass rings, frost motes, elemental sigils) that remains visible while standing, walking, or mounted, with zero pay-to-win stats and 100% earned swagger. |
| **4. Exclusive Skins & Cosmetics** | Dofus: `194` `AppearancesDataRoot` presets, `76` `VeteranRewards`, `427` cosmetic sets (Wave 25R). Wakfu: `66` cosmetic UI keys, `14` costume keys. | Earned via regional meta-achievements, high Success Point thresholds, and Dungeon Stele challenges, driving long-term collection without breaking combat balance. |

---

## 5. Actionable Solvane Upgrade Blueprint

Every recommendation below maps directly onto Solvane's live architecture (`docs/lore/`, `crates/server-db/src/achievements.rs`, `crates/server-zone/src/quests/`, `crates/server-zone/src/auth_http/discovery.rs`, `crates/client-web/static/js/ui/`, and `ADR-0036` Grand Guild Hall) while honoring Solvane's strict guardrails (`0` WASM bytes for UI/Grimoire/Ornaments, `<= 768 KiB` raw optimized WASM ceiling, SQLite WAL `DbReactor` authority, deterministic `sim-core`, and EN/FR/ES/PT/JA locale parity).

### 5.1 Master Lore Bible Reconciliation (`docs/lore/`)

An audit of Solvane's repository found a minor canon drift between `docs/lore/SOLVANE_LORE_BIBLE.md` (which names expansion horizons *Mistveil Atoll*, *Cinderreach*, and *The Crown Spire*) and live server code in `crates/server-zone/src/auth_http/discovery.rs` + `WAVE_28` (which publish `vaelen_koi`, `coralis`, `rimehold`, and `chorus_rift` on the World Atlas). **Fix this canon seam now** in `SOLVANE_LORE_BIBLE.md` and `LORE_STYLE_AND_CANON_GLOSSARY.md` by establishing one unified geographic + Shard mapping:

| Live `zone_id` (`discovery.rs`) | Canonical Atlas Name & Subtitle | Level Band | Resonant Shard & Element | Guardian Faction | Monster Family (`5 + 1 Boss + Arch`) |
|---|---|---:|---|---|---|
| `dawnbreak` | **Dawnbreak Isle** (Sky Sanctuary) | `Lv 1 - 15` | Shard I keel (*Dawn-Clapper*, Solar) | Elder Bellkeeper & Cloister | Sun-Meadow Kin, Hollow Bell-Echoes (`Latchback`) |
| `valdoria` | **Valdoria** (Sun-Sanctuary of Living Runes) | `Lv 15 - 25` | Shard I resonance (*Sunken Belfry*) | Span Watch | Clockwork Belfry Wardens (`Bell-Archon`) |
| `solmere` | **Solmere** (Drowned Abbey & Tidal Causeways) | `Lv 25 - 35` | Shard II (*Tide-Rim*, Tide) | Sounding Houses | Salt-Reef Lurkers (`Drowned Bell-Crypt` Vault) |
| `aethelwood` | **Aethelwood** (Amber-Root Canopy & Monoliths) | `Lv 35 - 45` | Shard III (*Root-Crown*, Root) | Graft Assembly | Briar-Thorn Brood (`Hollow Canopy Spire` Vault) |
| `vaelen_koi` | **Four-Lantern Isles** (*Vaelen-Koi*, Mist-Peak Sanctuary) | `Lv 30 - 45` | Shard IV lead (*Gale-Tongue*, Gale + 4 Currents) | Kite Census & Lantern Wardens | **Four-Lantern Ink-Spirits** (4 elemental shrines + Ink-Caligrapher Boss) |
| `coralis` | **Coralis Canopy** (*Mistveil Reef*, Glass Alchemist Isle) | `Lv 45 - 65` | Shard IV seat (*Gale-Tongue* Observatory) | Kite Census & Reef Alchemists | **Singing-Reef Alchimeras** (Unlocks Build Respec Rite) |
| `rimehold` | **Frostspire Archipelago** (*Rimehold*, Glacier Harbor & Cinderreach Vents) | `Lv 65 - 110` | Shard V (*Ember-Core*, Solar in Root under eternal frost) | Last Kiln & Icebreaker Watch | **Frost-Bound Gearwolves** & **Glacier Kiln-Walkers** (3-chapter island + 3 dungeons!) |
| `chorus_rift` | **Chorus Rift** (*The Crown Spire*, Fractured Sky Dimension) | `Lv 110 - 200` | Shard VI (*Quiet-Heart*, All 4 Currents) | Still Choir | Primordial Echo Choirs (Endgame Mythic Tiers) |

**Why This Works:** Zero breaking changes to live `zone_id` keys (`vaelen_koi`, `coralis`, `rimehold`, `chorus_rift`), 100% preservation of every faction and Resonant Shard in `SOLVANE_LORE_BIBLE.md`, and seamless narrative fusion where **Frostspire Archipelago (`rimehold`)** marries the frozen harbor trapped since Age III with the **Last Kiln** geothermal basalt foundries fighting to keep the glacier from claiming the last warm bell!

### 5.2 Act I -> Act II Quest Graph Blueprint (Four-Lantern Isles & Frostspire Archipelago)

Apply Dofus 3 Unity's verified **Hub-and-Spoke + Convergence Gate DAG** (`>= 70%` chained, `median 4-5` objectives/quest, `>= 3` distinct beat types/quest, `<= 10%` pure grind) and Wakfu's **Dungeon Steles + Environmental Ecology Events** to Solvane's quest progression:

1. **Act I Polish (`Q0.1..Q3.1`, Dawnbreak -> Valdoria -> Solmere -> Aethelwood):**
   - Solvane already has `16` well-authored quests in `crates/server-zone/src/quests/` (`chapter0.rs` + `mainland.rs` + `errands.rs`).
   - **Upgrade 1 (Meta-Achievement & Relic Tracker):** Add an explicit **Six Shards Progression Ledger** (mirroring `DofusProgressionsDataRoot`, `6` primordial rows) inside `[J]` Chronicles so players always see their macro pilgrimage from Act I (*Dawn-Clapper*) into Act II (*Tide-Rim*, *Root-Crown*, *Four-Lantern Isles*, *Frostspire Archipelago*).
   - **Upgrade 2 (Recurring Cast Continuity):** Carry `3` Act I faces directly into Act II hubs: the **Ferrymaster** captains the Four-Lantern mist crossing, the **Bridge-Keeper's apprentice** joins the Icebreaker hull inspection for Frostspire, and the **Grove Archivist** sends field letters to the Grand Guild Hall Library!

2. **Act II-A: Four-Lantern Isles (`vaelen_koi`, Lv 30 - 45) | Elemental Mastery & Ink-Spirit Arc:**
   - **Structure:** `1` **Crossing Unlock Quest** (*Bridge of Four Lanterns*, gated on `Q1.3` + Tide-Cantor dialogue, playing a 3-second mist-bridge voyage cinematic) -> **`4` parallel Elemental Shrine Sub-Chapters** (branching hub with `out-degree = 4`: Solar Lantern, Tide Lantern, Gale Lantern, Root Lantern, `3` short quests each = `12` quests, `4` objectives/quest mixing shrine puzzles, local artisan banter, ink-spirit single fights, and calligraphy plaque rubbings) -> **`1` Convergence Gate Quest** (*The Unwritten Fifth Stroke*, `in-degree = 4` requiring all 4 Lantern Seals) -> **`1` 3-Room Story Dungeon** (*Pagoda of the Four Winds*, introducing **3 optional Dungeon Steles** inside Room 1/2/3 that add elemental terrain twists for guaranteed Four-Lantern Panoply mats and an exclusive **Ink-Brush Aura**!).
   - **Total:** `14` main/sub-chapter quests + `4` regional citizen side quests (bundled into the *Lantern-Keeper* Meta-Achievement -> unlocks the **Four-Lantern Nameplate Ornament**).

3. **Act II-B: Frostspire Archipelago (`rimehold`, Lv 65 - 110) | Multi-Chapter Frozen Island Arc:**
   - Modeled structurally on Dofus 3 Unity's flagship multi-chapter ice archipelago (`cid=27`: high chaining `73%`, compact `4`-objective quests, escalating sub-zones, rich dungeon ladder) fused with Solvane's **Last Kiln** lore:
   - **Crossing Unlock Quest (*The Brass Icebreaker*):** Requires forging a *Solar-Core Hull Plate* (connecting Professions directly to exploration!) and sailing from Valdoria Harbor through cracking sea ice (`Voyage Cinematic`).
   - **3 Escalating Island Chapters (each `6` main quests + `3` cohesive citizen side quests + `1` 3-room Dungeon = `27` quests, `3` Dungeons):**
     - **Chapter II.1 (Lantern Harbor & Frozen Pine Ridge, `Lv 65 - 80`):** Thaw the harbor beacon, broker a fuel truce between stranded fishermen and the Last Kiln furnace tenders, clear **Dungeon I: The Frozen Slipway** (Boss: *Rime-Keel Leviathan*, `Frost-Bound Gearwolves` family).
     - **Chapter II.2 (Geothermal Ash-Vents & Walking Foundries, `Lv 80 - 95`):** Repair a walking basalt furnace's iron shoes, solve a thermal pressure valve puzzle, stop frozen gear-hounds from extinguishing the town's boiler, clear **Dungeon II: Kiln of the Nine Bells** (Boss: *Furnace-Matron Cinderbell*, dropping materials for the *Rimehold Icebreaker Panoply*).
     - **Chapter II.3 (Glacier Citadel, `Lv 95 - 110`):** Convergence Gate requiring Chapters II.1 + II.2 + `2` Last Kiln citizen quests; uncover why the Age III Hold froze the fjord's tide; clear **Dungeon III: The Still Glacier Spire** (Boss: *Archivist of Zero Degrees*, unlocking **Shard V: Ember-Core** resonance + **Frostspire Crown Ornament** + **Frost-Ember 3D Aura**!).
   - **Monster Family Coherence Mandate for Every New Zone:**
     - Author **`5` regular species + `1` Dungeon Boss (`~3.0x` family median HP, `4` spells) + `1` named Archmonster** per family.
     - Share one thematic elemental resistance signature across the family, but give at least **`2` distinct primary elemental weaknesses** across sibling species (matching the `82.5%` Dofus anti-mono-element rule).
     - Link **`100%` of bosses** to at least `2` regional Panoply recipes, and grant **guaranteed boss resource drops** on the dungeon's First Clear & Tactical Challenge Successes.

### 5.3 In-Game Encyclopedia (`[B]`) Upgrade: 5-Tab Zero-Dead-End Cross-Linking

Solvane's `crates/server-zone/src/auth_http/discovery.rs` and `crates/client-web/static/js/ui/encyclopedia.js` + `bestiary.js` already deliver 4 tabs (`Bestiary`, `Items & Panoplies`, `Professions & Recipes`, `Zones & Dungeons`) with Monster -> Item clicks and Locate on Atlas! Upgrade `[B]` into a complete **5-Tab Closed-Loop Web** (`0` extra WASM bytes):

| Tab | New Cross-Links & Features to Add (`discovery.rs` + `encyclopedia.js`) |
|---|---|
| **1. Bestiary** | Add **Family Mastery Strip** (`3/5 species defeated` + direct jump to `[U]` Family Success), **Habitat Sub-District Chips** (clickable to Tab 4 Zone), **Crafted Panoplies Powered by This Monster** (reverse join: `monster.drops -> recipe.ingredients -> panoply`), and **Related Lore Grimoire Entries** (clickable to Tab 5!). |
| **2. Items & Panoplies** | Make every source badge clickable! Clicking a monster drop opens Tab 1 focused on that monster; clicking a profession badge opens Tab 3 focused on that recipe; clicking a Panoply opens a **Full Set Breakdown Card** showing all pieces, `2pc/3pc/4pc` bonuses, missing pieces, and **1-Click Full-Set 3D Paperdoll Preview**. Ensure **`100%` of items** carry a `10-20` word sensory flavor line (`desc`). |
| **3. Professions & Recipes** | Make every ingredient chip clickable (jumps to Tab 2 Item or Tab 1 Drop Monster) and add a **Locate Station** button (`atlas.locate`) + **"Craftable Now"** inventory filter. |
| **4. Zones & Dungeons** | Add **Zone Completion Progress Bar** (`Exploration + Quests + Bestiary + Lore Tomes`), clickable **Resident Families** (jumps to Tab 1 filtered by zone), clickable **Regional Panoplies** (jumps to Tab 2), **Dungeon Stele Modifiers Preview**, and **Unlock Quest Tracker Jump** (`[J]` Chronicles). |
| **5. Lore Grimoire *(NEW Tab)*** | Unified reader for all discovered **Tomes (`300-600` words, paginated 4-6 pages)**, **Field Scrolls (`80-150` words)**, **Dungeon Plaques/Steles (`15-35` words)**, and **Faction Dossiers**. Undiscovered entries show a **sealed wax silhouette + subtle discovery hint** (e.g., *"Shelved in the Grand Guild Hall Library, West Wing"* or *"Carved beside the Dry Wheel in the Sunken Belfry"*). Reading a world tome or plaque permanently unlocks it in Tab 5 and awards Exploration/Scholar Success progress! |

### 5.4 Grand Guild Hall Library (`ShrineInterior` West Wing, `ADR-0036`)

`ADR-0036` already built the physical **Grand Guild Hall** (`26 x 22 m`, `ShrineInterior`) with an open **West Wing Library** (`(-9750, 1250, 0)` mm) flanking the central Map Table! Turn that physical library into the living heart of Solvane's lore and encyclopedia:

1. **4 Interactive Physical Library Stations (Reusing Existing `openWorldSite` + Story Reach `3.0 m`):**
   - **The Broken Chorus Lectern (Center West Arch):** Opens the paginated **Master Chronicle Tomes** (Age I Twin Mallets, Age II Chorus of Eight, Age III The Stillness, Age IV Waking Tide) directly in the **Lore Grimoire Reader** modal (`typeId=1` paginated book styling: warm parchment spread, `80-100` words/page, Next/Prev page flip, brass bookmark ribbon).
   - **Shelf of the Six Orders (North Library Stack):** 6 physical bound codices (one per playable Sun-Ink Order, plus 2 locked brass clasps for reserved Orders 5 *Chronoseer* & 7 *Oathbroker*!) teaching Order origin anecdotes and LP visual rituals.
   - **Frontier Expedition Desk (South Library Table):** Houses illustrated **Act II Field Scrolls** (`typeId=2`, `100-140` words with parchment map sketches) teasing **Four-Lantern Isles** (mist-ink charts from the Kite Census) and **Frostspire Archipelago** (warm iron-shoe sketches from the Last Kiln) so players physically discover Act II hooks inside the Guild Hall!
   - **The Cloister Archivist's Archive Ledger (NPC / Board):** Offers repeatable **Scholar Recovery Errands** ("Recover 3 faded rubbings from Solmere's Drowned Abbey / Aethelwood's Watchtower") that physically fill empty bookshelves in the Guild Hall and unlock the **Grand Archivist Title & Brass Quill Ornament**!
2. **Data Contract (`crates/server-zone/src/lore_books.rs` + `GET /api/encyclopedia`):**
   - Publish `lore_documents: Vec<LoreDocument>` inside `/api/encyclopedia` with `{ id, doc_type: "tome"|"scroll"|"plaque", region_id, title_key, author_key, unlock_milestone, pages: [i18n_keys], related_monster_ids, related_zone_id, related_quest_id }`.
   - Zero WASM bytes added; the book reader is pure HTML/CSS/JS inside `crates/client-web/static/js/ui/grimoire.js` (`< 350` lines), triggered either from `[B]` Tab 5 or by pressing `E`/`F` at a physical Guild Hall bookshelf or dungeon stele!

### 5.5 Gamification & Successes UX Overhaul (`[U]`, Quick-Claim Chest, Ornaments & 3D Auras)

Solvane already has a clean server-authoritative foundation in `crates/server-db/src/achievements.rs` (`23` successes, `470` pts, `claim_achievement`, `set_active_title`), `crates/server-zone/src/auth_http/discovery.rs`, and `crates/client-web/static/js/ui/achievements.js` (`Claim All` inside `[U]`). Right now, however, `#success-toast` lives **inside `#achievements-modal`** (so players never see real-time unlocks while playing!) and there is no HUD Quick-Claim Chest, no Points Ladder, no Nameplate Ornaments, and no 3D Hero Auras.

Upgrade this into a flagship engagement loop with **five tightly scoped components**:

#### Component A: Real-Time World Success Unlocked Toast (`0` WASM bytes)
- Move/add a dedicated **global world toast** (`#world-success-toast`, top-center below the zone banner, `z-index` above world canvas, `pointer-events: auto` only on its action button, hidden during active spell targeting) fed by a lightweight `unlocked_successes: Vec<String>` delta field in `BattleResult` / `QuestSettle` / `CraftResult` / `Milestone` HTTP responses (plus an initial login reconciliation check against `GET /api/achievements`).
- **Presentation:** `48 px` gilded brass medal + category icon + **"Success Unlocked!"** eyebrow + Success Name + `+N pts` pill + **`Claim` 1-click wax-seal button**!
- **Audio & Motion:** Plays one crisp gilded chime (`ui_success_unlock`), slides in over `260 ms` (`prefers-reduced-motion`: instant fade), stays `5.5 s`, and clicking **Claim** immediately fires `POST /api/achievements/claim` and updates the wallet/XP bar live without ever opening `[U]`!

#### Component B: Glowing Golden Quick-Claim Success Chest HUD Button (`0` WASM bytes)
- Dock a compact **Golden Success Chest button** (`#quick-claim-chest`) directly above or beside the `[U]` trophy button on `#mmorpg-dock` (`crates/client-web/index.html`) whenever `unclaimedCount > 0` (completely hidden when `0` so the HUD stays pristine!).
- **Visual Craft:** Ornate brass chest SVG with a warm radial saffron glow (`#f6d18b`), gentle breathing shimmer (disabled under `prefers-reduced-motion`), and a crisp circular crimson-and-gold counter badge (`3`).
- **Interaction:**
  - **Primary Click:** Immediately invokes Solvane's existing atomic sequential `Claim All` queue (`achievements.js`), or if `unclaimedCount >= 2`, opens a sleek `320 px` **Quick-Claim Chest Popover** anchored right above the chest listing each pending success's reward icons (`+140 XP · +70 Sunmarks · +35 pts · Title: Chimebreaker`) with one giant convex gold **`Claim All (3)`** bar!
  - **Double-Click / Retry Safety:** Reuses the exact `newly_claimed` server receipt contract and character request queue so double-clicking or disconnecting mid-batch can never duplicate XP, Sunmarks, or items.

#### Component C: Solvane Success Points Progression Ladder (`server-db/src/achievements.rs`)
Expand `ACHIEVEMENTS` from `23` rows (`470` pts) toward **`75+` rows (`1,800+` pts across Act I + Act II)** including **Regional Meta-Achievements** (`20%` of catalog, e.g., *Master of Dawnbreak*, *Valdoria Vanguard*, *Four-Lantern Pilgrim*, *Icebreaker of Rimehold*), and add a declarative **`POINTS_LADDER`** table in `crates/server-db/src/achievements.rs` evaluated automatically inside `achievement_ledger()` and `claim_achievement()`:

| Cumulative Success Points | Unlock Type | Canonical Solvane Reward (100% Original) | Visual / World Presence |
|---:|---|---|---|
| `50 pts` | **Title** | *Bell-Listener* | Displayed under hero nameplate |
| `100 pts` | **Nameplate Ornament I** | *Initiate Brass Ribbon* | Simple brushed brass scroll framing name |
| `200 pts` | **Cosmetic Cloak Skin** | *Sun-Ink Apprentice Shawl* | Unlocked in Wardrobe / Appearance tab |
| `350 pts` | **Nameplate Ornament II** | *Valdoria Span Crest* | Twin-mallet side wings + sunlit top keystone |
| `500 pts` | **Visual 3D Hero Aura I** | *Chime-Ring Halo* | Subtle rotating golden harmonic ring at hero's feet (works on mount!) |
| `750 pts` | **Nameplate Ornament III** | *Tide & Root Laurel* | Emerald pearl drops + curling golden vine wings |
| `1,000 pts` | **Title + Exclusive Skin** | *Keeper of the Chorus* + *Gilded Bell-Hammer Skin* | Prestige weapon cosmetic override |
| `1,250 pts` | **Nameplate Ornament IV** | *Four-Lantern Filigree* | Glowing 4-current elemental corner lanterns (animated subtle pulse!) |
| `1,500 pts` | **Visual 3D Hero Aura II** | *Solar-Tide Constellation* | Orbiting warm saffron & cyan starlight motes around shoulders (works on mount!) |
| `2,000 pts` | **Nameplate Ornament V** | *Frostspire Glacier Crown* | Crystalline ice-and-amber filigree with animated frost shimmer |
| `2,500 pts` | **Visual 3D Hero Aura III** | *Resonant Bell-Chorus* | Ascending golden chime ripples + translucent fractured brass halo |

*(Plus direct regional Meta-Achievement grants: e.g., clearing Belfry Tier 3 + Challenges grants Ornament **Archon's Pendulum**, defeating all 5 Act I Archmonsters grants Title **Gilded Hunter** + **Golden Overtones Aura**, and filling 100% of the Grand Guild Hall Library grants Title **Grand Archivist** + **Wax-Seal Quill Ornament**!)*

#### Component D: 5-Piece Composable SVG/CSS Nameplate Ornaments (`0` WASM bytes)
Mirroring Dofus 3 Unity's measured 5-piece `Ornaments` architecture (`m_backgroundPath` + `m_backgroundPadding` + `top/bottom/left/right` anchored crests + `m_isAnimated`), render character ornaments in Solvane's world overlay (`crates/client-web/static/js/ui/nameplates.js` + `static/css/plates.css`) as a crisp lightweight DOM/SVG frame projected above the hero:

```text
           [ Top Crest SVG (anchored top-center, e.g. Bell / Lantern / Crown) ]
 [ Left Wing SVG ]  [ 9-Slice Stretchable Enamel+Brass Ribbon: Hero Name ]  [ Right Wing SVG ]
                    [ Optional Subtitle Row: << Equipped Title >>        ]
           [ Bottom Pendant SVG (anchored bottom-center, e.g. Gem / Seal)     ]
```

- **Server Persistence:** Add `active_ornament TEXT` and `active_aura TEXT` columns alongside existing `active_title TEXT` on `characters` in SQLite (`crates/server-db/src/schema.rs`), validated via the exact same owner-checked + unlocked-claim savepoint pattern as `set_active_title` (`POST /api/character/cosmetics`), and broadcast as compact `u8` ornament/aura IDs (`0` = none, `1..255`) in the multiplayer room presence snapshot (`2` bytes per peer!).
- **Readability Guardrail:** Automatically collapse ornaments to a clean compact tactical HP/Guard bar during active combat (`body.combat`) so tactical grid sightlines stay 100% crisp, and show full ornate Name + Title + Ornament out of combat (overworld, Dawnbreak, Guild Hall, dungeons between rooms).

#### Component E: Visual 3D Hero Auras (Mounted & On-Foot Compatible)
- Mirroring Dofus 3 Unity's `28 / 28` `allowOnMount=true` aura rule, anchor the 3D Hero Aura directly to the character's root world position `(x, ground_y + 0.04, z)` (and a secondary shoulder/halo offset when mounted) so it moves seamlessly whether walking or riding a mount (`ADR-0033`).
- **Lean Rendering Budget:** Implement 3D Auras using one lightweight shared additive ring/mote draw call in the existing WebGPU (`WGSL`) and WebGL2 (`GLSL`) particle/ground-ring pipeline driven by a single `u8` `aura_id` passed per hero (`<= 1.2 KiB` raw optimized WASM delta, well under the `768 KiB` cap in `ratchets.toml`). Respect `prefers-reduced-motion` by displaying a calm static luminance halo instead of orbiting particles.

---

## 6. Phased Delivery & Verification Roadmap

| Phase | Scope & Primary Files | WASM Budget | Mandatory Exit Evidence |
|---|---|---:|---|
| **Phase 1: Quick-Claim Chest, Live Toast & Points Ladder** | `server-db/src/achievements.rs` (`POINTS_LADDER`, `active_ornament`, `active_aura`), `server-zone/src/auth_http/discovery.rs` (`POST /api/character/cosmetics`), `client-web/index.html` (`#quick-claim-chest`), `ui/achievements.js`, `ui/hud.js`, `static/css/plates.css` (5-piece SVG Ornaments) | **0 B** | Double-claim idempotency test, reconnect mid-batch Claim All test, locked ornament/title rejection (`409`), live HUD toast + chest hide-at-zero Playwright & `successes_test.mjs` verification, EN/FR/ES/PT/JA locale parity |
| **Phase 2: 5-Tab Encyclopedia + Grand Guild Hall Library** | `server-zone/src/lore_books.rs`, `auth_http/discovery.rs` (`lore_documents`, reverse monster->panoply join), `ui/encyclopedia.js`, `ui/bestiary.js`, `ui/grimoire.js`, Guild Hall west-wing interactive stands (`ADR-0036`) | **0 B** | Every Bestiary/Item/Recipe/Zone/Grimoire hyperlink verified clickable with zero dead ends; walk-reach audit proving all 4 Guild Hall library stations are reachable from entrance (`world_room/tests/mainland/audit.rs`) |
| **Phase 3: Canon Bible Unification + Act II Quest DAG** | `docs/lore/SOLVANE_LORE_BIBLE.md`, `LORE_STYLE_AND_CANON_GLOSSARY.md`, `server-zone/src/quests/` (Act II Four-Lantern Isles & Frostspire Archipelago registries + Dungeon Steles + Six Shards tracker) | **0 B** | Graph acyclicity test (`Qf=` DAG has 0 cycles), all objectives reachable, every family passes `5 + 1 Boss + Arch` & `>= 2` weakness check, `just pr-ready` green |
| **Phase 4: Visual 3D Hero Auras (WebGPU + WebGL2)** | `crates/client-web/src/render3d/` shared aura ring/mote shader + `aura_id` byte in presence snapshot | **<= 1.2 KiB** | Measured raw post-`wasm-opt -Oz` delta below `1.5 KiB` and total WASM `<= 768 KiB`; live WebGPU + WebGL2 visual QA on foot and mounted (`ADR-0033`), calm fallback under reduced motion |
