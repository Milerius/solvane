# Solvane 3-Model Writers' Room Roundtable Transcript

**Date:** 22 December 2026 · **Scope:** Master Lore Bible v1 -> v2 Elevation (Volumes `00` through `06`)
**Panel:**
- **Seat 1 (`Claude Opus 5.6`):** Showrunner (Character, Voice, Humor, Heart, Twists)
- **Seat 2 (`Gemini Neon XHigh`):** Narrative-Systems, Encyclopedia & Gamification Director (Quest Graphs, Ecology, Economy, `[B]` Encyclopedia, `[U]` Prestige)
- **Seat 3 (`Codex gpt-6.3-astra`):** Lead Worldbuilder & 4K Art Director (Environmental Storytelling, Skylines, Silhouettes, Library Craft, Renderer Feasibility)

**Full Archive:**
- Round 1 Independent Audits: [r1_opus56.md](r1_opus56.md) · [r1_gemini_neon.md](r1_gemini_neon.md) · [r1_codex63.md](r1_codex63.md)
- Round 2 Cross-Examination & Ballots: [r2_opus56.md](r2_opus56.md) · [r2_gemini_neon.md](r2_gemini_neon.md) · [r2_codex63.md](r2_codex63.md)
- Master Index: [WORLD_LORE_AND_STORYLINE.md](../../design/WORLD_LORE_AND_STORYLINE.md)

---

## Executive Overview: Three Complementary Gears

The v1 Solvane Master Lore Bible (`39,439` words across Volumes `00` to `05`) already possessed rare literary craft: the *Careful* cabbage invoice, bronze-grain physics, the Undershore turncups, Merren and Pell's tragedy, `TURN THE PAGE OVER`, the 64 civic hearing outcomes, and kitchen-table warmth. Three rounds of blind audit, cross-examination, and collaborative rewrite turned that brilliant anthology into a playable, tightly wired MMORPG canon across seven volumes (`00` through `06`):

1. **Round 1 (Independent Audits):** Each seat audited the corpus plus live Rust/JS game contracts independently.
   - **Opus 5.6** ran word-count scripts on every line and uncovered a "silent film" famine in Acts II-V (`16` spoken lines across four acts, `0` exclamation marks in `39,439` words), invented Solvane's breakout mascot (**Trivet**), named the missing human counterweight (**Comfort Lisle**), and designed the **Five Suppers**, **8 Comic Engines**, and Order **Vows, Brags, and Grudges**.
   - **Gemini Neon XHigh** joined Volumes `00` to `05` directly against live server/client code (`discovery.rs`, `achievements.rs`, `monsters.toml`, `workshop.rs`, `encyclopedia.js`, `bestiary.js`, `crates/i18n/build.rs`), exposed `9` live Encyclopedia dead ends and broken monster/economy loops, and drafted the **90-Success Ledger**, **Quick-Claim Chest**, **5-Tab Encyclopedia**, and **Prestige Ladder** blueprint.
   - **Codex gpt-6.3-astra** performed ruthless self-surgery on his own v1 drafts, elevating the **Valdoria bridge dog**, blocking **9 three-second skyline arrivals**, authoring **15 plaques, 4 field scrolls, 2 witness tomes, 12 carved dungeon steles, 11 64-pixel boss silhouettes, and 69 item micro-stories**, and running real 3D mount envelope measurements against `mounts_meta.json` and both renderers.
2. **Round 2 (Cross-Examination & Convergence):** Every seat voted explicit `ACCEPT / AMEND / REJECT` on all peer proposals, tested each other's math and code assumptions, and traded concessions until zero irreconcilable splits remained.
3. **Round 3 (Parallel Canon Rewrite):** All three seats wrote the final locked canon in parallel without conflicting edits: Opus and Codex rewrote Volumes `00` through `04`, while Gemini Neon authored Volume `06`, updated Volume `05`, compiled this transcript, and updated the master index.

---

## Top Debates and Key Compromises

### 1. The Map Clash: 8 Live `zone_id`s vs. 9 Distinct Journeys
- **The Dispute:** Live [discovery.rs](../../../crates/server-zone/src/auth_http/discovery.rs#L140-L155) pins `8` zones (`dawnbreak` through `chorus_rift`, Lv 1-200). Gemini's Round 1 P1 proposed folding Cinderreach into Rimehold and unifying Four-Lantern/Vaelen-Koi to avoid schema breaks. Codex dissented (Cinderreach's walking laundry street is an arrival, not chapter two of an ice island). Opus wanted one clean spoken name for the ice (**Frostspire**) and one for the lanterns (**the Lanterns**).
- **The Unanimous Compromise (Two-Tier `districts` / `zone_id` Contract):** Opus spotted that `/api/encyclopedia` *already* publishes `districts` filtered by `zone_id` (`encyclopedia.js:76`). All **8 live `zone_id` rows stay byte-identical** (zero broken saves, tests, or frontier bands), while all **9 distinct regional journeys** ship as named `districts` behind those 8 seals, running **Lv 1 to 100 without a gap** alongside the 4 live frontier side roads. New canon seals the fit: **Cinderreach's stove keeps Frostspire's harbor mouth open** (Harbor Master: *"I've eight drawers and nine islands' worth of complaints. // Cinderreach goes in with the ice. They've both been told."*). Crossing 3 (*Living-Root Bridge*) drops its numbered camera so nine journeys have nine crossings.

### 2. Comfort Lisle vs. Solvane's "No Evil Villains" Principle
- **The Dispute:** Opus introduced Comfort Lisle ("Already taken care of, petal") as an underwriter who replays the player's own Act I Belfry knock to drop Dawnbreak, originally giving her a childhood backstory of waiting cold at a gate. Codex's Round 1 cut warned against giving every character a private confession, and Opus caught that his own Act IV line gave away Act V's reveal too early.
- **The Unanimous Compromise:** Opus cut Comfort's backstory and confession completely. Comfort stays a polite Tally Syndicate maritime underwriter who never lies about a fact, never has villain lighting, and **never knocks** until her optional post-ending visit with a cake on the inn step. In Act IV she genuinely thinks she answered a busy gauge to save everyone a walk, using the player's saved `belfry_reply` (`knock` or `lift`).

### 3. Prestige Tone: Imperial Trophies vs. Kitchen-Table Neighbors
- **The Dispute:** Gemini's Round 1 prestige ladder nailed the MMORPG reward cadence, but Opus pointed out that names like *Archon of Overtones* and *Seventh Toll Sovereign* sounded like imperial trophies while Solvane hands out neighborly jokes. Codex challenged rewarding the two-knock greeting (turning kindness into a 10-reply grind) and rewarding Merren's Tally Rope knot (putting a price on abstaining).
- **The Unanimous Compromise:** Kept the exact 90-Success / 20-Meta / 2,650-point skeleton and 13-rung cadence, while adopting Opus's warm neighborly titles (culminating at `2,500` pts in **`Off Duty`**), moving Regional Ornaments exclusively to Regional Metas so the 5 freed rungs award **Trivet's 5 Unlockable Hats** (starting with an unexplained Thimble at `350` pts), putting **Trivet wedged under the Golden Quick-Claim Chest lid**, and replacing the two-knock and Tally Rope Successes with **returning the rescue sling dry** and **checking all three panes on Merren's Desk**.

### 4. Optional Dungeon Steles vs. Closed Boss-to-Panoply Economy
- **The Dispute:** Gemini wanted Dungeon Achievements to guarantee Boss materials for crafting regional Panoplies; Codex insisted optional room wagers (Steles) must never gate story or set pieces and should pay visible body cosmetics only.
- **The Unanimous Compromise:** Clean separation of tracks. Clearing a dungeon ordinarily always grants boss materials (with +1 on first clear and +2 on separate tactical challenge Successes, once per hero). Optional **Carved Steles** require unanimous party consent, preview their exact rule on a palm-sized board model, and pay **only** their 12 guaranteed body cosmetics (plus Stele Meta auras).

### 5. Voice Pacing vs. Kokoro's 6-Second Cap & `crates/i18n`'s `u16` Limit
- **The Dispute:** Opus wanted longer conversational exchanges (`25-33` words) instead of clipped 10-word closers, while `build_npc_voices.py` caps every take at `6.0 s` and `crates/i18n` only had `6,815` UTF-8 bytes left before overflowing its `u16` offset table.
- **The Unanimous Compromise:** Chain longer beats across **two clips marked `//`** under measured per-voice caps (`<= 18w` quick, `<= 16w` Elder/Solla/Pim/new leads, `<= 15w` slow leads, `<= 14w` Root-Warden), preserving all `53` shipped Act I takes untouched. Route **100%** of new prose, suppers, notices, Library books, and Volume 06 prestige strings into external on-demand `data/lore/locales/` packs (`0` raw/gzipped WASM bytes).

### 6. Dawnbreak's Act IV Drop & Act V's Final Frame
- **The Dispute:** Dropping shared Dawnbreak Isle eleven steps risked massive multiplayer terrain/collision churn, and Opus's Round 1 pitch placed Trivet snoring inside the spoon during the epilogue's final shot.
- **The Unanimous Compromise:** Stage Crossing 9 as an **instanced Under-Keel descent** (lit windows passing the basket, Holl going down on the rope after Kip silently ties his laces) paired with a **per-character painted 11-step waterline mark** on the shared Sky-Pier post (`0` shared collision movement). For the ending, Opus yielded Trivet in the final frame (Trivet sleeps off-camera until the next visit) so Codex's quiet final shot holds undisturbed: Pim asking *"Oh, sorry. Which hand do you use?"* and the spoon sliding into place under `quiet_scene_hold`.

---

## Bugs and Canon Errors Caught by Cross-Review

Every seat caught concrete defects in another seat's draft or in live repository files before a single line of Round 3 canon locked:

| Defect caught | Caught by | Exact fix locked in Round 3 |
|---|---|---|
| **Unreachable `3,000`-pt ladder rung** on a `2,650`-pt catalog | Opus 5.6 & Codex 6.3 | Removed `3,000`-pt rung; capped ladder cleanly at **`2,500` pts (`Off Duty`)** until Chorus Rift expands. |
| **Canon error: *"Left-Handed Cook"*** attributed Merren's hand to Pell | Opus 5.6 | Renamed **`Kept It Hot`** (Pell wired the spoon for Merren's left hand so her right could stay on the brake). |
| **Root category & `1,500`-pt Aura mismatches** (promised 7 categories, listed 6; two auras claimed 1,500 pts) | Opus 5.6 & Codex 6.3 | Fixed heading to **6 root categories** (`90` rows, `2,650` pts exact); gave `1,500` pts to *A Boatful of Stars* and Pagoda Steles to *Someone Is Home*. |
| **`monsters.toml` empty `drop_ids` count** (`10 of 17`, not `11 of 17`) | Opus 5.6 & Codex 6.3 | Verified `10` empty rows in `monsters.toml`; contracted full drop coverage + `5 + 1 + 1` ecology. |
| **`bestiary.js:51` hardcoded `m.kind === 12`** hiding Latchback (`kind = 11`) as Boss | Gemini Neon | Replaced with server-authored **`is_boss: bool`** on `/api/encyclopedia` monster rows. |
| **`workshop.rs:16-41` 15 bare items** missing sensory `desc` text | Gemini Neon | Authored all 15 lines (`Meadow Down` through `Boss Relic Token`) in Volume 03 / Volume 05 contract. |
| **`crates/i18n/build.rs` `u16` offset limit** (`58,720 / 65,535`, only `6,815` bytes left) | Gemini Neon & Opus 5.6 | Banned long prose and all Volume 06 prestige strings from `crates/i18n`; moved to `data/lore/locales/`. |
| **Root-Warden `2.49 wps` pace** failing `6.0 s` cap at 18 words (`5.88 s` for 14 words) | Opus 5.6 (self-audit) | Replaced flat 18w rule with per-voice caps (`18 / 16 / 15 / 14` words/clip). |
| **Turncups, Moss Voles, and Still Choir nurses** accidentally pitched as huntable mobs | Opus 5.6 & Codex 6.3 | Banned Turncups (Act IV secret & Trivet's kin), Moss Voles (Auditor's family), and Still Choir nurses from hunting lists; promoted *Sock Magpie*, *Ladle Limpet*, *Cinderreach Strays*, and *The Night Shift* / mechanical constructs. |
| **Belfry 3 solo-melee AP/MP starvation** under 1-round Chime Shield exposure | Gemini Neon | Kept full 2-round exposure window; moved wager risk to a delayed brass counter-ring on the pad + 1-lane sweep widen. |
| **`Dole` & `Len` 64-px blind floor-tell failures** (ceiling shadow / subtle rail angle) | Gemini Neon | Anchored *Hunger* to a streaming grain pour, *Seed* to a lit screen-bisected floor wedge, and *Rounds* to a 15-degree comb tilt + brass wheel spark. |
| **Plaque and tome cross-file lock** | Opus 5.6 & Codex 6.3 | Locked [Volume 04](../04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) as the single canonical source for all 15 revised plaques (`TURN THE PAGE OVER`), 4 scrolls, and both Witness Tomes. |
| **10 of 12 Stele carvings ending as riddles** + 2 disguised tutorials (Belfry 2, Citadel 2) | Opus 5.6 | Rewrote 8 carvings into workplace notes left for the next shift; kept the 4 best questions. |
| **Mounted 3D Aura renderer reality check** (`2.127 m` Drake wings, missing WGSL sprite binding) | Codex 6.3 | Adjusted mounted geometry per aura (`mounts_meta.json` measurements) and added mandatory dual-backend WGSL/GLSL capture gate before release. |
| **Quest tracker spoiling Pim's chair** (*Carry the empty chair to Pim*) | Opus 5.6 | Locked Ch 15 objective copy to **`Find a seat for the hearing.`** (Trivet walks beside the chair if the player stalls). |
| **Two-knock greeting & Tally Rope knot rewards** punishing abstainers and grinding kindness | Codex 6.3 & Opus 5.6 | Cut both rewards permanently; replaced with **dry rescue sling** and **3-pane Desk inspection**. |
| **Trivet gameplay-distance readability question** | Opus 5.6 -> Gemini & Codex | Confirmed readable via **12-degree tripod tilt + pale lid rim bounce + hat kick-up** outside combat, and Charm/HUD perch in combat. |

---

## Final Unanimous Decision Matrix (Round 3 Lock)

| Pillar | Unanimous Ruling | Owning Volume |
|---|---|---|
| **Core Soul & Open Mysteries** | Protect all 16 untouchable moments; keep silence/deafness/rest humane; leave nail's sender, first blight, and Merren's fate permanently open; Merren never speaks live in the present. | [Vol 00](../00_SOLVANE_UNIVERSE_BIBLE.md) |
| **Orders, Selection & Rivalries** | Separate recruit primer (6 working tools + 2 dusty places) from Field Book; add Vow, Brag & Grudge per Order; rename Sella -> **Marga Hinge**; Overleaf Goat on Briarhex banner; Raw vs. Boiled Eggs tally; 8 Loose-Day Street-Play Masks with emotes. | [Vol 01](../01_THE_SIX_ORDERS_AND_FOUR_WAYS.md) |
| **Cast, Trivet & Comfort Lisle** | Trivet (`Socket 11`, zero stats, 12-deg tilt, 9 wrong experts incl. Len, third foot down in Act V); Comfort Lisle (Tally Syndicate underwriter, *petal*, 8 restraint rules, never knocks until post-ending cake); Pell & Merren funny Act I-III notices; endearment lock (*love / dear / petal*). | [Vol 02](../02_FACTIONS_AND_CAST.md) |
| **Atlas, Ecology & Outfits** | Two-tier `districts` / `zone_id` Atlas (8 live seals -> 9 distinct journeys, 9 three-second arrivals); 10 families (`5 + 1 + 1`) + 11 bosses with 64 px silhouettes (ring on Prior Ladle; `Dole`/`Len` floor fixes); 69 item stories (7 tightened) + 7 boss-gift frontier pieces + 15 bare item lines + Heartstone join table. | [Vol 03](../03_ATLAS_OF_REGIONS_MONSTERS_AND_BOSSES.md) |
| **Chronicle, Suppers & Library** | Atomic quest-card headers; Valdoria *Careful* side quest; Bridge Dog walkable before/after `Q3.1`; Five Suppers (Pim standing in all five); `Q4.S1` 4-shrine Diamond Hub; Vault III capstone + homecoming; 7-step Ch 13 Desk order; Crossing 9 11-step drop; bare Act V choice; 15 Plaques + 4 Scrolls + 2 Witness Tomes + 12 Carved Steles. | [Vol 04](../04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) |
| **Engineering & Integration** | `Knock on the rail` / `Lift the rope` in all 5 locales; `data/lore/locales/` (`0` WASM bytes); Kokoro `//` chaining (`18/16/15/14w`); 5-tab `[B]` Encyclopedia (`bestiary.js:51`, `monsters.toml`, `workshop.rs` fixes); Guild Hall West-Wing cases + kitchen Eggs board + East-Gallery Tally Rope (24 table cells clear); Trivet visibility & mixed-party memory overlays. | [Vol 05](../05_LORE_TO_GAME_INTEGRATION_GUIDE.md) |
| **Successes, Chest & Prestige** | 90 Successes (20 Metas, 2,650 pts, 6 root categories); Trivet propping open `#quick-claim-chest`; 9 `quiet_scene_hold` beats; 13-rung ladder (`50..2,500` pts, Trivet's 5 Hats, top title **Off Duty**); 29 neighborly titles; 12 SVG/CSS Ornaments (+ Trivet/Comfort crests); 8 mount-compatible 3D Auras (with WGSL/GLSL capture gate); 12 Stele body cosmetics; 6 Wardrobe sets. | [Vol 06](../06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md) |

---

*Signed unanimously by Seat 1 (`Claude Opus 5.6`), Seat 2 (`Gemini Neon XHigh`), and Seat 3 (`Codex gpt-6.3-astra`) on 22 December 2026.*
