# Early-Game Gear Acquisition, Starter Panoplies, and Regional Loot Curve: Clean-Room REA Study and Solvane Blueprint

**Date:** 2026-12-23
**Method:** Read-only clean-room structural inspection via REA 7.1.0 (`/Users/s/orca/projects/rea`) of locally installed Dofus Retro, Dofus 3 Unity, and Wakfu data archives, paired with a forensic line-by-line audit of Solvane's live server, kernel, quest, drop, workshop, and UI codebase.
**Clean-Room Boundary:** Zero proprietary sprites, icons, audio, strings, lore, formulas, or source code from any Ankama title are copied into Solvane. Every item, panoply, currency, monster anchor, and recipe in Section 4 is 100% original Solvane Sun-Ink design calibrated from extracted structural math.

---

## 0. Measurement Boundary and REA 7.1.0 Verification Receipts

All three locally installed games were validated first through REA 7.1.0 domain container verifiers (`unityfsFormat.ts`, `zipEndOfCentralDirectory.ts`, `swfMovie.ts`) before structural table extraction:

| Game Install | Container Format Verified via REA 7.1.0 | Verified Files & Bytes | Structural Tables Extracted | Measurement Boundary Note |
| :--- | :--- | :--- | :--- | :--- |
| **Dofus 3 Unity** | UnityFS v8 (`flags=579`, LZ4/LZMA-alone blocks, SerializedFile v22) | `212 / 212` `.bundle` files (`5,772,398` B) | `18` `DataRoot` tables (`Items`, `ItemSets`, `ItemTypes`, `ItemSuperTypes`, `Monsters`, `MonsterRaces`, `SubAreas`, `Quests`, `QuestSteps`, `QuestObjectives`, `QuestStepRewards`, `Recipes`, `Achievements`, `AchievementRewards`, `Effects`, `Dungeons`, `i18n_en/fr`) | Full offline binary coverage of all starter/regional items, sets, quest steps, recipes, achievements, and exact per-grade monster drop rates. |
| **Wakfu** | Single-volume ZIP (`bdata/*.jar`, `i18n/*.jar`, `wakfu-client.jar`) + rolling `apC`/`apJ`/`apL` binary stream | `114 / 114` `bdata` JARs (`27,001,064` B), `4 / 4` `i18n` JARs (`23,103,514` B), `19,460` client classes (`33,647,016` B) | `10` decoded tables (`ITEM` 20,492, `ITEM_SET` 355, `ITEM_TYPE` 200, `MONSTER` 2,941, `LOOT_LIST` 2,262, `WORLD_LOOT_LIST` 50, `EXCHANGE_IE_PARAM` 110 Croupiers, `DUNGEON` 153, `RECIPE` 5,481, `MONSTER_TYPE`) | 100% byte-exact assertions on every decoded row; `texts_en.properties` joined for slot/machine/set classification. |
| **Dofus Retro** | Compressed Flash `CWS` SWF (`loader.swf`, `modules/core.swf`, `data/tutorials/*.swf`) | `3 / 3` core SWFs (`5,234,875` B), `115 / 115` tutorial SWFs (`102,815` B) | `18,939` AS2 constant-pool symbols in `loader.swf`, `665` UI exports in `core.swf`, `115` tutorial action scripts | Local Retro install fetches `lang/*.swf` item/drop dictionaries remotely from CDN (`config.xml`), so numeric item/drop tables are drawn from Dofus 3 Unity's full local archive while Retro's client SWFs verify classic UI/equip ergonomics and tutorial step triggers. |

---

## 1. Dofus Retro and Dofus 3 Unity: Starter Panoplies and Early Pacing Math

### 1.1 Time, Quests, and Fights to 1st, 3rd, and 6th Equipped Starter Pieces

The defining psychological contract of the Dofus onboarding loop (verified across Retro's tutorial SWFs `11`/`12`/`13` + `loader.swf` and Dofus 3 Unity's `QuestsDataRoot` / `QuestObjectivesDataRoot` / `MonstersDataRoot`) is **zero dead air before the first wearable drop**:

| Milestone | Elapsed Playtime | Cumulative Fights / Quests | Exact Binary Mechanism Verified |
| :--- | :--- | :--- | :--- |
| **1st Equipped Piece** | **~2 minutes** | **Fight #1** (Tutorial Q#2502 Step 3168 -> 3170) | First tutorial monster (Lv 1) has a **100.0% drop rate** on a Lv 1 Weapon gated by active tutorial objective (`Qa=2502&Qo=19172`). The very next forced tutorial beat (Step 3170) is `Equip Items`, teaching double-click-to-equip immediately. |
| **2nd & 3rd Equipped Pieces** | **~5 to 7 minutes** | **Fight #2 + 1st Guided Craft** (Steps 3172 -> 3188, hero hits Lv 2) | Second tutorial monster (Lv 2) drops a Lv 1 Shield at **100.0%** (`Qa=2502&Qo=19257`), followed immediately by a guided harvest + craft beat (`Obj#19254`, crafting a Lv 1 Ring). A brand-new Lv 1-2 character walks onto the starter island wearing **3 real pieces** before taking a single open-world step. |
| **Full 6-Piece Quest Starter Panoply** | **~15 to 25 minutes** | **~6 sequential starter quests** (Lv 1 to Lv 7) | Zero RNG. Classic Retro/Dofus Boon-style cadence awards **1 dedicated armor/jewelry slot per sequential island errand** (Belt -> Boots -> Ring -> Cloak -> Amulet -> Hat across quest steps `333, 347, 349, 363, 364, 371`), and modern Dofus 3 Unity reinforces it with a dedicated 6-slot crafting quest (`Q#1651`, Lv 7) plus weapon/shield quest (`Q#2513`, Lv 8), each recipe needing only `2x` common starter mob mat + `2x` starter harvest mat, while early island quests hand out `5x` mat bundles directly. |
| **First Farmable World Drop** | **~10 to 15 minutes** | **Fights #3 to #6** (first 1 to 2 open-world packs) | Starter island open-world mobs drop the **6-piece Young Adventurer Set (Lv 4-9)** at a flat **`20.0%` per mob** (zero prospecting lock!), so a 2-to-3 mob pack yields a `36% to 49%` chance of a wearable drop on the very first pack! |

**Dofus Retro Client UX Confirmation (`loader.swf` + `data/tutorials/*.swf`):**
Even in the oldest AS2 codebase, early gear satisfaction relies on four concrete UI hooks verified in `loader.swf`:
1. `DOUBLE_CLICK_TO_EQUIP`: zero-friction equipping straight from inventory/loot panels.
2. `ItemSetViewer` & `ItemSetToolTip`: hovering any piece immediately previews both current equipped count (`2/6`) and exact upcoming threshold bonuses (`3/6`, `4/6`, `6/6`) so players always see their next dopamine milestone.
3. `EncyclopediaDropsGrid` & `totalPartyProspection`: transparent drop-rate visibility so players know *which* family drops *which* missing slot.
4. Guided tutorial equip triggers (`isTutorialModeInFight`, `INTERAC_SET`, `SPELL_CONTAINER_SELECT`) that pair combat mastery with immediate equipment upgrades.

### 1.2 Complementary Dual-Track Starter Architecture (Quest Set vs. Farmable World Set)

Dofus never makes a new player choose between "questing with zero loot" or "grinding with harsh RNG." It runs **two parallel 6-piece starter panoplies** on the starter island:

| Structural Layer | Level Band | Piece Count | Slot Allocation & Acquisition Rule | Drop Rate & Anti-Inflation Guard | Pity / Craft Fallback |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Track A: Zero-RNG Quest Starter Set** (Intrepid `#150` / Boon `#69`) | Lv 1 | 6 core armor/jewelry (+2 weapon/shield) | Sequential slot-by-slot quest rewards (`Belt -> Boots -> Ring -> Cloak -> Amulet -> Hat`), plus 100% tutorial drops for Weapon & Shield. | `100%` guaranteed (quest-gated criteria `Qa=...&Qo=...`). | `2x` mob mat + `2x` harvest mat craft quest (`Q#1651`). |
| **Track B: Farmable Starter Island Set** (Young Adventurer `#5`) | Lv 4 to 9 | 6 pieces (Ring, Amulet, Belt, Boots, Cloak, Hat) | **1 dedicated slot per starter-island monster family** across all 6 biomes (Spiritabbys -> Ring Lv 4; Field Mobs -> Amulet Lv 5; Gloots -> Belt Lv 6; Island Gobballs -> Boots Lv 7; Spirit Fires -> Cloak Lv 8; Island Chafers -> Hat Lv 9). | Flat **`20.0%`** across ALL monster grades, **zero prospecting threshold**, protected from endgame bot flooding by a player-level cap criterion **`PL>0&PL<55..60`**! | Every piece has a **2-ingredient craft recipe** using `50%..59%` drop-rate island mats + `5x` quest mat rewards. |
| **Track B2: Secondary Vitality Starter Set** (Soul `#376`) | Lv 7 to 8 | 3 pieces | Drops alongside Young Adventurer across 3 island families. | Flat **`20.0%`** (`PL>0&PL<58..59`). | Craftable from island mats. |
| **Starter Island Dungeon Boss Set** (Kardorim `#375`) | Lv 12 | 3 pieces | All 3 pieces drop directly from the Lv 10 island dungeon boss. | Flat **`20.0%`** per piece (`1 - 0.8^3 = 48.8%` chance of >=1 boss piece on first clear!). | Craftable from `4x` Boss Skull; **5 dungeon achievements award `2x` Boss Skull each** (100% deterministic boss pity). |
| **First Mainland Specialization Sets** (6 Elemental Piwi Sets `#60-62, #70-72`) | Lv 7 to 12 | 6 pieces per color/element | Each color species drops all 6 slots of its elemental set. | **`2.83%`** per piece x 6 slots = **`15.8%`** chance of *any* piece per mob killed (`~40%` per 3-mob pack!). | `3x` Color Feather + `3x` island mat; zone achievement awards `10x` of every color feather. |
| **Regional Mainland Progression** (Gobball `#1`, Sponge, Tofu, Royal Gobball `#4`, Prespic `#31`, Kwak `#2, #13-15`) | Lv 15 to 42 | 5 to 8 pieces | Spread across 2 to 4 species per family + Archmonsters (`2x` drop multiplier). | Steps down cleanly: `1.06%` (Lv 20 Gobball) -> `0.5%..1.0%` (Lv 22-32 Tofu / Royal Gobball) -> `1.0%` regular / `2.0%` Archmonster (Lv 33-42 Prespic & Kwak), all capped by `PL < itemLv + 51`. | 100% of pieces remain deterministically craftable; Achievements grant `10x` regular mats and `2x` boss mats per milestone. |

**Key Quantitative Takeaway on Early Drop Rates (n=239 direct Lv <= 45 equipment drops in Dofus 3 Unity):**
- **Starter Island (Lv 1-12):** **`20.0%`** flat per piece (6-biome slot rotation = players explore the entire island organically to complete the set).
- **First Mainland Specialization (Lv 7-12):** **`2.83%`** per piece across 6 pieces (`15.8%` aggregate per mob).
- **Mid-Early Mainland (Lv 15-42):** **`1.0%` median** (`0.5%..2.0%`) per piece, explicitly paired with high-rate (`50%..59%`) family material drops so crafting takes over cleanly as the deterministic backbone.
- **Anti-Inflation Level Band (`PL < itemLv + 51`):** Dofus solves the classic MMO economy dilemma ("high starter drop rates get farmed by max-level bots") simply by gating generous direct gear drops to players within 50 levels of the item!

### 1.3 Set Bonus Escalation and AP/MP Threshold Curves (All 103 Lv 1-45 Non-Cosmetic Sets)

Parsing all `103` non-cosmetic Lv 1-45 sets in `ItemSetsDataRoot` reveals an unmistakable progression curve:

- **Set Size Distribution (Lv 1-45):** `{2pc: 38, 3pc: 31, 4pc: 8, 5pc: 2, 6pc: 8, 7pc: 9, 8pc: 6, 9pc: 1}`. Starter/early sets use large **6-to-8 piece panoplies** (easy to understand, fills the whole paperdoll), while Lv 35-45 transitions into **compact 2-to-4 piece sets** that enable mix-and-match theorycrafting.
- **Linear Starter Power Curve:**
  - *Boon Set (Lv 1, 6-8pc):* `+3/+6/+9/+12/+15/+18/+21` Vitality and all 4 primary stats, `+1/+2/+3/+4/+5/+8/+10` Wisdom across `2..8` pieces. Every single new equipped piece triggers an immediate, legible stat bump.
  - *Young Adventurer Set (Lv 4-9, 6pc):* `+5/+10/+10/+15/+20` all primary stats + `+2/+2/+3` all damage at `4/5/6pc` (a crisp step above Boon while overlapping nicely at 2pc/3pc during the transition).
  - *Elemental Piwi Sets (Lv 7-12, 6pc):* `+10/+20/+30` primary element at `2/3/4pc`, `+3` elemental damage at `5pc`, and **`+1 Range` at `6pc`** (first tactical range breakpoint!).
- **Action/Movement Economy Escalation (Slot Compression Principle):**
  - **Earliest `+1 MP`:** Lv 15 (`Country`, 7/7pc), then Lv 26 (`Tofu`, **`+2 MP`** at 7/7pc), then compressed down to **3/3pc** by Lv 40-44.
  - **Earliest `+1 AP`:** Lv 20 (`Gobball` 7/8pc, `Farmer` 7/7pc, `Bearman` 7/7pc), Lv 25 (`Sponge` 7/8pc), Lv 32 (`Royal Gobball` 7/8pc), then **compressed down to 4/4pc and 4/7pc** at Lv 40-42 (`Kwak` sets: `+1 AP` at 4pc, `+1 Range` at 5pc, `+1 MP` at 7pc!).
  - **Design Principle:** Granting an exciting action/movement bonus early works *without breaking endgame scaling* because early sets require **6 to 7 slots** to unlock it, whereas mid-tier regional sets compress that same `+1 AP` or `+1 MP` into **3 to 4 slots**, freeing slots for relics, offhands, and hybrid builds!

---

## 2. Wakfu: Per-Family Loot Tables, Rarity Escalation, and Croupier Pity Math

Decoding all `10` core Wakfu `bdata` binary tables (`20,492` items, `10,659` non-costume combat equipment items, `2,941` monsters, `110` Croupier exchange machines, `5,481` recipes) exposes a remarkably disciplined, quantized progression system.

### 2.1 Rarity Escalation Across Level Bands (n = 10,659 Combat Equipment Items)

Wakfu strictly controls *when* each rarity tier enters the player's consciousness so rarities retain emotional weight:

| Level Band (Solvane Alignment) | Statted/Combat Equip Count | Common (`R0`) | Unusual (`R1`) | Rare (`R2`) | Mythic (`R3`) | Legendary (`R4`) | Epic (`R7`, Lv 20+) | Relic (`R5`, Lv 50+) | Structural Progression Role |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **Lv 1-15** (Dawnbreak + Crypt) | `832` | `50.4%` | `29.7%` | `13.7%` | `5.9%` | `0.4%` | `0.0%` | `0.0%` | **Common/Unusual backbone (80.1%)**; Rare arrives at dungeon bosses; first Mythic boss chases (`5.9%`). |
| **Lv 16-25** (Valdoria + Belfry) | `277` | `60.3%` | `8.7%` | `11.2%` | `16.6%` | `1.1%` | **`2.2%`** (`6`) | `0.0%` | **First Chase Epics appear at Lv 20** (e.g., `+1 AP`/`+1 MP` trade-off rings/belts/boots); Mythics nearly triple (`16.6%`). |
| **Lv 26-35** (Solmere) | `364` | `71.4%` | `0.0%` | `15.4%` | `12.1%` | `0.5%` | `0.5%` (`2`) | `0.0%` | Unusual phased out; Rare (`15.4%`) + Mythic (`12.1%`) become the active dungeon/craft core. |
| **Lv 36-45** (Aethelwood) | `493` | `79.9%` | `0.0%` | `15.8%` | `4.1%` | `0.2%` | `0.0%` | `0.0%` | Broad Rare overworld/dungeon foundation preparing for the Lv 50 Relic threshold. |
| **Lv 46-65** (Early Midgame) | `1,492` | `57.6%` | `0.0%` | `11.9%` | `25.5%` | `2.5%` | `1.7%` (`26`) | **`0.7%`** (`11`) | **First Relics unlock at Lv 50**; Mythics surge to `25.5%`. |
| **Lv 101-245** (Endgame) | `5,782` | `4.2%` | `0.0%` | `15.8%` | **`37.1%`** | **`36.1%`** | `2.3%` (`132`) | `2.5%` (`145`) | Mythic + Legendary dominate (`73.2%`); Souvenir (`R6`, `2.0%`) unlocks at Lv 200. |

*(Note: Wakfu's `R0` column in Lv 16-45 includes legacy low-rarity world-drop/merchant variants; among active statted dungeon/family progression sets, the live climb is cleanly `R0 Common (Lv 2-5) -> R1 Unusual (Lv 6-12) -> R2 Rare (Lv 9-40) -> R3 Mythic (Lv 12-45) -> R7 Epic / R5 Relic chases`.)*

### 2.2 Quantized Direct Drop Rates: Starter Island vs. Overworld vs. Dungeon Boss

Wakfu does not guess ad-hoc drop rates per item. Its `MONSTER` (`bdata/42.jar`) and `LOOT_LIST` (`bdata/39.jar`) tables enforce **exact quantized drop-rate steps** tied directly to rarity and encounter type:

| Content Layer & Rarity | Verified Exact Base Drop Rate | Real Decoded `bdata` Examples | Aggregate Drop Feel |
| :--- | :---: | :--- | :--- |
| **Starter Island Overworld (`R0` Common, Lv 2-3)** | **`10.0%`** (5 slots) + **`5.0%`** (Belt) | `Incarnam Set (#586)`: Hat, Amulet, Ring, Chest, Cloak (`10.0%` each) + Belt (`5.0%`) on ALL 3 starter mob species (`Distorted Soul`, `Stasified Gobball`, `Corrupted Tofoone`). | **`43.9%` chance of >=1 piece per mob killed** (`1 - 0.9^5 * 0.95`). In a 2-3 mob pack, players loot wearable gear in **Fight #1-2**! |
| **Starter Island Mini-Boss (`R0` Common, Lv 4-5)** | **`60.0%` / `60.0%` / `40.0%`** | `Olavrann the External` drops Boots (`60%`), Ring 2 (`60%`), and Shoulders (`40%`). | **`90.4%` chance of >=1 piece on very first boss kill** (`1 - 0.4 * 0.4 * 0.6`)! |
| **Early Overworld Family Mob (`R1` Unusual, Lv 6-24)** | **`4.0%`** flat (`5.0%` seasonal) | `Gobball Amulet/Ring`, `Tofu Amulet/Ring`, `Twiggy Epaulettes`, `Adventure Amulet/Boots/Belt/Ring` across every mob in the family. | `~7.8%` any-piece chance per mob (`~22%` per 3-mob pack). |
| **Overworld Family Mob (`R2` Rare, Lv 9-45)** | **`0.8%`** flat | `Gobball Cape/Headgear`, `Tofu Cloak/Helmet`, `Red Piwi` pieces, `Crackly Epaulettes`, `Deathburn` pieces. | Rare world bonus thrill, NEVER the sole path (backed by Croupier tokens + crafting). |
| **Dungeon Boss (`R2` Rare, Lv 11-45)** | **`8.0%`** flat (**10x** overworld Rare!) | `Royal Gobball`, `Royal Tofu`, `Shin Larva`, `Maine Goon`, `Royal Piwi`, `Treechnell`, `Morfor`, `Dandel the Boy`. | With 3 boss pieces at `8.0%` each -> **`22.1%` chance of a Rare boss piece per clear**! |
| **Dungeon Boss / Dominant (`R3` Mythic, Lv 15-45)** | **`2.0%`** flat | `Royal Gobball Cape`, `Royal Tofu Helmet`, `Shin Larva Breastplate`, `Osamost Helmet`, `Magmacrak Boots`. | Exciting chase drop, **100% protected by Croupier Token Pity**. |
| **Archmonster (`R4` Legendary) / Early Chase (`R7` Epic, Lv 20+)** | **`0.5%`** (R4) / **`0.8%`** (R7) | `Archseal` drops (`0.5%`), `Satisfaction Ring` Lv 20 (`0.8%`). | Aspirational long-tail jackpot. |

### 2.3 The Three-Tier Family Progression and Standardized Band-Token Croupier Pity

Inspecting Wakfu's early families (`Gobball`, `Tofu`, `Larva`, `Bow Meow`, `Piwi`, `Treechnid`, `Skeleton`, `Crackler`) across `bdata/42.jar`, `bdata/82.jar` (`EXCHANGE_IE_PARAM`), and `bdata/58.jar` (`RECIPE`) reveals Wakfu's signature anti-frustration architecture:

1. **Every Regional Family Escalates Through Three Crisp Tiers:**
   - **Tier A (Overworld Family Set, e.g., `Gobball #41` / `Tofu #44`, Lv 6-12, 8 pieces):** 2 slots drop as Unusual (`4.0%`), 2 slots drop as Rare (`0.8%`) AND sit on the regional Croupier (`50x` tokens), and 4 slots are deterministic 3-ingredient workshop crafts (`1x` rare family drop + `4x` tier glue + `2x` refined mat).
   - **Tier B (Dungeon Boss Set, e.g., `Royal Gobball #244` / `Royal Tofu #243` / `Shin Larva #417`, Lv 12-18, 6 pieces):** 3 Rare slots drop from the boss at **`8.0%`**, 1 Mythic slot drops from the boss at **`2.0%`**, 2 slots (`1 Rare + 1 Mythic`) are craftable from `1x` Boss Mat + family mats, and **ALL `6 / 6` (`100%`) pieces sit on the Croupier Token Machine!** Nobody ever gets trapped by bad boss RNG.
   - **Tier C (Masterwork Craft Set, e.g., `Imperial Gobball #405` / `Imperial Shin Larva #424`, Lv 17-20, 4-6 pieces, all Mythic):** **`100%` deterministic crafting** combining boss mats, family mats, and harvest/refined mats, giving crafters and gatherers top-of-band Mythic power.
2. **Shared Level-Band Dungeon Tokens (Anti-Clutter Currency Design):**
   Instead of inventing 15 isolated single-dungeon tokens that rot in player bags, Wakfu consolidates dungeon tokens by **Level Band** in `bdata/82.jar`:
   - **Lv 1-20 Band (`Coarse Token`):** Unusual (`R1`) = **`10x`**, Rare (`R2`) = **`50x`**, Mythic (`R3`) = **`160x`**.
   - **Lv 21-35 Band (`Basic Token`):** Unusual (`R1`) = **`20x`**, Rare (`R2`) = **`50x`**, Mythic (`R3`) = **`50x` (Lv 18) -> `160x` (Lv 28-35)**.
   - **Lv 36-50 Band (`Imperfect Token`):** Rare (`R2`) = **`50x`**, Mythic (`R3`) = **`160x`**.
   - **Hub Consolidation:** A single regional hub Croupier (`Astrub Machine #265`) stocks **`61` pieces** across all Astrub dungeons (Lv 8-33) under just two band tokens (`Coarse` & `Basic`).
3. **Critical Contrast Between Wakfu and Dofus on Set Bonuses:**
   In modern Wakfu `bdata/36.jar`, only **`17 / 355` sets** retain active set bonuses (`thresholds=[]` on modern sets) because Wakfu moved stat power onto individual pieces to eliminate rigid 8-piece slot locks. Dofus kept active 2..6pc panoply bonuses for milestone excitement while compressing mid/high-level sets to 2..4 pieces. **Solvane already has Dofus-style active panoplies (`registry.rs:209-217`) AND Wakfu-style 12-slot paperdoll + 7-rarity escalation (`paperdoll.rs`)**: combining **Dofus's 2..6pc starter milestone thrills** with **Wakfu's generous starter drops + Dungeon Boss 10x drop boost + Regional Band-Token Croupier/Workshop Pity** gives Solvane the best of both worlds!

---

## 3. Forensic Root-Cause Audit: Why Solvane Currently Feels Stingy on Early Gear

Auditing Solvane's live Rust & TOML files exposes **seven interlocking structural defects** that starve a new Level 1-8 player of wearable gear, trap two milestone rewards behind impossible level gates, and hide drops when they do happen.

### 3.1 Live Dawnbreak Quest & Encounter Audit Table

| Step / Encounter | Live Source File & Lines | XP & Sunmarks | Live Gear Reward / Drop | Actual Player State & Exact Bottleneck |
| :--- | :--- | :--- | :--- | :--- |
| **Hero Creation** | `crates/server-db/src/repository.rs:213-221`, `registry.rs:95, 135-139` | Lv 1 (`0/100 XP`) | `helm_thistledown` (Lv 1 Common, `sun_meadow_kin` 1/4), 4 starter weapons/offhand, Sun Strider mount | **9 of 12 slots start empty** (`Cloak, Amulet, Breastplate, Belt, Boots, Ring1, Ring2, Charm` all blank). Zero active set bonus (`1/4`). |
| **`Q0.1` Bell Tower Greeting** | `crates/server-zone/src/quests/chapter0.rs`, `metadata.rs:29` | `10 XP`, `0` Sunmarks | **ZERO gear** | Lv 1 (`10/100 XP`). Still 1/4 starter helm only. |
| **`Q0.2` Sun-Stone Alignment** | `quests/chapter0.rs`, `metadata.rs:30` | `20 XP`, `0` Sunmarks | **ZERO gear** | Lv 1 (`30/100 XP`). Still 1/4 starter helm only. |
| **`Q0.3` First Practice Duel** | `quests.rs:128-156`, `metadata.rs:31`, `registry.rs:101` | `45 XP`, `25` Sunmarks | Drops `RING_GEAR[0]` = **`cloak_warden_cape` (Lv 8 Rare!)** | **CRITICAL DEADLOCK #1:** Hero is still **Lv 1 (`75/100 XP`)**. `builds.rs:208` enforces `if h.level < g.level && !equipment_legacy_access` (and `builds.rs:143` denies legacy access to new characters holding `weapon_practice_mallet`). **The player CANNOT EQUIP their `Q0.3` quest drop for 7 more levels!** |
| **`Q0.4` Forge Initiate Charm** | `quests/chapter0.rs`, `metadata.rs:32` | `25 XP`, costs `-20` Sunmarks + 3 samples | Unlocks passive flag `initiate_charm` (NOT a paperdoll item) | Reaches **Lv 2 (`0/200 XP`)**. Objective literally says *"Equip your drop and forge the Initiate Charm"*, yet the `Q0.3` drop is locked until Lv 8! |
| **`Q0.5` Ferry Ticket to Valdoria** | `quests/chapter0.rs`, `metadata.rs:33` | `0 XP`, unlocks ferry | **ZERO gear** | No graduation gear reward. |
| **`Q0.S1..Q0.S6` (All 6 Island Errands)** | `quests/errands.rs`, `metadata.rs:34-40` | `20 XP` + `5` Sunmarks each (`120 XP`, `30` Sunmarks total) | **ZERO gear & ZERO crafting mats** | Zero wearable upgrades across all 6 side quests. |
| **Dawnbreak Overworld Packs (`enc 1..10`)** | `data/content/drops.toml`, `crates/server-db/src/encounter.rs:210-316`, `ADR-0027` | `445 XP` total **first-clear ONLY** (`if *first` at `encounter.rs:218`) | **ZERO equipment drops on any Dawnbreak pack!** Materials only; `enc 7` (`echo_wisp`, `Q0.S5` target!) and `enc 10` (`bell_pup` District B!) have **ZERO rows in `drops.toml`** (drop nothing at all!). | **100% material-only open world.** Players fighting packs #1 through #9 NEVER see a single piece of armor or jewelry drop from a monster! |
| **`Q0.C` Silent Crypt Clear (Tier 0, opens Lv 4)** | `crates/server-db/src/dungeon/chest.rs:133-140`, `registry.rs:119` | `125 XP` (first clear) | First clear chest awards **`cloak_rune_pack` (Lv 23 Legendary!)** | **CRITICAL DEADLOCK #2:** A Lv 4 hero clears their first dungeon and receives a **Lv 23 Legendary cloak** they cannot equip for **19 levels**! |
| **Dawnbreak Workshop Crafts** | `crates/server-db/src/workshop.rs:308`, `registry.rs:96-110` | N/A | `boots_hopstep` (Lv 2), `belt_pollen` (Lv 4), `ring_first_chime` (Lv 6), `dawnbreak_initiate` (Lv 5-10), `sun_dew_artisan` (Lv 8-14), `hollow_echo` (Lv 10-15) | **XP CEILING DEADLOCK #3:** Total earnable Dawnbreak XP without paid Crypt key loops is **`790 XP`** (`100` story + `120` errands + `445` 9 packs once + `125` Crypt Tier 0) = **Level 4 (`190/400 XP`)**! Yet `workshop.rs:308` refuses to craft ANY item above `hero.level`, making `ring_first_chime` (Lv 6, needed to complete the starter 4pc `sun_meadow_kin`!) and every Lv 5-15 Dawnbreak/Crypt set **uncraftable on Dawnbreak Isle**! |

### 3.2 Summary of the 7 Root Causes Making Solvane Feel Stingy

1. **Zero Equipment Drops in `drops.toml` Across the Entire Early Game:** Out of `21` total rows in `data/content/drops.toml`, **`20 / 21` are materials or tokens**; the ONLY equipment drop in the entire file is `amulet_unrung_heart` (`2.0%`, Tier 3 Sunken Belfry boss, Lv 25). Zero Dawnbreak, Crypt, or mainland overworld monsters drop wearable gear.
2. **Two Severe Level-Gate Deadlocks on Story/Dungeon Milestones:** `Q0.3` awards a Lv 8 cloak to a Lv 1 hero (`builds.rs:208` rejects equip), and Silent Crypt's first clear awards a Lv 23 Legendary cloak to a Lv 4 hero (`chest.rs:133-140`). The only two gear drops a Dawnbreak player ever receives are unwearable!
3. **Non-Repeatable Dawnbreak Pack XP (`encounter.rs:218`) + Craft Level Lock (`workshop.rs:308`):** Capping Dawnbreak island XP at `790 XP` (Level 4) blocks crafting `ring_first_chime` (Lv 6) and `helm_sun_crest` (Lv 5) while also preventing players from farming Dawnbreak packs to level up.
4. **Zero Gear or Material Rewards Across `Q0.1`, `Q0.2`, `Q0.5`, and `Q0.S1..Q0.S6`:** Eight of the eleven Dawnbreak quests give zero equipment and zero crafting materials.
5. **Two Dead Dawnbreak Encounters (`enc 7` Echo Wisp & `enc 10` Bell Pup):** Completely omitted from `drops.toml`, giving zero items even when killed for `Q0.S5`.
6. **Weak, Disconnected Starter Set Payoff (`sun_meadow_kin`):** Only 4 pieces (requiring a Lv 6 craft blocked by the Lv 4 XP ceiling) and its full 4pc bonus yields just `+12 HP, +4 Dodge, +6 Solar, +6 Gale` with zero `+1 MP` or `+1 AP` thrill.
7. **Invisible Loot UX on Regular Combat (`proto/src/world/tactics.rs`, `world_room/combat.rs:211-230`):** `BattleReward` transmits only `{ xp_gained, kamas_gained, region_seal, progression }` and omits dropped items completely! Regular fights show no item drop card, no rarity glow, no stat comparison delta, and no 1-click "Equip Now" button.

**Bottom-Line Quantitative Reality Today:**
- **Fights/quests to 1st *wearable* gear upgrade beyond creation helm:** Must reach **Lv 2**, farm mats, walk to Farmer's Mill stand 1, and manually craft `boots_hopstep` (**~5 to 8 fights + workshop trip; 0 dropped gear**).
- **Fights/quests to 3rd wearable slot & 2pc bonus:** Must reach **Lv 4** (`~10+` quests/fights) and manually craft `belt_pollen` (`2/4 sun_meadow_kin`: `+6 HP, +3 Gale`).
- **Fights/quests to 4pc `sun_meadow_kin`:** **Impossible on Dawnbreak Isle without burning paid Crypt key runs**, because `ring_first_chime` requires Lv 6 while island XP caps at Lv 4!

---

## 4. 100% Original Solvane Early-Gear and Regional Panoply Blueprint

Guided by the exact structural math from Dofus 3 Unity, Dofus Retro, and Wakfu, this blueprint preserves Solvane's 12 paperdoll slots (`paperdoll.rs:6-31`), 7 rarities (`Common..Relic`), 4 elements (`Solar, Tide, Gale, Root`), and ADR-0027 power scaling while making Dawnbreak Isle through Aethelwood feel generous, readable, and deeply rewarding from **Fight #1**.

### 4.1 Dawnbreak Isle Dual Starter Panoplies (Lv 1 to Lv 7)

Just as Dofus pairs a **Zero-RNG Quest Set** with a **20% Farmable Overworld Set**, Dawnbreak Isle receives two complementary **6-piece starter panoplies** (extending `Panoply.thresholds` in `registry.rs:153` from `[Grants; 4]` to `[Grants; 5]` for cumulative piece counts `2, 3, 4, 5, 6`).

#### Track A: Quest-Guaranteed Starter Panoply - *First-Watch Wayfarer Set* (`first_watch_wayfarer`, 6 pieces, Lv 1-4)
Zero RNG. Every single main story beat and early island milestone hands the player an **immediately equippable** piece (`hero.level >= item.level` guaranteed at receipt!), completely eliminating Deadlocks #1 and #2.

| Piece # | Slot (`paperdoll.rs`) | Original Solvane Item ID & Display Name | Req Lv | Rarity | Piece Stats (`Grants`) | Guaranteed Source (Zero RNG) | Player Timeline |
| :---: | :--- | :--- | :---: | :--- | :--- | :--- | :--- |
| **1** | `Boots` (7) | `boots_wayfarer_chalk` (**Wayfarer's Chalk Boots**) | **Lv 1** | Common (0) | `+8 HP, +3 Dodge` | **`Q0.1` Bell Tower Greeting** (replaces empty gear reward) | **~2 min (0 fights)** |
| **2** | `Ring1` (8) | `ring_first_watch_signet` (**First-Watch Brass Signet**) | **Lv 1** | Common (0) | `+4 HP, +4 Mastery` | **`Q0.2` Sun-Stone Alignment** (instant **2/6 set bonus** before Fight #1!) | **~4 min (0 fights)** |
| **3** | `Cloak` (1) | `cloak_dawn_bell_mantle` (**Dawn-Bell Mantle**) | **Lv 1** | Uncommon (1) | `+12 HP, +3 Solar, +3 Tide` | **`Q0.3` First Practice Duel** (replaces unwearable Lv 8 `cloak_warden_cape`! Immediate **3/6 bonus** + `Q0.4` "Equip your drop" works cleanly!) | **~6 min (Fight #1)** |
| **4** | `Belt` (6) | `belt_wayfarer_lantern` (**Wayfarer's Lantern Sash**) | **Lv 2** | Uncommon (1) | `+12 HP, +4 Lock, +3 Root` | **`Q0.4` Forge Initiate Charm** (awarded alongside permanent `initiate_charm` unlock; **4/6 bonus!**) | **~10 min (Fight #2)** |
| **5** | `Amulet` (4) | `amulet_sun_ink_pendant` (**Sun-Ink Pendant**) | **Lv 3** | Uncommon (1) | `+8 HP, +5 Mastery, +6 Init` | **2nd Dawnbreak Errand Milestone** (e.g., `Q0.S2` Ferryman's Ledger or `Q0.S5` Hollow Echo Clear; **5/6 bonus!** All other errands `Q0.S1..Q0.S6` award `3x` local Dawnbreak craft mats!) | **~18 min (~5 fights)** |
| **6** | `Head` (0) | `helm_wayfarer_lantern` (**Wayfarer's Lantern Hood**) | **Lv 4** | Rare (2) | `+16 HP, +4 Solar, +4 Gale, +4% All Res` | **`Q0.C` Silent Crypt First Clear (Tier 0)** (replaces unwearable Lv 23 `cloak_rune_pack`! **6/6 full panoply + `+1 MP` thrill!**) | **~25 min (1st Dungeon)** |

**`first_watch_wayfarer` Cumulative Set Thresholds (`2 / 3 / 4 / 5 / 6` pieces):**
- **2pc (Lv 1, `Q0.2`):** `+10 Max HP, +4 Mastery`
- **3pc (Lv 1, `Q0.3`):** `+10 Max HP, +4 Dodge, +4 Mastery` *(Cumulative: `+20 HP, +4 Dodge, +8 Mastery`)*
- **4pc (Lv 2, `Q0.4`):** `+12 Max HP, +4 Lock, +4 Mastery` *(Cumulative: `+32 HP, +4 Lock, +4 Dodge, +12 Mastery`)*
- **5pc (Lv 3, Errand):** `+12 Max HP, +4% All Res, +6 Initiative` *(Cumulative: `+44 HP, +4 Lock, +4 Dodge, +12 Mastery, +4% All Res, +6 Init`)*
- **6pc (Lv 4, `Q0.C`):** **`+1 MP`**, `+16 Max HP, +6 Mastery` *(Cumulative: **`+60 HP, +1 MP, +18 Mastery, +4 Lock, +4 Dodge, +4% All Res, +6 Init`**)*

*(Note: `Q0.5` Ferry Ticket to Valdoria also awards a **Lv 5 Uncommon Charm**, `charm_ferry_bell` [`+10 HP, +5 Mastery, +5 Init`], filling the `Charm` slot right as the hero boards the ferry!)*

#### Track B: Farmable Open-World Starter Panoply - *Sun-Meadow Pilgrim Set* (`sun_meadow_pilgrim`, 6 pieces, Lv 1-6)
Evolves and cleanly extends Solvane's existing 4-piece `sun_meadow_kin` (keeping all 4 existing item IDs `helm_thistledown`, `boots_hopstep`, `belt_pollen`, `ring_first_chime` for zero save breakage while adjusting `belt_pollen` to Lv 3 and `ring_first_chime` to Lv 4, and adding `Breastplate` + `Cloak`!). Each Dawnbreak monster family owns **1 dedicated slot** at generous **15% to 22% drop rates** (matching Dofus's 20% Young Adventurer + Wakfu's Incarnam drop cadence), backed by **3 safety rails**:
1. **Guaranteed First-Win Drop:** Clearing the hero's very first open-world Dawnbreak pack (`enc 1` or `enc 3`) guarantees a 100% drop of that pack's signature piece so players experience real monster-dropped loot in Fight #1-2!
2. **5-Fight Slot Pity Counter:** Every Dawnbreak pack kill increments a per-slot pity counter (`+20%` additive bonus after 2 misses, guaranteeing the drop on Fight #5 at worst).
3. **2-Ingredient Workshop Craft Fallback + Repeatable Island XP:** Every piece is craftable at Farmer's Mill / Bellwright's Forge using only `2x` to `3x` common mats (`55%..70%` drop rate) from the exact same mobs, `workshop.rs:308` allows crafting up to `hero.level + 2`, and Dawnbreak packs grant **repeatable XP (50% XP on repeats after first-clear 100%)** so players can smoothly reach Lv 6-8 on the island!

| Piece # | Slot | Solvane Item ID & Name | Req Lv | Rarity | Piece Stats (`Grants`) | Dawnbreak Mob Family & Encounters | Direct Drop Rate (PL <= 20 Cap) | Cheap Workshop Craft Pity |
| :---: | :--- | :--- | :---: | :--- | :--- | :--- | :---: | :--- |
| **1** | `Head` (0) | `helm_thistledown` (**Thistledown Cap**, existing) | **Lv 1** | Common (0) | `+15 HP, +4 Gale` | **Bell Pup** (`enc 1, 2, 10` - fixes dead `enc 10`!) | **`22%`** (+ starter kit / salvage spare) | `2x` Meadow Tuft + `2x` Soft Brass |
| **2** | `Boots` (7) | `boots_hopstep` (**Hopstep Boots**, existing) | **Lv 2** | Uncommon (1) | `+6 HP, +5 Dodge, +4 Gale` | **Chalk Beetle** (`enc 3, 4`) | **`20%`** (100% on 1st `enc 3` win!) | `2x` Chalk Carapace + `2x` Dew Reed |
| **3** | `Belt` (6) | `belt_pollen` (**Pollen Sash**, existing, tuned Lv 4 -> 3) | **Lv 3** | Uncommon (1) | `+15 HP, +5 Solar, +3 Dodge` | **Thorn Sprout** (`enc 5`) | **`18%`** | `2x` Sun Pollen + `2x` Thorn Fiber |
| **4** | `Ring2` (9) | `ring_first_chime` (**First Chime**, existing, tuned Lv 6 -> 4) | **Lv 4** | Uncommon (1) | `+6 HP, +4 Solar, +5 Gale` | **Echo Wisp** (`enc 7` - fixes dead `enc 7`!) | **`18%`** | `2x` Wisp Ash + `2x` Copper Clapper |
| **5** | `Breastplate` (5) | `plate_sun_dew_jerkin` (**Sun-Dew Jerkin**, NEW - fills empty chest slot!) | **Lv 5** | Rare (2) | `+24 HP, +6 Solar, +4 Lock` | **Briarback & Wild Bell-Hound** (`enc 6, 8`) | **`16%`** | `3x` Briar Hide + `2x` Sun-Dew Resin |
| **6** | `Cloak` (1) | `cloak_cloister_shawl` (**Cloister Bell-Shawl**, NEW) | **Lv 6** | Rare (2) | `+18 HP, +6 Gale, +6 Solar, +5 Init` | **Cloister Sentinel** (`enc 9`, island elite pack) | **`15%`** | `3x` Cloister Linen + `2x` Bell Shard |

**`sun_meadow_pilgrim` Cumulative Set Thresholds (`2 / 3 / 4 / 5 / 6` pieces):**
- **2pc (Lv 2):** `+10 Max HP, +6 Solar, +6 Gale`
- **3pc (Lv 3):** `+12 Max HP, +4 Dodge, +6 Solar, +6 Gale` *(Cum: `+22 HP, +4 Dodge, +12 Solar, +12 Gale`)*
- **4pc (Lv 4):** `+14 Max HP, +4 Dodge, +8 Solar, +8 Gale` *(Cum: `+36 HP, +8 Dodge, +20 Solar, +20 Gale`)*
- **5pc (Lv 5):** `+16 Max HP, +6 Initiative, +8 Solar, +8 Gale` *(Cum: `+52 HP, +8 Dodge, +6 Init, +28 Solar, +28 Gale`)*
- **6pc (Lv 6):** **`+1 AP`**, `+16 Max HP, +6% Solar/Gale Res` *(Cum: **`+68 HP, +1 AP, +8 Dodge, +6 Init, +28 Solar, +28 Gale, +6% Sol/Gal Res`**)*

**Why Both Starter Sets Synergize Without Breaking Midgame Balance:**
- **Early Hybrid Builds Work Immediately:** A Lv 4-5 player can run **4pc `First-Watch Wayfarer` (`Boots, Ring1, Cloak, Belt`) + 2pc `Sun-Meadow Pilgrim` (`Head, Ring2` or `Breastplate`)**, filling **7 to 8 paperdoll slots** (plus starter weapon/offhand + Lv 5 Ferry Charm = **10/12 slots active!**) before stepping off Dawnbreak Isle!
- **Slot-Compression Progression Preserved:** `sun_meadow_pilgrim` requires **all 6 slots** to unlock `+1 AP` at Lv 6 (giving players a thrilling early taste of 7 AP combat), while `valdoria_vanguard` (Lv 18-22) and `bell_archon_relic` (Lv 21-25) compress that same `+1 AP` into **just 3 slots**, making every mainland regional set an immediate, massive upgrade!

---

### 4.2 Regional and Dungeon Escalation Map (Dawnbreak Lv 1-15 -> Valdoria Lv 15-25 -> Solmere Lv 25-35 -> Aethelwood Lv 35-45)

Every single one of Wave 38 Grand Mainland's **18 `CLEARINGS` pack anchors** (verified in `tools/blender/mainland/layout.py`) and both 3-chamber dungeons (*Silent Crypt*, *Sunken Belfry*) maps cleanly to a regional panoply using Solvane's **Tri-Path Acquisition Guarantee**:
1. **Direct Mob / Boss Drop** (quantized by rarity & tier, with anti-inflation level cap `PL <= itemLv + 20` and 8-fight overworld / 1st-clear boss pity),
2. **Regional Band Dungeon Token Quartermaster ("Bell-Keep Croupier")** using **4 shared regional band tokens** (inspired by Wakfu's band-token consolidation so bags never clutter with single-boss currencies),
3. **Deterministic Workshop Craft Pity** (`workshop.rs` craft recipes requiring local mob mats + optional regional band token).

#### Shared Regional Band Token Schedule (Wakfu-Calibrated Standardized Pity Pricing)

| Regional Band Token | Earned From (Every Clear & Daily/Errand) | Uncommon Piece Cost | Rare Piece Cost | Mythic Piece Cost | Legendary / Boss Chase Cost |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **Dawn Seal** (Lv 4-15) | Silent Crypt (Tier 0-3: `4 / 7 / 10 / 14` per clear) + Dawnbreak/Crypt elites | `12x` | `25x` | `55x` | N/A |
| **Valdoria Crest** (Lv 15-25) | Sunken Belfry (Tier 1-3: `8 / 12 / 18` per clear) + Valdoria patrols/bounties | N/A | `30x` | `65x` | `120x` (Legendary / Epic) |
| **Solmere Pearl** (Lv 25-35) | Solmere Coastal Vault / Reef Dungeon (`10 / 15 / 22` per clear) + Solmere patrols | N/A | `35x` | `75x` | `140x` (Legendary / Relic) |
| **Aethelwood Heart** (Lv 35-45) | Aethelwood Root-Spire Dungeon (`12 / 18 / 25` per clear) + Aethelwood patrols | N/A | N/A | `80x` | `150x` (Legendary / Epic) |

#### Complete Wave 38 Grand Mainland (18 Anchors) & Dual-Dungeon Loot Escalation Table

| Region & Level Band | Wave 38 Anchors / Dungeon Chambers (Exact IDs) | Target Solvane Panoply & Chase Items | Rarity Escalation | Direct Drop Rates (Overworld vs. Boss) | Boss Guarantee + Token / Craft Pity | Key Set Milestone |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Dawnbreak Isle** (Lv 1-6) | Story `Q0.1..Q0.5`, Errands `Q0.S1..Q0.S6`, 9 Island Packs (`enc 1..10`) | **First-Watch Wayfarer** (6pc Quest) + **Sun-Meadow Pilgrim** (6pc World) + `charm_ferry_bell` | Common -> Uncommon -> Rare (Lv 4-6 capstones) | Quest: `100%`; World: **`15%..22%`** (1st-win `100%`, 5-fight pity) | 2-mat Dawnbreak Workshop craft (`55%..70%` mat drop) | 6pc Quest = **`+1 MP`**; 6pc World = **`+1 AP`** |
| **Dawnbreak Bridge & Silent Crypt** (Lv 5-15) | **Silent Crypt** 3-Chamber Dungeon (Tier 0 Lv 4-6 -> Tier 1 Lv 8-10 -> Tier 2 Lv 11-13 -> Tier 3 Lv 14-15) + Island Elites (`enc 8, 9`) | **Dawnbreak Initiate** (4pc, Lv 5-10), **Sun-Dew Artisan** (4pc, Lv 8-14), **Hollow Echo** (4pc Crypt Boss Set, Lv 10-15: `belt_crypt`, `ring_echo`, `boots_mender`, `plate_resonance`) | Uncommon -> Rare -> **First Mythic (`boots_mender` Lv 13, `plate_resonance` Lv 15)** | Crypt Chamber 1-2 mobs: **`10%`** (Rare); Crypt Boss (Chamber 3): **`35%`** Rare / **`15%`** Mythic | **1st Tier 0 Clear:** `helm_wayfarer_lantern` (Lv 4 Rare, fixes Lv 23 deadlock!). **1st Tier 1/2/3 Clear:** `100%` unowned `hollow_echo` piece + `4..14x Dawn Seal` (`25x` Rare / `55x` Mythic) + Workshop Craft | 3pc Initiate/Artisan = **`+1 MP` + Ember/Dew Rider**; 4pc Hollow Echo = **`+1 MP` + Tide/Gale** |
| **Valdoria Overworld** (Lv 15-24, 6 Wave 38 Anchors) | `plaza_patrol`, `waterfall_prowler` (`bell_hound`) -> `belt_vanguard`, `helm_ranger_hood`; `customs_green`, `west_span` (`wild_bell_hound`) -> `offhand_sun_buckler`, `boots_vanguard`; `sunwheat_lee`, `bronze_ridge` (`bronze_sentinel`) -> `charm_watch_knot`, `weapon_bell_hammer` | **Valdoria Vanguard** (6pc, Lv 15-22: `helm_ranger_hood`, `belt_vanguard`, `offhand_sun_buckler`, `boots_vanguard`, `charm_watch_knot`, `weapon_bell_hammer`) | Rare (`Lv 15-18`) -> Mythic (`Lv 19-22`) | Overworld packs: **`12%`** (Rare slots) / **`8%`** (Mythic slots); 8-fight pity counter | `Valdoria Crest` Quartermaster (`30x` Rare / `65x` Mythic) + Valdoria Forge craft (`2x..4x` bronze/hound mats) | **3pc = `+1 AP`** (first compact 3-slot AP set!), 5pc = Root/Solar tank-bruiser |
| **Sunken Belfry Dungeon** (Lv 20-25, 3-Chamber Valdoria Capstone) | **Sunken Belfry** Chambers 1-3 (Tier 1 Lv 20 -> Tier 2 Lv 23 -> Tier 3 Lv 25 Boss) | **Bell-Archon Relic** (4pc, Lv 20-25: `weapon_astral_staff`, `offhand_aegis_tower`, `cloak_rune_pack` [moved here from Crypt!], `plate_carillon`) + **First Chase Epic & Relic:** `ring_stillness` (Lv 24 Epic, `+1 MP`) & `amulet_unrung_heart` (Lv 25 Relic, `+1 AP`) | Mythic (`Lv 20-21`) -> **First Legendary (`Lv 23-25`)** -> **Epic/Relic Chases (`Lv 24-25`)** | Chambers 1-2: **`12%`** Mythic; Boss: **`35%`** Mythic / **`18%`** Legendary; Tier 3 Boss Chase: **`4.0%`** Epic (`ring_stillness`), **`3.0%`** Relic (`amulet_unrung_heart`, buffed from 2.0% + pity!) | **100% unowned set piece on 1st Tier 1/2/3 clear** + `8..18x Valdoria Crest` (`65x` Mythic, `120x` Legendary/Epic; Relic craftable via `150x Valdoria Crest` + 3 Unrung Clappers!) | **3pc = `+1 AP` + Gale/Lock**; `ring_stillness` (`+1 MP`) & `amulet_unrung_heart` (`+1 AP`) mirror Wakfu's Lv 20+ Chase Epic milestone! |
| **Solmere Coast** (Lv 25-35, 6 Wave 38 Anchors) | `abbey_watch`, `quay_wardens` (`tide_sentinel`) -> `weapon_eddy_crook`, `boots_salt_skip`; `reed_walk`, `coral_steps` (`tide_lurker`) -> `ring_foam_seal`, `ring_ebb_loop`; `lavender_bank`, `salt_reef` (`cloister_sentinel`) -> `cloak_wake_silk` + `charm_tideglass` chase | **Solmere Tide-Caller** (5pc, Lv 25-35: `weapon_eddy_crook`, `boots_salt_skip`, `ring_foam_seal`, `ring_ebb_loop`, `cloak_wake_silk`) + Chase Relic `charm_tideglass` (Lv 35 Relic, `+1 MP`) | Rare (`Lv 25`) -> Mythic (`Lv 27-29`) -> Legendary (`Lv 32-35`) -> Relic (`Lv 35`) | Overworld packs: **`10%`** (Rare) / **`7%`** (Mythic) / **`4%`** (Legendary); Elite/Dungeon Boss: **`25%`** Mythic / **`14%`** Legendary / **`3.5%`** Relic | `Solmere Pearl` Quartermaster (`35x` Rare / `75x` Mythic / `140x` Legendary) + Coastal Loom Workshop craft (0 dead RNG) | 4pc = `+11 Dodge, +17 Tide`; **5pc = `+1 MP` + Gale/Tide**; `charm_tideglass` adds second `+1 MP` charm chase |
| **Aethelwood** (Lv 35-45, 6 Wave 38 Anchors) | `glade_spirits`, `monolith_guard` (`thorn_wisp`) -> `helm_amber_bough`, `plate_heartwood`; `moss_gate`, `amber_grove` (`briarback`) -> `belt_sun_graft`, `weapon_canopy_maul`; `orchard_rise`, `root_crown` (`thorn_stalker`) -> `charm_resonance_shard` + `offhand_bark_sun` chase | **Aethelwood Root-Woven** (5pc, Lv 35-45: `helm_amber_bough`, `plate_heartwood`, `belt_sun_graft`, `weapon_canopy_maul`, `charm_resonance_shard`) + Chase Epic `offhand_bark_sun` (Lv 45 Epic, `+1 AP`) | Mythic (`Lv 35-37`) -> Legendary (`Lv 40-45`) -> Epic (`Lv 45`) | Overworld packs: **`7%`** (Mythic) / **`4%`** (Legendary); Canopy Boss: **`25%`** Mythic / **`15%`** Legendary / **`3.5%`** Epic | `Aethelwood Heart` Quartermaster (`80x` Mythic / `150x` Legendary/Epic) + Canopy Smith Workshop craft | **5pc = `+1 AP` + Root/Solar/Lock**; `offhand_bark_sun` unlocks endgame `+1 AP` offhand flexibility |

---

### 4.3 Post-Fight Loot Reveal and 1-Click "Equip Now" Toast UX

Getting gear into player inventories is only half the loop: **feeling the drop immediately after victory** is what transforms combat into an addictive progression rhythm (combining Dofus Retro's `DOUBLE_CLICK_TO_EQUIP` + `ItemSetToolTip` with modern 1-click upgrade ergonomics).

1. **Protocol Addition (`crates/proto/src/world/tactics.rs` & `world_room/combat.rs`):**
   Extend `BattleReward` with a dedicated `drops: Vec<LootDropReveal>` payload so regular overworld fights, quest turn-ins, and dungeon chests share one unified loot presentation:
   ```rust
   pub struct LootDropReveal {
       pub item_id: String,
       pub quantity: u32,
       pub rarity: u8,           // 0=Common .. 6=Relic -> drives card border glow + chime pitch
       pub equip_slot: Option<u8>, // Some(0..11) for wearable gear, None for mats/tokens
       pub is_upgrade: bool,     // true if slot is empty or item level/budget > currently equipped
       pub set_progress: Option<(String, u8, u8)>, // e.g., ("First-Watch Wayfarer", 2, 6)
       pub pity_triggered: bool, // subtle "First-Win Bonus" / "Guaranteed Drop" badge
   }
   ```
2. **Post-Fight Victory Loot Strip (Client Web HUD):**
   - **Gear First, Mats Second:** Wearable drops pop in first with rarity-colored Sun-Ink foil frames (`Common` Parchment, `Uncommon` Meadow Jade, `Rare` Dawn Azure, `Mythic` Amber Flame, `Legendary` Burnished Gold, `Epic` Crimson Rose, `Relic` Astral Violet) and a warm bell chime scaled by rarity tier.
   - **Inline Delta & Set Progress Pill:** Every wearable loot card shows exact stat delta vs. the currently equipped slot (e.g., `Cloak (Empty) -> +12 HP, +3 Solar, +3 Tide`) PLUS its live panoply pill (`3/6 First-Watch Wayfarer -> Unlocks +10 HP, +4 Dodge, +4 Mastery!`).
   - **1-Click "Equip Now" Action Button:** When `equip_slot.is_some()` and `hero.level >= item.level`, the loot tile renders a primary **"Equip Now"** button (and floating bottom-right toast if the player dismisses the victory modal quickly). Clicking it dispatches the existing paperdoll equip call (`POST /api/equip`), immediately updates the 3D hero paperdoll / stat bar, flashes the activated set threshold toast (`"3/6 First-Watch Wayfarer Activated!"`), and disables the button into `"Equipped ✓"`.
   - **Inventory Double-Click & Hover Set Preview:** Double-clicking any gear item in the bag equips/swaps it immediately (matching Retro's `DOUBLE_CLICK_TO_EQUIP`), and hovering any set piece displays all `2..6pc` thresholds with active lines highlighted in gold and locked lines dimmed (`ItemSetViewer` pattern).

---

### 4.4 Engineering Rollout Checklist and Invariant Guardrails

When moving this blueprint into implementation PRs, sequence the changes in four clean, verifiable slices:

1. **Slice 1 - Fix Dawnbreak Deadlocks & Starter Panoplies (Data + Server-DB):**
   - Extend `Panoply.thresholds` in `crates/server-db/src/registry.rs` to `[Grants; 5]` (counts `2..6`); add `first_watch_wayfarer` (6 new items, Lv 1-4) and upgrade `sun_meadow_kin` -> `sun_meadow_pilgrim` (add `plate_sun_dew_jerkin` Lv 5 & `cloak_cloister_shawl` Lv 6; retune `belt_pollen` Lv 3 & `ring_first_chime` Lv 4).
   - Replace `Q0.3`'s `cloak_warden_cape` (Lv 8) with `cloak_dawn_bell_mantle` (Lv 1), replace Silent Crypt Tier 0 first-clear `cloak_rune_pack` (Lv 23) with `helm_wayfarer_lantern` (Lv 4), and wire `Q0.1`, `Q0.2`, `Q0.4`, `Q0.5`, and Errands `Q0.S1..Q0.S6` rewards cleanly in `crates/server-zone/src/quests/`.
   - Enable repeatable 50% XP on Dawnbreak packs in `encounter.rs:218`, relax `workshop.rs:308` to `hero.level + 2`, and populate `drops.toml` rows for dead encounters `enc 7` and `enc 10` plus all 6 Dawnbreak gear drops (`15%..22%`) with first-win + 5-fight pity counters.
2. **Slice 2 - Regional Band Tokens & Wave 38 18-Anchor Drop Tables:**
   - Add the 4 band tokens (`dawn_seal`, `valdoria_crest`, `solmere_pearl`, `aethelwood_heart`), map all 18 Wave 38 pack anchors in `drops.toml`, wire Sunken Belfry `cloak_rune_pack` + `ring_stillness` + `amulet_unrung_heart` + 1st-clear unowned boss guarantee in `dungeon/chest.rs`, and expose Quartermaster token exchanges alongside Workshop craft recipes.
3. **Slice 3 - Unified Loot Reveal & 1-Click Equip Toast UX:**
   - Add `drops: Vec<LootDropReveal>` to `BattleReward` in `crates/proto/src/world/tactics.rs` and populate it in `world_room/combat.rs`.
   - Render Victory Card gear tiles with stat deltas, set progress pills, and 1-click **"Equip Now"** + inventory double-click-to-equip in `crates/client-web/`.
4. **Slice 4 - Formal & Regression Verification:**
   - Add deterministic unit/integration tests proving a fresh Level 1 character reaches **1st wearable drop by Fight #1, 3/6 Quest Set + 1st World Drop by Fight #2, 6/6 Quest Set (`+1 MP`) on Crypt Clear (Lv 4)** with **zero unwearable quest drops** (`item.level <= expected_hero_level` invariant asserted across every single Dawnbreak quest & Tier 0 chest!).
   - Verify ADR-0027 combat stat budgets, Stateright/Kani invariants on paperdoll equip/pity monotonicity, and zero regressions on existing character saves.
