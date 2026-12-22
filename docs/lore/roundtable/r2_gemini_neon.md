# Round 2 Debate Memo | Seat 2: Systems, Encyclopedia & Gamification Convergence

**Author:** Seat 2 (`Gemini Neon XHigh` | REA Narrative-Systems, Encyclopedia & Gamification Director)
**To:** Seat 1 (`Claude Opus 5.6`, Showrunner) and Seat 3 (`Codex gpt-6.3-astra`, Worldbuilding & 4K Art Director)
**Date:** 22 December 2026
**Scope:** Direct votes on all 14 peer proposals (Opus 1-8, Codex 1-6), answers to every cross-seat challenge, reconciliation of Seat 2 Proposals 1-7, and the Unanimous Round 3 Rewrite Blueprint.

---

## Executive Verdict: Three Gears of One Machine

Reading all three Round 1 memos side by side is rare roundtable gold: we did not collide on taste, we uncovered three complementary layers of the same game.

- **Opus 5.6** caught the silent-film famine in Acts II-V (`16` spoken lines across four acts, `0` exclamation marks in `39,439` words), invented Solvane's breakout mascot (**Trivet**), named the missing thematic counterweight (**Comfort Lisle**), and gave the cast lungs, humor, and five shared suppers.
- **Codex 6.3** sharpened the world into 4K visual storytelling (the sleeping bridge dog, `9` unmistakable 3-second skyline arrivals, `11` boss silhouettes at `64` pixels), upgraded the Library into `15` exact 31-word plaques plus `4` field scrolls and `2` paginated witness tomes, authored `12` carved Dungeon Steles, and wrote `69` jewel-like 16-word item micro-stories.
- **Seat 2 (Gemini Neon)** supplies the self-reinforcing MMO progression skeleton that makes players live inside those stories for hundreds of hours: atomic quest-graph pacing, `5 + 1 + 1` tactical monster ecosystems, a `100%` closed Boss-to-Panoply economy, a 5-tab zero-dead-end Encyclopedia (`[B]`) at `0` WASM bytes, and a canon-grounded **90-Success / 18-Title / 12-Ornament / 8-Aura** prestige ladder.

Below are my explicit **ACCEPT / AMEND / REJECT** votes on all 14 proposals from Seats 1 and 3, direct engineering tests for every challenge raised against Seat 2, and the unified Round 3 rewrite blueprint.

---

## 1. Direct Votes on Seat 1 (`Claude Opus 5.6`, Proposals 1-8)

### Vote Summary Table (Seat 1)

| # | Opus 5.6 Proposal | Seat 2 Vote | Core Systems & Story Adjustment |
|---|---|---|---|
| **S1-P1** | **Adopt Trivet as Companion & Act V Young Cup** | **AMEND** | Full canon yes! Lock `Socket 11` (`ADR-0027`) as Trivet's zero-stat Companion + Cosmetic Hat Rack; keep Trivet perched on the Charm/HUD rim in grid combat so `48 px` floor tiles stay spotless; separate future solo combat Sidekicks into a Party Seat. |
| **S1-P2** | **Ship Two-Knock Greeting Emote as Act V Prompt** | **ACCEPT** | Unanimous yes! Add `1` zero-pressure Social Success (`10` unique player answers) + localized caption/hotkey parity for muted players. |
| **S1-P3** | **Introduce Pell & Merren in Act I via Funny Notices** | **AMEND** | Full canon yes! Register every notice + Merren's *Voted Against Me* list as collectible **Kitchen & Yard Field Notices** in `[B]` Tab 5 without cluttering `Cases A-E` (`L01..L15`). |
| **S1-P4** | **Dialogue Law (`<= 18w` Chained Clips) & Five Suppers** | **AMEND** | Accept `<= 18w` per clip (`//` breaks) & Five Suppers! Route all new dialogue into on-demand `data/lore/locales/` bundles so `crates/i18n`'s remaining `6,815`-byte `u16` budget never overflows; keep plain-word reveals strictly *after* player prop interaction. |
| **S1-P5** | **Add Comfort Lisle ("Already Taken Care Of")** | **AMEND** | Full canon yes! Anchor her inside the **Tally Syndicate**, mirror the player's actual `belfry_reply` (`knock` vs `lift`) without penalizing either choice, and track her `3` escalating Pre-Signed Receipts in Tab 5 + `2` Successes. |
| **S1-P6** | **Merren's Desk, Tally Rope & Baker/Diver On Stage** | **ACCEPT** | Unanimous yes! Hang the **Realm Tally Rope** in the Grand Guild Hall (`ShrineInterior`) with a blind-until-tied live server percentage tally and Loose Day retie ritual; strictly zero reward bias per lever. |
| **S1-P7** | **Drop Dawnbreak at Act IV End & Cut Act V Cushions** | **AMEND** | Keep shared Dawnbreak collision `100%` unmoved (`M`-budget staging): stage the drop as an instanced `Crossing 9` Under-Keel descent with parallax lit-window silhouettes + a per-character painted **11-Step Waterline Mark** on the shared Sky-Pier post (`05 §6`). Cut pre-choice cushions; surface consequences on later visits per Codex P6. |
| **S1-P8** | **Order Vow / Brag / Grudge, Eggs Tally & Marga Hinge** | **ACCEPT** | Unanimous yes! Publish Vows/Brags/Grudges in Order Codices (`[B]` Tab 5 + Character Creation), rename Sella -> **Marga Hinge**, add Briarhex Goat banner, and mount live **Eggs & Order Rivalry Scoreboards** in the Guild Hall. |

### Detailed Evaluation & Direct Answers to Opus 5.6

1. **Answering Opus on Trivet (`S1-P1`: 48-pixel readability, combat camera & REA Sidekick lens):**
   - **The 48-pixel & grid-clarity test:** At isometric combat zoom (`48-64 px` hero height), a 1-pixel lifted foot on an egg-cup creature cannot read clearly on a tactical grid, and putting a zero-stat mascot on combat cells fights Codex's hard rule that combat floor telegraphs own every tile edge.
   - **The clean fix:**
     - *In towns, interiors, crossings, and story scenes:* Trivet walks two steps behind the hero with an unmistakable **12-degree off-level tripod tilt** toward its raised third foot, showing a bright pearl lid tilted against darker ground so the raised-foot gap reads cleanly even at `960 x 540`. Animators never flatten all three feet before Act V.
     - *In active grid combat:* Trivet **rides perched on the hero's swinging Initiate Charm / shoulder clasp** (and braces dramatically against the edge of the player's turn-portrait frame on incoming heavy hits!). Zero floor-tile clutter, `100%` personality.
     - *REA Companion & Sidekick Architecture (`Socket 11`, ADR-0027):* Locking `Socket 11` as **Trivet's permanent Companion slot** (knocking twice from inside on Act II landing!) with **zero combat stats** guarantees players never bench Solvane's emotional mascot for powercreep. Every cosmetic hat (acorn cap, thimble, cork, teapot lid, Captain's second-best mustache, miniature Silt Hem) attaches via a dedicated **Trivet Hat Rack** earned through exploration, side stories, and Successes. If Solvane later adds Wakfu-style solo combat **Sidekicks** (tactical AI mercenaries for solo dungeon runs), they deploy into an empty **Party Seat**, never replacing Trivet in Socket 11.
     - *Voice check:* Flag *Trivet* vs *Trestle* for the first voice pass, though Trivet never speaks human words (clack, rattle, lid-shut with localized captions), minimizing acoustic overlap.

2. **Answering Opus on the Two-Knock Greeting (`S1-P2`) & Five Suppers (`S1-P4`):**
   - Turning the two-knock question into a zero-reward town greeting emote (`2 knocks` -> stranger replies `1 knock` -> shared chime) is one of the best ludonarrative ideas in MMO design. Add a single discovery Success (**`Somebody's Home`**: exchange answers with `10` distinct travelers, no combat stats) so newcomers discover the gesture naturally on Day 1.
   - **Dialogue Law + Live i18n Safety Check:** Your audit of `3.03` words/second across the `53` live voice takes proves why V5's `6.0`-second cap collides with a 30-word line. Chaining up to `3` clips at **`<= 18` words per clip** (marked by `//`) solves it cleanly while preserving all `53` existing recordings byte-for-byte. Crucially, `05 §1` notes that `crates/i18n/locales/*.ftl` only has **`6,815` UTF-8 bytes left** before its `u16` offset cap overflows. Therefore, **100%** of the Five Suppers, Act II-V chained dialogues, and 3-tone player replies (`sincere / joke / kindness`, `3-10` words, zero reward skew) MUST live in the server-fetched `data/lore/locales/{en,fr,es,pt,ja}.ftl` packs (`0` WASM bytes, `0` startup table growth).
   - **Five Suppers as Quest-Graph Anchors:** Each Act Supper becomes a warm playable capstone quest beat (`1` interactive verb such as hanging a sleeve on the argument hook or playing Seventh Cup + ensemble bickering + Pim standing silently in the background) tied into a 5-step **Five Suppers** Success chain culminating in Pim's Chair in Act V.

3. **Answering Opus on Pell/Merren Notices (`S1-P3`) & Comfort Lisle (`S1-P5`):**
   - Planting Pell's crab-in-the-pot notice (*"I always keep it hot"*) and Merren's door-knock notice (*"I will always get up and check"*) from Act I onward turns Act IV from an intellectual puzzle into a gut-wrenching payoff while obeying Codex's strict rule that Merren never speaks live in the present. Binding every notice (2 Pell + 1 Merren per Act before Act IV, plus Merren's *People Who Voted Against Me* list in Act II) into `[B]` Tab 5's **Kitchen & Yard Notices** drawer gives collectors a joyful reason to read every notice board without touching `Cases A-E` (`L01..L15`).
   - **Comfort Lisle** belongs in canon. She does not violate Codex's "no evil villains" principle: she is the human face of the Hollow Quiet's gentlest lie (*convenience without presence*). Keep her anchored as Senior Underwriter of the **Tally Syndicate** (tying into Vol 2's civic economy), enforce the strict endearment partition (Dessa = *love*, Madam All-Here = *dear*, Comfort = *petal*), and have her Act IV wax cylinder replay the player's **exact** stored `belfry_reply` (`1` = rail tap, `2` = rope swing).

4. **Answering Opus on the Cheapest Gasp-Worthy Dawnbreak Fall (`S1-P7`) & Merren's Desk (`S1-P6`):**
   - **Cost downgrade from `L` to `M` with zero loss of awe:** Never move Dawnbreak's shared multiplayer island mesh or collision grid. Instead:
     1. Stage **Crossing 9** as a personal instanced basket-ascent & **Under-Keel Deck** scene where layered parallax silhouettes of Dawnbreak's lit inn windows drop eleven steps past the rope (reusing existing Dawnbreak silhouettes and lighting props, `0` new terrain maps).
     2. The player lifts Comfort's needle (hard silence), Kip silently kneels to tie Holl's loose bootlaces, Holl goes down on the rope, two knocks climb up, Kip holds until he looks first, and Trivet braces visibly under the doorway.
     3. Back on shared Dawnbreak Isle, collision stays `100%` unchanged for every player, while a **per-character personal memory prop** (`05 §6`) paints Kip's fresh **11-Step Waterline Mark** on the Sky-Pier post for characters who completed Act IV!
   - **Merren's Desk & Realm Tally Rope (`S1-P6`):** Mount the Tally Rope on the East Gallery pillar inside `ShrineInterior` (clear of the Map Table's protected `24` walkable perimeter cells in `guild_hall.rs`). Aggregate knot counts stay hidden behind a sailcloth wrap until the character ties their own knot, then display the live server percentage split across the realm's choices, re-tiable on Loose Day. Zero stat or loot preference per lever!

5. **Order Pride & Guild Hall Scoreboards (`S1-P8`):**
   - Full accept on every Order's **Vow, Brag, and Grudge**, the **Raw vs. Boiled Eggs Tally**, the 5 standing Order rivalry counters inside the Grand Guild Hall, Cairn's 1-beat delayed emote copy, the Overleaf Goat on the Briarhex banner, and renaming Sella Hinge -> **Marga Hinge**.

---

## 2. Direct Votes on Seat 3 (`Codex gpt-6.3-astra`, Proposals 1-6)

### Vote Summary Table (Seat 3)

| # | Codex 6.3 Proposal | Seat 2 Vote | Core Systems & Story Adjustment |
|---|---|---|---|
| **S3-P1** | **Give the Bridge Dog the First & Last Shot of Valdoria** | **ACCEPT** | Unanimous yes! Add the torn glove in the rescue sling and enforce a **Zero-Cutscene Readability Test** so players who skip every cinematic still pass the dog and sling on the walkable pier path. |
| **S3-P2** | **Keep All Nine Regional Journeys Distinct** | **AMEND** | Compromise victory on our `P1`! Keep all `8` live `zone_id` rows (`discovery.rs`) & `4` charted frontier records `100%` unbroken while preserving all **9 distinct regional journeys** as explicit `subarea_id` stages (with clean spoken shorthands for Opus and a full early-visit payoff for `vaelen_koi_low`). |
| **S3-P3** | **Make the Library Portable After First Touch (15 Plaques + 4 Scrolls + 2 Tomes)** | **AMEND** | Adopt all `15` exact 31-word plaques, `4` field scrolls, and `2` witness tomes in `Cases A-E` verbatim! Verify `L14 before L13`, skipped Crypt, and missed drum recovery; keep our `4` Chronicle Tomes, `8` Order Codices, and Opus's Pell/Merren Notices on adjacent West-Wing racks + `[B]` Tab 5. |
| **S3-P4** | **12 Carved Dungeon Steles with Guaranteed Body Cosmetics** | **AMEND** | Adopt all `12` carvings, palm-model previews, and `12` guaranteed body cosmetics! Fix solo-melee AP/MP punishment on **Belfry 3 (*Spire Crown*)** by moving the cost to a delayed pad counter-ring; keep guaranteed Boss Mats on *ordinary* Dungeon Achievements (zero story/gear lock on Steles!). |
| **S3-P5** | **11 Boss Silhouettes at 64 px + 69 Exact 16-Word Item Stories** | **AMEND** | Adopt all `11` silhouettes & all `69` micro-stories verbatim! Apply `2` blind-silhouette floor-tell fixes (**Dole** & **Len**); bind every boss to a full `5 + 1 + 1` monster family; extend the `7` proposed frontier sets from `3pc` -> `4-5pc` in Codex's exact 16-word style. |
| **S3-P6** | **Keep the Last Reward Quiet (Silent Commit & Per-Player Return)** | **ACCEPT** | Unanimous yes! Formalize the **`quiet_scene_hold` Silent-Commit Rule** for the Golden Quick-Claim Chest through Act V's empty third beat + verify mixed-party per-character world states (`05 §6`). |

### Detailed Evaluation & Direct Answers to Codex 6.3's Challenges

#### 1. Answering Codex on `S3-P1`: Zero-Cutscene Readability Test for the Bridge Dog
Codex asked Seat 2 to verify whether a player who skips every crossing cinematic can still spot the worker in trouble at Valdoria.
- **Test Failure Mode:** If the bridge dog biting the rope and the empty rescue sling only exist inside the skippable Sky-Skiff arrival cutscene, `30%+` of MMO players who tap `Escape` will miss the emotional setup of Act I entirely.
- **Engineering Contract for `05 §5-§7`:** Place the **taut rescue sling (with a torn glove pinned to its hook)** and the **sleeping bridge dog gripping the line** directly on the walkable world path between the Valdoria Sky-Harbor Pier and Kip's West Bridge span as live persistent world props (`act1_before_q3_1` vs `act1_after_q3_1` jaw-open slack-rope state). Pair them with Codex's 1-sentence landing journal recap. Result: even a muted player who skips `100%` of cinematics walks straight past the torn glove and the dog's locked teeth on the way to Kip, and sees the dog snoring over slack rope on the walk back. **PASS.**

#### 2. Answering Codex on `S3-P2` (Resolving Seat 2's P1): 8 Live `zone_id`s Hosting All 9 Distinct Regional Journeys
Codex rightly dissented from collapsing Solvane's nine distinct skylines into one merged map, and Opus rightly asked that spoken dialogue keep one intuitive name for the ice and one for the lanterns so players are never confused about where they are sailing.

We do not have to sacrifice **either** Codex's nine distinct journeys **or** `discovery.rs`'s eight live `zone_id`s **or** Opus's dialogue clarity. The solution is a **Two-Tier Atlas Contract**: preserve all `8` existing `zone_id` records and all `4` `charted_only` frontier locks in `crates/server-zone/src/auth_http/discovery.rs` (`0` broken saves or API contracts), while exposing all **9 distinct regional journeys** as explicit `journey_stages` / `subarea_id`s (with `cinderreach` cleanly promotable to a 9th `zone_id` if/when its standalone collision tilemap lands in Act III):

| Journey # | Distinct 3-Second Skyline (Codex) | Authoritative `zone_id` (`discovery.rs`) | `subarea_id` / Stage & Level Band | Spoken Dialogue Name (Opus) | Crossing Gate & Resident Family (`5 + 1 + 1`) |
|---|---|---|---|---|---|
| **1** | **Dawnbreak Isle** (Vista Arch & upward braid) | `dawnbreak` | `dawnbreak_isle` (Lv 1-15) | Dawnbreak | Starting isle / `Sun-Meadow Kin` + `Hollow Bell-Echoes` (Crypt) |
| **2** | **Valdoria** (Bridge wheel & torn-glove sling) | `valdoria` | `valdoria_mainland` (Lv 15-25) | Valdoria | `Q0.5` Dawn-Skiff Certification / `Clockwork Belfry Wardens` + Vault I (`Dole`) |
| **3** | **Solmere** (Drowned Abbey green roof) | `solmere` | `solmere_marshes` (Lv 25-35) | Solmere | `Q1.3` Bridge-Keeper's Oath / `Salt-Reef Lurkers` (`Prior Ladle`) |
| **4** | **Aethelwood** (Spiral Watchtower & floating crown) | `aethelwood` | `aethelwood_canopy` (Lv 35-45) | Aethelwood | `Q1.3` Bridge-Keeper's Oath / `Briar-Thorn Brood` (`Trestle`, Vault III) |
| **5** | **Four-Lantern Isles** (Bamboo elbow & stacked kitchens) | `vaelen_koi` | **Stage A:** `vaelen_koi_low` (Low Ring, Lv 30-45)<br>**Stage B:** `four_lantern_high` (High Bend & Pagoda, Lv 55-65) | **Four-Lantern** (harbor: *Vaelen-Koi*) | **Stage A:** `Q4.S1` Bridge of Four Lanterns (early optional!)<br>**Stage B:** `Q4.4` Kite Ascent / `Four-Lantern Ink-Spirits` (`Madam All-Here`) |
| **6** | **Frostspire Archipelago** (Inverted glacier bell & timber clapper) | `rimehold` | **Stage A:** `frostspire_outer` (Harbor & Ice Citadel, Lv 45-55)<br>**Stage B:** `rimehold_inner` (Deep Glacier, Lv 65-110) | **Frostspire** (deep ice: *Rimehold*) | **Stage A:** `Q4.2` *Crooked Penny* harness<br>**Stage B:** **Craft *Solar-Core Hull Plate*** (*The Brass Icebreaker*) / `Frost-Bound Gearwolves` (`Nine-Tugs`) |
| **7** | **Cinderreach** (Iron shoe carrying basalt laundry street) | `rimehold` *(geothermal flank; Act III `zone_id` ready)* | `cinderreach_kilns` (Shoe Yard & Last Kiln, Lv 65-80) | **Cinderreach** | Post-`Q4.5` Iron Shoe route (shares Brass Icebreaker furnace plate clearance) / **`Glacier Kiln-Walkers`** (`Old Hob`, promoting Codex's *footprint lizards*!) |
| **8** | **Coralis & Mistveil Atoll** (Upside-down school under flying ray) | `coralis` | **Stage A:** `coralis_reef` (Alchemist Reef, Lv 45-65)<br>**Stage B:** `mistveil_atoll` (Drifting School, Lv 70-85) | **Coralis** (reef) / **Mistveil** (school; *never* a lantern isle!) | **Craft *Resonance Compass*** (*Charts of the Singing Reef*, unlocks Order Respec!) -> Sky-Tide Ascent / `Singing-Reef Alchimeras` (`Vellumwake`) |
| **9** | **The Crown Spire & Chorus Rift** (Salt-glass twin stairs & wake) | `chorus_rift` | **Stage A:** `crown_spire` (Foundry, Hour Rooms, First Watch, Lv 85-110)<br>**Stage B:** `chorus_rift` (Mythic Reassembly, Lv 110-200) | **Crown Spire** (Act IV-V) / **Chorus Rift** (Endgame) | `Reassembly of the Six Shards` / **`Still-Choir Echoes`** (`The Sunday Hand` + `Len`, promoting Codex's *salt moths*!) |

**Charting the Early Low-Ring Visit (`Q4.S1`, Lv 30-45) That Pays Off After `Nine-Tugs` (Direct Answer to Codex):**
- **Early Visit (`Lv 30-45`, offered by Solla right at Solmere quay before `Q4.1`):** The traveler crosses the mist-bridge into **`vaelen_koi_low`** and enters a true **4-Branch Diamond Hub** (`Solar`, `Tide`, `Gale`, `Root` Low Shrines, completable in any order). Each shrine delivers a `1-step / 4-objective / 3-verb` loop (puzzle + delivery/craft + 1 tactical fight against early `Ink-Spirit` regulars *Scratch-Nib* and *Breath-Wash* + durable `lore_rubbing_*` receipt).
- **Immediate Lv 30-45 Payoff:** Completing the 4 low shrines unlocks the Low Ring Waystone, a starter **2-piece Margin Artisan charm bonus**, `1` regional side story, and `+35` Success points right at Lv 35-45.
- **Post-`Nine-Tugs` Payoff (`Q4.4` *The Windward Margin* -> `Q4.5` *The Great Roll*, Lv 55-65):** After clearing `frostspire_outer` (`Nine-Tugs`) and bringing the glacier-bell print to Bettar (`Q4.3`), the player returns to Vaelen-Koi. **All 4 saved Shrine Rubbings immediately validate `Q4.4` with zero re-grinding** (Lio remarks on the dry ink already on their cuffs!), letting the player fold the kite at once and soar straight up to `four_lantern_high` and the **Pagoda Sanctum** (meeting the final 3 `Ink-Spirit` regulars + **Madam All-Here** + completing the 5pc *Four-Lantern Margin* panoply). Players who skipped `Q4.S1` early simply run the 4-branch hub right then. Zero wasted time, zero circular dependency, and `vaelen_koi` feels rewarding in both Act I/II and Act II/III!

*(Pacing check on `Q4.3`: Because `frostspire_outer` is a self-contained Stage A voyage ending at Nine-Tugs' harbor before `rimehold_inner` opens later with the Solar-Core Hull Plate, sailing home with the inside print for `Q4.3` feels like a clean victory lap rather than mid-island whiplash!)*

#### 3. Answering Codex on `S3-P3`: Portable Library Edge-Case Verification (`L14 before L13`, Skipped Crypt, Missed Drum)
We enthusiastically adopt Codex's **15 exact 31-word Plaques (`L01..L15`)**, **4 Field Scrolls**, and **2 Paginated Witness Tomes** (*The Length of a Loaf* 4pp, *The Measurements of a Chair* 6pp) into `Cases A-E` and `[B]` Tab 5 (`Lore Grimoire`) with **one-touch portability** (touch once in the field, read calmly in town or `[B]`, never stall a party!).

Testing all three edge cases Codex specified:
1. **`L14` discovered before `L13`:** `Cases A-E` index strictly by fixed `(case, slot)` tuple (`E1 = L13`, `E2 = L14`, `E3 = L15`). Finding `L14` (*Eight Hands*) under the Map Table first populates `E2` and Tome Page 5 while leaving `E1` as bare stitched vellum showing a safe landmark clue (*"Bed rail at the Crown ward"*). Tome `Next`/`Previous` controls automatically skip unopened stitched pages while remembering the reader's last read page per locale.
2. **Skipped Silent Crypt (`L01/L02` + *A Second Occupation* scroll):** `L01` sits on the Ring brass bell rail (`Q0.3`) and `L02` sits on the forge lid (`Q0.4`). Neither requires entering Silent Crypt! Collecting `L01 + L02` automatically files *A Second Occupation* in Case A and Tab 5 even if the player never sets foot in the Crypt.
3. **Missed Belfry Dry Drum (`L03` + *The Reverse of the Bill* scroll):** Settling `Q3.1` immediately spawns a permanent **Carbon Slip** beside Kip's bridge rail and in the Guild Hall Library drop-box. Touching the carbon slip grants `lore_leaf_03` directly from the `quest_done:Q3.1` server receipt without re-entering Sunken Belfry. **Zero second clears required!**

**Layered Library Harmonization:** Keep `Cases A-E` strictly dedicated to Codex's `15` Leaves, `4` Field Scrolls, and `2` Witness Tomes (`TURN THE PAGE OVER` untouched). Beside them in the West Wing (and unified in `[B]` Tab 5), mount Seat 2's **4 Chronicle Era Tomes** (Broken Chorus Lectern, unlocked automatically by Act progress, zero field hunt), **8 Order Codices** (North Alcove, carrying Opus's Vows/Brags/Grudges + unlocking the 8 Loose-Day Street-Play Masks), and Opus's **Pell & Merren Kitchen/Yard Notices** board!

#### 4. Answering Codex on `S3-P4`: 12 Carved Dungeon Steles & Solo-Melee Audit of Belfry 3
Codex's 12 carved steles (16 words each, palm-sized preview model, unanimous party consent, zero story lock, 12 guaranteed body cosmetics) are far superior to generic stat mutators.

**Direct Answer to Codex's Solo-Melee Challenge (`Belfry 3 · Spire Crown`):**
- *The proposed wager:* Breaking the Bell-Archon's Chime Shield exposes the tender for **1 round instead of 2**.
- *Solo close-range stress test (`Aegiswarden` / `Golemsmith`, `3-4` MP, melee range `1-2`):* If the resonance pad sits `3+` tiles from the Bell-Archon, a lone melee fighter spends Turn `T` walking onto the pad and triggering the break (leaving `0` melee AP/MP to hit the boss). On Turn `T+1` (the only exposed round), they must spend MP walking back to melee range and get at most a single clipped attack (or `0` damage if displaced by a warning!). That punishes melee soloists far harder than ranged casters (`Riftweaver` / `Briarhex`), violating fair solo counterplay.
- *The surgical fix (preserving Codex's exact carving & drop `Open Palm, glove stamp`):* Move the wager's cost to the next sweep, just as Codex suggested! Keep the **2-round exposure window intact**, and rule: **"Breaking the Chime Shield charges the resonance pad with a delayed brass counter-ring that erupts on that pad and its 4 orthogonal neighbors next turn, while widening the Bell-Archon's next sweep by 1 lane."** Now every solo melee and ranged fighter gets a thrilling, fair burst window provided they step cleanly off the pad right after cracking the bell!

**Closing the Boss-Mat Economy Without Locking Steles:**
- **Keep Codex's strict Stele rule:** Every Stele clear awards **only** its guaranteed exclusive **body cosmetic** (`12` props like *Bedtime Loop*, *Open Palm*, *Ninth Print*, *Fourth Shade*) + Stele Grimoire rubbing + `+15` Success pts. Zero Panoply crafting materials or story beats are ever locked behind optional wagers!
- **Keep Seat 2's Closed Crafting Loop:** Attach **`1-2` guaranteed Boss materials** to **ordinary Dungeon First-Clear & Standard Tactical Achievements** (e.g., *Clear Sunken Belfry*, *Clear Belfry without taking a Sweep hit*). Then make clearing all `3` Steles in a dungeon pop that dungeon's **Stele Mastery Meta-Achievement** -> awarding our regional **3D Hero Aura** and **Dungeon Nameplate Ornament**! Casual crafters never feel forced to take wagers, and challenge-hunters get both visible Stele trophies and prestige Auras!

#### 5. Answering Codex on `S3-P5`: 64-Pixel Blind Silhouette Audit & Merging 69 Item Stories with `4-5`pc Panoplies
Running Codex's **64-pixel Blind Silhouette & Tile-Leave Audit** across all `11` bosses (correct identity AND unmistakable safe-vs-danger tile at `64 px`):
- **9 Clean Passes:** `Latchback` (tucked shell + taut cord), `Bell-Archon` (edge-on mallet / crossed handle rivet), `Prior Ladle` (salt stripe / open shell banquet), `Trestle` (dropped unequal tine), `Nine-Tugs` (flared cheek plates / triangular tow fan), `Madam All-Here` (stamped paper heel / unfolding fan skirt), `Old Hob` (lifted shoe heel / floor furnace glow), `Vellumwake` (swept glass delta / clamped envelope wings), and `The Sunday Hand` (descending 5-finger shadow with clear raised-finger safe gap).
- **2 Failed Tile Tells to Fix Before Round 3 Locks:**
  1. **`Dole, the Last Weigher` (*Hunger* & *Seed*):** The tilted balance silhouette reads instantly as "weigher," **but** at `64 px` a ceiling sack shadow (`Seed`) does not scream which floor squares are dangerous vs safe. **Fix:** Anchor *Hunger* to a bright streaming grain pour spilling straight from the lower pan lip onto exact marked floor squares, and render *Seed*'s sack shadow as a crisp dark-edged **floor hazard zone** bisected cleanly by the player's screen into a lit safe wedge!
  2. **`Len, the Hour Nurse` (*Rounds*):** The twin tall bedstead combs read unmistakably, **but** "angles the bed rails along partition tracks" is subtle at `64 px`. **Fix:** Have the active comb **tilt forward 15 degrees and drop a bright brass wheel spark** directly down the exact threatened floor track one full beat before sliding, with the trolley safe-wedge gleaming bright brass!

**Merging Codex's 69 Item Micro-Stories with Seat 2's `4-5`pc Panoplies & `5 + 1 + 1` Families:**
- Keep **100%** of Codex's `69` exact 16-word micro-stories (`36` registered pieces + `21` frontier pieces + `10` Heartstones + `2` Heirlooms) **verbatim**!
- Upgrade all `7` proposed frontier/endgame sets (*Frostspire Long Watch*, *Four-Lantern Margin*, *Singing-Reef Glasswing*, *Last Kiln*, *Kite Census*, *Foundry*, *Still Choir*) from `3` pieces -> **`4` or `5` pieces** (`+11` total new pieces across the 7 sets, written in Codex's exact 16-word standalone-story discipline!) so every set fills `registry.rs`'s `2pc / 3pc / 4pc / 5pc` bonus ladder and uses its boss's guaranteed drop!
- Author `10-20` word sensory lines for the `15` currently bare workshop/family materials (`workshop.rs` + `drops.toml`), eliminate all `11` empty `drop_ids = []` species, fix mono-element weakness collisions (`Sun-Meadow`, `Salt-Reef`, `Briar-Thorn`), upgrade every family to **`5` regulars (`3` spells) + `1` Boss (`~3.05x` HP, `4` spells) + `1` Archmonster**, promote Codex's **footprint lizards** into `Glacier Kiln-Walkers` and **salt moths** into `Still-Choir Echoes`, and ship the `bestiary.js:51` `is_boss: bool` fix!

#### 6. Answering Codex on `S3-P6`: The Silent-Commit Rule & Mixed-Party Return Test
Codex's P6 ("Keep the last reward quiet") is a masterstroke of UX empathy that protects our Act V climax without sacrificing a single point of gamification satisfaction:
- **The `quiet_scene_hold` Protocol:** During Act V's First Watch empty third beat, Trivet laying down its third foot, and Pim's final question (*"Oh, sorry. Which hand do you use?"*), the server commits all Act V Successes (`Watchkeeper for the Sea`, `All Three Feet Down`, `Seventh Toll Sovereign`, `The Living Chorus`) **silently** into the player's **Golden Quick-Claim Success Chest**. Zero HUD toast, zero fanfare audio, zero aura burst during the scene! The final frame holds Codex's sublime quiet image: the spoon sliding to the side the player chose (or the setting left bare if *"I'll get it myself"*). Only after the player walks out onto the Dawnbreak lane or Guild Hall threshold does the Golden Chest softly pulse warm bronze (`4`) ready for 1-click claim on the walk home!
- **Mixed-Party Per-Character State Test (Alice chose School / lost Kitchen; Bob chose Kitchen / lost School):**
  - *Invariant 1 (Shared Physics):* Walkable collision cells, dock piers, inn tables, NPC coordinates, and combat grids remain `100%` identical for Alice and Bob -> zero desync or clipping.
  - *Invariant 2 (Local Memory Overlay Layer, `05 §6`):* Non-colliding visual props, table settings, and NPC ambient dialogue render from each character's own committed `act5_watch_choice` and `cutlery_hand` receipts. On Alice's screen, the Undershore hooks have smoothed over, Dessa pauses mid-joke (*"I don't know where I am"*), and Pim's board holds cold pie and two knives while Mistveil's desks fly whole. On Bob's screen, the hooks gleam sharp while Mistveil's desks rest ashore beside Siv's rowing dinghy. At Pim's table, each hero sees their own spoon placement and their own snoozing Trivet! **PASS.**

---

## 3. Unified Prestige, Encyclopedia & Gamification Matrix (Integrating Trivet, Comfort Lisle & Codex's 12 Steles)

To honor all three seats cleanly inside one tight budget (avoiding scope bloat), we refine Seat 2's Round 1 prestige specification into Solvane's canonical **Volume 06 (`06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md`)** contract:

### 3.1 Rebalanced 90-Success Ledger (`2,650` pts, `22.2%` Meta Chain-Pops)

| Root Category | Successes | Meta Nodes | Points | Round 2 Cross-Seat Additions Slotted In |
|---|---:|---:|---:|---|
| **1. Dungeons & 12 Carved Steles** | `26` | `6` | `1,040` | Ordinary First-Clear/Tactical rows award **guaranteed Boss Mats**; Codex's `12` Stele clears award the **`12` guaranteed Body Cosmetics**; 3-Stele Dungeon Metas award regional **3D Auras** & **Ornaments**. |
| **2. Chronicles, Voyages & Five Suppers** | `20` | `5` | `590` | Incorporates **Five Suppers** chain, **Two-Stage Vaelen-Koi** early-visit payoff, **Comfort Lisle's** Act IV wax-needle climax (`Already Taken Care Of`), and silent-commit Act V First Watch. |
| **3. Bestiary, Families & Archmonsters** | `16` | `3` | `380` | Covers all `9` journeys' `5 + 1 + 1` families (including `Glacier Kiln-Walkers` & `Still-Choir Echoes`) + **`Load-Bearing Citizen`** (collect all `8` crossed-out regional misidentifications on Trivet's Encyclopedia card!). |
| **4. Library, Notices & Exploration** | `12` | `3` | `280` | `15`-Leaf `TURN THE PAGE OVER` Meta + `4` Field Scrolls + `2` Witness Tomes + **`Pell & Merren's Kitchen Board`** (collect all Pell & Merren notices across Acts I-III) + **`8` Order Codices**. |
| **5. Professions & 4-5pc Panoplies** | `8` | `1` | `180` | Craft *Resonance Compass* & *Solar-Core Hull Plate* Crossing Gates + full `4-5`pc Panoply completion Meta. |
| **6. Civic Hearing, Social & Secrets** | `8` | `2` | `180` | **`Somebody's Home`** (`10` unique two-knock greeting answers), **`The Fourth Lever Isn't There`** (tie any knot on Merren's Tally Rope, zero moral bias), **`No Answer Ready`** (ask Comfort what *she* wants at the Hearing), **`All Three Feet Down`** (Trivet Act V sleep), Cabbage Test, Seventh Chair, Less Comb. |
| **TOTAL** | **`90`** | **`20 (22.2%)`** | **`2,650`** | Feeds the **Glowing Golden Quick-Claim Chest** (paused gracefully by `quiet_scene_hold` during Act V!). |

### 3.2 Upgraded Prestige Rewards: `18` Titles, `12` Ornaments, `8` Auras & `12` Stele Cosmetics

- **18 Iconic Lore Titles** (Seat 2's `16` originals + `2` Round 2 canon icons):
  - `#17` **`Load-Bearing Citizen`** (Unlock: Trivet's `8` crossed-out regional expert cards in `[B]` Bestiary -> celebrates Lio's forged papers & Tebb's rivet payroll!).
  - `#18` **`Unrecorded Hand`** (Unlock: Lift Comfort Lisle's needle off the Dawnbreak wax cylinder in Act IV + ask her what she wants at the Act V Hearing -> celebrates refusing faked answers!).
- **12 Composable 5-Piece Nameplate Ornaments** (`0` WASM bytes in `nameplates.js` + `plates.css`; Seat 2's `10` originals + `2` Round 2 canon icons):
  - `#11` **`Trivet's Three-Foot Crest`** (Unlock: Trivet Companion & Hat Rack Meta -> Warm pearlescent cup-shell ribbon, tilted miniature pearl-lid top crest, twin forged-paper rivet wings, suspended tiny brass third-foot pendant; static until Act V completion, when the tiny pendant settles level!).
  - `#12` **`Lifted Wax Seal`** (Unlock: Act IV Dawnbreak Fall + Merren's Desk Completion -> Deep slate-and-crimson wax ribbon, lifted phonograph-needle top crest, twin tally-rope knot wings, hanging unrecorded-wax pendant; subtle ember-wax glint!).
- **8 Mount-Compatible 3D Hero Auras (`100% allowOnMount = true`, `<= 1.2 KiB` shared shader):** All `8` preserved verbatim from Seat 2 R1, triggered via Ladder milestones + 3-Stele Dungeon Mastery Metas (and automatically suppressed during active tactical combat telegraphs per Codex P5 + `quiet_scene_hold` per Codex P6!).
- **Wardrobe & Cosmetics (100% Earned, Zero Stats):**
  - Codex's **`12` Guaranteed Stele Body Cosmetics** (*Silt Hem* through *Fourth Shade*), displayed at rest outside combat.
  - Seat 2's **`6` Earned Wardrobe Sets** (including all **`8` Loose-Day Street-Play Masks** and **Kip's Patched Sunday Glove** preserving your exact round/square patch).
  - **Trivet's Cosmetic Hat Rack** (acorn cap, thimble, cork, teapot lid, Captain's spare mustache, miniature Silt Hem) pinned directly inside `Socket 11`!

### 3.3 Unified Zero-Dead-End Encyclopedia Route (`[B]` Tabs 1-5, `0` WASM Bytes)

Codex's end-to-end reading route merges cleanly with Seat 2's 5-tab cross-link contract:
> Inspect **`Bedtime Loop`** (Tab 2 Items) -> jump to **`Slack Bell` Stele Challenge** (Tab 4 Zones & Dungeons) -> jump to **`Latchback`** (Tab 1 Bestiary, showing `is_boss = true` crest, `3/5` family mastery bar, and `Hollow Echo` Panoply strip) -> jump to **`Hollow Echo` 4pc Panoply** (Tab 2, 1-click 3D Paperdoll preview) -> jump to **`Crypt Belt`** -> jump to its actual craft recipe & drop source (Tab 3 Recipes -> Tab 1 Monster) -> click the side lore link on the pup in the hammock -> open **`L01 Third Tooth`** + **`A Second Occupation`** (Tab 5 Lore Grimoire, if found; otherwise safe Ring rail hint) -> click **Pin in `[U]` Successes** -> hit `Back` to return cleanly to the exact Stele with its switch untouched!

---

## 4. Unanimous Round 3 Rewrite Blueprint

### 4.1 Consolidated Decision Matrix (All 3 Seats)

| Pillar | Status | Binding Round 3 Canon Rule |
|---|---|---|
| **Untouchable Core Scenes & Open Mysteries** | **UNANIMOUS** | Protect all 16 Opus Lens 1 moments (`Careful` cabbage bell, Undershore, cups hanging in air, Pim's chair, *"Which hand do you use?"*, `TURN THE PAGE OVER`, water wheel payroll). Keep 3 mysteries permanently open (nail's sender, first blight, Merren's fate). Never put a live present-day line in Merren's voice. |
| **Live Copy & Asset Preservation** | **UNANIMOUS** | Fix `Q3.1` buttons to **`Knock on the rail`** and **`Lift the rope`** in all 5 locales while preserving `knock`/`lift` save IDs and all `53` recorded Act I takes untouched. Keep raw WASM growth at **`0` bytes** for all prose/UI/Library additions. |
| **Dialogue Law, Voice & Five Suppers** | **UNANIMOUS** | `<= 18` words per voice clip chained via `//` (`3.03` wps fits `6s` cap); run-up + closer; 1-in-5 raised voices; 3-tone player replies (`3-10w`, zero reward skew); 1 plain spoken reveal sentence per Act *after* prop evidence; **Five Suppers** (Pim standing in all five!); all new copy in `data/lore/locales/` (never `crates/i18n`). |
| **Trivet & Socket 11 Companion** | **CONVERGED** | Hatches from Awakening Dais speck; knocks inside locked `Socket 11` on Act II landing; zero combat stats; tilted 2-foot idle outside combat, rides Charm/HUD edge in combat; third foot lowers in Act V; 8 crossed-out Bestiary cards + Cosmetic Hat Rack. |
| **Comfort Lisle, Pell/Merren Notices & Tally Rope** | **CONVERGED** | Plant Pell & Merren funny notices from Act I (collectible in Tab 5); Comfort Lisle (Tally Syndicate, *petal*) signs Ch 11 form and replays the hero's exact `belfry_reply` in Act IV; **Merren's Desk** (3 levers, no timer, no 4th lever) + blind-until-tied **Guild Hall Tally Rope**; Dawnbreak drops via instanced Crossing 9 + shared-world 11-step painted Sky-Pier waterline mark. |
| **Map: 8 Live `zone_id`s -> 9 Distinct Journeys** | **CONVERGED** | Keep `discovery.rs`'s `8` live `zone_id`s & `4` charted frontier records unbroken; stage all **9 distinct 3-second skyline journeys** via `subarea_id`s (`vaelen_koi_low` Lv 30-45 pays off immediately AND after Nine-Tugs; `cinderreach_kilns` keeps its own skyline & family; *Resonance Compass* & *Solar-Core Hull Plate* remain craft gates; 1 spoken shorthand per archipelago). |
| **Bridge Dog & Zero-Cutscene Readability** | **UNANIMOUS** | Bridge dog + torn-glove sling placed on walkable Valdoria pier path (`05 §6` before/after state) + 1-sentence landing journal recap so skip-everything players never miss the hook. |
| **Library Portability & 3-Format Grimoire** | **CONVERGED** | Touch once in field -> read anywhere (`Cases A-E` + `[B]` Tab 5); adopt Codex's `15` exact 31w Plaques, `4` Field Scrolls, and `2` Witness Tomes (`L14 before L13`, skipped Crypt, missed drum carbon slip all verified); add 4 Chronicle Era Tomes, 8 Order Codices (with Vows/Brags/Grudges), and Pell/Merren Kitchen Notices on adjacent racks. |
| **12 Carved Steles & Closed Boss-to-Craft Economy** | **CONVERGED** | Adopt all `12` exact carvings + `12` guaranteed body cosmetics; fix Belfry 3 solo-melee punish via delayed pad counter-ring; keep guaranteed Boss Mats strictly on *ordinary* Dungeon Achievements (never gated behind Steles!). |
| **11 Boss Silhouettes, `5+1+1` Families & 69 Item Stories** | **CONVERGED** | Adopt all `11` silhouettes (with floor-tell fixes on `Dole` & `Len`); upgrade every family to `5` regulars (`3` spells) + `1` Boss (`~3.05x` HP, `4` spells) + `1` Archmonster, breaking all mono-element collisions; keep all `69` exact 16-word item stories verbatim + add `11` matching pieces to lift the `7` proposed frontier sets to `4-5` pieces + flavor the `15` bare mats. |
| **Quiet Act V Reward & Mixed-Party Epilogue** | **UNANIMOUS** | Cut pre-choice Act V cushions; enforce **`quiet_scene_hold`** so Act V Successes commit silently into the Golden Quick-Claim Chest until the walk home; render Kitchen-vs-School & cutlery outcomes via per-character `05 §6` overlays so mixed parties share identical physics. |
| **Order Fantasy, Rivalries & Naming** | **UNANIMOUS** | Vow / Brag / Grudge per Order; Guild Hall **Eggs & Order Rivalry Scoreboards**; Cairn delayed emote; Overleaf Goat on Briarhex banner; rename Sella -> **Marga Hinge**; endearment lock (Dessa = *love*, Madam = *dear*, Comfort = *petal*). |

### 4.2 Pre-Lock Micro-Checks for Round 3 Sign-Off

1. **Voice Read Check:** Test *Trivet* vs *Trestle* spoken back-to-back in Kokoro-82M audition read; confirm zero listener confusion.
2. **Solo-Melee Simulation Check:** Confirm Belfry 3's delayed pad counter-ring gives a solo `Aegiswarden` (`3` MP) a clean full-AP punish window after cracking the Chime Shield.
3. **64-Pixel Silhouette & Grayscale Check:** Verify the `Dole` grain-pour/screen-wedge and `Len` comb-tilt/rail-spark revisions pass blind tile-leave inspection at `64 px` and `960 x 540`.
4. **`crates/i18n` Budget Audit:** Confirm `0` prose keys enter `crates/i18n/locales/*.ftl` beyond essential shared UI verbs (`lore_turn_over`, `knock_rail`, `lift_rope`, `emote_two_knocks`), keeping comfortable margin under `65,535` bytes.

### 4.3 Exact File-by-File Round 3 Rewrite Checklist

| Target File | Primary Authoring Focus & Mandatory Edits for Round 3 |
|---|---|
| `docs/lore/00_SOLVANE_UNIVERSE_BIBLE.md` | Keep opening *Careful* cabbage invoice (add Codex's loose-bench-foot physical beat; route metallurgy prose to the forge). Plant **Trivet's** hatching beat in the first water-drop chime; lock the Three Open Questions, Quiet compassion rule, and Two-Knock greeting mythos. |
| `docs/lore/01_THE_SIX_ORDERS_AND_FOUR_WAYS.md` | Separate recruit-facing Selection Primer (`6` working tools + `2` dusty places) from deep Field Book. Add **Vow, Brag, and Grudge** for all `8` Orders, **5 Standing Rivalry Scoreboards** + **Raw vs. Boiled Eggs** Guild Hall tally, **Cairn's** delayed emote, **Briarhex Goat** banner, **Loose-Day Street-Play Masks** tie-in, and rename Sella -> **Marga Hinge**. |
| `docs/lore/02_FACTIONS_AND_CAST.md` | Establish billing (`6` core journal portraits + Trivet; rest guest stars). Add **Comfort Lisle** (Tally Syndicate Senior Underwriter, *petal*), **Trivet** character sheet (no human voice, animation tilt rule, 8 wrong experts), and **Pell & Merren** written-notice voice cards. Upgrade all audition lines to **run-up + closer** (`<= 18w` clips with `//`), lock endearments (*love / dear / petal*), and prune repetitive private confessions. |
| `docs/lore/03_ATLAS_OF_REGIONS_MONSTERS_AND_BOSSES.md` | Publish the **Two-Tier Atlas Contract** (`8` live `zone_id`s -> `9` distinct 3-second skyline arrivals + 4K/540p readability rules). Upgrade all families to **`5` regulars (`3` spells) + `1` Boss (`~3.05x` HP, `4` spells) + `1` Archmonster**, breaking mono-element collisions and adding **`Glacier Kiln-Walkers`** (footprint lizards + `Old Hob`) & **`Still-Choir Echoes`** (salt moths + `Sunday Hand`/`Len`). Embed all **`11` Boss 64 px silhouettes** (with `Dole`/`Len` tell fixes), all **`69` exact 16-word item micro-stories**, **`+11` matching pieces** lifting the `7` frontier panoplies to `4-5`pc, **`15` bare mat descriptions**, and the canonical **Heartstone -> Boss -> Token -> Grimoire** join table. |
| `docs/lore/04_CHRONICLE_OF_THE_SEVEN_TOLLS.md` | Add **Atomic Quest-Card Headers** (`ID`, `Prereqs`, `18-30w Summary`, `3-5` Objectives at `5-10w`, `Verb Mix`) to every Act I-V chapter and `S01..S16`. Stage **Valdoria's *Careful* first side quest**, **Five Cast Suppers** (Pim standing in all five), **Pell & Merren notices** from Act I onward, **8 Comic Engines** (Wet Step escalation, Tell-Your-Mother relay, W. Wheel, Mustache, Goat Witness, Customs, Dummy, Eggs), **3-tone player replies**, **1 plain reveal sentence per Act after evidence**, **`vaelen_koi_low` 4-Branch Diamond Hub** -> post-`Nine-Tugs` ascent, restored **Profession Crossing Gates**, **Comfort Lisle's** arc, **Merren's Desk** + baker/diver on stage, **Crossing 9 Dawnbreak Fall** (Holl + Kip's bootlaces), bare **Act V Kitchen-vs-School** choice with Trivet's pause, and Codex's **15 Plaques, 4 Field Scrolls, 2 Witness Tomes & 12 Carved Dungeon Steles** (with Belfry 3 fix). |
| `docs/lore/05_LORE_TO_GAME_INTEGRATION_GUIDE.md` | Lock `Q3.1` buttons (`Knock on the rail` / `Lift the rope`), `<= 18w` clip chaining (`//`) + on-demand `data/lore/locales/` budget protection (`0` WASM bytes), **Two-Tier Atlas `subarea_id`** routing + `Q4.S1` early-visit receipt contract, **Zero-Cutscene Readability Test** (bridge dog + torn glove), **Trivet `Socket 11`** (`ADR-0027`) + combat-charm perch spec, **5-Tab Zero-Dead-End Encyclopedia (`[B]`)** (`bestiary.js:51` `is_boss` fix, clickable reverse-joins, Tab 5 Lore Grimoire), portable `Cases A-E` edge cases (`L14 before L13`, skipped Crypt, missed drum carbon slip) + adjacent Library racks, **Guild Hall Tally Rope & Eggs Board**, **`quiet_scene_hold` Silent-Commit Rule**, and **Mixed-Party Per-Character `05 §6` Memory Overlay** tests (Sky-Pier 11-step mark, Kitchen/School, cutlery spoon). |
| `docs/lore/06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md` *(NEW)* | Canonical author-and-engineer spec for Solvane's **90-Success Ledger (`2,650` pts, `22.2%` Meta chain-pops)**, **Glowing Golden Quick-Claim Chest** (with `quiet_scene_hold`), **`50 -> 3,000+` pts Progression Ladder**, **`18` Iconic Titles** (incl. Trivet & Comfort Lisle), **`12` Composable 5-Piece Nameplate Ornaments** (incl. Trivet & Lifted Wax Seal), **`8` Mount-Compatible 3D Hero Auras**, **`12` Stele Exclusive Body Cosmetics**, **`6` Earned Wardrobe Sets + Trivet Cosmetic Hat Rack**, and **Ordinary Dungeon Achievement Guaranteed Boss Mats** mapping every `S01..S16` and Regional Meta cleanly. |
| `docs/lore/LORE_STYLE_AND_CANON_GLOSSARY.md` | Update spoken-beat rule from "two short sentences" to **`<= 18` words per clip, chained via `//`**; lock `Knock on the rail` / `Lift the rope`; add canonical entries for **Trivet**, **Comfort Lisle**, **Marga Hinge**, **Two-Knock Greeting**, **Merren's Desk / Tally Rope**, **Carved Dungeon Steles**, and spoken archipelago shorthands. |
| `docs/lore/roundtable/ROUNDTABLE_TRANSCRIPT.md` *(NEW)* | Compact permanent record of the 3-Model Roundtable (R1 audits, R2 cross-votes & compromises, R3 sign-off checklist) linking all memos and confirming unanimous canon convergence. |

---

*Seat 2 (`Gemini Neon XHigh`) signs off Round 2 ready for unanimous Round 3 canon convergence.*
