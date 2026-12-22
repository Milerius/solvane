# From the shelf to the game

**05 / Lore integration guide** · [Master index](../design/WORLD_LORE_AND_STORYLINE.md) · [Scripts and reveal order](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) · [Performance cards](02_FACTIONS_AND_CAST.md) · [Field guide](03_ATLAS_OF_REGIONS_MONSTERS_AND_BOSSES.md)

Start with a single tooth. Win the Ring, inspect the brass bell, find **L01. Third Tooth** in the Library, close the book, change language and read it again. The same dirty paw should turn up on both copies. That small trip exercises the whole route from a verified action to a piece of writing that belongs to a character.

This volume describes future work. **Current** means a contract or asset in this checkout. **Proposed** means a content or engineering decision for a future change. New names in the manuscripts give writers something to call people in private. Map labels, voiced takes, IDs, quest receipts, level bands, combat rules and gear bonuses keep their current meanings.

[Text](#1-put-each-line-in-one-place) · [Encyclopedia](#2-open-the-encyclopedia-at-the-right-sentence) · [Library](#3-let-readers-find-the-books) · [Voice](#4-carry-a-voice-from-the-kitchen-to-the-quay) · [Act II](#proposed-act-ii-quest-chain) · [Props](#6-give-the-environment-a-memory) · [Checks](#7-evidence-to-attach-to-each-change)

## 1. Put each line in one place

| Current source | What it owns | Proposed addition |
|---|---|---|
| [English keys](../../crates/i18n/locales/en.ftl) and the four sibling files | Short interface copy, names, original Chronicle titles, place and spell labels | Shared actions such as `lore_turn_over` and a short accessible label for each new interaction |
| [Public lore](../../crates/server-zone/src/auth_http/lore.rs) | Three introductions, with `id`, `name_key`, `region`, English `dialogue` and four `translations` | Keep the introductions available on first meeting. Attach later conversation to the quest and speaker. |
| [Quest catalog](../../crates/server-zone/src/quests.rs), [targets](../../crates/server-zone/src/quests/metadata.rs) and [steps](../../crates/server-zone/src/quests/steps.rs) | Objectives, prerequisites, evidence, rewards, dialogue order and interaction points | Add a stable key per new beat. Derive the journal, caption, line for recording and replay from that beat. |
| [Public guide](../../crates/server-zone/src/auth_http/discovery.rs), [equipment](../../crates/server-zone/src/auth_http/equipment.rs), [workshop](../../crates/server-zone/src/auth_http/workshop.rs) and [live content](../../crates/server-zone/src/content_reload/bestiary.rs) | The facts behind the Encyclopedia and catalog | Join a short field note by entity type and ID. Longer readings open separately. |
| [Act I recording script](ACT_1_STORYLINE_AND_QUESTS.md), [voice builder](../../tools/audio/build_npc_voices.py) and [voice manifest](../../assets/runtime/audio/voices_meta.json) | Existing text, direction, take identity, timing and jaw motion | A separate list for new performances, with its own coverage check |
| [Chronicle](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md) and [universe bible](00_SOLVANE_UNIVERSE_BIBLE.md) | Authoring copy, private history and intended discoveries | Extract approved lines by hand into reviewed language files. Keep production notes, alternatives and unearned explanations out of play. |

### Two language budgets

**Current.** [The native build](../../crates/i18n/build.rs) splits a line at its first `=`, trims both sides and places each sorted key once beside its five values. The last decoded offset has to fit in a `u16`. At this revision 490 keys occupy **58,720 of 65,535 UTF-8 bytes**, leaving **6,815** before any other team adds a label. Recount the encoded lengths of the keys once and all five values before each batch. Compression cannot buy more decoded offsets.

[The publisher](../../tooling/xtask/src/publish.rs) writes `dist/assets/locales.tsv`. [The web client](../../crates/client-web/src/locales.rs) installs six nonempty tab-separated cells per row in strictly increasing key order. The localized HTTP view is `/api/locales/en.json` and its language siblings. The checked-in [graphics table](../../crates/i18n/locales.tsv) adds 16 deferred labels. This is why `just pr-ready` reports 506 keys per language. Edit the five `.ftl` sources. Use a single physical line per key, no tabs, duplicate keys, inline annotations or multiline message syntax.

**Proposed interface example.** Put `lore_turn_over = <value>` in each sibling file. Have a native reader test the verb on an actual page.

| en | fr | es | pt | ja |
|---|---|---|---|---|
| Turn the page over | Retourne la page | Dale la vuelta a la página | Vire a página | ページを裏返す |

**Proposed reading files.** Use a separate five-file set under `data/lore/locales/{en,fr,es,pt,ja}.ftl`. Keep the same simple line convention. Compile with a host tool, outside the client build. Check the five key sets for equality, nonempty translations, unique IDs, paragraph order, valid entity references, permitted reveal states and a resolvable key for every caption, including sound cues. Reject unknown or missing fields before publication. Keep the server quest text and English transcript in agreement with a fixture test.

```ftl
leaf_01_title = Third Tooth
leaf_01_p1 = In payment for one Warden Cape, I received a pup's third tooth.
leaf_01_p2 = He came back for it before I had entered it in the ledger.
leaf_01_p3 = I have closed the account with a dirty paw.
```

A proposed source row for both the rail and the shelf follows. The field key identifies a physical interaction. The prerequisite makes the copy eligible for discovery. Recording the discovery puts it on the shelf.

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

1. Publish public field notes in small, revisioned files such as `assets/lore/<rev>/fr/valdoria.json`. Request a single language on first expansion. Reuse an existing entry and retry affordance while the note loads. A failed note leaves the original card intact.
2. Keep private pages in the zone service. A proposed authenticated reading request selects a character, locale and leaf ID. Verify ownership and evidence there. Return only eligible text with an ID, revision, locale, title and ordered paragraphs. Keep that response out of public caches. Leave unopened leaves, the solution text and the ending out of search, initial downloads, filenames and achievement descriptions.
3. Render text nodes in the existing JS windows. Create emphasis from controlled styles and separate paragraphs. Treat content as text throughout. Cancel on close or change of character, language or session. Discard responses from an earlier request even if they arrive last. Clear private in-memory pages on logout. On a missing translation keep a localized retry and the previously working view.
4. Save the discovery once. A reread changes neither inventory nor the progress of a quest. Field and Library share the same record, including corrected translations. Voice, caption, reading order and text size remain independent controls.

### A zero-byte target for the WASM module

Keep all of the above in host tooling, server data, optional assets and panel JS. Never embed a chapter in Rust, the simulation, a snapshot, a shader, a startup JS string or the default locale table. The client frame loop has no reading work to do. Publish the reading manifest and its assets together. Keep the previous revision available while old clients close their books.

Take clean `just wasm-build` measurements before and after each text-only implementation wave with identical toolchain, flags and compression. Record both raw `client_web_bg.wasm` bytes and gzipped bytes. Compare the module itself for identity. **Target growth is 0 bytes** for both sizes. Despite the [ratchet](../../ratchets.toml) name `wasm_gzip_kib_max`, [the build gate](../../tooling/xtask/src/main.rs) measures the raw optimized module against 768 KiB (786,432 bytes). Record changes to startup TSV, JS, optional audio and per-page transfers separately. A new interactive space or simulation rule gets its own change and budget. This manuscript adds no executable content.

## 2. Open the Encyclopedia at the right sentence

**Current.** Follow `/api/encyclopedia` through [the four tabs](../../crates/client-web/static/js/ui/encyclopedia.js) and [Bestiary](../../crates/client-web/static/js/ui/bestiary.js). `/api/catalog` shares equipment facts. The [registry](../../crates/server-db/src/registry.rs), [monster definitions](../../data/content/monsters.toml), [drops](../../data/content/drops.toml) and [spell definitions](../../data/content/spells.toml) own numbers and membership. No piece of flavor text can grant a spell, define a weakness, award a drop or change a set threshold.

| Surface | Join and placement | First acceptance case |
|---|---|---|
| Bestiary | `families[].id` for habits, `monsters[].id` for an individual's note. Preserve `family_id`, `kind`, `name_key`, `is_archmonster` and `audio_kind_id`. Put one observation after the existing `lore` and before the expandable account. | Find the Bell Pup by its local name. Gildwing the First has a separate account and the same base kind. Searching for the new observation finds the right row only after it becomes public. |
| Items & Panoplies | Join `items[].id` below `desc`. Link `panoplies[].id` to its short story. Use `pieces` and `choice_groups` as supplied. | Show the cape's history with either display name. Replacing a piece keeps the current set calculation and preview. No hidden line replaces its acquisition source. |
| Professions & Recipes | Link an anecdote using the recipe's stable ID. Keep `workshop_recipes`, profession, output, station, ingredients and Tally Altar prices visible. | A reader can follow a piece to its maker and return to the same selection. A charm with no gear output remains readable. |
| Zones & Dungeons | Join `zones[].id` and `dungeons[].id`. Put a landmark beside `level_range`. Preserve `locked`, `charted_only`, `unlock_quest`, `quest_id`, `requires`, `rooms` and `tiers`. | The Silent Crypt (14) and Belfry of the Bell-Archon (16) keep their combat instructions. A locked island shows a route clue and quest. A field observation never produces a travel button by itself. |

The [fitting mirror and the wardrobe](03_ATLAS_OF_REGIONS_MONSTERS_AND_BOSSES.md#counter-labels-and-stable-doors) use different naming conventions. An `equip_` pattern such as *Brass Astrolabe* is a fitting label. It cannot grant an equippable item or substitute for Dovei's Tea Astrolabe in a quest.

**Family routing.** Use `sun_meadow`, `briar_thorn`, `hollow`, `clockwork` and `salt_reef` for the first five families. `archmonsters` is a filter across families. The seventeen base rows use IDs 0 through 16. The five champion rows use 17 through 21. For example, Bramblemaw the Untamed is row 18 with kind 2, the Thorn-Wisp. The [live overlay](../../crates/server-zone/src/content_reload/bestiary.rs) supplies English lore by kind, so add a champion note after that lookup. Keep the original lore within its validated length. Extend search with the visible localized note using the same normalization as display.

Keep `ink_spirits` at Vaelen-Koi, `alchimeras` at Coralis and `gearwolves` at Rimehold in the existing guide. Add a second territory for an outer-island population only when there are actual packs. A family with no live specimen can have a drawing and a rumor. Its bestiary count, Success ledger and rewards still come from the server.

**The label is allowed to change.** Use [older item names](../../crates/auth/src/items.rs) in letters and [current inventory names](../../crates/server-db/src/registry.rs) in the card heading. Use the same ID in every language.

| Item ID | Names a reader may know |
|---|---|
| `helm_sun_crest` | Sun-Crested Helm / Helm Sun Crest |
| `weapon_bell_hammer` | Bell-Hammer / Bell Hammer |
| `offhand_sun_buckler` | Sun-Bell Buckler / Sun Buckler |
| `offhand_spirit_orb` | Spirit Focus / Spirit Orb |
| `cloak_warden_cape` | Warden Mantle / Warden Cape |
| `mount_sky_drake` | Winged Sky-Drake / Sky Drake |

A useful first regression test joins all 44 equipment rows, three mounts and eight sets to the atlas. Reject two notes for the same ID, an unbound name or a proposed item that already appears in a drop table. Keep proposed Heartstones, inscriptions and Order relics out of inventory until their own content changes land.

## 3. Let readers find the books

**Current.** The [Grand Guild Hall floor plan](../adr/ADR-0036-grand-guild-hall.md) puts the Library west of the Map Table in `ShrineInterior`. [The generator](../../tools/blender/guild_hall/wings.py) places five ground-floor `Guild_Archive` fixtures and two smaller copies upstairs. [The hall tests](../../crates/sim-core/src/world/tests/guild_hall.rs) protect the south entrance, stairs, table circuit and Library approach. Keep the table at (0, 0), its 24 accessible perimeter cells and its existing Walk There point at (250, 1750).

**Proposed.** Give the five floor fixtures stable interaction IDs. Bind them in the placement source by wall and position. Never address a book by mesh draw order. Positions below are local **(x, z) in millimetres**, north is negative z. The suggested standing cells connect to the south spawn through ground-floor walkable cells in [the exported grid](../../assets/runtime/continent_meta.json). Check actual approach, facing, camera and reach in the room tests before use. E is approached from the south end of the shelf, clear of the furniture.

| Case and wall | Existing shelf center | Proposed stand | Field copies in binding order | Earliest inspection |
|---|---|---|---|---|
| A · north, left | (-11073, -5630) | (-11250, -4750) | L01 Ring rail, L02 forge lid, L03 dry drum | Q0.3, Q0.4, Q3.1 settled respectively |
| B · north, right | (-8427, -5630) | (-8250, -4750) | L04 scale, L05 sill, L06 outer stone | Dole relieved, Prior Ladle relieved, third shoot sighted |
| C · west, north | (-12260, -2410) | (-11250, -2250) | L07 glacier bell, L08 screen, L09 low window shelf | Nine-Tugs home, Great Roll washed, lantern vote recorded |
| D · west, middle | (-12260, 245) | (-11250, 250) | L10 cooling rack, L11 stool, L12 press | Old Hob relieved, school tow finished, supper lifted |
| E · west, south | (-12260, 5220) | (-11250, 6750) | L13 bed rail, L14 table underside, L15 ledge | Len met at the Crown, seventh chair set, handover complete |

**A visit.** From `guild_library` offer a list of the five cases. Focusing a case names it and its three positions aloud. Select a found title to read, turn or reread it. A vacant position gives the next safe landmark if known. Each case offers the same keyboard and touch actions. Closing restores focus to that case. Use the accessible transcript for the handwriting. Visiting the gallery never triggers a floor interaction.

**A discovery.** Confirm the actual character, space, reach, floor and story prerequisite in the room. The current [step helper](../../crates/server-zone/src/quests/steps.rs) infers interior only at (0, 0). Give new steps an explicit space and floor. Define an interaction point on the accessible edge of each case. Test the five approaches with zero network grace, including the end of E, the next case, the far side of the wall and the gallery. Use the existing Library destination (-9750, 1250) as a manual browse fallback. Preserve normal Map Table priority when L14 becomes available.

**A missed copy.** Place a public carbon slip by the door after a completed dungeon or a one-way departure. Retrieving the slip at a safe location uses the same server evidence and leaf ID. Support older saves through existing receipts, including a veteran's eligible island skip. Keep every page obtainable without repeating a fight, changing factions or replaying a cutscene. Let L14 arrive before L13. Binding order is fixed by case and slot, independent of discovery order.

**Turning the book.** At fifteen leaves, the English titles spell [the instruction on the rail](04_CHRONICLE_OF_THE_SEVEN_TOLLS.md#the-binding-trick). Expose one selectable raised letter per slot, in order, and read the complete localized instruction on request. For other scripts use an engraved phrase across the five rails. Keep the full action available directly. On turning the register, record which face was left up. S15's page-turner can be encountered earlier. Never demand the acrostic, audio, color recognition, a specific keyboard layout or a fast response for a story gate.

## 4. Carry a voice from the kitchen to the quay

**Current.** [The voice design](../design/EXPRESSIVE_NEURAL_VOICES_AND_NPC_ACTING.md) and builder use Kokoro-82M offline for English. The first collection has **53 distinct recordings**, six greetings and 47 quest lines. The builder compares the caption table with [Chapter 0](../../crates/server-zone/src/quests/chapter0.rs) and [the mainland](../../crates/server-zone/src/quests/mainland.rs). Its verifier checks an exact file set. Preserve those inputs and the `bridge_keeper` alias of `bellkeeper`. The wax and the brass tender have their own treatment. Leave the existing caption-only performances intact.

Watch three different identities in a scene. `npc_id` gives the interaction site, `guide_id` links to a guide and `npc_voice_id` hints at the read. The speaking character can change halfway through. Q2.1, for example, has the Ferrymaster at the quay and a merchant hint. [The current matcher](../../crates/client-web/static/js/audio/voices.js) tries the actor's words and then an exact normalized phrase across the cast. Giving another actor the same short line can pick the wrong take.

**Proposed first new take.** Give Orra a part she can play seated. Use the following record as a production brief. The direction remains private.

| Field | Value |
|---|---|
| Scene, voice and take | Second hour, `orra`, `hour_ribbon_01` |
| English caption and spoken text | You can put that in your report. I spent forty minutes choosing a ribbon. |
| Direction | 0.97 speed, -0.35 semitones. Two nail taps against the mug before *forty*. Let *ribbon* take the last of the air. |
| Pose | `warm_wisdom`, `open_hand`, tilt -2 degrees. Align the accent to a voiced frame on *forty*. Keep the cup in her other hand. |
| Caption for the sound | [Two taps on a mug.] |
| What matters without sound | A loose ribbon across the wrist that signed the application. She puts it on, in her own time. |

1. Give the new collection a distinct input manifest and output directory for production. Register the actor, language, casting blend, rate, pitch, beat key, final text and one direction per take. Preserve the first collection's exact checks. Either extend the packer to merge the verified sets at publication or explicitly version the loader. Retain the existing `voices/<actor>_<key>.m4a` delivery pattern. Check for duplicate paths, mismatched text and ambiguous phrases.
2. Synthesize and mix away from the game. Keep each clip within 1.5 to 6 seconds. Split at sentence boundaries if a read needs it. Deliver mono AAC-LC at 48 kHz, target 72 kb/s. Measure the decoded samples. Generate one jaw value from 0 to 15 at 30 Hz, `ceil(samples / 1600)` values, first and last closed. Retain the version, text, file, rate, samples, duration, digest, engine and license. Never send model weights or raw takes to the player.
3. Derive `acting_cues.accent_frame` from the final audio, zero-based and inside the track. Use the existing emotions `warm_wisdom`, `solemn`, `urgent`, `wonder`, `encouraging` and gestures `nod`, `open_hand`, `lean_in`, `look_skyward`. Bound `head_tilt_deg` to -6 through 6. Keep these line cues separate from [NPC behavior hints](../../data/scripts/act1_quests_and_npcs.luau).
4. Prefer a new explicit speaker and take key per beat, retaining phrase lookup for old dialogue. Add the clip to the optional asset inventory. Wire through [speech](../../crates/client-web/static/js/ui/speech.js) and [dialogue](../../crates/client-web/static/js/ui/dialogue.js). Test missing files, duplicate lines spoken by different actors, aliases, blocked playback and a late response. A failed voice leaves a readable line and working choices. Other languages retain localized captions and chimes until a matching performance exists.
5. On skip, close, combat start, locale change, character change, lost connection or departure, stop audio, release ducking, close the jaw and cancel pending playback. Replay cannot settle a quest. No playback clock should choose Orra's answer.

Run `python3 tools/audio/build_npc_voices.py --verify` in the audio workspace with the original clips present. Extend the new collection's checks to timings and licenses. Check both packs with the client fixture. A metadata-only pass cannot certify a missing recording.

## 5. Take the next boat

### Keep the current journey readable

`GET /api/quests` returns `quests`, `npcs`, `workshops`, `story_steps`, `silent_crypt` and `belfry`. The [fixture](../../crates/client-web/test/quest_catalog.json) has 22 quests, including the optional Crypt and eight errands. For later acts put public titles and safe route hints here. Fetch private conversation only after its gate, just like a Library leaf. Keep the four earlier `quest_1_title` through `quest_4_title` objectives separate. The [old performance ledger](ACT_1_STORYLINE_AND_QUESTS.md) also has content IDs. Use the actual durable IDs when checking a save.

- **Q0.5** is *The Lantern Below*. The chart calls the passage *Dawn-Skiff Certification*. Keep `dawnbreak_board_skiff` as boarding evidence. Q1.3, *A Bell Underfoot*, serves the chart's *Bridge-Keeper's Oath*. Keep its impression distinct from spendable Vault Seals.
- **Q2.1** still needs the Aethelwood cove boarding followed by the Solmere landing. A return to the cove leaves that journey open. This test makes a useful model for both new crossings.
- **Q3.1** closes with `POST /api/quests/complete`. [The handler](../../crates/server-zone/src/auth_http/characters.rs) reads `char_id`, `quest_id` and `answer`. Use `knock` or `lift`. It returns `character`, `quest_id` and `newly_completed`. Read `quest_done:Q3.1` for settlement, `belfry_free_answer` for the milestone and `belfry_reply` for the later prop (1 thumbprint, 2 slack loop).
- **Copy discrepancy to resolve with the next dialogue pass.** The current buttons say *Knock twice* and *Lift the bell*. The authored actions are *Knock on the rail* and *Lift the rope*. Keep both accepted answer IDs and saved values. Use the authored labels in all five locales when updating the scene. The two knocks come from below. The third, independent answer belongs to the player. Add a replay test for old saves under either label.

For translated labels follow the [existing stem and suffix list](LORE_STYLE_AND_CANON_GLOSSARY.md#quest-text-index). Retain `quest_q3_1_knock`, `quest_q3_1_lift`, `quest_tomorrows_waterline_title` and `quest_tomorrows_waterline_desc`. Distinguish these authored keys from the keys already shipped. Give each new spoken line its own suffix. Keep quantities in complete translated messages. Check 130% text size and the Japanese names for the Elder, the mainland Keeper and Solmere against the existing locale.

### Proposed Act II quest chain

These are proposed identifiers. All locations beyond the currently traversable spaces need their own validated map, collision, arrival point, travel rules and authority before advertising passage. An Atlas level band guides the reader. Any enforced level requirement belongs to a separately approved progression rule.

| ID and title | Offer when | Action and server evidence | What opens |
|---|---|---|---|
| Q4.1 · Tomorrow's Waterline | Q3.1 settled, either answer | Compare the nail at Solla's quay, sail the three drafts and sight the Tide-Rim. Save `voyage_waterline`. | The rescue letter and a lead to the high orchard |
| Q4.2 · An Address in Ice | Q4.1, Vaults I and II and the outer Spire shoot witnessed | Fit the harness at Valdoria. Record boarding on the *Crooked Penny*, then arrival in the outer harbor. | `frostspire`, Lv 45-55. A return berth and the Ice Citadel investigation |
| Q4.3 · The Stone That Came Down | Outer landing and the inside print from Nine-Tugs' glacier bell | Take the print to Bettar, finish Vault III and obtain separate answers at the three sanctuaries. | Sanctuary depth and attunement. The ink trace on the chart |
| Q4.S1 · Bridge of Four Lanterns | The Tide-Cantor can guide the low crossing from Solmere, even before Q4.1 | Take the mist-bridge into Vaelen-Koi. Retain the receipt on a later visit. | `vaelen_koi`, Lv 30-45. Each shrine supplies one distinct rubbing. |
| Q4.4 · The Windward Margin | Q4.3, low crossing and all four rubbings, in any shrine order | Fold the kite with Lio. Validate launch at the atoll and landing above the bend. | `four_lantern`, Lv 55-65. Upper landing and the Pagoda Sanctum |
| Q4.5 · The Great Roll | Upper landing | Clear the three chambers, give the teacher the page and record pooled or individual lanterns. | The corrected chart, L09's source and the iron shoe route to Cinderreach |

Here Q4.4 delivers the expedition, and Q4.5 closes its story. Place the letter of absence only after the outcome. Keep *Charts of the Singing Reef* at Coralis, *The Brass Icebreaker* at Rimehold and *Reassembly of the Six Shards* at the Chorus Rift. The existing four frontier records are `charted_only` and `locked` today. Enable each separately once its route works. A new outer harbor does not clear an inner lock.

**Catalog work.** The current quest builder infers Dawnbreak for chapter zero and Exterior for later chapters. Supply explicit space, site, map coordinates, actual reachable stand and next unresolved evidence for each new trip. Keep existing rows byte-compatible where possible. Add a branch-aware eligibility check. The current dialogue finds the first incomplete numeric ID, which cannot express an early side trip that becomes a later prerequisite. Q4.S1 can be taken early. When it is needed, offer that route directly if outstanding. Avoid a circular dependency between the two islands.

**Durable work.** Reserve `voyage_` and `lore_` alongside the protected prefixes in [the quest service](../../crates/server-zone/src/quests.rs) before any new receipt exists. A generic milestone request must fail to write them. Let the client request an interaction using a typed intent. Validate actual ship, source, party seat, route, ownership, active session and prerequisites in the authoritative room. Bind confirmed departure and arrival to the same crossing. Settle the durable destination, return permission, journal receipt and any approved grant exactly once through the writer. Retry after an interrupted transfer using the same receipt. Reconstruct the landing from the committed state. No synthetic evidence from a camera, cache or click.

**Follow.** Add each step and localized hint to [mainland interactions](../../crates/client-web/static/js/ui/mainland.js), [navigation](../../crates/client-web/static/js/ui/navigation.js), [Chronicles](../../crates/client-web/static/js/ui/codex.js) and [the Atlas](../../crates/client-web/static/js/ui/atlas.js). Before boarding, point to the near pier. Aboard, name the destination. After arrival, point to the person taking the line. Never draw a walkable ribbon across the gap. A chart lock names the missing quest. The server always rechecks travel, including return travel.

### Put the clue where skip can find it

Build on [the camera controls](../../crates/client-web/static/js/ui/cinematics.js). These are proposed cuts using existing world objects and optional sound. Store the landing sentence in the journal even if every frame was skipped.

| Crossing | On departure | At the seam | On confirmed arrival, including reduced motion |
|---|---|---|---|
| Ice | Fasten brass runners over open water. | Keep one horizon while foam becomes a ridge of snow. The runner sounds a floor below. | “Someone knocked from under the bow. Orra answered with a pan. Upstairs, the harbor opened its windows.” |
| Bamboo | Turn the list so a folded beetle can get out. | Keep the bend of the same stem in view while four doorways rise. | “The fourth lantern shines through the paper from the inside. A name is walking along the gutter.” |

Return control on Space, Escape, tap, reduced motion or interruption. Reset pose, camera, speech and input in a cleanup path even when an asset fails. A reconnect before acceptance leaves a traveler at the old berth. A committed traveler can dismiss the recap and walk from the new one. Test a party member who stays behind and two who skip at different instants. A leader's decision belongs to the leader.

## 6. Give the environment a memory

**Proposed prop list.** A shared landmark can carry an individual detail through a local inspection card or an optional visual layer. Derive it from a confirmed state. Keep shared ground, obstruction, rewards and combat tells identical for everyone.

| Anchor | First look | Return after a verified event | Equivalent text or touch |
|---|---|---|---|
| Awakening Dais, third socket | White speck held in a drop | After the charm, the two edges open. After the handover they make room for a third. | A raised rim and a caption describing the gap |
| West rail at the Valdoria bridge | A glove, an empty hook and a wet lamp | Q1.S1 selects the patch. Q3.1 adds thumbprint or slack loop. | Trace the rail. Name both changes independently. |
| Solmere quay, tide staff | An old flood mark | After Q3.1, a nail above today's reading. A new wake meets it in Q4.1. | Read yesterday, today and the extra notch aloud. |
| Aethelwood Watchtower | A peg disappearing under bark | After the rubbing the new ring visibly crosses the nail. | Compare the order of the two marks in relief. |
| Ice Citadel inn | A single harness and a doorknob in a drawer | After Nine-Tugs, warm condensation appears on the knob even in the cold. | Show two distinct sets of tracks on the plan. |
| Pagoda eaves | A line of black rain drains onto an empty seat | After the vote, a household lantern or a common lamp shelters the beetle. | Describe the light's owner without exposing a hidden address. |
| Last Kiln and Mistveil | A shoe nudges a cart. A desk light looks like a star. | After the tow, a sock hangs from a desk leg over the dock. | Let the reader turn the freight sketch upside down. |
| Foundry kitchen | A pressed mark on a cold wall | On lifting supper the same mark appears on the left of the bowl. | Compare the two impressions with a single action. |
| Map Table and inn | Six chairs, seven cups. A spoon set on the left. | After the hearing, a chair for Pim. After the ending, the spoon remembers Left, Right or I'll get it. | State the seat and offer to change the place again. |

## 7. Evidence to attach to each change

| Slice | Test before expanding |
|---|---|
| L01 from Ring to case A | Reject an early read and a forged discovery. Exercise a field copy, missed-copy recovery, language switch during load, a second character and reopening offline. Confirm zero module growth and no startup prose request. |
| Public guide | Extend [the shared catalog test](../../crates/server-zone/src/auth_http/tests/discovery.rs) and [atlas contracts](../../crates/server-zone/src/auth_http/tests/discovery/atlas.rs). Assert every JSON property the UI reads, nullability, IDs and array shapes. Keep public catalog and guide facts equal after content reload. |
| Library and voices | Visit every stand from the south door and return. Test L14 before L13, all fifteen leaves, every language, keyboard-only reading and a missing clip. Interrupt a line while the character switches. The old jaw must close. |
| Voyages | Extend [the Chronicle tests](../../crates/server-zone/src/auth_http/tests/chronicle.rs), [room tests](../../crates/server-zone/src/world_room/tests/mainland.rs) and [UI audit](../../crates/client-web/quest_audit_test.mjs). Regenerate and compare the fixture to the server. Cover both Belfry replies, both orders of the low crossing, missed boat, duplicate arrival, reconnect on either side of settlement and a locked return. |
| Hearing and ending | Exercise all 64 civic combinations with each personal watch. Check the three cutlery choices separately. Two players in the same room must keep distinct letters and props with the same route home. |

Run `just pr-ready` for each change. For implementation use `just check` and the affected Node suites, including the following existing fixtures.

```sh
node --test crates/client-web/quest_audit_test.mjs crates/client-web/discovery_test.mjs crates/client-web/atlas_test.mjs crates/client-web/voices_test.mjs
```

Rebuild client and server together for interface changes. Keep the frame loop and all exit controls usable during failure. Apply the [project guardrails](../../.agents/skills/solvane-formal-guardrails/SKILL.md) to actual simulation, combat, dungeon, inventory, economy and persistence edits. Update [formal coverage](../../testing/formal-manifest.toml), models, real-code replays and proofs wherever their subject changes. Run the required break-the-fix and mutation checks then. The [tracker](../tracker/tasks.tsv) and [decision log](../tracker/decision-log.tsv) should distinguish a written scene, an implemented interaction and a verified journey.
