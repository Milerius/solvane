# Round 1 Writers' Room Memo | Seat 2: Narrative-Systems, Encyclopedia Cross-Linking & Gamification Audit

**Author:** Seat 2 (Gemini Neon | REA Narrative-Systems, Encyclopedia Cross-Linking & Gamification Director)
**Roundtable:** Solvane Master Lore Bible v1 -> v2 Elevation (with Seat 1 Claude Opus 5.6 & Seat 3 Codex gpt-6.3-astra)
**Audited Corpus:** `docs/lore/00_SOLVANE_UNIVERSE_BIBLE.md` through `05_LORE_TO_GAME_INTEGRATION_GUIDE.md` against `ANKAMA_LORE_QUEST_COHERENCE_AND_ENCYCLOPEDIA_REA_STUDY.md` (REA 7.1.0 benchmarks) and live server/client contracts (`monsters.toml`, `drops.toml`, `species.rs`, `registry.rs`, `family.rs`, `achievements.rs`, `discovery.rs`, `chapter0.rs`, `mainland.rs`, `errands.rs`, `encyclopedia.js`, `bestiary.js`).

---

## Executive Verdict: Brilliant Literary Soul, Unwired MMO Skeleton

Codex's v1 Master Lore Bible has rare literary craft. The cabbage test, bronze grain physics, Merren and Pell's tragedy, the turncup Undershore twist, the `TURN THE PAGE OVER` 15-leaf acrostic, the 64 civic hearing outcomes, and the "wet boots" kitchen-table wit give Solvane an unmistakable voice that stands shoulder to shoulder with the best fantasy worlds ever written. **Keep that soul untouched.**

Audited through our clean-room REA 7.1.0 structural benchmarks (Dofus 3 Unity + Wakfu) and joined directly against live Solvane server data, however, v1 currently behaves like an **anthology of linked short stories** rather than a **self-reinforcing MMORPG progression loop**. Four structural cracks stand out immediately:

1. **Canon Geography Split & Act II-V Quest-Graph Collapse:** Volumes 3 and 4 split Solvane's live 8-zone Atlas (`discovery.rs`) into 12 overlapping destinations (`vaelen_koi` vs `four_lantern`, `frostspire` vs `rimehold`, plus unmapped `cinderreach`, `mistveil`, `crown_spire`) while leaving Acts II-V as continuous prose essays rather than atomic `1-step / 4-objective / 3-verb` DAG quest cards with regional convergence gates.
2. **Broken Monster Families & Leaky Boss-to-Craft Loop:** Zero of the 9 monster families satisfy the REA golden formula (`5` species + `1` Boss at `~3.05x` HP + `1` Archmonster, `>= 2` elemental weakness split across siblings, `100%` closed Boss-drop -> Panoply recipe + Dungeon Achievement guaranteed boss mat). Worse, `11 / 17` live species have empty drop tables, two Act I families have `100%` mono-element weakness collisions, and Acts III-V introduce three boss panoplies with zero monster families behind them.
3. **Encyclopedia Dead Ends & Missing Tab 5 (`Lore Grimoire`):** Volume 5 leaves `[B]` at 4 tabs, keeps drop sources, recipe ingredients, monster zones, and dungeon cards as static non-clickable `<span>` text in `encyclopedia.js` / `bestiary.js`, omits Dungeon Steles, and limits the Grand Guild Hall Library to 15 micro-leaves (`35-55` words) without paginated Chronicle Tomes (`300-600` words) or Frontier Scrolls (`80-150` words).
4. **Total Absence of Gamification, Successes & Prestige Identity:** Across all 6 volumes, Solvane's Successes ledger (`[U]`), Points Progression Ladder (`50 -> 2,500+` pts), Meta-Achievement chain pops (`~20%`), Glowing Golden Quick-Claim Success Chest, Titles, 5-piece Nameplate Ornaments, mount-compatible 3D Hero Auras, and unlockable skins are completely unauthored.

Below is the line-by-line audit, the complete canon-grounded Prestige & Successes blueprint, and 8 crisp proposals for Round 2 debate.

---

## 1. Quest-Graph & Pacing Audit (Volumes 4 & 5 vs REA Golden Ratios)

### 1.1 Benchmark Scorecard

| Metric | REA 7.1.0 Golden Target | Live Act I (`Q0.1..Q3.1`, `22` quests) | Vol 4-5 Acts II-V + `S01..S16` | Audit Verdict |
|---|---|---|---|---|
| **Steps per quest** | `median = 1` (`p90 = 1`) | `1` step across all `22` quests | Unstructured multi-scene prose chapters (except `6` Act II rows in Vol 5 §5) | **Pass (Act I) / Fail (Acts II-V)** |
| **Objectives per quest** | `median = 4` (`p25 = 3`, `p75 = 11`) | Prologue: `1`; Mainland: `2-5` (`med = 3`) | Not decomposed into atomic objective lines | **Needs expansion in Acts II-V** |
| **Distinct verbs per quest** | `median = 3` (`37%` interactive/puzzle, `34%` talk, `17%` deliver/craft, `6.5%` single-fight, `5.6%` explore) | `Q2.2` hits `4` verbs (model!); `Q0.1..Q0.5` hit `1` verb each; `Q1.1..Q1.3` hit `2` | `S01..S16` have stellar puzzle/inspect verbs; Ch. 11, 12, 14, 15 are `>75%` talk/cutscene with `0` combat/craft verbs | **Rebalance Ch. 7, 11, 12, 14, 15** |
| **Island chaining rate** | `73% - 96%` chained (`Qf=` DAG) | Prologue `100%`, Mainland `100%`, Errands `0%` (flat off `Q0.1`) | Vol 5 Act II chains `5 / 6` (`83%`), but misses `4`-branch Diamond Hub on `vaelen_koi` | **Upgrade to Hub + Convergence DAG** |
| **Summary / Objective word budgets** | Summary `18-30` words (`med 24`); Objective `5-10` words (`med 6-8`) | Summaries `7-17` words (crisp, slightly sparse on stakes) | Zero authored quest-card summaries or objective strings in Vol 4 | **Add Quest-Card headers to every beat** |
| **Zero "kill-10" grinds** | `86%` of combat beats are single tactical fights | `100%` single-fight or targeted patrol (`0` kill-10 grinds!) | `100%` zero kill-10 grinds across all 18 chapters & 16 side stories | **Strong Pass!** |
| **Side-quest coherence** | Shared cast + regional Meta-Achievement + convergence feed | Shared cast present; `errands` only checks "any 5" (`0` zone Metas) | `S01..S16` explicitly unlinked from Metas, rewards, or convergence gates | **Wire `S01..S16` into Zone Metas** |

### 1.2 Pinpointed Chapters & Quests in Volume 4 Requiring Surgery

1. **Act I `Q2.1 -> Q2.3` (*A Boatful of Stars* -> *The Nail in the Orchard*, Vol 4 §3):**
   - **Route Ping-Pong Friction:** `mainland.rs:153` and Vol 4 §3 require the player to walk north out of Valdoria into Aethelwood's cove *only* to board the Suntide Skiff south to Solmere, then return west/Valdoria, then walk north *back* across the Living-Root Bridge into Aethelwood. That burns an unnecessary round-trip before fast-travel attunement.
   - **Fix:** Keep the Aethelwood Cove boarding trigger for existing save compatibility, but give Valdoria's East Quay / Stone Causeway an explicit ferry-hail sign or Waystone preview cue so the player understands *why* the skiff launches from the northern cove (tidal lee), and make `Q2.1`'s pearl-alignment puzzle an explicit interactive step (bringing `Q2.1` to `4` objectives / `3` verbs).
2. **Act I `Q3.1` (*The Hand Under the Bell*, Vol 4 §4 & Vol 5 §5):**
   - **Live Copy Bug Confirmed:** Live buttons say *Knock twice* / *Lift the bell*, contradicting the authored lore (*Knock on the rail* / *Lift the rope*, since the *two knocks* come from below and the player supplies the *third* independent beat). Lock the authored copy into all 5 locales immediately.
3. **Act I §5 (*Two lines on the same map*, Vol 4 lines 82-93):**
   - **Hidden Convergence Trap:** §5 bundles three separate Vault arcs (Vault I *Sunken Root-Cellar* Lv 20, Vault II *Drowned Bell-Crypt* Lv 35, Vault III outer approach *Hollow Canopy Spire* Lv 45), Rillet's *Underleaf* inquiry, and 3 civic votes into unnumbered prose with no quest IDs. Yet Vol 5's `Q4.2` (*An Address in Ice*) suddenly hard-gates Frostspire on *all three* (`Q4.1`, Vault I, Vault II, and Vault III shoot)!
   - **Fix:** Split §5 into `3` explicit parallel Sanctuary Quests (`Q3.2` *The Sunken Root-Cellar*, `Q3.3` *Songs Under the Emerald Tide*, `Q3.4` *The Third Shoot*) plus `1` visible **Act I-to-II Convergence Gate** (`Q3.5` *Three Lines on One Map*, `in-degree = 3`) tracked directly inside `[J]` Chronicles' new **Six Shards Progression Ledger**.
4. **Act II §6 (*An Address in Ice*, Vol 4 lines 96-119) & Vol 5 `Q4.2`:**
   - **Dropped Profession Crossing Gate & Zone Split:** Live `discovery.rs:148` unlocks `rimehold` (Lv 65-110) via *The Brass Icebreaker* ("Forge a Solar-Core Hull Plate"), creating an awesome **Crafting -> World Exploration** loop. Vol 4 §6 splits out a separate Lv 45-55 `frostspire` harbor unlocked merely by strapping a harness onto Orra's boat, dropping the profession gate and stranding `rimehold` off-stage.
   - **Missing Sub-Chapter Density:** Packing an entire frozen archipelago into one quest (`Q4.2`) plus one dungeon undershoots the REA multi-chapter island curve (`cid=27` in Dofus). Give the archipelago `3` escalating chapters (Harbor & Pine Ridge -> Geothermal Kilns -> Glacier Citadel) with `1` craft-gated Crossing, `3` sub-district hub quests (`out-degree = 3`), `1` Convergence Gate, and `3` citizen side stories.
5. **Act II §7 (*The stone that came down*, Vol 4 lines 120-129) & Vol 5 `Q4.3`:**
   - **Pacing Whiplash:** Forcing players to abandon Frostspire mid-arc to backtrack to Aethelwood (Vault III, Lv 50) and then immediately pivot to Four-Lantern Isles (Lv 55-65) breaks island momentum. Better flow: resolve Vault III (*Hollow Canopy Spire*) as the **Lv 45-50 Mainland Act I/II Capstone** (completing Shard III *Root-Crown* and opening Harmonic Depth I-X), so every Act II/III sea voyage plays as a clean, uninterrupted regional saga!
6. **Act II §8 (*The Windward Margin*, Vol 4 lines 130-147) & Vol 5 `Q4.S1 / Q4.4 / Q4.5`:**
   - **20-Level Zone Split & Wasted Diamond Hub:** Splitting `vaelen_koi` (Lv 30-45) from `four_lantern` (Lv 55-65) forces a 20-level hiatus between crossing the mist-bridge and climbing the bamboo cliff, while compressing the **Four Elemental Shrines (Solar, Tide, Gale, Root)** into a single sentence!
   - **Fix:** Unify into one vertical **Four-Lantern Isles (`vaelen_koi`)** arc with Dofus's textbook **Diamond Hub Topology**: `1` Crossing (*Bridge of Four Lanterns*) -> **`4` parallel Elemental Shrine Quests (`out-degree = 4`)**, each carrying `4` objectives / `3` verbs (shrine puzzle + artisan delivery/craft + 1 elemental ink-spirit bout + plaque rubbing) -> **`1` Convergence Gate (`in-degree = 4`: *The Unwritten Fifth Stroke*)** -> `Pagoda Sanctum`!
7. **Act III §9 (*A very large shoe*, Cinderreach) & §10 (*A flying school*, Coralis / Mistveil):**
   - **Skippable Profession Gate:** Live `discovery.rs:147` unlocks `coralis` (Lv 45-65) via *Charts of the Singing Reef* ("Craft a Resonance Compass"). Vol 4 §10 undermines that craft gate by letting any player borrow a free demo plate at the Valdoria freight yard to skip straight to Mistveil. Make the **Resonance Compass** the mandatory Crossing craft for the Reef/Atoll voyage (and keep the Order Respec rite at Coralis's Alchemist Spire as its flagship permanent unlock!).
   - **Fusing Cinderreach into `rimehold`:** Folding Cinderreach's walking basalt furnaces (`Old Hob` and the Last Kiln) into the geothermal vent chapter of **Frostspire Archipelago (`rimehold`, Lv 65-110)** unites two complementary halves (frozen harbor vs walking kilns fighting the frost) under one live `zone_id`!
8. **Acts III-V §11, §12, §14, §15 (Low Mechanical Verb Variety):**
   - Emotionally, §11 (Orra's ribbon), §13 (Pell's meal press), and §15 (Pim's seventh chair) are **10/10 peak narrative beats**. Mechanically, however, four late-game chapters stack consecutive dialogue/inspect steps with zero tactical grid encounters or crafting verbs.
   - **Fix:** Give §12 (*The country nobody built*) a real **Undershore Pressure-Tile Puzzle** (walking the turncup gaps where stepping out of sync shifts adjacent platforms); anchor §13's climax around **The Sunday Hand** tactical encounter; make §14's 6-Shard cast-order test an interactive **Harmonic Sequence Puzzle** with live audio-visual feedback; and give Act V's `Hour Rooms` (`§16`) optional **Tuning Steles** plus a clear bridge into **`chorus_rift` (Lv 110-200)** endgame!
9. **Side Stories `S01..S16` (Vol 4 lines 366-465):**
   - Every single side story avoids kill-10 grinds and uses inventive interactive verbs (pen-bruise forensics in S02, steam-pipe tracing in S03, vertical sightlines in S09, handle-heat tasting in S13, flour-dusting the Library in S15).
   - **Fix:** Keep main island crossings free of side-quest hard locks, **but** bind `S01..S16` into **Regional Meta-Achievements** (2-3 side quests + zone exploration + local dungeon = Regional Title & Nameplate Ornament) and attach an `18-30` word summary + `3-4` crisp `6-8` word objective lines to each entry!

---

## 2. Monster Family & Closed Boss-to-Craft Economy Audit (Volume 3 + Live Data)

### 2.1 Verified Audit Matrix of All 9 Families (+ 3 Orphaned Act III-V Bosses)

Comparing Volume 3 (`03_ATLAS_OF_REGIONS_MONSTERS_AND_BOSSES.md`) and live `monsters.toml`, `species.rs`, `drops.toml`, `family.rs`, `registry.rs`, and `achievements.rs` against the REA golden laws (`5` species + `1` Boss at `~3.05x` HP + `1` Archmonster, `>= 2` elemental weakness split, `3` spells/regular, `4` spells/boss, `100%` Boss-drop -> Panoply recipe + Dungeon Achievement guaranteed boss mat):

| Family (`family_id`) | Regulars / Boss / Arch (Target: `5 + 1 + 1`) | Boss HP Ratio (Target: `2.67x - 3.94x`) | Elemental Weaknesses (`species.rs` / Vol 3) | Boss-to-Panoply & Achievement Loop | Critical Defects Found |
|---|---|---|---|---|---|
| **1. Sun-Meadow Kin** (`sun_meadow`, Dawnbreak) | **`3 + 0 + 1`** (Bell Pup 46, Wild Bell-Hound 84, Chalk Beetle 88; Arch: *Gildwing*) | **N/A (No Boss)** | **FAIL (`100%` Tide-weak!)**: Pup `-10T`, Wild `-10T`, Beetle `-20T` | `Bell Pup` drops `meadow_down` & `bridge_bell` -> 2 sets. `Wild` & `Beetle` have **`drop_ids = []`**. No boss mat, no ach mat. | Missing 2 species + 1 Boss; mono-Tide spam; 2/3 mobs drop nothing. |
| **2. Hollow Bell-Echoes** (`hollow`, Dawnbreak / Crypt) | **`3 + 1 + 1`** (Hollow Echo 42, Echo Wisp 54, Cloister Sentinel 105; Boss: *Latchback* 190; Arch: *Vesper*) | **`3.52x`** of med `54` (`2.39x` non-dummy `79.5`) -> **PASS** | **PASS (3-way split!)**: Wisp `-15T`, Sentinel `-15G`, Latchback `-10S` | `Latchback` -> `mat_echo_shell` -> `Hollow Echo` (4pc). **PASS** on craft loop, **FAIL** on `crypt` ach (`0` boss mat) & `Sentinel`/`Echo` `drop_ids = []`. | Missing 2 species; **`bestiary.js:51` bug** fails to mark `Latchback` (`kind=11`) as Boss! |
| **3. Clockwork Belfry Wardens** (`clockwork`, Valdoria / Belfry) | **`3 + 1 + 1`** (Bell-Hound 72/48, Bronze Sentinel 72, Belfry Echo 48; Boss: *Bell-Archon* 360; Arch: *Pendulum-Seven*) | **`5.00x`** of med `72` (High; stabilizes to `~3.5x` once 2 tougher regulars added) | **PARTIAL PASS**: Hound `-15T`, Sentinel `-15G`, Echo/Archon `[0,0,0,0]` neutral | `Bell-Archon` -> `mat_muted_bronze` -> `Bell-Archon Relic` (4pc) + chase Relic. **FAIL** on `belfry` ach (`0` boss mat) & `Sentinel`/`Echo` `drop_ids = []`. | Missing 2 species (forcing Belfry Room 2 to borrow off-family mobs); both Echo & Boss are 0-resist neutral. |
| **4. Salt-Reef Lurkers** (`salt_reef`, Solmere / Vault II) | **`2 + 1* + 1`** (Tide-Sentinel 82, Tide Lurker 82; *Prior Ladle* unstated; Arch: *Skerry*) | **Undefined** (Prior Ladle has no HP/kit) | **FAIL (`100%` Identical!)**: Both are `[0, +20, -10, -20]` (Root-weak) | `Tide-Sentinel` -> `mat_reef_thread` -> `Solmere Tide-Caller` (5pc). `Tide Lurker` has `drop_ids = []` and `zone_id = "valdoria"`. | Missing 3 species; 100% weakness collision; Prior Ladle has no boss drop or ach mat. |
| **5. Briar-Thorn Brood** (`briar_thorn`, Aethelwood / Vault III) | **`4 + 1* + 1`** (Sprout 62, Briarback 92, Wisp 68, Stalker 68; *Trestle* unstated; Arch: *Bramblemaw*) | **Undefined** (Trestle has no HP/kit) | **FAIL (`100%` Solar-weak!)**: All 4 are `-15` to `-20` Solar (Vol 3 line 45 confirms!) | `Thorn-Wisp` -> `mat_sap_braid` -> `Aethelwood Root-Woven` (5pc). Other 3 have `drop_ids = []`. | Missing 1 species; mono-Solar spam; only 1 species lives in `aethelwood`; Trestle has no boss drop. |
| **6. Frost-Bound Gearwolves** (`gearwolves`, Frostspire / Rimehold) | **`0 + 1* + 0`** (Generic prose; Boss: *Nine-Tugs*; **No Archmonster**) | **Undefined** | **FAIL (1 weakness)**: Vol 3 cites only Gale weakness | Vol 3 proposes **3pc** *Long Watch* set on generic springs; no boss mat from Nine-Tugs. | Missing 5 named species, 2nd weakness, Archmonster, 4th/5th set pieces, boss mat. |
| **7. Four-Lantern Ink-Spirits** (`ink_spirits`, Vaelen-Koi / Four-Lantern) | **`0 + 1* + 0`** (Generic prose; Boss: *Madam All-Here*; **No Archmonster**) | **Undefined** | **PARTIAL PASS**: Vol 3 cites Gale + Tide (needs explicit per-species split) | Vol 3 proposes **3pc** *Margin* set on generic paper; no boss mat from Madam All-Here. | Missing 5 named species, Archmonster, 4th/5th set pieces, boss mat. |
| **8. Singing-Reef Alchimeras** (`alchimeras`, Coralis / Mistveil) | **`0 + 1* + 0`** (Generic prose; Boss: *Vellumwake*; **No Archmonster**) | **Undefined** | **FAIL (1 weakness)**: Vol 3 cites only Root weakness | Vol 3 splits into two **3pc** sets (*Glasswing* & *Kite Census*); no boss mat from Vellumwake. | Missing 5 named species, 2nd weakness, Archmonster, boss mat. |
| **9. Archmonsters** (`archmonsters`, Cross-Family) | `5` Act I champions (`0` frontier champions) | Inherits leader stats | Inherits base species | **Zero unique Archmonster drops** in `drops.toml` (only generic pack loot + 1 flat achievement) | Missing frontier Archmonsters & dedicated Archmonster collection/crafting hook. |
| **ORPHANED BOSSES (Act I & III-V)** | **Dole** (Vault I), **Old Hob** (Cinderreach), **The Sunday Hand** (Foundry), **Len** (Crown Spire) | **Undefined** | **Undefined** | Vol 3 invents **3pc** *Last Kiln*, *Foundry*, and *Still Choir* panoplies with **zero monster families** dropping their mats! | **4 major bosses and 3 panoplies have NO family, NO regular species, and NO drop chain!** |

### 2.2 Systemic Live-Code & Volume 3 Repairs Required

1. **Spell-Count Deficit:** All `15` live regular species in `monsters.toml` carry only **`2` spells** (1 attack + 1 passive movement/guard), and both live bosses carry **`3` spells**. REA golden formula is **`median = 3` spells/regular** and **`4` spells/boss**. Adding a 3rd tactical signature spell per family species (e.g., `Chalk Beetle` *Burrow-Clamp*, `Briarback` *Cool-Mud Poultice*, `Bronze Sentinel` *Dry-Side Brace*) makes combat match Volume 3's rich behavioral ecology!
2. **Promote Volume 3's "Second Field Book" (Vol 3 line 111) Into Real Roster Slots:** Codex already wrote six delightful regional creatures as props! Promote them directly to close the `5 + 1 + 1` roster gaps:
   - `Sun-Meadow Kin`: add **Moss-Vole Sorter** (Gale-weak skirmisher) + **Sunwheat Ram** (Root-weak bruiser) + Mini-Boss **Meadow Clapper** (`~250` HP). Give `Chalk Beetle` **Solar** (`-15%`) weakness (heat cracks chalk!) to break mono-Tide spam.
   - `Clockwork Belfry Wardens`: add **Spoutfin Valve-Hound** (Root-weak) + **Buckleback Clamp** (Solar-weak) so Belfry rooms stay `100%` clockwork-coherent and regular median HP rises to `~95`, putting `Bell-Archon` (`360` HP) right at `3.7x`!
   - `Salt-Reef Lurkers`: add **Wick Crab** (Solar-weak rusher), **Window Ray** (Gale-weak skirmisher), and **Turncup Diver** (Root-weak protector) -> `5` species + Boss **Prior Ladle** (`~260` HP, `3.17x` med `82`) + Arch **Skerry**!
   - `Briar-Thorn Brood`: add **Thimble Jay** (Tide-weak skirmisher), flip mud-armored `Briarback` to **Gale-weak (`-20%`) / Solar-resistant (`+10%`)** -> breaks mono-Solar spam! Boss **Trestle** (`~275` HP, `3.4x` med) + Arch **Bramblemaw**!
   - `Four-Lantern Ink-Spirits`: promote Vol 3's four named brush voices into 4 distinct species (**Scratch-Nib**, **Breath-Wash**, **Tap-Seal**, **Fold-Crane**) + **Margin Mimic** (5th) -> split weaknesses across Tide, Solar, and Gale! Boss **Madam All-Here** + Arch **Red-Margin the Unstruck**!
   - `Frost-Bound Gearwolves` & `Glacier Kiln-Walkers` (Rimehold / Cinderreach): define 5 Gearwolf species (e.g., *Milk-Gear Pup*, *Chin-Listener*, *Sled-Hauler*, *Vent-Howler*, *Boiler-Mastiff*, split Solar/Gale/Tide weak) + Boss **Nine-Tugs** + Arch **Ratchet-Jaw the Ninth**, AND promote **Old Hob** into the flagship Boss of **Glacier Kiln-Walkers** (5 ash-and-iron walking-furnace minions)!
   - `Singing-Reef Alchimeras`: define 5 reef/airborne glass species (*Polyp-Rider*, *Caustic Glider*, *Salt-Stirrer*, *Banyan Bell-Ray*, *Varnish-Wing*, split Root/Solar/Gale weak) + Boss **Vellumwake** + Arch **Glasschord the Unmuted**!
   - `Still-Choir Echoes` (Foundry + Crown Spire / Chorus Rift): unify **The Sunday Hand** and **Len, the Hour Nurse** under Solvane's endgame family (`5` acoustic/ward constructs + `2` wing bosses + Arch **The Uncounted Hour**).
3. **Close Every Drop-to-Panoply & Achievement Loop:**
   - Eliminate all `11` empty `drop_ids = []` rows in `monsters.toml`: every regular species drops either its family's common crafting mat or a regional harvestable.
   - Upgrade all 6 proposed Act II-V panoplies in Volume 3 from **`3` pieces -> `4` or `5` pieces** so they fit `registry.rs`'s `2pc / 3pc / 4pc / 5pc` threshold table.
   - Require **`1` Boss-exclusive material** (e.g., *Slack-Bell Rope-Pin* from Latchback, *Muted Bronze* from Bell-Archon, *Ladle-Rim Shell* from Prior Ladle, *Snapped Graft-Tine* from Trestle, *Brass Milk-Tooth* from Nine-Tugs, *Fourth-Lantern Seal* from Madam All-Here) in every regional Panoply recipe, AND make every Dungeon First-Clear & Tactical Challenge Achievement grant **`1-2` guaranteed Boss materials**!
   - Fix `bestiary.js:51`: replace `const boss = m.kind === 12;` with a server-authored `is_boss: bool` field so `Latchback` (`kind = 11`) and all future bosses display their `♛` Boss crest properly!

---

## 3. Encyclopedia Zero-Dead-End Cross-Link Audit (Volumes 0-5 + `[B]` + Guild Hall Library)

### 3.1 Live `[B]` Encyclopedia Dead-End Audit (`encyclopedia.js` & `bestiary.js`)

Inspecting `encyclopedia.js` (188 lines), `bestiary.js` (234 lines), `discovery.rs`, and Volume 5 §2-§3 exposes **9 live dead ends** that break the REA Curiosity Web:

| Navigation Edge | Current Status in v1 & Live Code | Required Fix (`0` WASM bytes) |
|---|---|---|
| **Tab 1 Bestiary -> Tab 2 Items** | **Works** (`bestiary.js:137` clicks drop -> Tab 2) | Keep! Extend to include Boss Relic Token & Dungeon Achievement guaranteed mats. |
| **Tab 1 Bestiary -> Tab 2 Crafted Panoplies** | **MISSING!** Monster card never shows which Panoplies use its drops | Add reverse-join strip (`monster.drops -> recipe.ingredients -> panoply`) with clickable Panoply pills. |
| **Tab 1 Bestiary -> Tab 4 Zone** | **DEAD END** (`bestiary.js:83` static `<span>`) | Convert zone & family pills into clickable cross-tab buttons (`selectZone(m.zone_id)` / filter by family). |
| **Tab 1 Bestiary -> `[U]` Family Mastery** | **MISSING!** | Add `3 / 5 species defeated` mastery bar linking directly to that family's `[U]` Success row. |
| **Tab 1 Bestiary -> Tab 5 Lore Grimoire** | **MISSING!** | Link each monster/boss to its discovered Library Leaf, Tome, or Dungeon Stele (or sealed silhouette hint). |
| **Tab 2 Items -> Tab 1 Monster / Tab 3 Recipe** | **DEAD END** (`encyclopedia.js:46` renders all drop & craft sources as plain `<span>`!) | Turn every drop badge into a clickable button jumping to that Monster in Tab 1, and every craft badge into a jump to that Recipe in Tab 3! |
| **Tab 2 Items -> Panoply Full Breakdown** | **PARTIAL!** Only shows small `setBadge` on individual pieces; no dedicated Panoply view | Add clickable **Panoply Cards** showing all `4-6` pieces, owned checkmarks, `2/3/4/5pc` cumulative bonuses, family link, and **1-Click Full-Set 3D Paperdoll Preview**. |
| **Tab 2 Items -> Flavor Text (`desc`)** | **BROKEN (`15` bare items)!** `workshop.rs:19,24,39` gives `5` workshop items, `2` chest mats, and `8` family mats (`mat_meadow_down`..`mat_sap_braid`) either `desc = name` or no `desc` | Author `10-20` word sensory flavor lines for `100%` of items (matching Wakfu's `96.4%` coverage) and bind Vol 3 line 379's prose to `WORKSHOP_ITEMS` / `CHEST_MATERIALS`. |
| **Tab 3 Recipes -> Ingredients & Station** | **DEAD END** (`encyclopedia.js:67` ingredients & station are static `<span>` / `<b>`) | Make every ingredient chip click-through to Tab 2 Item (or Tab 1 Drop Monster), add a **Locate Station** button (`atlas.locate`), and add a **"Craftable Now"** toggle. |
| **Tab 4 Zones & Dungeons -> Everything** | **DEAD END** (`encyclopedia.js:71-84` is `100%` static text!) | Add **Zone Completion Bar** (`Exploration + Quests + Bestiary + Lore`), clickable **Resident Families** (-> Tab 1), **Regional Panoplies** (-> Tab 2), **Dungeon Stele Previews**, **Lore Grimoire Entries** (-> Tab 5), and **Unlock Quest Jump** (`[J]`). |
| **Tab 5 Lore Grimoire (`NEW`)** | **ABSENT** from both live code and Vol 5 §2! | Add Tab 5 to `[B]` unifying **Chronicle Tomes**, **Order Codices**, **Frontier Scrolls**, **15 Late Watch Leaves**, and **Dungeon Steles**, with sealed wax silhouettes + discovery hints for unread items! |

### 3.2 Heartstones, Heirlooms & Grand Guild Hall West-Wing Library Audit

1. **Orphaned Heartstones in Volume 3:** Volume 3 names **8 proposed Heartstones** (*The Finishing Knot*, *The Orchard's Address*, *The Ninth Tug*, *A Light Left In*, *Heat for Number Nine*, *A Chair for One*, *Supper Held*, *One Hour of Terrible Fiddle*) alongside the 4 live Relics/Epics (`Heart of the Unrung Bell`, `Clapper-Ring of Stillness`, `Tideglass Prism`, `Bark Sun`). Volume 5 currently drops them completely from the cross-link contract. **Fix:** Bind every Heartstone and Heirloom in a single canonical table mapping `Heartstone -> Source Boss / Dungeon -> Chase Token Recipe (family.rs) -> Lore Grimoire Entry -> Unlocking Success` so players can trace every chase item in `[B]` with zero dead ends.
2. **Grand Guild Hall West-Wing Library (`ShrineInterior`, Vol 5 §3):**
   - **What v1 Nailed:** Binding the 5 exact physical `Guild_Archive` fixtures (`Cases A-E`) with verified millimeter stands against `continent_meta.json`, carbon-slip missed-copy recovery, and the `TURN THE PAGE OVER` 15-leaf acrostic (`L01..L15`). **Keep 100% of this!**
   - **What v1 Missed (REA 3-Format Reading Architecture):** Every single one of `L01..L15` is `35-55` words (Type 3 Plaque/Note scale). Players visiting a monumental West-Wing Library expect **multi-page bound books** alongside field scraps! Upgrade the West-Wing Library into **3 layered reading formats** synced 1:1 with `[B]` Tab 5 (`0` WASM bytes):
     - **Format 1: Paginated Chronicle Tomes & Order Codices (`Type 1`, `300-500` words, `4-5` pages of `80-100` words/page):** Placed on the **Broken Chorus Lectern** (4 Tomes: Ages I-IV from Vol 0) and **North Shelf of the Six Orders** (6 open Order Codices + 2 brass-clasped "On Leave" folios for `Chronoseer` and `Oathbroker` from Vol 1).
     - **Format 2: Illustrated Frontier Expedition Scrolls (`Type 2`, `100-140` words, single parchment scroll with map sketch):** Placed on the **South Expedition Table** teasing `vaelen_koi`, `coralis`, `rimehold`, and `chorus_rift`, linking directly to their Tab 4 Zone & Crossing Quest!
     - **Format 3: The 15 Leaves of the Late Watch (`Cases A-E`, `35-55` words) + Carved Dungeon Steles (`Type 3`, `15-35` words):** Found across dungeons and landmarks, pinned automatically into Cases A-E and Tab 5!

---

## 4. Lore-Bound Gamification & Prestige Ladder (Solvane Successes Blueprint)

Grounded 100% in the Seven Tolls canon and engineered directly onto Solvane's live `crates/server-db/src/achievements.rs` + `discovery.rs` architecture (`0` WASM bytes for HUD Chest, Live Toast, Points Ladder, and 5-piece SVG/CSS Ornaments; `<= 1.2 KiB` shared shader for 3D Auras).

### 4.1 Architecture: 90 Successes (`2,650` pts), `22%` Meta Chain-Pops & HUD Golden Quick-Claim Chest

Expand `ACHIEVEMENTS` from `23` flat rows (`470` pts, `0` Metas, `0` guaranteed boss mats) to **`90` Successes (`2,650` pts)** across **7 Root Categories** matching the verified REA weight distribution:

| Root Category | Count | Meta Rows | Total Pts | % Share | Signature Rewards |
|---|---:|---:|---:|---:|---|
| **1. Dungeons & Steles** | 26 | 6 | 1,040 | **39.2%** | Guaranteed Boss Mats on every clear/challenge, 2 Ornaments, 3 Auras, 3 Titles |
| **2. Chronicles & Voyages** | 20 | 5 | 590 | **22.3%** | Regional Metas (bundling Acts + `S01..S16`), 3 Ornaments, 5 Titles, 2 Skins |
| **3. Bestiary & Archmonsters** | 16 | 3 | 380 | **14.3%** | Family completion mats, 1 Ornament, 1 Aura (*Golden Overtones*), 2 Titles |
| **4. Library & Exploration** | 12 | 3 | 280 | **10.6%** | 15-Leaf *Turn the Page Over* Meta, 1 Ornament, 2 Titles, Street-Play Masks |
| **5. Professions & Panoplies** | 8 | 1 | 180 | **6.8%** | Station/Craft Mastery, 5pc Panoply Meta, Weapon Skins |
| **6. Civic Hearing & Secrets** | 8 | 2 | 180 | **6.8%** | Cabbage Test, Seventh Chair, Comb Review, Companion Trinket Skins |
| **TOTAL** | **90** | **20 (`22.2%`)** | **2,650** | **100%** | **20 Meta Chain-Pop Nodes feeding the Golden Quick-Claim Chest!** |

**The Signature Chain-Pop Experience (HUD Toast + Glowing Golden Quick-Claim Success Chest):**
Every time a server transaction commits an achievement unlock, a non-blocking gilded **World Success Toast** slides in (`5.5 s`, 1-click **Claim** wax-seal button). Any unclaimed rewards gather inside the **Glowing Golden Quick-Claim Success Chest** docked beside `[U]` with a live counter badge (`3`), allowing **1-click Claim All** with zero menu diving! Because `22.2%` of the catalog consists of **Meta-Achievements** (`OA=` bundles), completing a zone's final dungeon challenge or side story triggers thrilling **triple-pop cascades**:
> *Example:* Finish S04 + S05 + Valdoria Watch Patrols -> pops **Good Dogs, Honest Ledger** (`+20 pts`) -> cascades into **Valdoria Regional Meta** (`+40 pts` + Title + guaranteed `mat_tally_brass`) -> crosses **`350 pts`** on the Points Ladder -> pops **Nameplate Ornament II: Valdoria Span Crest**! The Golden Chest pulses `(3)` and pays out the entire cascade in one brass-stamped click.

### 4.2 Solvane Success Points Progression Ladder (`50 -> 2,500+` pts)

Zero dead zones from Dawnbreak Level 1 through Act V Endgame (`13` milestones, alternating Titles, 5-Piece Nameplate Ornaments, Mount-Compatible 3D Auras, and Unlockable Skins at the REA `20-26%` cosmetic cadence):

| Points | Unlock Type | Canon-Grounded Solvane Reward | In-World Presence & Lore Tie |
|---:|---|---|---|
| **`50`** | **Title + Coin Pouch** | Title: **Road Sleeper** (`+150` Sunmarks) | Honors the newly awakened Listener on the Dais with a pulse out of step with local bells. |
| **`100`** | **Ornament I** | **Dawnbreak Brass Laurel** | Brushed limestone ribbon + twin sunrise brass sprouts (Dawnbreak's second leaf). |
| **`200`** | **Cloak Skin** | **Sun-Ink Apprentice Shawl** | Orchid-lined travel shawl stitched with tiny brass bridge-pegs along the hem. |
| **`350`** | **Ornament II** | **Valdoria Span Crest** | Twin-mallet side wings + sunlit arch keystone + hanging wet-step drop pendant. |
| **`500`** | **3D Hero Aura I** | **Dawn-Clapper Chime Ring** | Rotating golden harmonic ring at feet with 6 cast-seam ticks (mount-compatible!). |
| **`750`** | **Ornament III** | **Solmere Coral Arch** | Emerald tide-ribbon + barnacle-edged coral arch + suspended sea-glass Tide Pearl. |
| **`1,000`** | **Title + Weapon Skin** | Title: **Voice of the Three Lands** + **Six-Seam Bellwright Mallet** | Ceremonial cast-bronze weapon override etched with the six seams of the Great Bell. |
| **`1,250`** | **Ornament IV** | **Aethelwood Graft Crown** | Living apple-root filigree + three-shoot top crest + warm suspended Amber Shard. |
| **`1,500`** | **3D Hero Aura II** | **Four-Lantern Ink Halo** | Four miniature hovering elemental brush-sparks (Solar/Gale/Root/Tide) orbiting shoulders (mount-compatible!). |
| **`1,750`** | **Ornament V** | **Four-Lantern Ink Filigree** | Paper-lantern corner wings + animated warm ink-wash shimmer + fifth unwritten brushstroke crest. |
| **`2,000`** | **Ornament VI** | **Frostspire Ice-Kiln Crown** | Blue glacier-bell facets fused with glowing Last Kiln ember rivets & brass wolf-tooth pendant. |
| **`2,250`** | **Coat + Mount Skin** | **Keeper's Loose-Day Coat & Twin-Lantern Saddle** | Eight-Order patched watchkeeper coat + bronze lantern mount barding for Strider, Skimmer, and Sky Drake. |
| **`2,500`** | **Ornament VII + 3D Aura III** | **Seventh Toll Sovereign** + **The Living Chorus Aura** | Animated opalescent turncup-shell nameplate crowned by a suspended seventh cup + ascending bronze-and-pearl chime ripples around the hero! |
| **`3,000+`** | **Endgame Prestige** | Title: **Archon of the Open Palm** + **Chorus Rift Astral Halo** | Post-Act V mythic Chorus Rift prestige tier (Lv 110-200). |

### 4.3 Sixteen Iconic Lore-Grounded Titles

All 16 titles honor Solvane's exact canon (preserving live `achievements.rs` favorites like `Hand Under the Bell`, `Chimebreaker`, and `Gilded Hunter` while filling Acts I-V, the Library, and hidden secrets):

| # | Title | Unlock Source | Canon Grounding |
|---:|---|---|---|
| 1 | **Bell-Listener** | Craft the swinging Initiate Charm (`Q0.4`) | First moment the chime answers *after* your own footfall (Vol 0). |
| 2 | **Hand Under the Bell** | Complete `Q3.1` (*The Hand Under the Bell*, live `act1`) | Supplying the independent third beat so Kip can open his glove (Vol 4 §4). |
| 3 | **Chimebreaker** | Defeat `Bell-Archon` in the Sunken Belfry (live `belfry`) | Breaking the Chime Shield and lifting the mallet from the tender's palm. |
| 4 | **Cabbage-Test Master** | **Hidden Secret:** Trigger the cabbage-test diagnostic on 5 resonant props across Dawnbreak & Valdoria | Master bellwright exam bill: *four tacks, one cabbage, finding the right question* (Vol 0). |
| 5 | **Gilded Hunter** | Defeat any named Archmonster (live `archmonster`) | Reading the twin shadow of a golden-aura pack champion (Vol 3). |
| 6 | **Archon of Overtones** | **Bestiary Meta:** Defeat every named Archmonster across the Three Lands & Frontiers | Mastering every split-schedule champion in the Bestiary. |
| 7 | **Tide-Reader of the Low Step** | **Solmere Meta:** Clear Vault II (*Prior Ladle*) + `S07` + `S08` | Sounding the half-wet barnacled step where the water changed its mind (Vol 4 §3). |
| 8 | **Keeper of the Third Shoot** | **Aethelwood Meta:** Clear Vault III (*Trestle*) + `S09` + `S10` | Leaving the third wild lane open so the orchard can outgrow its scar (Vol 3). |
| 9 | **Unwritten Fifth Stroke** | **Four-Lantern Meta:** Clear all 4 Elemental Shrines + *Pagoda Sanctum* + `S12` | Leaving one blank line so Madam All-Here steps out of the roll (Vol 4 §8). |
| 10 | **Walks the Stove** | **Frostspire / Kiln Meta:** Clear *Ice Citadel* (*Nine-Tugs*) + *Shoe Yard* (*Old Hob*) + `S11` + `S13` | Quotes Vol 0's Cinderreach lover proverb: *"I'd walk the stove for you."* |
| 11 | **Population One** | **Mistveil / Coralis Meta:** Clear *Drifting School* (*Vellumwake*) + `S14` | Honors Siv Picket's one-stool airborne observatory & four-legged harbor dues (Vol 2). |
| 12 | **Reader of the Back Page** | **Library Meta:** Collect all 15 Late Watch Leaves (`L01..L15`) and turn the Register over | Rewards discovering `TURN THE PAGE OVER` and reading the knee-worn time sheet (Vol 4). |
| 13 | **Left-Handed Cook** | **Act IV Meta:** Defeat *The Sunday Hand* and lift Pell's supper off the heat | Honors Pell Sill's wire-ringed left-handed spoon and 300-year kitchen watch (Vol 4 §13). |
| 14 | **Holder of the Seventh Chair** | **Act V Secret/Beat:** Carry the empty chair to Pim Noll at the Map Table Hearing | Uncovers the hidden knee-polished bridge lever under the Guild Shrine Map Table (Vol 2 & 4 §15). |
| 15 | **Watchkeeper for the Sea** | **Act V Finale:** Complete *First Watch* on Loose Day and take a shift for the Undershore | Answering the turncups' seventh toll: someone has to take a watch for the sea (Vol 0 & 4 §17). |
| 16 | **Could Do With Less Comb** | **Hidden Comedy Meta:** Complete `S01` (Auditor), `S02` (Dummy), `S12` (Hat), and `S16` (Len's comb concert) | Directly quotes the Grand Hall's immortal concert review in Vol 4 `S16`! |

### 4.4 Ten Composable 5-Piece Nameplate Ornaments (`Ornements`)

Mirroring Dofus 3 Unity's measured 5-piece schema (`9-slice background ribbon` + `top crest` + `left wing` + `right wing` + `bottom pendant` + optional tint & subtle prestige animation; `0` WASM bytes in `nameplates.js` + `plates.css`, collapsing cleanly in active combat):

| # | Ornament Name | Unlock Source | Background Ribbon | Top Crest | Left & Right Wings | Bottom Pendant | Animated Shimmer |
|---:|---|---|---|---|---|---|---|
| 1 | **Dawnbreak Brass Laurel** | `100 pts` Ladder | Warm limestone parchment, thin bronze trim | Twin sunrise bell-sprouts | Sunwheat stalks curving inward | Single brass tack | Static |
| 2 | **Valdoria Span Crest** | `350 pts` Ladder | Burnished bridge-slate enamel, gold border | Sunlit keystone arch | Crossed twin bellwright mallets | Wet-step blue dewdrop | Static |
| 3 | **Belfry Resonance Crest** | **Dungeon Meta:** Belfry Tier 3 + Stele/Challenge | Deep bronze bezel with etched gear-teeth | Fractured Great Bell silhouette (6 seams) | Swinging pendulum arcs | Tiny brass tuning fork | Subtle bronze gleam |
| 4 | **Solmere Coral Arch** | `750 pts` Ladder / Solmere Meta | Sea-glass teal enamel, pearl-beaded edge | Glazed drowned-abbey gable | Barnacled coral scrolls | Suspended Tide Pearl | Static |
| 5 | **Aethelwood Graft Crown** | `1,250 pts` Ladder / Aethelwood Meta | Heartwood bark-brown with amber vein | Three diverging live apple shoots | Curled stag-antler boughs | Glowing Amber Shard | Static |
| 6 | **Four-Lantern Ink Filigree** | `1,750 pts` Ladder / Four-Lantern Meta | Translucent rice-paper scroll, sumi-ink trim | Open fifth calligraphic brush arc | Pair of glowing paper lanterns (4-color gems) | Folded paper beetle | Gentle warm lantern pulse |
| 7 | **Frostspire Ice-Kiln Crown** | `2,000 pts` Ladder / Frostspire-Kiln Meta | Dark iron-and-glacier slate, riveted rim | Inverted clear-ice glacier bell with ember core | Sled-runner curves & iron furnace shoes | Warm brass milk-tooth | Frost glint + ember breath |
| 8 | **Overleaf Wax-Seal Folio** | **Library 100% Meta** (15 Leaves + 4 Tomes + 8 Codices) | Cream vellum page with ruled margin lines | Open turned-over guild register | Twin briar-ink quills | Cracked crimson wax seal | Subtle gilt letter sheen |
| 9 | **Gilded Overtone Wreath** | **Bestiary Meta:** All Archmonsters defeated | Obsidian-and-gold double ribbon (offset shadow!) | Twin-halo golden crown | Golden harmonic wave arcs | Seven-notched collar bell | Twin-beat gold shimmer |
| 10 | **Seventh Toll Sovereign** | `2,500 pts` Ladder / Act V Complete Meta | Mother-of-pearl turncup nacre framed in heirloom brass | Suspended upside-down cracked seventh cup | Living hinged coral-and-bronze wings | Left-handed wire spoon ring | Soft breathing chorus wave |

### 4.5 Eight Mount-Compatible 3D Hero Auras (`100% allowOnMount = true`)

Implemented via one shared WebGPU/WebGL2 additive ring/mote shader driven by a single `u8 aura_id` byte in room presence (`<= 1.2 KiB` raw WASM delta; calm static luminance halo under `prefers-reduced-motion`):

| # | 3D Hero Aura | Unlock Source | Order / Way Resonance | Visual Signature (On-Foot & Mounted) |
|---:|---|---|---|---|
| 1 | **Dawn-Clapper Chime Ring** | `500 pts` Ladder | Solar / Aegiswarden | Rotating ground-level brushed brass ring with 6 seam notches and slow-rising warm spark motes. |
| 2 | **Solar-Tide Constellation** | `1,500 pts` Ladder / Solmere Vault II Stele | Solar + Tide / Riftweaver | Dual tilted bronze astrolabe arcs circling waist/mount flanks with orbiting saffron & sea-cyan starlight dots. |
| 3 | **Briar-Sap Firefly Drift** | Aethelwood Vault III Stele Meta | Root / Hearthdruid & Briarhex | Gentle spiral of emerald sap-motes and rose-tinted thorn-ink fireflies rising around boots and hooves. |
| 4 | **Gale-Pennant Slipstream** | Coralis / Mistveil Stele Meta | Gale / Galeblade | Translucent ivory wind-ribbons and prismatic glasswing caustic flecks streaming behind movement. |
| 5 | **Four-Lantern Ink Halo** | Four-Lantern Pagoda Stele Meta | All Four Ways | Four miniature glowing elemental lantern glyphs orbiting calmly at shoulder height, leaving brief ink-wash wisps. |
| 6 | **Frost-Ember Kiln Vapor** | Frostspire / Rimehold Glacier Stele Meta | Solar in Root / Golemsmith | Interlaced drifting pale glacier prisms and ascending forge cinders, visually fusing frost and furnace heat. |
| 7 | **Golden Overtones** | All Archmonsters Defeated Meta | Archmonster Resonance | Warm gilded ground-halo plus a faint golden after-ring echoing one half-step behind the hero's stance. |
| 8 | **The Living Chorus** | `2,500 pts` Ladder + Act V Finale | The Seventh Toll | Concentric bronze-and-nacre sound ripples expanding underfoot + a delicate open-arc halo celebrating the seventh beat. |

### 4.6 Six Unlockable Skins & Cosmetics (100% Earned Lore Flair, Zero Stats)

1. **Sun-Ink Apprentice Shawl** (`200 pts` Ladder) - Orchid-lined cloak with stitched bridge-pegs along the hem.
2. **Loose-Day Street-Play Masks (8-Mask Collection)** (Unlocked by reading each Order Codex in the Guild Hall Library + clearing its linked side story): wearable wardrobe versions of Volume 1's beloved children's masks (*Keelbell*, *Pleat*, *Saffron*, *Kilncall*, *Calico*, *Silverplate*, *Sheartail*, *Tollcrow*).
3. **Six-Seam Bellwright Weapon Skins** (`1,000 pts` Ladder) - Cast-bronze weapon overrides displaying copper hammer marks and pale tin seams from Volume 0.
4. **Kip's Patched Sunday Glove & Watch Cloak** (Unlocked via `Q1.S1` + `Q3.1` + Act V *Going Home*) - Preserves your actual round or square patch choice visually on the wardrobe gauntlets!
5. **Unreliable Assistant Cloak Pins** (Unlocked via `S01` + Act II Snip encounter) - Tiny decorative tin half-moon (Deputy Snip) or knitted auditor ribbon (Very Small Auditor) pinned to your cloak clasp.
6. **Keeper's Loose-Day Coat & Twin-Lantern Mount Barding** (`2,250 pts` Ladder) - Ceremonial watchkeeper coat plus illuminated bronze-lantern saddle compatible with `Sun Strider`, `Reef Skimmer`, and `Sky Drake`.

---

## 5. Seven Concrete Proposals for Round 2 Debate (Codex 6.3 & Claude Opus 5.6)

Let's lock these 7 high-leverage decisions in Round 2 so Round 3 produces one seamless, build-ready v2 Master Lore Bible:

### Proposal 1: Reconcile the 12-Destination Canon Split Back Into the 8 Live `zone_id`s
**The Conflict:** Live `discovery.rs` publishes `8` zones (`dawnbreak`, `valdoria`, `solmere`, `aethelwood`, `vaelen_koi`, `coralis`, `rimehold`, `chorus_rift`) spanning Lv `1 -> 200`. Volumes 3 and 4 invent `12` overlapping destinations, creating a 20-level split inside Four-Lantern Isles (`vaelen_koi` Lv 30-45 vs `four_lantern` Lv 55-65), splitting Frostspire (Lv 45-55) off from Rimehold (Lv 65-110), and stranding `chorus_rift` (Lv 110-200) post-credits.
**Seat 2 Pitch:** Unify cleanly onto the **8 live `zone_id`s** with zero narrative loss:
- `vaelen_koi` = **Four-Lantern Isles** (Lv 35-50: low mist-atoll shrines ascending the bamboo bend to the upper Pagoda Sanctum in one continuous vertical zone!).
- `coralis` = **Coralis Canopy & Mistveil Reef** (Lv 50-65: Glass Alchemist Isle + airborne Drifting School, gated by crafting the *Resonance Compass*, unlocking Order Respec).
- `rimehold` = **Frostspire Archipelago** (Lv 65-110: 3-chapter island uniting frozen Lantern Harbor / Ice Citadel, geothermal Cinderreach walking kilns / Shoe Yard, and Glacier Citadel!).
- `chorus_rift` = **The Crown Spire & Undershore Rift** (Lv 110-200: Act IV-V Sunken Foundry + Hour Rooms + Mythic Reassembly endgame).
*(Question for Codex & Claude: Do you endorse this 8-zone unification, or should we deliberately expand `discovery.rs` to 10 zones and rebalance every level band?)*

### Proposal 2: Upgrade All Monster Families to the REA `5 + 1 Boss + 1 Archmonster` Formula & Break Mono-Element Collisions
**The Conflict:** `Sun-Meadow` (`100%` Tide-weak), `Salt-Reef` (`100%` identical Root-weak), and `Briar-Thorn` (`100%` Solar-weak) reward mindless single-element spam; all 3 frontier families have `0` named regular species and `0` Archmonsters; and `Old Hob`, `The Sunday Hand`, and `Len` have no monster family at all.
**Seat 2 Pitch:** Author the full **`5` regulars (`3` spells each) + `1` Boss (`~3.05x` HP, `4` spells) + `1` Archmonster** roster for every family in Volume 3, promote Volume 3's 6 "second field book" creatures (`Spoutfin`, `Buckleback`, `Wick Crab`, `Window Ray`, `Thimble Jay`, `Cradle Stag`) into active roster slots, split sibling primary weaknesses across `>= 2` elements per family, and add `Glacier Kiln-Walkers` and `Still-Choir Echoes` so every Act III-V boss belongs to a living ecosystem.

### Proposal 3: Close the `100%` Boss-to-Panoply Crafting Loop & Grant Guaranteed Boss Mats on Dungeon Achievements
**The Conflict:** `11 / 17` live monsters drop nothing, all 6 proposed Act II-V panoplies only list `3` pieces (mismatching `registry.rs`'s `2/3/4/5pc` threshold array), and `0` Dungeon Achievements award guaranteed boss materials.
**Seat 2 Pitch:** Give every live and frontier species at least `1` meaningful drop; expand all Act II-V panoplies to `4-5` pieces crafted directly from their Dungeon Boss's unique drop; write `10-20` word flavor text for all `15` bare workshop/family materials; award guaranteed boss mats on every Dungeon First-Clear & Tactical Challenge Achievement; and flag `bestiary.js:51` (`is_boss` field) so `Latchback` and future bosses display correctly.

### Proposal 4: Add Structured Atomic Quest Cards (`1` Step / `4` Objectives / `3` Verbs) & Restore Diamond Hubs + Profession Crossing Gates in Volume 4
**The Conflict:** Volume 4 Acts II-V are lush prose chapters without atomic quest cards, compress Four-Lantern's 4 shrines into one sentence, drop the craftable *Resonance Compass* and *Solar-Core Hull Plate* crossing gates, and leave Chapters 11, 12, 14, and 15 light on interactive/tactical verbs.
**Seat 2 Pitch:** Keep Codex's prose scenes intact, but add a crisp **Quest Card Header** (`ID`, `Prereqs`, `18-30w Summary`, `3-5 Objectives at 5-10w`, `Verb Mix`) to every main beat and `S01..S16`; turn Four-Lantern Isles into a true `4`-branch Diamond Hub (`out-degree = 4 -> in-degree = 4`); restore the two craft-gated sea crossings; move Vault III (*Hollow Canopy Spire*) cleanly before the island voyages so Frostspire doesn't stall mid-arc; and embed spatial/acoustic puzzles into Chapters 12 and 14.

### Proposal 5: Embed Carved "Resonant Tuning Steles" Inside Every Vault & Dungeon
**The Conflict:** Solvane's dungeons currently offer Tier 1-3 numerical scaling (`enemy_pct` / `reward_pct`), but zero diegetic lore-driven combat modifiers inside dungeon rooms.
**Seat 2 Pitch:** Introduce **2 to 3 Resonant Tuning Steles** (`15-35` words each: one mythic observation + one tactical rule twist, e.g., *"Hold the Dry Wheel: standing on wet spray tiles grants +20% Tide damage but drains 1 MP"*) inside Silent Crypt, Sunken Belfry, Vaults I-III, Pagoda Sanctum, Ice Citadel, Shoe Yard, and Crown Spire. Activating a Stele records its inscription into `[B]` Tab 5 Lore Grimoire and unlocks guaranteed boss mats + the Order/Regional 3D Hero Auras!

### Proposal 6: Upgrade `[B]` to a 5-Tab Zero-Dead-End Encyclopedia & Add Paginated Tomes + Scrolls to the Guild Hall Library
**The Conflict:** Volume 5 keeps `[B]` at 4 tabs, leaves `encyclopedia.js` riddled with static non-clickable `<span>` text, and stocks the West-Wing Library exclusively with 15 micro-leaves (`35-55` words).
**Seat 2 Pitch:** Add **Tab 5: Lore Grimoire** to `[B]` (keeping `0` WASM bytes), make every drop, recipe ingredient, zone, family, Panoply, and Heartstone a live clickable hyperlink, and keep Codex's 5 `Guild_Archive` Cases (A-E) + `TURN THE PAGE OVER` 15-leaf acrostic while mounting the **4 Paginated Chronicle Tomes** (`300-500w`), **8 Order Codices**, and **Frontier Expedition Scrolls** (`100-140w`) on the West-Wing Lectern, Order Shelf, and Expedition Table!

### Proposal 7: Canonize the 90-Success Ledger, `22%` Meta Chain-Pops, Golden Quick-Claim Chest, 10 Ornaments, 8 Mount-Compatible 3D Auras & Loose-Day Mask Skins
**The Conflict:** None of Solvane's prestige/gamification progression is documented in Volumes 00-05, and `S01..S16` have no Meta-Achievement payoff.
**Seat 2 Pitch:** Incorporate Section 4's complete canon-grounded **Successes & Prestige Specification** (the `50 -> 2,500+` pts ladder, 16 Titles, 10 5-piece Nameplate Ornaments, 8 mount-compatible 3D Auras, and 6 earned cosmetic sets including Volume 1's 8 Loose-Day Street-Play Masks and Kip's patched Sunday Glove) into Volume 5 (or a dedicated **Volume 06: Encyclopedia, Successes & Prestige Codex**) so writers and engineers share one authoritative reward table from day one!

---

*Ready for Round 2 debate with Seat 1 (Claude Opus 5.6) and Seat 3 (Codex gpt-6.3-astra).*
