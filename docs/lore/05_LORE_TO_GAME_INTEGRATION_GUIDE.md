# From the shelf to the game

**05 / Lore integration guide** · [Master index](../design/WORLD_LORE_AND_STORYLINE.md) · [Successes & prestige](06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md) · [Scripts and reveal order](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) · [Performance cards](02_FACTIONS_AND_CAST.md) · [Field guide](03_ATLAS_OF_REGIONS_MONSTERS_AND_BOSSES.md) · [Roundtable record](roundtable/ROUNDTABLE_TRANSCRIPT.md)

Start with a single tooth. Win the Ring, inspect the brass bell, find **L01. Third Tooth** in the Library, close the book, change language and read it again. The same dirty paw should turn up on both copies. That small trip exercises the whole route from a verified action to a piece of writing that belongs to a character.

This volume describes live contracts and converged future work. **Current** means a contract or asset in this checkout. **Proposed** means a content or engineering decision locked by the Round 3 canon for a future change. Map labels, voiced takes, IDs, quest receipts, level bands, combat rules and gear bonuses keep their current meanings.

[Text](#1-put-each-line-in-one-place) · [Atlas & Districts](#2-two-tier-atlas-eight-seals-nine-journeys) · [Encyclopedia](#3-five-tab-zero-dead-end-encyclopedia) · [Guild Hall & Library](#4-grand-guild-hall-library-scoreboards-and-tally-rope) · [Voice & Pacing](#5-carry-a-voice-from-the-kitchen-to-the-quay) · [Voyages & Quests](#6-take-the-next-boat) · [Trivet & Memory](#7-trivet-visibility-and-environment-memory) · [Checks](#8-evidence-to-attach-to-each-change)

---

## 1. Put each line in one place

| Current source | What it owns | Proposed addition |
|---|---|---|
| [English keys](../../crates/i18n/locales/en.ftl) and the four sibling files | Short interface copy, names, original Chronicle titles, place and spell labels | Shared action verbs only: `lore_turn_over`, `knock_rail`, `lift_rope`, `emote_two_knocks`, and short accessible interaction labels |
| [Public lore](../../crates/server-zone/src/auth_http/lore.rs) | Three introductions, with `id`, `name_key`, `region`, English `dialogue` and four `translations` | Keep the introductions available on first meeting. Attach later conversation to the quest and speaker. |
| [Quest catalog](../../crates/server-zone/src/quests.rs), [targets](../../crates/server-zone/src/quests/metadata.rs) and [steps](../../crates/server-zone/src/quests/steps.rs) | Objectives, prerequisites, evidence, rewards, dialogue order and interaction points | Add a stable key per new beat and atomic quest card. Derive journal, caption, voice take and replay from that beat. |
| [Public guide](../../crates/server-zone/src/auth_http/discovery.rs), [equipment](../../crates/server-zone/src/auth_http/equipment.rs), [workshop](../../crates/server-zone/src/auth_http/workshop.rs) and [live content](../../crates/server-zone/src/content_reload/bestiary.rs) | The facts behind the Encyclopedia and catalog | Join short field notes by entity type and ID; add `is_boss: bool` and district `name`; populate empty `drop_ids` and 15 bare item `desc` lines. |
| [Act I recording script](ACT_1_STORYLINE_AND_QUESTS.md), [voice builder](../../tools/audio/build_npc_voices.py) and [voice manifest](../../assets/runtime/audio/voices_meta.json) | Existing 53 recordings, direction, take identity, timing and jaw motion | Separate production manifest for Act II-V chained two-clip takes (`//`) with per-voice word caps. |
| [Chronicle](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md), [universe bible](00_SOLVANE_UNIVERSE_BIBLE.md) and [prestige bible](06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md) | Authoring copy, private history, intended discoveries and prestige catalog | Extract approved lines by hand into external `data/lore/locales/` packs. Keep production notes and unearned explanations out of play. |

### Two language budgets (zero WASM growth)

**Current.** [The native build](../../crates/i18n/build.rs) splits a line at its first `=`, trims both sides and places each sorted key once beside its five values. The last decoded offset has to fit in a `u16`. At this revision 490 keys occupy **58,720 of 65,535 UTF-8 bytes**, leaving **6,815 bytes** before any other team adds a label. Recount encoded lengths of the keys once and all five values before each batch. Compression cannot buy more decoded offsets.

[The publisher](../../tooling/xtask/src/publish.rs) writes `dist/assets/locales.tsv`. [The web client](../../crates/client-web/src/locales.rs) installs six nonempty tab-separated cells per row in strictly increasing key order. The localized HTTP view is `/api/locales/en.json` and its language siblings. The checked-in [graphics table](../../crates/i18n/locales.tsv) adds 16 deferred labels (`506` keys per language reported by `just pr-ready`). Edit the five `.ftl` sources using a single physical line per key, no tabs, duplicate keys, inline annotations or multiline message syntax.

**Proposed interface keys (strictly minimal in `crates/i18n`).** Add only essential shared UI verbs such as `lore_turn_over`, `emote_two_knocks`, and the authored `Q3.1` action labels (`Knock on the rail` / `Lift the rope`) across all five locales:

| en | fr | es | pt | ja |
|---|---|---|---|---|
| Turn the page over | Retourne la page | Dale la vuelta a la página | Vire a página | ページを裏返す |

**Proposed on-demand external bundles (`data/lore/locales/`).** Route **100%** of Five Suppers scripts, Act II-V chained dialogues, 3-tone player replies (`sincere / joke / kindness`), Library leaves/scrolls/tomes/codices, Pell & Merren Kitchen & Yard notices, Stele carvings, item micro-stories, and Volume 06 Successes/Titles/Ornaments/Hats into external five-file bundles under `data/lore/locales/{en,fr,es,pt,ja}.ftl`. Never place long prose or prestige strings inside `crates/i18n/locales/*.ftl`. Compile with a host tool outside the client build. Check all five key sets for equality, nonempty translations, unique IDs, paragraph order, valid entity references, permitted reveal states and resolvable sound-cue captions. Reject unknown or missing fields before publication.

```ftl
leaf_01_title = Third Tooth
leaf_01_p1 = A Bell Pup paid his third tooth for a Warden Cape.
leaf_01_p2 = Before I could enter the sale he came back for the tooth.
leaf_01_p3 = We settled on a print of his paw.
```

A proposed source row binds field interaction, prerequisite evidence, and Library slot cleanly:

```json
{
  "id": "L01",
  "case": "A",
  "slot": 1,
  "field": "ring_brass_bell",
  "requires": ["quest_done:Q0.3"],
  "found": "lore_leaf_01",
  "title": "leaf_01_title",
  "paragraphs": ["leaf_01_p1", "leaf_01_p2", "leaf_01_p3"]
}
```

1. Publish public field notes in small, revisioned files such as `assets/lore/<rev>/fr/valdoria.json`. Request a single language on first expansion. Reuse an existing entry and retry affordance while loading. A failed note leaves the original card intact.
2. Keep private pages in the zone service. An authenticated reading request selects character, locale and entry ID, verifies ownership and evidence server-side, returns only eligible text, and stays out of public caches. Unread leaves, solution text and the Act V ending stay out of search, initial downloads, filenames and achievement descriptions.
3. Render text nodes in existing JS windows. Cancel on close or change of character, language or session; discard stale responses; clear private in-memory pages on logout.
4. Save each discovery once. Field props, Library cases and `[B]` Tab 5 share the same server record across all five languages. Voice, caption, reading order and text size stay independent controls.

### A zero-byte target for the WASM module

Keep all reading packs, Library panels, Encyclopedia links, Quick-Claim Chest UI, and 5-piece SVG/CSS Nameplate Ornaments in host tooling, server data, optional assets and panel JS. Never embed chapters, lore notices, or prestige strings in Rust, the simulation, a snapshot, a shader or startup JS.

Take clean `just wasm-build` measurements before and after each text/UI implementation wave with identical toolchain, flags and compression. Record both raw `client_web_bg.wasm` bytes and gzipped bytes. **Target growth is 0 bytes** for both sizes. Despite the [ratchet](../../ratchets.toml) key `wasm_gzip_kib_max`, [the build gate](../../tooling/xtask/src/main.rs) measures the raw optimized module against 768 KiB (786,432 bytes).

---

## 2. Two-tier Atlas: eight seals, nine journeys

**Current.** [discovery.rs](../../crates/server-zone/src/auth_http/discovery.rs#L140-L155) publishes **8 `zone_id` rows** (`dawnbreak`, `valdoria`, `solmere`, `aethelwood`, `vaelen_koi`, `coralis`, `rimehold`, `chorus_rift`) with fixed order, names, `level_range`, `unlock_quest`, `charted_only` and `locked` flags, plus a `districts` array filtered by `zone_id` in [encyclopedia.js](../../crates/client-web/static/js/ui/encyclopedia.js#L76-L77). Existing tests index zones by position and pin `chorus_rift` at Lv 110-200.

**Proposed Two-Tier Atlas Contract (zero schema breaks).** Keep all **8 live `zone_id` rows byte-identical** (same keys, order, names, level bands and frontier locks). Host all **9 distinct regional journeys** and their side roads as explicit **`districts` rows** (`id`, `name`, `zone_id`, `level_range`, `unlock_quest`, `locked`) behind those 8 existing seals. No new top-level `zone_id` is required, no published level band moves, and the main road runs **Lv 1 to 100 without a gap** while the four live frontier charts keep their exact bands as side roads beside it.

| Journey (spoken & journal name) | Main road | Seal (`zone_id`, unchanged) | District rows behind the seal | Passage / lock rule & Shard |
|---|---|---|---|---|
| **1. Dawnbreak Isle** | Lv 1-15 | `dawnbreak` (1-15) | Live districts A to G | Starting isle · Shard I (*Dawn-Clapper*) |
| **2. Valdoria** | Lv 15-25 | `valdoria` (15-25) | `valdoria_mainland` (15-25) | `Q0.5` *Dawn-Skiff Certification* · Shard I voice in Belfry |
| **3. Solmere** | Lv 25-35 | `solmere` (25-35) | `solmere_marshes` (25-35) | `Q1.3` *Bridge-Keeper's Oath* · Shard II (*Tide-Rim*) |
| **4. Aethelwood** | Lv 35-45, Vault III to 50 | `aethelwood` (35-45) | `aethelwood_canopy` (35-45) | `Q1.3` *Bridge-Keeper's Oath* · Shard III (*Root-Crown*) |
| **5. Frostspire Archipelago** | Lv 45-55 | `rimehold` (65-110) | `frostspire` (45-55) · `rimehold_fjord` (65-110, side road) | `Q4.2` Orra's boat opens `frostspire` only; *The Brass Icebreaker* (*Solar-Core Hull Plate*) still guards `rimehold_fjord` |
| **6. Four-Lantern Isles** | Lv 55-65 | `vaelen_koi` (30-45) | `vaelen_koi_low` (30-45, early visit) · `four_lantern` (55-65) | `Q4.S1` opens `vaelen_koi_low` early (saves 4 rubbings); `Q4.4` kite opens `four_lantern` |
| **7. Cinderreach** | Lv 65-75 | `rimehold` (65-110) | `cinderreach` (65-75) | Post-`Q4.5` iron shoe route (Cinderreach's stove keeps Frostspire's harbor mouth open) · Shard V (*Ember-Core*) |
| **8. Mistveil Atoll** | Lv 75-85 | `coralis` (45-65) | `coralis_canopy` (45-65, charter) · `mistveil` (75-85) | *Resonance Compass* (forged or commissioned) opens `coralis_canopy` (Order Respec) and onward `mistveil` · Shard IV (*Gale-Tongue*) |
| **9. The Crown Spire** | Lv 85-100 | `chorus_rift` (110-200) | `sunken_foundry` (75-85) · `crown_spire` (85-100) · `chorus_rift_deep` (110-200) | Story approach records separately without opening `chorus_rift_deep` (*Reassembly of the Six Shards*) · Shard VI (*Quiet-Heart*) |

**Rules that keep the Atlas clear to players:**

1. **Locks belong to districts.** Opening `frostspire` on Orra's sled-boat never clears the deep lock on `rimehold_fjord`. Opening `crown_spire` for Acts IV-V never bypasses *Reassembly of the Six Shards* on `chorus_rift_deep`.
2. **No raw IDs in the UI.** Add a localized `name` field to every district row and update [encyclopedia.js:77](../../crates/client-web/static/js/ui/encyclopedia.js#L77) to render `d.name` instead of `d.id`.
3. **Clean spoken shorthand:** Dialogue says **Frostspire** for the ice, **the Lanterns** / **Four-Lantern** for the high isles, and **Cinderreach** / **Mistveil** for their ports; harbor tickets retain *Vaelen-Koi* and *Rimehold*. The Harbor Master handles the paperwork in canon: *"I've eight drawers and nine islands' worth of complaints. // Cinderreach goes in with the ice. They've both been told."*
4. **Nine crossings for nine journeys:** Crossing 3 (*Living-Root Bridge*) drops its numbered crossing camera and chapter card so players simply walk it and notice a peg moved when they return.
5. **Existing family rows stay intact:** `gearwolves` (`rimehold`), `ink_spirits` (`vaelen_koi`), and `alchimeras` (`coralis`) already match their outer harbor, high isles, and Mistveil destinations in [discovery.rs:180-182](../../crates/server-zone/src/auth_http/discovery.rs#L180-L182).

---

## 3. Five-tab zero-dead-end Encyclopedia

**Current.** `/api/encyclopedia` powers four tabs in [encyclopedia.js](../../crates/client-web/static/js/ui/encyclopedia.js) and [bestiary.js](../../crates/client-web/static/js/ui/bestiary.js). Drop sources (`encyclopedia.js:46`), recipe ingredients (`encyclopedia.js:67`), monster zones (`bestiary.js:83`), and zone/dungeon cards (`encyclopedia.js:71-84`) are currently static non-clickable `<span>` text. Numbers and membership stay owned by [registry.rs](../../crates/server-db/src/registry.rs), [monsters.toml](../../data/content/monsters.toml), [drops.toml](../../data/content/drops.toml) and [spells.toml](../../data/content/spells.toml); flavor text never grants a stat, spell, weakness or drop.

### 3.1 Three mandatory live-code bug fixes

1. **Fix `bestiary.js:51` Boss detection (`is_boss: bool`):** [bestiary.js:51](../../crates/client-web/static/js/ui/bestiary.js#L51) currently hardcodes `const boss = m.kind === 12;`, which hides the `♛` Boss crest on **Latchback** (`kind = 11`) and every future boss. Publish an authoritative `is_boss: bool` field from [discovery.rs:300-304](../../crates/server-zone/src/auth_http/discovery.rs#L300-L304) and read `m.is_boss` in `bestiary.js`.
2. **Fix `monsters.toml` empty `drop_ids` (`10 of 17` live species) and family roster contracts:** Ten of the seventeen live entries in [monsters.toml](../../data/content/monsters.toml) currently ship with `drop_ids = []`, and `sun_meadow`, `salt_reef` and `briar_thorn` carry mono-element weakness collisions. Assign every regular species a useful family or regional drop (ordinary clears also supply boss mats so no panoply is gated behind optional challenges or rare spawns), break mono-element collisions, add a 3rd tactical spell per new regular and 4th per boss, and expand each of the 10 habitat families toward **5 regulars + 1 Boss (~3.05x median regular HP, preserving Bell-Archon's live 5x profile) + 1 Archmonster** (plus The Sunday Hand as the 11th boss). **Canon guard:** Never place **Turncups**, **Moss Voles**, or living **Still Choir nurses** on any monster hunting list.
3. **Fix `workshop.rs` missing item flavor text (15 bare items):** [workshop.rs:16-41](../../crates/server-zone/src/auth_http/workshop.rs#L16-L41) currently sets `desc: name` on `5` `WORKSHOP_ITEMS` and `2` `CHEST_MATERIALS` and omits `desc` completely on `8` `mat_*` family materials (`mat_meadow_down` through `mat_sap_braid`). Attach the 15 authored 10-20 word sensory lines (`Meadow Down` through `Boss Relic Token`) alongside all `69` item micro-stories and the `7` frontier boss-gift fourth pieces (with 1-to-1 alternate finishing recipes for `Dole`, `Prior Ladle`, and `Trestle` on live Act I panoplies).

### 3.2 The five linked tabs (`[B]`, 0 WASM bytes)

| Tab | Authoritative join & live contract | Zero-dead-end cross-links & acceptance criteria |
|---|---|---|
| **1. Bestiary** | `families[].id`, `monsters[].id`, `is_boss`, `is_archmonster`, `audio_kind_id`, `zone_id` | Clickable **Zone** (-> Tab 4), **Family filter**, **Drop item** (-> Tab 2), **Crafted Panoply reverse-join strip** (`monster.drops -> recipe -> panoply` -> Tab 2), **Family Mastery bar** (-> `[U]` Success row), and **Lore Grimoire link** (-> Tab 5, or safe landmark hint). Keep the `64 px` boss silhouette rules (including `Dole` streaming grain/lit safe wedge and `Len` 15-degree comb tilt + brass rail spark) and show a tiny wedding ring on one shell of `Prior Ladle`. |
| **2. Items & Panoplies** | `items[].id`, `panoplies[].id`, `pieces`, `choice_groups`, plus Heartstone & Heirloom join table | Turn every drop badge into a clickable jump to Tab 1 Monster and every craft badge into a jump to Tab 3 Recipe. Add dedicated **Panoply Cards** with owned checkmarks, cumulative `2/3/4/5pc` bonuses, and **1-Click Full-Set 3D Paperdoll Preview**. Bind all `10` Heartstones and `2` Heirlooms to actual drop/token/grimoire sources (keeping story associations clearly separated from crafting ingredients). Keep older letter names ([items.rs](../../crates/auth/src/items.rs)) searchable alongside current inventory titles ([registry.rs](../../crates/server-db/src/registry.rs)). |
| **3. Professions & Recipes** | `workshop_recipes`, `recipes`, `workshops`, Tally Altar prices | Every ingredient chip jumps to Tab 2 Item (or Tab 1 Monster); station chip triggers **Locate Station** (`atlas.locate`); add a **Craftable Now** filter toggle. |
| **4. Zones & Dungeons** | `zones[].id`, `districts[]` (with localized `name`), `dungeons[].id`, `tiers`, `steles[]` | Display Zone Completion bar, clickable **Resident Families** (-> Tab 1), **Regional Panoplies** (-> Tab 2), **Unlock Quest Jump** (`[J]`), **Dungeon Stele previews** (showing carving, plain rule, and guaranteed body cosmetic without arming anything), and **Lore Grimoire links** (-> Tab 5). |
| **5. Lore Grimoire** *(NEW)* | Synced 1:1 with Guild Hall West-Wing cases, shelves, drawers, and Stele rubbings | Unifies **15 Late Watch Leaves (`L01..L15`)**, **4 Field Scrolls**, **2 Paginated Witness Tomes**, **4 Chronicle Era Tomes**, **8 Order Codices** (6 open + 2 clasped on-leave covers), **4 Frontier Expedition Scrolls**, **Pell & Merren Kitchen & Yard Notices**, **Comfort Lisle's Wax-Sleeve Case**, and **Stele Rubbings**. **Spoiler guard:** Undiscovered silhouettes never print unread leaf titles, never leak how the 15 initials spell the rail instruction, and stay excluded from search. |

**Mandatory bidirectional route test:** Inspect **Bedtime Loop** (Tab 2) -> **Slack Bell** Stele (Tab 4) -> **Latchback** (`is_boss = true`, Tab 1) -> **Hollow Echo** Panoply (Tab 2, 3D fitting mirror) -> **Crypt Belt** -> actual craft recipe (Tab 3) -> side lore link on the pup in the hammock -> **L01 Third Tooth** & **A Second Occupation** (Tab 5, or Ring rail hint if unread) -> pin in `[U]` Successes -> hit **Back** to return cleanly to the exact unarmed stone with its switch still off.

*(Keep `equip_` fitting-mirror patterns distinct from real quest objects such as Dovei's Tea Astrolabe. Keep proposed Heartstones, frontier sets, and Order relics out of live drop tables until their own content PRs land.)*

---

## 4. Grand Guild Hall: Library, scoreboards, and Tally Rope

**Current.** [ADR-0036](../adr/ADR-0036-grand-guild-hall.md) places the Library west of the Map Table in `ShrineInterior`. [wings.py](../../tools/blender/guild_hall/wings.py) generates five ground-floor `Guild_Archive` fixtures and two smaller upstairs copies. [guild_hall.rs](../../crates/sim-core/src/world/tests/guild_hall.rs) protects the south entrance, stairs, Library approach, Map Table at `(0, 0)`, its **24 accessible perimeter cells**, and its Walk There point at `(250, 1750)`.

### 4.1 West-Wing Library: portable after first touch

Touch any leaf, scroll, or notice **once in the field** -> read calmly in town, at the West-Wing cases, or in `[B]` Tab 5 in any language, with zero repeat clears and zero party stalling. Bind the five ground-floor cases by stable placement ID (millimeters, north is `-z`), never by mesh draw order:

| Case and wall | Existing shelf center | Proposed stand | Bound leaves (`Cases A-E`) | Bound scrolls & witness tomes |
|---|---|---|---|---|
| **A · north, left** | `(-11073, -5630)` | `(-11250, -4750)` | `L01` Ring rail (`Q0.3`), `L02` forge lid (`Q0.4`), `L03` dry drum (`Q3.1`) | Scroll 1 *A Second Occupation* (`L01 + L02`, works even if Silent Crypt was skipped); Scroll 2 *The Reverse of the Bill* (`L03`, carbon slip by Kip's rail after `Q3.1`) |
| **B · north, right** | `(-8427, -5630)` | `(-8250, -4750)` | `L04` scale (Dole), `L05` sill (Prior Ladle), `L06` outer stone (3rd shoot) | Witness Tome 1 *The Length of a Loaf* (4 pages, bound to `L04..L06`) |
| **C · west, north** | `(-12260, -2410)` | `(-11250, -2250)` | `L07` glacier bell (Nine-Tugs), `L08` screen (Great Roll), `L09` low shelf (vote) | Scroll 3 *Returned to Sender* (`L07`); Scroll 4 *A Correction in Fruit Juice* (`L08`, `L09` filed behind) |
| **D · west, middle** | `(-12260, 245)` | `(-11250, 250)` | `L10` cooling rack (Old Hob), `L11` stool (Siv's tow), `L12` press (supper lifted) | Witness Tome 2 *The Measurements of a Chair* (Pages 1-3 bound to `L10..L12`; Pages 4-6 bound to `L13..L15`) |
| **E · west, south** | `(-12260, 5220)` | `(-11250, 6750)` | `L13` bed rail (Len), `L14` table underside (7th chair), `L15` ledge (handover) | Approached from south end of shelf; `L14` may arrive before `L13` without shifting fixed `(case, slot)` order |

**Plaque and tome lock:** [Volume 04](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) is the single canonical source of truth for all 15 brass plaques (`L01-L15`, spelling `TURN THE PAGE OVER`), all 4 bound scrolls, and both Witness Tomes (*The Length of a Loaf* and *The Measurements of a Chair*). Keep the localized text tables in `data/lore/locales/` synchronized verbatim with Volume 04.

**Adjacent West-Wing fixtures (never cluttering `Cases A-E`):**
- **Broken Chorus Lectern:** **4 Chronicle Era Tomes** (300-500 words each, unlocked by Act progress, each written as two rival historical hands arguing in the margins).
- **North Alcove of the Orders:** **6 open Order Codices** (each authored by its Order and annotated by its rival, carrying its Vow, Brag, and Grudge) plus **2 brass-clasped "On Leave" covers** for Chronoseer and Oathbroker (readable covers that never block completion).
- **South Expedition Table:** **4 Frontier Expedition Scrolls** (100-140 words each) linking to Tab 4 Zones & Crossing Quests.
- **Kitchen & Yard Notices Drawer:** Collects Pell & Merren's funny working notices from Acts I-III (two of Pell's and one of Merren's per act before the Foundry, planting *"I always keep it hot"* and *"I will always get up and check"* early) plus Merren's *People Who Voted Against Me* list from Act II.

**Edge-case guarantees:**
- **`L14` before `L13`:** Fixed `(case, slot)` indexing places `L14` in `E2` and Tome Page 5 while `E1` shows bare stitched vellum with a safe landmark clue; `Next`/`Previous` skips unopened sheets and preserves the reader's last page per locale.
- **Missed copies:** Carbon slips spawn at safe town exits (e.g., Kip's bridge rail and the Library drop-box) using the same `quest_done:*` evidence so no player ever reruns a dungeon or replays a cutscene for a missed leaf.
- **Turning the book:** At 15 leaves, expose the 15 raised initials (`TUR / NTH / EPA / GEO / VER` in English; engraved phrase across the 5 rails in other scripts) plus the direct **Turn the page over** action, never gating story progress on the acrostic, audio, or speed.

### 4.2 Eggs & Order Rivalry scoreboards (kitchen hatch)

Mount the **Raw vs. Boiled Eggs Tally** and the **5 standing Order rivalry counters** beside the Guild Hall kitchen hatch, well clear of the Map Table and Merren's Tally Rope. Hang a suspiciously clean frying pan between the Raw and Boiled columns so the world's oldest Galeblade-vs-Hearthdruid argument remains visibly unsettled.

### 4.3 East-Gallery / hearth-side Realm Tally Rope

Mount a single **`90 cm` oak belaying rail** on the East Gallery / hearth-side stone pier, explicitly **outside the Map Table's 24 walkable perimeter cells**, stairs, firebox, and all five West-Wing cases (verify exact reach against [ADR-0036](../adr/ADR-0036-grand-guild-hall.md) and `guild_hall.rs` before fixing the stand).

- **Bounded geometry:** One hawser splits into three unlike tails over brass pins: **flat braid / forked root handle** (cut the nursery road), **round laid line / spoon handle** (leave Solmere out), and **square sennit / brake grip** (hold every shore). Never spawn individual rope meshes per voter.
- **Blind until tied:** Before a character commits a knot, three identical canvas sleeves hide all counters with equal motion and zero public tying animation. Once the server records one knot per character, the sleeves slip back **for that viewer alone**, moving three small brass travelers along ruled tracks and showing anonymous realm percentages, exact text counts, and the character's own knot.
- **Changeable, optional, zero bias:** On Loose Day a hero may unpick and move their knot in one atomic operation. A passerby can abstain forever. Tying a knot grants **zero Success points, zero titles, zero faction credit, and zero seventh civic bit** (the 6 hearing choices remain 64 rooms).

---

## 5. Carry a voice from the kitchen to the quay

**Current.** [The voice design](../design/EXPRESSIVE_NEURAL_VOICES_AND_NPC_ACTING.md) and [voice builder](../../tools/audio/build_npc_voices.py) synthesize offline English voice clips with Kokoro-82M. The shipped Act I pack contains **53 distinct recordings** (`694` words in `229.1 s`, average **`3.03` words/second**; roughly `1.0 s + 0.25 s/word`) with a hard **`6.0 s` per-clip builder ceiling**. All **53 shipped takes** and the `bridge_keeper` alias stay byte-identical.

### 5.1 Two-clip `//` chaining law and per-voice word caps

Measured across all 53 shipped takes, a flat 18-word rule fails slower voices (`Root-Warden` Bettar needed `5.88 s` for `14` words at `2.49 wps`). Therefore, every new voiced beat obeys **per-voice clip ceilings** and chains longer speeches (`25-33` words) across **two clips separated by `//`** (three clips only for very slow speakers like Bettar):

| Voice group | Measured pace (`wps`) | Hard word cap per clip |
|---|---:|---:|
| **Quick voices:** Kip, Dessa, Ild, Crypt Keeper, Tailor | `3.16 - 3.36` | **`<= 18` words** |
| **Mid / Elder / Solla / Pim:** Solla (`3.07`), Holl (`2.78`), Merchant / Pim (`2.80`) | `2.78 - 3.07` | **`<= 16` words** |
| **Unmeasured new leads:** Orra, Lio, Siv, Madam All-Here, Issen, Comfort Lisle | unmeasured | **`<= 16` words** until first take is timed |
| **Slow new leads by direction:** Tebb, Talve, Len | unmeasured | **`<= 15` words** until first take is timed |
| **Root-Warden:** Bettar | `2.49` | **`<= 14` words** |

**Authoring and playback rules:**
1. **One clip, one caption, one tap.** Break `//` where the speaker breathes or turns their thought: put the run-up in clip 1 and the closer in clip 2. Keep roughly half of all beats single-clip and crisp.
2. **Never chain a confession.** After *"I saw."* or *"Oh."*, there is no second clip.
3. **Volume and choice:** Roughly one spoken line in five may raise its voice across a quay; social conversations offer 3-tone player replies (`sincere / joke / kindness`, `3-10` words, zero reward skew); one plain spoken sentence closes each act's mystery strictly *after* prop evidence.
4. **Endearment partition:** Dessa owns *love*, Madam All-Here owns *dear*, Comfort Lisle owns *petal*. No crossover.
5. **Voice read check:** Audition *Trivet* vs. *Trestle* back-to-back in Kokoro-82M before locking Act II takes (Trivet itself uses captioned clacks/rattles, never human speech).
6. **Production pipeline:** Register new takes in a separate manifest (`voices/<actor>_<key>.m4a`, mono AAC-LC 48 kHz, ~72 kb/s, `1.5-6.0 s`, 30 Hz jaw curve `0..15` with first and last frame closed, `head_tilt_deg` in `-6..6`, explicit speaker + take key per beat so identical short lines never mis-match across actors). Other languages keep localized captions and chimes until matching performances exist. On skip, close, combat start, locale switch, character change, disconnect or departure, stop audio, release ducking, close the jaw and cancel pending playback.

**Proposed reference production brief (Orra):**

| Field | Value |
|---|---|
| Scene, voice and take | Second hour, `orra`, `hour_ribbon_01` (14 words, single clip) |
| English caption and spoken text | You can put that in your report. I spent forty minutes choosing a ribbon. |
| Direction | `0.97` speed, `-0.35` semitones. Two nail taps against the mug before *forty*. Let *ribbon* take the last of the air. |
| Pose & non-audio cue | `warm_wisdom`, `open_hand`, tilt `-2 deg`, `[Two taps on a mug.]`, loose ribbon across the wrist that signed the application. |

---

## 6. Take the next boat

### 6.1 Keep Act I readable and resolve the `Q3.1` copy mismatch

- `GET /api/quests` returns `quests`, `npcs`, `workshops`, `story_steps`, `silent_crypt` and `belfry` (`22` quests in [quest_catalog.json](../../crates/client-web/test/quest_catalog.json)). Keep `Q0.5` (`dawnbreak_board_skiff`), `Q1.3` (*Bridge-Keeper's Oath*, distinct from spendable Vault Seals), and `Q2.1` (Aethelwood cove boarding + Solmere landing; add a south-streaming pennant and sheltered-berth sign at Valdoria East Quay reading **Board at Aethelwood cove for Solmere**, plus interactive pearl alignment).
- **Mandatory `Q3.1` button fix (all 5 locales):** Current live buttons read *Knock twice* / *Lift the bell*. Update the visible copy in all five languages to **`Knock on the rail`** and **`Lift the rope`** while preserving accepted POST values `knock` / `lift`, saved receipts `quest_done:Q3.1`, `belfry_free_answer`, and `belfry_reply` (`1` thumbprint, `2` slack loop). Add a replay test for legacy saves under either label.
- **Atomic quest-card contract:** Every Act II-V main chapter and `S01..S16` ships with a 1-step card (`ID`, `Prereqs`, `18-30w` stakes written in the requester's voice and never wiser than the player, `3-5` objectives at `5-10w`, `3` distinct verbs). **Critical spoiler lock:** In Ch 15, the tracker objective MUST read **`Find a seat for the hearing.`** rather than *Carry the empty chair to Pim*! If the hero pauses long, Trivet quietly walks over and stands beside the empty chair.

### 6.2 Converged Act I-to-III progression & voyage chain

| ID and title | Offer when | Action, crossing gate, and server evidence | What opens |
|---|---|---|---|
| **Q3.2 / Q3.3 / Q3.4** · Vaults I, II & III approach | `Q3.1` settled | Track Vault I (*Dole*), Vault II (*Prior Ladle*), and Vault III (*Trestle*, Lv 45-50 capstone) independently. | Individual Sanctuary receipts |
| **Q3.5** · *Three Lines on One Map* | `Q3.2`, `Q3.3`, `Q3.4` | Visible convergence gate (`in-degree = 3`) in `[J]` Six Shards Ledger. | Act II ocean voyages |
| **Q4.1** · *Tomorrow's Waterline* | `Q3.1` settled, either answer | Compare nail at Solla's quay, sail three drafts, sight Tide-Rim (`voyage_waterline`). | Rescue letter & high orchard lead |
| **Q4.2** · *An Address in Ice* | `Q3.5` + `Q4.1` | Fit harness at Valdoria, board *Crooked Penny* with Orra, land in outer harbor. | District `frostspire` (45-55), Ice Citadel; does **not** unlock `rimehold_fjord` |
| **Q4.3** · *The Stone That Came Down* | `Q4.2` + glacier-bell print | Short homecoming visit (no fight!): fit ice print into Bettar's socket, hear 3 separate keepers, share Supper II. | Sanctuary attunement + ink trace on chart |
| **Q4.S1** · *Bridge of Four Lanterns* | Solla at Solmere quay (even before `Q4.1`!) | Cross mist-bridge into `vaelen_koi_low` (Lv 30-45); complete 4-branch Diamond Hub (`Solar / Tide / Gale / Root` shrines in any order). Save all 4 `lore_rubbing_*` receipts! | Early Waystone + immediate Lv 30-45 rewards; **zero re-grind** when returning for `Q4.4`! |
| **Q4.4** · *The Windward Margin* | `Q4.3` + all 4 rubbings (early or now) | Fold Lio's kite (existing `Q4.S1` rubbings validate instantly!), soar above the bamboo bend. | District `four_lantern` (55-65), Pagoda Sanctum |
| **Q4.5** · *The Great Roll* | `Q4.4` landing | Clear 3 Pagoda rooms, give teacher the page, record lantern vote. | Corrected chart, `L09`, iron shoe route to `cinderreach` (65-75) |
| **Coralis / Mistveil Crossing** | Post-`Q4.5` or charter | **Story never stalls on a profession:** cut the free borrowed demo plate; require the *Resonance Compass*, obtainable either by **forging it yourself** (your maker's mark goes on the hull) or **commissioning it** (the smith signs it larger than the compass). | `coralis_canopy` (45-65, Order Respec) + `mistveil` (75-85) |
| **Deep Fjord Gate** *(side road)* | Optional frontier | Forge *Solar-Core Hull Plate* (*The Brass Icebreaker*), keeping its hard crafting gate because it guards a side road! | `rimehold_fjord` (65-110) |

**Durable authority & zero-cutscene readability:**
- Reserve `voyage_` and `lore_` alongside protected prefixes in [quests.rs](../../crates/server-zone/src/quests.rs). Validate departure, ship, party seat, ownership and prerequisites in the authoritative room; settle destination and return berth once through the writer.
- **Zero-Cutscene Readability Test (Valdoria Bridge Dog):** Place the **taut rescue sling (with a torn glove pinned to its hook)** and the **sleeping bridge dog gripping the line** directly on the walkable world path between Valdoria Sky-Harbor Pier and Kip's West Bridge span (`act1_before_q3_1` taut teeth vs. `act1_after_q3_1` open jaws over slack rope with optional **Good boy** tail-thump prompt). Even a muted player who skips 100% of crossing cinematics walks right past both props and receives the 1-sentence landing recap in `[J]`.
- Keep Crossing 9 (*Dawnbreak*) and every earlier crossing skippable on Space, Escape, tap or reduced motion, restoring pose, camera, speech and input cleanly even on asset failure.

---

## 7. Trivet visibility and environment memory

### 7.1 Answering Seat 1: does Trivet's raised foot read at gameplay camera distance?

**Yes, cleanly, without pretending a 1-pixel toe carries the silhouette.** At normal walking and town zoom (and down to `960 x 540`), the raised-foot joke and its Act V payoff read reliably through **three layered visual cues working together**:

1. **12-degree off-level tripod tilt:** Walking two steps behind the hero in towns, interiors, crossings, and story scenes, Trivet's entire 7 cm egg-cup body leans at a permanent **12-degree diagonal tilt** toward its raised third peg, which sits **outside the body contour**. Animators never flatten all three feet at rest prior to First Watch (`48 px` portraits reserve a clean `5 px` daylight gap under that lifted toe).
2. **Tipped pearl-lid rim bounce:** The saucer lid catches a bright pale rim bounce against darker stone, grass, or deck planks, opening a dark wedge gap underneath the lifted side that reads immediately in motion and in still frames.
3. **Hat kick-up amplification:** Any hat equipped in `Socket 11` (Thimble, Acorn Cap, Cork, Teapot Lid, Captain's Mustache, Hammer's Nightcap) kicks up along that tilted axis, turning a tiny cup's lean into an unmistakable jaunty silhouette across the whole quay, so when all three feet finally touch level and the lid clicks horizontal at First Watch, every player feels the shift in their bones.
4. **Combat grid discipline:** In active tactical combat (`48-64 px` grid tiles), we do **not** render Trivet on the floor. Trivet folds its lid and perches on the hero's swinging Initiate Charm / shoulder clasp (bracing dramatically against the player's turn-portrait rim on heavy hits), keeping every combat floor tile and telegraph 100% spotless.

### 7.2 Give the environment a personal memory (shared physics, local overlays)

A shared landmark carries individual history through a local inspection card or non-colliding visual layer derived from committed server receipts. **Invariant:** Shared walkable ground, collision cells, NPC coordinates, spawns, rewards and combat tells remain **100% identical** for every player in the room.

| Anchor | First look | Return after verified event | Equivalent text / touch |
|---|---|---|---|
| **Awakening Dais, 3rd socket** | White speck held in a drop | Opens after charm; Trivet knocks inside `Socket 11` on Act II landing; all 3 feet level after handover | Raised rim + caption describing gap |
| **Valdoria pier & west rail** | Taut sling with torn glove; dog biting rope; wet step | Dog sleeps open-jawed over slack rope (**Good boy** prompt); `Q1.S1` patch; `Q3.1` thumbprint (`1`) or slack loop (`2`) | Trace rail & sling; name changes independently |
| **Solmere quay, tide staff** | Old flood mark | After `Q3.1`, nail above today's reading; new wake meets it in `Q4.1` | Read yesterday, today and extra notch |
| **Aethelwood Watchtower** | Peg disappearing under bark | After rubbing, new ring visibly crosses nail | Compare mark order in relief |
| **Ice Citadel inn** | Single harness & doorknob in drawer | After Nine-Tugs, warm condensation on knob even in cold | Two distinct track sets on plan |
| **Pagoda eaves** | Black rain draining onto empty seat | After vote, household lantern or common lamp shelters beetle | Describe light owner without leaking address |
| **Last Kiln & Mistveil** | Shoe nudges cart; desk light looks like star | After tow, a sock hangs from a desk leg over the dock | Turn freight sketch upside down |
| **Foundry kitchen & Desk** | Cold wall mark; 3-lever reconstruction desk | Meal press & gate light the same lamp; lifting supper leaves mark on bowl left; `belfry_reply` drives Comfort's wax replay | Compare impressions; read all 3 glass panes |
| **Sky-Pier post (Dawnbreak)** | Original harbor waterline | **Crossing 9 instanced Under-Keel drop:** shared Dawnbreak collision never moves; post displays a per-character painted **11-Step Waterline Mark** & 11 exposed rungs after Act IV | Read old waterline and Kip's fresh paint mark |
| **Map Table & Inn** | Six chairs, seven cups; spoon set left | After Hearing, Pim's chair is placed; after Act V, local overlay renders Kitchen-vs-School cost (cold pie + two knives + smoothed hooks vs. grounded desks + Siv's dinghy), remembered spoon (`Left / Right / bare`), and snoozing Trivet on next visit | State seat and offer to change place again |

**Silent-commit bridge to Volume 06:** Connect all 9 `quiet_scene_hold` beats defined in [Volume 06 §2.2](06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md#22-the-nine-quiet_scene_hold-silent-commit-beats) directly to the client dialogue/cutscene controller so `#world-success-toast`, `[J]` tracker text, chimes, auras and `#quick-claim-chest` pulses pause cleanly while server receipts commit immediately.

---

## 8. Evidence to attach to each change

| Slice | Test before expanding |
|---|---|
| **L01 from Ring to Case A & external bundles** | Reject early reads and forged discoveries. Exercise field copy, missed-copy carbon slip, language switch mid-load, second character and offline reopen. Confirm **0-byte** `client_web_bg.wasm` growth, `0` startup prose requests, and `crates/i18n` safely under `65,535` bytes. |
| **Two-tier Atlas & 5-tab Encyclopedia** | Extend [discovery tests](../../crates/server-zone/src/auth_http/tests/discovery.rs) and [atlas contracts](../../crates/server-zone/src/auth_http/tests/discovery/atlas.rs). Assert byte-identical 8 live `zone_id` rows, district `name` rendering, `is_boss: bool` on Latchback & Bell-Archon, non-empty `drop_ids`, 15 populated item `desc` lines, unread Tab 5 spoiler exclusion, and Codex's bidirectional `Bedtime Loop -> L01 -> unarmed stone` route. |
| **Guild Hall, Library & Tally Rope** | Visit `Cases A-E`, Lectern, North Alcove, Notices Drawer, Eggs Board, and Tally Rope from south spawn while proving all 24 Map Table perimeter cells stay clear. Test `L14` before `L13`, skipped Crypt, blind-until-tied Tally Rope, Loose Day retie, and abstention. |
| **Voices & `//` chaining** | Run `python3 tools/audio/build_npc_voices.py --verify` preserving all 53 takes. Enforce per-voice word caps (`18/16/15/14`) and `<= 6.0 s` durations on new packs; test `Trivet`/`Trestle` read clarity, missing files, duplicate lines across actors, and jaw closure on interruption. |
| **Voyages, Zero-Cutscene & Crossing 9** | Extend [chronicle tests](../../crates/server-zone/src/auth_http/tests/chronicle.rs), [mainland tests](../../crates/server-zone/src/world_room/tests/mainland.rs) and [UI audit](../../crates/client-web/quest_audit_test.mjs). Verify `Knock on the rail` / `Lift the rope` in all 5 locales, walkable bridge-dog props after skipping every cinematic, `Q4.S1` early rubbings validating `Q4.4`, Compass forge/commission routes, and unchanged shared Dawnbreak collision after Crossing 9. |
| **Hearing, Ending, Mixed-Party & Prestige** | Exercise all 64 civic combinations with both watches and all 3 cutlery choices. Verify two players in the same room (one chose School, one chose Kitchen) share identical physics while seeing their own hooks/pie/dinghy/spoon overlays. Verify all 9 `quiet_scene_hold` beats, `90` Successes (`2,650` pts), Trivet tilt readability at `960 x 540`, and matched WebGPU/WebGL2 captures before enabling any mounted aura. |

Run `just pr-ready` for each change. For implementation use `just check` and the affected Node suites:

```sh
node --test crates/client-web/quest_audit_test.mjs crates/client-web/discovery_test.mjs crates/client-web/atlas_test.mjs crates/client-web/voices_test.mjs
```

Rebuild client and server together for interface changes. Keep the frame loop and all exit controls usable during failure. Apply the [project guardrails](../../.agents/skills/solvane-formal-guardrails/SKILL.md) to actual simulation, combat, dungeon, inventory, economy and persistence edits. Update [formal coverage](../../testing/formal-manifest.toml), models, real-code replays and proofs wherever their subject changes. Distinguish a written scene, an implemented interaction and a verified journey in [tasks.tsv](../tracker/tasks.tsv) and [decision-log.tsv](../tracker/decision-log.tsv).
