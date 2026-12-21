# Ankama combat mechanics deep dive

**Solvane | Combat systems and tactical UX | 19 December 2026 | Local macOS builds | Clean-room study**

## Decision for the next combat milestone

**Make the next click predictable.** A player deciding whether to walk out of contact needs to see the route, the escape penalty and the spell budget left at the destination. A player aiming a push needs to see the first collision, its separate damage and the target's remaining HP. Both decisions can use the simulation Solvane already has.

| Priority | Local finding | Decision for Solvane |
|---|---|---|
| A. Trust the board | In Dofus, 559 of 575 preview entries have different display and activation shapes. In Solvane, the movement highlight accounts for Tackle while the forecast text counts only steps. | Separate legal centers, affected cells, future triggers and actual losses. Use a single shared forecast for the board and HUD. |
| A. Trust the controls | Solvane already reads physical digits. The page intercepts Escape, but its self-cast exception and a second Rust mapping leave inconsistent cancellation paths. | Give cancel its own action. Require explicit confirmation for Retreat. Make the board readable from the allied side with one tactical toggle. |
| B. Grow the rules | 21,750 of 35,553 Dofus level rows contain multiple normal effects. Only 115 of 6,574 states set any of twelve direct vetoes. | Compose operations, keep state identity separate from permissions and make event order observable. |
| B. Make costs visible | 448 of 528 equippable Waven spells carry gauge changes. All 119 equippable companions have elemental costs. | Show what a cast costs now and what it enables later. Retain four fixed slots and one LP pool for the first iteration. |
| C. Give the party a response | Wakfu help connects Stasis with reward scaling. Waven separates match policy from fight-specific modifiers. | Teach one interruptible lane attack before increasing difficulty. Verify that every telegraph resolves at most once. |

[Evidence](#1-evidence-and-counting-method) | [Dofus](#2-dofus-3-unity) | [Wakfu](#3-wakfu) | [Waven](#4-waven) | [Current Solvane](#5-solvane-baseline) | [Phase A](#6-phase-a-proposed-adr-0019) | [Phase B](#7-phase-b-effects-ai-and-objectives) | [Phase C](#8-phase-c-bell-archon-and-formal-verification) | [Checks](#9-verification-receipt)

## 1. Evidence and counting method

**Study question.** Which decisions can a player predict exactly from public battle state, and which rules require an explicit event, veto or encounter policy to explain them?

**Measured** denotes a count or relationship in the installed data. **Reading** denotes a behavioral interpretation, including evidence from descriptions. **Current** denotes a static observation of this workspace. **Proposal** denotes original Solvane design. A field, a teaching cue and an executed server rule have different evidentiary weight. No executable, browser, network service, battle replay or game session was used.

### Local evidence register

Paths D, K and V are relative to `/Users/s/Library/Application Support/Ankama/Games/`. App versions identify wrappers. Manifest lengths identify the observed installs without assuming a server patch.

| Ref | Source | Coverage and unit |
|---|---|---|
| R | `/Users/s/orca/projects/rea`, version 7.1.0, local CLI and supported-target references, UnityFS and ZIP domain readers | Node 26.13.1 and locally cached TypeScript 5.9.3 loaded source modules in memory. No install or build. |
| D1 | `dofus/DofusContent/Content/Data/` | 212 UnityFS bundles, 211 named data roots. Selected roots below. Manifest 23,443,955 bytes. |
| D2 | `dofus/Dofus.app/Contents/Resources/Data/` | App 3.0.0.0. Static type and constant metadata, version 39, and the standalone macOS UI elements bundle. |
| D3 | Sibling English index under `DofusContent/Content/I18n/` | In-memory concept checks by numeric reference. No text reproduced. |
| K1 | `wakfu/contents/` under `bdata`, `data`, `gui_jar` and `i18n` | 114 binary-data archives, one data archive, one GUI archive and four language archives. Manifest 6,243,250 bytes. Build revision unresolved. |
| K2 | K1 shortcut XML and standard English and French properties | 133 shortcut entries in eight groups. 159,397 distinct parsed keys per language. Excludes the second language member in each archive. |
| V1 | `waven/Waven.app/Contents/Resources/Data/StreamingAssets/AssetBundles/core/` | App 0.23.7. Manifest 8,637,636 bytes. Data, game settings, English localization and four UI bundles. |
| V2 | V1 definition and English reference joins | 21,650 distinct type and ID pairs across 67 types. 31 text collections. Count definitions including work in progress unless filtered. |
| S | `/Users/s/orca/projects/Gaming` | ADRs 0009, 0011, 0012, 0017 and 0018 provide context. Current behavior below is tied to specific source paths. ADR-0019 is proposed here. |

**Reproduction method.** From the install parent, REA's `observeUnityFsHeader` and `unityFsLayoutFlags` checked the signature, version, flags and declared file length. Its ZIP end-directory reader checked single-volume layout and directory extents. All 220 selected Unity headers were complete, version 8, flags 579, with matching lengths. Revision 0.0.0 leaves a reused flag ambiguous. Only ordinary aligned, size-checked compressed blocks were read. No protection was bypassed.

Supplementary `python3 -B` probes read serialized-file version 22 object directories and type trees in memory. They checked array lengths, unique keys, reference resolution and complete consumption of each selected D1 root object. They paired packed values with D2 enum defaults using the declared field width. This is data and metadata inspection only. No method bodies, decompilation, asset export or installation changes were involved. V2 resolves script class, numeric ID, structured data and the separate work flag. K2 and description joins contribute aggregate counts and semantic checks only.

## 2. Dofus 3 Unity

### 2.1 Data model and denominators

| D1 root or group | Measured rows | What can be established |
|---|---:|---|
| Effects | 899 | Nine category values, 98 characteristic values, 407 nonzero priority rows, 147 opposite references and 496 rows with action filters. |
| Spell states | 6,574 | 3,260 have nested effect descriptors, 215 have a nonzero spell-level link, 177 request a remaining-turn display. |
| Spells | 17,702 | One catalog entry can point to several grades. |
| Spell levels | 35,553 | 17,723 distinct spell references. All 17,702 catalog IDs occur, plus 21 references outside this catalog. Kept in the level census. |
| Spell variants | 454 | 912 distinct referenced spells with 1,907 level rows. This narrower comparison group includes every positive breed reference, including one six-entry variant. |
| Fight scenarios | 30 | Thirty distinct keys and thirty distinct name references. The serialized rows expose only these two roles. |
| Challenges | 866 | Seven categories. Activation, completion, incompatibility and monster targeting can be examined separately. |
| Breach dungeon modifiers | 410 | Every dictionary key matches the modifier reference. All 410 differ from the internal row ID. |
| Dream intensities and trials | 10 and 5 | Separate intensity economics and trial definitions. No dedicated idol root found in the 211-root inventory. |

**Reading.** The effect catalog describes reusable operations. A level supplies costs, eligibility, ordered normal and critical arrays and optional preview descriptors. An effect instance carries its own recipient mask, geometry, roll parameters, order, grouping, duration, delay and trigger expression. Filtering the catalog to the 31 rows with its fight-use bit set would miss most spell operations. Every normal and critical action reference resolved against the primary catalog key and the metadata action enum. The secondary effect reference is a different field.

### 2.2 Aim, eligibility and geometry

D1 and D2 provide 14 named bits in a 16-bit level field. All observed bits resolve. There are 108 distinct combinations overall and 36 in the variant-linked group. Counts below are levels with a bit set unless the row specifies a partition. Conditions overlap across rows.

| Gate | All 35,553 | Variant-linked 1,907 | Tactical interpretation |
|---|---:|---:|---|
| Minimum range span | 0 to 16 | 0 to 6 | Zero permits the origin by distance alone. |
| Maximum range span | 0 to 63 | 0 to 63 | 7,917 full-corpus rows use 63. Its live meaning is unresolved. |
| Maximum range zero | 12,365 | 217 | Also includes internal effects. A zero maximum alone cannot identify a player self-cast. |
| Equal minimum and maximum | 15,476 | 288 | A fixed distance can be a ring of legal centers. |
| Modifiable range | 4,671 | 615 | Distance modification has its own permission. |
| Neither direction bit | 32,066 | 1,552 | Other tests can still disqualify the cell. |
| Line only | 3,223 | 315 | Orthogonal aim. |
| Diagonal only | 136 | 4 | Distinct diagonal gate. |
| Both direction bits | 128 | 36 | Six in each column also have proportional diagonal enabled. |
| Free cell required | 2,133 | 226 | Check vacancy at the selected center. |
| Occupied cell required | 1,943 | 228 | Team and state filters are separate. |
| Neither occupancy bit | 31,477 | 1,453 | Zero rows require both. |
| Free trap location required | 219 | 32 | Independent of general occupancy. |
| LoS test enabled | 11,587 | 1,335 | Sight from caster to center. |
| LoS bit clear, positive maximum | 11,932 | 362 | Candidate sight bypasses. A clear bit alone does not ensure a successful cast. |
| Visible entity required | 18 | 0 | Separate from geometric sight. |
| Portal-free cell / projection forbidden | 42 / 11 | 5 / 3 | Placement and redirection differ. |
| Hide effects / hide spell / play animation | 8 / 1 / 29,516 | 0 / 0 / 1,903 | Presentation flags share storage with legality. |
| Nonempty state condition | 2,522 | 349 | Additional expression outside the packed flags. |

**Range and economy checks.** Ten rows have minimum above maximum, none in the variant group. The raw AP span reaches 7,222 and 3,002 levels cost zero. For comparison, the variant-linked group spans 1 to 7 AP, with 1,723 of 1,907 at 2 to 4 AP and 1,021 with maximum range 4 to 6. These are grade-weighted samples. Availability, character selection and actual cast rates remain unknown. In that group 1,340 rows have a nonzero per-turn limit, 539 a per-target limit and 592 a minimum interval. Limits should be inspectable before aiming.

**Effect footprint.** Count one shape per effect instance. Normal and critical arrays contain 105,736 and 26,413 instances respectively. They are alternative data paths. A single level can mix shapes, as 5,824 normal arrays do. D2 defines 30 shape values, of which 27 occur in normal arrays and 26 in critical arrays.

| Exact primary shape | Normal | Critical | Distinction for the player |
|---|---:|---:|---|
| Single point | 71,622 | 17,753 | One center, which can still resolve a follow-up action. |
| Cross | 3,864 | 2,218 | Center plus cardinal arms. Centerless and diagonal forms counted separately. |
| Circle | 10,793 | 3,262 | Filled footprint with parameters. |
| Line | 1,047 | 708 | Affected ray differs from line-only aiming. |
| Cone | 356 | 262 | Orientation matters even when the center is unchanged. |
| Ring | 375 | 106 | Preserve the hollow center. |
| Square | 914 | 312 | Corners distinguish the shape from an orthogonal radius. |

| Other normal shapes, counted separately | Instances in listed order |
|---|---|
| Whole board, whole board including fallen units, custom, relative | 7,014 / 1,853 / 4,168 / 246 |
| Centerless cross, diagonal cross, centerless diagonal cross, star | 1,627 / 237 / 152 / 278 |
| Perpendicular line, line from caster, diagonal line, diagonal perpendicular | 306 / 217 / 24 / 18 |
| Outside circle, outside complex circle, half circle | 227 / 5 / 146 |
| Fork, checkerboard, rectangle, square excluding diagonals, boomerang | 60 / 56 / 50 / 42 / 39 |

Zone descriptors can carry explicit cells, two shape parameters, falloff step and cap, forced direction, stopping, carried-unit inclusion and a secondary sight requirement. In normal arrays, 272 instances request that sight check and 163 set the stop-at-target flag. Shape names establish categories. The precise rasterization and falloff order are unresolved.

**Why preview deserves its own data.** Only 348 levels carry explicit preview arrays. Their 575 entries contain 506 hidden flags. Display and activation shape differ in 559. Display uses circles 260 times, activation uses points 432 times. Hidden entries are included. The aggregate does not imply 559 visible discrepancies. For Solvane, a trap's placement center, pressure plate, blast and visibility policy need separate representations.

### 2.3 Resolution families

The normal branch contains 429 distinct action values. The critical branch contains 286, present on 10,349 levels. These are **selected exact families**, grouped by D2 numeric action constants and counted in D1 arrays. The numeric selectors make the sample reproducible without copying definition strings. Ranges are inclusive. Rows omit unrelated variants and delegated effects. They do not measure total damage, outcomes or the frequency of use in play.

| Operation and scope | Numeric selectors | Normal | Critical |
|---|---|---:|---:|
| Base direct HP damage across five channels | 96 to 100 | 12,191 | 8,242 |
| Base lifesteal across five channels | 91 to 95 | 1,836 | 1,575 |
| Shield, including level, life and turn-based forms | 1020, 1039, 1040, 1056, 1088 | 917 | 226 |
| Heal, flat and elemental sample | 81, 108, 143, 407, 2998 to 3002, 3006 | 1,117 | 671 |
| Percentage heal | 1109 | 994 | 175 |
| Basic push / pull / exchange | 5 / 6 / 8 | 1,630 / 1,150 / 429 | 1,032 / 514 / 154 |
| Forced push / pull / exchange | 1021 / 1022 / 1023 | 54 / 41 / 166 | 5 / 1 / 12 |
| Push without damage | 1103 | 171 | 70 |
| Same-map teleport / return to start | 4 / 784 | 1,013 / 20 | 230 / 0 |
| Rewind to turn start / previous position | 1099 / 1100 | 75 / 138 | 11 / 39 |
| AP gain / withdrawal / theft | 111,120 / 101,168,1079 / 84,440 | 1,185 / 1,185 / 95 | 318 / 605 / 67 |
| MP gain / withdrawal / theft | 78,128 / 127,169,1080 / 77,441 | 1,469 / 1,584 / 177 | 289 / 758 / 120 |
| Range gain / withdrawal / theft | 117 / 116 / 320 | 338 / 565 / 72 | 124 / 324 / 57 |
| Erosion increase / reduction | 776 / 3804 | 590 / 0 | 339 / 0 |
| Flat / percentage life malus | 1047 / 1048 | 7 / 79 | 0 / 23 |
| Damage tied to AP / MP use | 1131 to 1135 / 1136 to 1140 | 133 / 78 | 64 / 48 |
| Trap placement | 400 | 375 | 12 |
| Glyph, end-turn glyph, aura, immediate glyph, prison | 401, 402, 1091, 1165, 4040 | 1,622 | 74 |
| Portal creation / use / disable / cell removal | 1181 / 1182 / 1183 / 4007 | 43 / 10 / 8 / 8 | 0 / 0 / 2 / 0 |
| Creature summon / kill then summon / bomb | 181 / 405 / 1008 | 4,790 / 401 / 70 | 112 / 17 / 1 |
| Apply / remove / disable state | 950 / 951 / 952 | 13,948 / 4,966 / 173 | 1,168 / 262 / 7 |
| Scenario / phase trigger | 2194 / 2200 | 26 / 6 | 0 / 0 |

**Resolution implications.** The five base damage selectors describe what lands. Trigger and delay decide when it lands. Only 11,206 of their 12,191 normal instances combine the apparent immediate expression with zero delay. Distinguish shield absorption, actual HP lost, max-HP change and healing received. Lifesteal requires a recipient and a conversion basis. A withdrawal can be resistible, a theft also needs a transfer rule. A life malus and erosion have independent selectors. Neither the conversion coefficient nor a universal max-HP formula follows from these rows.

There are 11,763 target-side and 6,962 caster-side normal spell-execution entries in the two basic delegation families. An action can therefore represent another cast. The data also separates tooltip, buff display, log, terrain, client-only and ground-mark visibility. 5,792 normal instances carry the client-only bit. A count of rows cannot stand in for a count of authoritative hits.

### 2.4 State vetoes

The following twelve direct state fields are counted independently across 6,574 D1 records. 115 states have at least one, leaving 6,459 with none of these twelve. The latter can still have other effects, criteria, display or script roles.

| Direct veto or exemption | States set | Distinction to preserve |
|---|---:|---|
| Prevent spellcasting | 5 | Casting eligibility |
| Prevent fighting | 13 | Separate action gate |
| Cannot be moved | 23 | General displacement |
| Cannot be pushed | 25 | Push-specific immunity |
| Cannot swap | 19 | Validate both endpoints |
| Cannot deal damage | 11 | Outgoing damage, including a pacification case |
| Invulnerable | 25 | Incoming damage |
| Invulnerable in melee | 14 | Conditional incoming damage |
| Invulnerable at range | 15 | Separate conditional damage gate |
| Cannot be healed | 9 | Recovery eligibility |
| Cannot tackle | 20 | Cannot impose a departure cost |
| Cannot be tackled | 18 | Does not pay that cost |

**Named checks.** D3 name associations were checked against raw flags without reproducing the strings. In the Gravity example with state ID 7, the only direct veto is swap. Its number also appears as a standalone numeric token in 642 level criteria. Polarity and evaluation of those expressions remain unresolved. The Rooted example at ID 6 blocks push and swap and carries both Tackle exemptions. Its general movement veto is clear. The unmovable example at 97 sets only the general movement bit among the twelve. The pacified example at 218 blocks outgoing damage. The unhealable example at 76 blocks healing. IDs 375 and 376 separate ranged and melee immunity. Similar names can denote other records.

**Counterexample to a single immobilized flag.** Eight states block movement without setting push immunity. Ten have the inverse combination. Two set only the swap veto. A place exchange can fail even where a push succeeds. Do not equate any of these flags with voluntary walking, teleport permission or the entire behavior of a named state. The 3,140 silent flags and icon controls are a different dimension.

### 2.5 Trigger timing

D1 has 871 distinct normal trigger expressions, including 729 rows with a multi-token separator. There are 39,815 nonzero durations including 12,277 negative-one values, 2,819 positive delays and 11,180 positive trigger-duration values. Of the delays, 2,352 coexist with the apparent immediate expression and 467 with others. The dedicated trigger bit is clear on all 105,736 normal instances. Neither that bit nor the delay field alone finds all reactions.

The table reports exact whole-expression clusters, labeled by **inferred meaning**. The aggregate below groups identical expressions without publishing the source strings. For example, the start cluster is the largest non-default normal cluster and the end cluster is the third largest non-default cluster. No partial matches are included in the first two count columns. For the last column, join distinct parent spell IDs to nonempty English descriptions, then count the indicated concept among those descriptions. A parent can have many operations. Co-occurrence supports an interpretation without proving dispatch order.

| Likely hook | Normal | Critical | Independent D3 check on normal parents |
|---|---:|---:|---|
| Immediate or default | 94,996 | 24,423 | Dominant cluster. Explicit delay can still be set. |
| Start of turn | 2,486 | 625 | 100 of 241 mention a turn opening. 546 normal instances use the five base damage selectors. |
| End of turn | 1,478 | 307 | 72 of 210 mention a turn ending. 201 normal instances use those damage selectors. |
| On hit or damage received | 1,598 | 461 | 27 of 233 match a narrow received-damage or hit concept. Additional melee and ranged candidates form distinct clusters. |
| On move | 103 | 18 | 5 of 11 mention movement. Voluntary and forced sequences remain uncertain. |
| On push | 72 | 9 | 7 of 7 mention pushing. Small sample. |
| On push damage | 118 | 30 | 13 of 17 mention pushback damage. Keep collision separate from displacement. |
| Healing reaction | 268 | 127 | 34 of 36 mention healing. |

**Poison and burn.** In a case-insensitive English description screen, 95 poison-related parent spells link to 590 normal instances, 153 in the start cluster and 102 in the end cluster. Only six have positive delay. Eleven burn-related parents link to 122 instances, three in the start cluster and five with positive delay. These samples include supporting actions. They establish neither a universal poison phase nor a single burn opcode. Document the clock owner, tick, expiry and refresh policy on each Solvane status.

### 2.6 Objectives, scenarios and modifiers

| Observation | Measurement | Meaning and limit |
|---|---|---|
| Selection and completion | 841 activation expressions, 866 completion expressions, 737 nonzero monster references | Eligibility, victory conditions and target identity are separate. A pool of 866 includes specialized content. |
| Exclusion graph | 58 rows list 278 distinct directed incompatibilities. 198 resolve reciprocally, 80 point outside the current key set, zero self-pairs. | There are 99 reciprocal pairs in the resolved subset. Treat unresolved references as unknown compatibility. |
| Description cues | 414 mention a turn, 96 adjacency, 80 damage, 53 first, 28 last, 21 a spell and 14 healing | English substring counts overlap. They suggest ordering, position, resource and conduct constraints. |
| Choice and feedback | Six of 695 visual-tree names concern challenges. Separate binding roles cover two choices, leader selection, random selection, a reward switch, progress and results. | Two alternatives on a choice panel do not establish two simultaneous objectives. |
| Scenario orchestration | 30 scenario identities and normal action counts of 26 scenario triggers and six phase triggers | A scenario root alone supplies no boss graph, priority order or turn schedule. |
| Modifier economics | 410 modifier records. Reward factors 1.00, 1.10, 1.30 and 1.50 occur 11, 133, 133 and 133 times. Ten rows mark player-positive effects. | Scores of 0, 10, 25 and 40 have the same marginal counts. Two records cross the expected 25 and 40 pairing. Read both fields. |
| Intensity economics | Ten tiers store matching XP and drop values of 0.50, 0.75, 1.00, 1.20, 1.40, 1.60, 1.90, 2.20, 2.50 and 3.00, rounded | These belong to a separate mode. They are not a challenge payout table or evidence of active idols. |

**Reading [D1 to D3].** A local help entry distinguishes a single objective from two in certain dungeon or area contexts. It also distinguishes a choice from random selection and experience from loot bonuses. This supports a one- or two-constraint loop with a reward preference. The challenge rows contain no fixed XP or drop multiplier. Treat the choice between reward channels and the number of constraints as encounter policy. The installed data cannot establish a universal double payout, the active rotation or exact server calculation.

## 3. Wakfu

### 3.1 What the local build teaches

K1 contains numbered binary members. Their directory counts do not supply a typed combat table. K2 provides the following narrower evidence.

| System | Measured locally [K1, K2] | Reading and implication |
|---|---|---|
| Facing | Three orientation entries in each of English and French carry the same 10% and 25% values. Each language has two distinct texts across those entries. | Side and rear bonuses are taught explicitly. Normalize the front to 100%, flank to 110% and backstab to 125%. This does not identify diagonal tie rules or rounding. |
| Lock and Dodge | Separate stat descriptions and criteria for both. One tutorial entry ties adjacency, Lock, Dodge, AP and MP loss together. | A withdrawal has an opportunity cost. Show the difference in available actions after moving. Exact coefficients, rounding, stacking and caps remain unknown. |
| Elements | Four paired damage and resistance descriptions cover air, earth, fire and water. Separate rear bonus and rear resistance descriptions also exist. | Treat outgoing mastery, incoming resistance and position as independent inputs. The build does not establish a universal conversion curve. |
| Wakfu Points | Two teaching surfaces distinguish WP from turn resources and mention class-specific recovery. | WP gates bursts across turns. Give LP a visible recovery rule and cap before adding asymmetric sources. |
| Challenges | Four fight-specific keys cover additional information, rewards, success and failure. Five dungeon challenge keys include an XP reward. One teaching entry connects challenges, XP, loot and bonus. | Expose stakes, current validity and the failure event. No reliable universal active count or stacking formula was measured. |
| Boss phases | Two English content entries co-mention boss, phase, HP, turns and percentages. | Useful evidence of conditional phases. The entries cannot establish a shared threshold, a distinct boss count or phase order. |
| Stasis | 54 dungeon Stasis keys, including six numbered difficulty labels and 27 bonus tooltip variants. Seven numbered bonus families. Help covers scaling and increased experience and loot. | Tier labels, affixes, downscaling, ladder and rewards need separate explanations. Six labels do not imply six live levels. |
| Tactical view | Three mode labels with three descriptions. The shortcut XML contains one tactical binding with control enabled and key code 84. A teaching entry mentions grid, obstacles and scenery together. | A discoverable visibility action matters. The packaged binding corresponds to Ctrl+T. Plain T is the Solvane proposal. |

**Facing example.** For an unresisted, unshielded 40-point strike, the three multipliers imply 40, 44 and 50 damage. Walking to the rear is attractive only if the player retains enough AP to attack and can survive the new exposure. A destination preview should compare the final reachable damage with the current shot, including Tackle.

**Pacing example for Solvane.** A hero with 6 LP can afford a 2 LP signature on five successive own turns given one replenishment between casts and no other spend. The pools just before each cast are 6, 5, 4, 3 and 2. Turn six starts at 1. Spending 1 LP on an intervening blink advances the shortage. Show both today's spend and the next turn's starting pool. This is derived from Solvane's resource rules.

**Boss difficulty.** Keep phase changes legible at the base difficulty. At higher tiers, adjust one disclosed variable at a time, such as a second marked lane or a second interrupt requirement. Show the additional reward before commitment. A new mechanic and a higher damage budget should have separately testable effects.

## 4. Waven

### 4.1 Rules and arena modifiers

| V1 and V2 measurement | Count | Interpretation |
|---|---:|---|
| `FightRules` | 44, including 3 work flags | Sixteen distinct fight-type values. A policy can be reused across encounters. |
| Maximum hand field | 43 at 7, one at 0 | A configured ceiling says nothing about initial draws or the meaning of zero. |
| Fixed level | 17 at 1, 12 at 50, one at 100, 14 unset | Normalization is configurable. |
| Equipment / skills / critical hits / champions enabled | 12 / 12 / 33 / 32 | Different rules can remove sources of complexity. |
| Sharing | 4 share both companions and summons, 40 share neither. Zero share team mechanisms or gauges. | Pool ownership must stay visible in co-op. |
| Sudden-death lists | 3 with two entries, 41 empty | A match can carry late-pressure settings. |
| `CustomRule` | 386, including 2 work flags | 158 rows have dynamic value references and 214 have keyword references. The precomputed effect marker is false on all 386. |
| Fight definitions | 881, including 5 work flags | 779 have no direct custom rule, 97 have one and 5 have two. |
| Direct fight-to-rule links | 107 links, 73 distinct targets, 0 unresolved | The most reused target appears 12 times. Other selection channels are unknown. No direct policy-to-fight join is assumed. |
| Floor / object mechanisms | 164 / 182 | Floor data separates activation and consumption. 163 use one trigger code and one uses a second. 117 request removal on activation. |
| Challenge definitions | 21 | Paired XP and currency bonus fields agree on every row. Raw pairs are 0 on one, 15 on eight, 40 on seven and 100 on five. No payout units assumed. |

**Reading.** A policy constrains the match. A custom rule describes an exception. A persistent board object has a trigger and an independent lifetime. Expose all three before turn one when they change a legal action. The precomputed marker on custom rules cannot tell us whether the server runs an effect.

### 4.2 Gauge generation, auras and companion spending

| Measured field | Entire definition family | Player-equippable subset |
|---|---:|---:|
| Spells | 1,211 | 528 |
| One AP cost entry | 1,211 | 528 |
| Constant AP value / other expression | 1,093 / 118 | 423 / 105 |
| Zero / one / two gauge changes on play | 613 / 503 / 95 | 80 / 357 / 91 |
| Total gauge changes | 693 | 539 |
| One / two / conditional target definitions | 987 / 169 / 55 | 440 / 43 / 45 |
| Companions | 268 | 119 |
| Zero / one / two / three elemental cost entries | 126 / 113 / 22 / 7 | 0 / 92 / 20 / 7 |
| Distinct-element combinations within one cost | 29 | 27 |
| Elemental cost components | 178 | 153 |
| Generic / custom spawn selectors | 259 / 9 | 118 / 1 |

The narrower filter reads the player-equippable flag on spell details or the companion record. Neither subset contains a work flag. Among the 539 gauge changes, 384 have constant values. Of these, 294 grant one, 82 grant two and eight grant three. The other 155 require context. Of the 153 companion cost components, 149 are constant and 119 of those cost 2, 3 or 4 points. The spell-side changes use six element codes, companion costs five. Avoid assuming that every generator funds every companion.

**Reading.** Spending AP can change future summon access. A companion decision also needs a legal spawn and an eligible caster. Seven English tutorial entries mention gauges and elements together, three also mention summoning. The static data supports this economic link. It cannot settle consumption order, overfill, refunds or whether a failed attempt changes a gauge.

**Aura evidence.** Joined English description IDs resolve to nonempty descriptions for 384 of 386 custom rules, 1,210 of 1,211 spells and 267 of 268 companions. Whole-word singular or plural aura matches occur in 15, 63 and 18 respectively. Among those 15 rule descriptions, two contain a turn-start marker and five a turn-end marker. Among the 18 companion descriptions, 12 contain an appearance cue and eight a turn-start marker. These sets overlap. There are also 73 start and 66 end marker matches across all 386 custom rule descriptions. These are text and annotation associations. They do not reconstruct an execution graph. In Solvane, encode the event, source, recipients, duration, stacking and dispel behavior explicitly.

### 4.3 Immediate card readability

The common UI bundle exposes 5,794 game objects. Case-insensitive name fragments match 28 cost objects, 39 element objects, 13 companion objects and 95 tooltip objects. A separate definition check finds 229 equippable spells without keyword references, 146 with one and 153 with two or more. There are 43 tutorial mask records among 63 instructions. None of these counts measures scan time, pixel size or a rendered card.

**Proposal for Solvane.** A player should be able to answer three questions without moving the pointer across the screen.

| Moment | Information kept in place | Detail on demand |
|---|---|---|
| Choosing a slot | Physical slot number, AP and LP, range, elemental symbol, silhouette of the area | Trigger and cooldown, restrictions, modifiers and delay |
| Aiming | Valid center, facing bonus, affected units, final resources, illegal reason | Per-target shield, HP, collision and next tick calculation |
| Comparing a follow-up | Remaining budget and newly affordable or disabled cards | Exact shortage, recovery source and next activation |

Keep all four cards in the same positions across exploration, placement and combat. Grey out unavailable actions with a lock mark and numeric shortfall. Avoid moving the cost or covering a targeted cell on hover. Reserve a second line for conditional cost or delayed timing. A forced movement arrow belongs on the board as well as the card.

## 5. Solvane baseline

**Current [S].** The active world module is selected explicitly by `crates/sim-core/src/world.rs`. The following references use `combat/` relative to `crates/sim-core/src/world/` and `web/` relative to `crates/client-web/src/`. The separate starter board and sibling `combat.rs` are unsuitable as the baseline for world combat.

| Source | Current behavior | Main gap |
|---|---|---|
| `combat/arena.rs`, `combat/mod.rs` | 9 by 9 one-meter cells. Approach-dependent placement, four ally slots, center leader, adjacent companion. Cardinal pathfinding, terrain edge checks and living-unit LoS. | The camera needs the actual approach side. Walkable centers alone cannot prove a legal edge. |
| `combat/spells.rs`, `combat/units.rs` | Six Orders, four slots each. Six effect variants, four elements, optional self restoration and spell-ID status selection. Heroes start at 6 AP, 3 MP and 6 of 6 LP. | A single effect choice plus exceptions makes mixed effects and reactions difficult to preview. |
| `combat/turns.rs` | Own turn refills AP to 6 for heroes or 1 for enemies, MP to 3, LP by 1 up to cap. Burning deals base 8 Solar, poison 7 Root, Rooted removes up to 2 MP. Ticks run in that order and stop on death. | Rooted currently taxes movement. A complete movement ban would change the rules. |
| `combat/patrol.rs`, `combat/turns.rs` | Six roaming groups, three monster kinds. The AI chooses the shortest path to a firing cell, breaking ties by hero slot. Ranges are 1, 2 to 4 and 1 to 2. | Enemy reach must account for minimum range, occupancy, sight and the AP required to fire. |
| `combat/forecast.rs`, `crates/sim-math/src/lib.rs` | `BattleView` abstracts room and snapshot. `preview_hit` predicts damage, resistance, direction, landing and collision. A hit amount includes absorbed shield. | Project shield and HP separately. A total-damage overlay on HP alone exaggerates the injury. |
| `web/world_state/tactics.rs`, `web/render3d/fx.rs` | Cached marks and paths, breadcrumb dots, splash highlights, facing markers and a landing marker already exist. Move text reports path length. | Show the additional AP and MP loss, numbered steps, trajectory, reason for stopping and enemy threat. |
| `web/camera.rs`, `web/render3d/hero.rs` | Combat changes pitch to 46 degrees and distance to 24.5. Entry does not establish a team-relative yaw. The nature instance list is cleared in battle. | Test occlusion across every render pass. A suppressed instance list does not prove a clear foreground. |
| `web/input.rs` and `crates/client-web/index.html` | Physical digit and numpad codes, Space, repeat guards, second activation for a self spell and an explicit Retreat dialog exist. HTML capture consumes Escape and toggles off ranged spells. The Rust key handler still maps Escape to action 5, which sends Retreat if reached. | Remove that fallback. Self spells need a dedicated cancel path because reactivating them confirms. A selected self spell can otherwise survive a menu opening. |
| `crates/proto/src/world.rs`, `crates/server-zone/src/world_room.rs` | `world.v8` carries participant-specific battle snapshots. The room stages actions, awards the party on victory, commits and broadcasts. | Keep hover, inspection, cancellation and view switches local. Add explicit event identity before more actors or reactions. |
| `crates/auth/src/store/progression.rs`, `crates/auth/src/items.rs`, `crates/server-db/src/gameplay.rs` | Each victory selects one regional drop, preferring unowned gear and falling back to material. The database party writer checks unique recipients inside a transaction. | A fractional loot bonus on one drop requires a rounding policy. Reapplying a whole victory would also duplicate the seal and win credit. |

## 6. Phase A. Proposed ADR-0019

**Scope.** Immediate work extends ADR-0011 forecasts, ADR-0012 combat and ADR-0017 controls. This is a decision proposal in this study. No ADR, runtime, content, tracker or protocol file was changed. Keep `world.v8` unchanged for this phase.

### 6.1 Frame the battle from the allied side

1. On entry save exploration yaw, pitch, distance, target and screen offset. Derive a stable allied anchor from the four placement slots and a hostile anchor from the leader's fixed opening cell (4, 4). Both participants can reconstruct these anchors from deployment data after deaths, movement or reconnect.
2. With X and Z on the ground, put the eye on the allied side. For the existing camera convention, initial yaw is `atan2(ally.x - enemy.x, ally.z - enemy.z)`. For coincident centroids use the first slot relative to center, then a fixed south view. No simulation coordinates change.
3. Score projected opening positions in screen coordinates with Y increasing downward. Maximize the gap between the topmost ally and bottommost enemy. Check the desired yaw and small adjacent angles against deployment slots and the fixed leader anchor. Use a fixed tie order so reconnects yield the same view. If terrain wraps a deployment, favor the largest positive centroid gap and preserve team badges. Do not silently relocate units. Lock the chosen view until manual reset or exit.
4. Fit all 81 cell centers and four outer corners inside the viewport above the bottom console and below the timeline. Include head, weapon and HP-bar clearance. Start from the current pitch and distance and solve against actual HUD insets. Keep raw terrain picking and overlays on the same inverse projection. Suspend action clicks during reframing.
5. For normal combat remove foreground trees, trunks, canopies and other decorative occluders whose projected bounds cover a board cell or unit. Check static scenery, instances and shadows. Keep gameplay blockers legible. On exit restore the saved view, including an explicit retreat or disconnect transition.

**Acceptance.** On each sampled approach the allied deployment centroid projects below the hostile centroid, measured in the usable board rectangle. Flag any inseparable opening for deployment review. Zero decorative tree coverage over pickable cells, unit heads or projected bars. Placement changes must cause zero camera flips. Test both seats, portrait and landscape, including 1440 by 900 and 1280 by 720.

### 6.2 True tactical mode [T]

Use `KeyT` and a visible pressed-state button. Toggle locally while placing, acting or inspecting another turn. Retain the preference across battles. Keep the current selection, hover cell, path and camera. No intent crosses the socket.

| Layer | Proposed treatment | Rule source |
|---|---|---|
| Floor | Opaque alternating slate and pale blue-grey tiles by `(x + z) & 1`. Target at least 3 to 1 luminance contrast between adjacent fills and 4.5 to 1 for labels against their backing. Keep a slim border under effects. | Same 81 terrain patches and mask for both modes. |
| Hard sight blocker | Solid charcoal pillar with a light top rim and recognizable footprint. Cap screen height to avoid hiding the next row. No translucent tree as a proxy. | Current unset walkability bits populate static sight pillars. If walkability and opacity diverge, expose both masks. |
| Edge and occupant | Draw a short curb for an impassable edge between open centers. Show living blockers as units with a sight-break tick on the intercepted ray. | Shared step legality and Bresenham sight, excluding the shooter. |
| Decor | Suppress foliage, scenic meshes over the board, moving grass, heavy shadows and nonessential particles. Keep units, facing, placement, hazards, objectives and action impacts. | Presentation only. Collision, sight and targeting are identical with T on or off. |
| Overlay order | Board, blockers, threat outline, path, aim, impact, forced route, units, labels. Use outline, cross-hatch, arrow and stop glyphs as well as color. | A valid center has a distinct border. A future trigger uses a dashed boundary and turn label. |

### 6.3 Input and cancel grammar

Use one combat input reducer. The page handles text focus, modal priority and native controls. WASM owns selection and sends accepted gameplay actions. Consume each key once. Replace the numeric Escape fallback with a dedicated local `CancelSelection` operation that cannot cast or retreat. Scope shortcuts to the world, ignore composition, repeats and Alt, Control or Meta combinations, and leave chat and editing alone. Use physical `event.code` on AZERTY and QWERTY.

| Input or circumstance | Transition | Network effect |
|---|---|---|
| `Digit1` through `Digit4`, corresponding numpad key or card | Arm the affordable slot. Another slot replaces it. Repeat a targeted slot to disarm. Announce shortages without changing the prior choice. | None |
| Self-only slot | First activation arms and previews. Second deliberate press or click on that slot, or a click on the highlighted caster, confirms. Require a release between activations. Clear on actor, phase, slot or snapshot change. | One cast after current validation |
| Legal occupied center | Target the authoritative cell even while the model settles. | One validated cast |
| Empty cell while armed | Check legality first. Legal blink destinations, empty-centered splashes and future ground placements remain castable. An empty cell that is not legal cancels the spell and consumes the click. | One cast if legal, otherwise none. Never fall through to movement. |
| Blocked occupied target | Keep aim and show the actual gate, such as sight, team, immunity or insufficient resources. | None |
| Right-click while armed | Consume the press, release and context menu. Clear selection, markers and self-confirmation. No orbit on this gesture. Reserve middle drag for the camera where allowed. | None |
| `Space` | Challenger readies in placement. Active local hero ends turn in combat. Ignore while pending, in enemy playback, in a dialog or on someone else's turn. Keep native button activation isolated. | Exactly one Ready or End Turn |
| `Escape` | Close the top dialog or overlay, release text focus, cancel an armed spell including self, clear pinned inspection, then open or close the system menu. One layer per press. | None. Never Retreat. |
| Retreat control | Explicit button opens confirmation, with Stay focused. Escape closes it. Only affirmative confirmation while still in the same battle may submit. | At most one Retreat |
| `KeyT`, hover or inspect | Change local presentation only. Pointer exit clears transient overlays. | None |

**Picking detail.** The current `Ray::target` drops unmarked cells, and its model test depends on a selected spell. Split raw picking into outside, board cell and unit, then apply tactical legality. An off-board UI click must not become an empty-cell cast. Use raw unit hits for enemy inspection even without a spell. Check owner, phase, resources and pending action again when committing. Never let a click that dismisses a modal also hit the board.

### 6.4 Shared preview contract

Add pure queries beside `BattlePreview` and `preview_hit` in `sim-core`. The room and the snapshot implement `BattleView`. A read-only query returns a value or a specific rejection. A rejected action must preserve resources and state. Cache by battle identity, accepted snapshot revision, acting slot, selection and hovered tile. Rebuild when any input changes. Do not use the interpolated playback pose for legality.

| Proposed output | Shared computation | Exact display |
|---|---|---|
| `MovePreview` | Ordered predecessor path, start-cell Tackle loss, final facing and resources, plus a reason if unaffordable | Numbered breadcrumbs, first-step tax and MP total. Mark the first unaffordable step and remaining AP. |
| `CastPreview` | Legal center and reason, footprint cells including empty splash, per-recipient ordered results, self restoration and resource changes | Center reticle plus filled splash. Use a hollow reticle if the valid AoE hits no enemies. |
| `DisplacementPreview` | Origin, each traversed cell, last legal cell, first blocked edge or occupied slot, collision and remaining HP | Solid travel arrow, ghost landing and stop bar. Draw the stop bar even for zero displacement. Omit the arrow on lethal initial hits. |
| `FacingPreview` | Current target facing relative to the caster and final actor facing from the last step or cast | Show front arc, side ticks and rear region with numeric bonus. Use the simulation's half-planes, including diagonal cases. |
| `ThreatPreview` | For a hovered enemy, compute legal attack cells at rest and after each reachable firing position on its next activation | Solid immediate outline, dashed move-and-fire extension, minimum-range hole and blocked rays. Label this potential reach. |
| `VitalityDelta` | Split shield absorbed, HP lost, self heal, shield granted, collision and scheduled tick into separate numbers | Hatch projected losses on live HP and shield bars. Use an outline for gains and a tick badge for future damage. Commit on the matching impact only. |

**Exact movement math [S].** Let `L` be the strongest living cardinally adjacent enemy lock at departure and `D` the mover's dodge. If `D >= L`, loss is zero. Otherwise set `d = L - D`. AP loss is `min(current AP, 4, floor(d / 35))`. MP loss is `min(current MP, 3, 1 + floor(d / 25))`. Charge once per nonempty move command, then one MP per step. Starting a second command can incur another departure cost. Teleport bypasses this walk tax. A failed movement request pays nothing.

| Starting AP, MP | Lock, dodge | Proposed route | Correct result |
|---|---|---|---|
| 6, 3 | 35, 45 | 3 steps | No tax. End at 6 AP and 0 MP. |
| 6, 3 | 35, 10 | 1 step | Difference 25. Lose 0 AP and 2 MP to Tackle, then 1 MP. End at 6 AP and 0 MP. |
| 6, 3 | 45, 10 | 1 step | Difference 35. Lose 1 AP and 2 MP to Tackle, then 1 MP. End at 5 AP and 0 MP. |
| 6, 3 | 45, 10 | 2 steps | Need 4 MP. Reject unchanged. The second step is unaffordable. |
| 1, 3 | 80, 10 | 1 step | Capped losses would consume 1 AP and 3 MP. No step is possible. Reject unchanged. |

**Damage example [S].** Take a base 22 Root push with zero caster bonus, a rear strike against a Root-neutral target, 30 HP and 10 shield. Truncating `22 * 1250 / 1000` gives 27. The strike removes 10 shield and 17 HP. A blocked push adds one unmodified collision of 8. Display projected shield 0, HP 5 and a separate collision marker. A target with only 12 unshielded HP instead dies on impact, with zero push or collision. The simulation applies the caster bonus, facing, signed element resistance, shield and HP cap in order. Preserve each rounding point.

**Facing and threat details.** Use the dot product of target forward and target-to-attacker displacement. Positive means front, negative rear, zero at a distinct cell flank. Same cell is neutral. For threat, stage the next own-turn refill and status ticks on a scratch copy. A dead actor threatens no cells. Include stationary shots without departure tax. For moves, apply Tackle once and require AP left to shoot. Use the same occupied cells, step checks, minimum and maximum ranges and sight as the enemy action. Exclude its old body from hypothetical sight. Deduplicate cells, distinguish current hero positions from hypothetical tiles and never imply certainty about target choice.

**Phase A exit tests.** Extend the existing all-cell preview test across six Orders, four slots, both co-op seats, three resource budgets and 81 cells. Compare ordered paths, costs, landed positions and HP plus shield deltas with `ActiveBattle::after_for`. Test equal-length detours, two lockers, exact threshold values, lethal pushes, blocked first step, edge cliffs, empty AoE and occupied blink. Replay input sequences for both keyboard layouts, repeats, IME, self-cancel, context menu, focus loss and stale snapshots. Assert zero packets for cancel, inspect or T. Preserve the existing shot and walk choreography.

## 7. Phase B. Effects, AI and objectives

**Proposal.** Start by expressing the existing 24 spells as ordered, immutable operation lists. Replay each against the present resolver before enabling new mechanics. Preserve the existing fixed self-heal on a damaging spell. Replacing it with damage-derived lifesteal would be a balance change. Preserve refresh-by-maximum duration on existing statuses until a specific migration says otherwise.

### 7.1 Ownership and migration

| Boundary | Responsibility |
|---|---|
| `kernel` | Branded battle, actor, effect and event identities, cells and fixed numeric units. No rendering, I/O or Bevy. |
| `sim-math` | Dependency-free scalar damage, clamps, transfers, score terms and rounding. Widen before multiply. Kani harness and Lean-targetable pure function for every addition. |
| `sim-core` | Pure definitions, spatial queries, staged resolution, event scheduling, encounter phase, challenge predicates and deterministic utility scoring. No clock, sockets, unseeded randomness or unordered iteration. |
| `proto` | Version the world contract before adding visible hazards, summon identities, explicit caster and source, event sequence, objective progress or phase. Use typed intents and recipient-specific snapshots. |
| `server-zone` | Authenticate the owner, check the battle lease and sequence, stage one transition, save any party reward atomically and publish only committed state to authorized viewers. |
| `client-web` | Read-only forecasts from public snapshots, card presentation, animation and impact timing. No direct server dependency. A client submits an action and target, never approved damage, rewards or AI decisions. |

**Room sequencing.** Use the existing Reactor and QnFSM separation. The room queues an intent, validates it against the current actor, stages the transition and, for terminal rewards, waits for a correlated persistence reply. During that pending state, reject duplicate actions or return the existing receipt. Success commits once. Failure leaves the previous snapshot authoritative. No simulation step waits on a socket or database.

**First compatibility boundary.** The current `Tactics.visual` and choreography samples use four slots. Two heroes plus two enemies fill them. Before enabling summons, migrate every fixed visual array, HUD loop, picking zip and event consumer to a bounded actor table keyed by stable identity and generation. Include explicit source actor, cause, target, impact order and action sequence in combat events. Inferring the attacker from AP or slot order fails with reactions, repeated attacks and summons. Test a fifth actor, death, despawn, reconnect and a stale event against a reused slot.

### 7.2 Deterministic resolution contract

A `SpellSpec` contains costs, a `TargetSpec`, ordered `EffectOp` values and presentation hints. The target spec owns minimum and maximum range, boost permission, direction mask, occupancy, team, sight and state predicates. Each operation owns its recipient mask and footprint. A timed `StateInstance` carries source, owner, stable identity, remaining activations, stack policy, expiry edge, dispel class, `StateFlag` set and event subscriptions. Keep the following operations orthogonal.

| Operation group | Proposed semantics | Failure or cap |
|---|---|---|
| Damage, shield, heal, drain | Resolve actual shield and HP changes once. Drain credits a bounded fraction of HP actually removed. | No healing credit for absorbed damage, overkill or vetoed damage. Cap healing at effective maximum. |
| Erosion, maximum HP change | Track base and effective maximum separately. Apply erosion only to qualifying HP loss. Clamp current HP after a maximum reduction. | Effective maximum stays at least 1 for a living unit. Expiry restores capacity without free healing. |
| Modify or withdraw AP, MP, range, LP | Temporary modifiers expire at a specified boundary. Theft removes only what can be received within the cap. | Clamp at zero, enforce maximums and recheck a prevented cast before spending. |
| Push, pull, swap, teleport | Use one ordered displacement trace. Check all destination and veto conditions before swapping. Forced movement never pays voluntary Tackle. | Stop at the first blocker. One eligible collision per operation. Swap is atomic. |
| Grant, clear, suppress a state | Recompute effective flags from active sources. Preserve independent push, swap, displacement, teleport, voluntary walk, cast, damage, heal, Tackle and immunity gates. | Removing one source cannot clear a veto still supplied by another. Silence of presentation never implies pacification. |
| Place glyph, trap or portal | Store owner, cells, visibility, filter, lifetime and a separate trigger footprint. Glyph pulses at its declared edge. An armed trap consumes its charge before firing. Pair portals by ID. | Reject invalid placement before cost. One transit per pair per root action, with an explicit destination check. |
| Summon or dismiss | Validate open spawn and capacity. Reserve a stable generation, team and owner. Join initiative on the next round. | No same-round activation, duplicate occupancy or stale owner credit. Define owner death and expiry as explicit cleanup events. |

**State examples.** For a new Solvane gravity state, deny teleport and swap. A brace vetoes push and pull. A pacified unit can shield but cannot originate damage. A heal veto still permits shielding. Use source-to-target Manhattan distance at impact for melee distance 1 and ranged distance at least 2. Treat self, environmental and collision damage as separate classes with explicit policy. A state may carry several permissions. The old Rooted MP tick stays intact.

**Order of a root action.**

1. Validate actor, turn, target, visibility, costs, vetoes and required capacity on the current state. Resolve all mandatory preconditions before reserving costs on a staged copy.
2. Freeze the legal center and facing input. For each operation in author order, derive its recipients from the staged state at that operation's start. Sort by row, column and stable actor ID. Skip dead recipients unless explicitly allowed.
3. Apply primary deltas and record the actual amount. A positive hit emits a hit event. Record shield-only contact separately from HP loss. A lethal hit emits defeat and suppresses later displacement of that target. Drain uses the recorded HP delta.
4. For each successful step, publish leave, position change and enter in order. Resolve entry hazards before another step. Recheck life and next edge. Distinguish voluntary motion, forced motion and teleport arrivals. A blocked push emits a stop, then eligible collision damage, then a completed-push event with distance and cause. Zero distance cannot satisfy a movement objective.
5. Process each event's subscriptions by explicit priority, source actor ID, state instance ID and operation index. Use a monotone insertion sequence for remaining ties. Drain reactions in FIFO order before the next primary operation. Mark one-shot charges spent before dispatch. Never recurse through the host call stack.
6. On own turn start, refill, tick existing statuses in the current order, then dispatch new start subscriptions. On own turn end, resolve end subscriptions, expire that edge's durations and advance initiative. Identify the clock owner explicitly. A newly applied two-tick poison first fires on the next eligible opening. A newly granted end-turn shield states whether the current closing edge counts.
7. Update objective monitors from committed event facts. Resolve terminal state only after compulsory reactions and defeat cleanup. Define simultaneous elimination as party defeat for the first version. Reject invalid or over-budget transitions atomically, publishing no partial log, reward or resource spend.

**Bounds and hidden information.** Start with a proposed cap of 12 actors, 32 persistent board objects and 256 emitted events per root action. Validate catalog chains for cycles and worst-case expansion before admitting content. Guard each reaction with a root-action and subscription key plus a bounded trigger allowance. On overflow, discard staged state, return a typed error and quarantine the offending content outside the simulation. Include enemy-turn chains in the budget. A hidden trap never appears in an opponent snapshot, threat outline or rejection reason. Exact forecasts cover public facts. If hidden reactions are possible, communicate the general uncertainty consistently across eligible cells without revealing location. The server alone resolves hidden effects.

### 7.3 Four utility archetypes

Generate candidates with the same path, Tackle, sight, resource and veto queries as the player. Include hold, move-only and action-only. For the first version, enumerate each reachable firing position and at most one action, then forecast its consequences. Deduplicate identical plans. Score only information visible to that actor.

Use bounded integer features on a 0 to 10 scale. Use `floor(10 * actual_delta / capacity)` for normalized damage, shielding and prevented damage, with a nonzero denominator. For spatial features use capped cell counts. Define exposure as the count of enemy attack options reaching the destination, capped at 10. A kill or broken channel is worth 10 when achieved and 0 otherwise. Initial weights are tuning proposals.

| Archetype | Score to maximize | Scenario test |
|---|---|---|
| `Pursuer` | `5 * kill + 3 * damage + 2 * distance_closed - exposure` | Finish an exposed low-HP target. If no shot exists, take a safe approach step. |
| `Skirmisher` | `4 * damage + 3 * safe_distance - 4 * exposure - 2 * escape_cost` | Maintain a usable firing band. Never pay away the only attack AP to reach a nominal shot. |
| `Protector` | `5 * prevented_damage + 3 * shield_used + 2 * lanes_blocked - 2 * exposure` | Block a lethal lane or guard the threatened ally. Avoid shielding above capacity. |
| `Controller` | `5 * interrupt + 3 * denied_cells + 2 * displacement - 5 * allied_harm` | Break a channel or isolate a threat. Refuse an illegal push into an immune target. |

Use distance closed as nonnegative Manhattan improvement. Safe distance scores extra space only inside a legal firing band. Escape cost is AP plus MP forfeited. For protection, estimate the next public hit with and without the candidate. Count only usable shield and newly intercepted enemy lanes. Denied cells are newly unsafe opposing destinations. Displacement counts actual traversed cells. Allied harm uses the same loss fraction as enemy damage. Clamp every feature before multiplication. Break ties by lower friendly loss, lower AP plus MP spend, action ID, target ID, destination row and column, then stable path order. Repeat the same fixture with permuted storage order. The selected intent and log must match.

### 7.4 In-fight challenges

**Launch policy.** Offer one constraint in a standard encounter and at most two compatible constraints in a harder fight. Filter by party, enemy types, board, mobility and available tools. Reject unknown incompatibility links. Freeze selection before Ready from a server-assigned encounter seed and sorted eligible IDs. Preserve it across retries and reconnects. An empty eligible pool means no challenge. Do not select a requirement with no valid opportunity.

| Original objective | Progress event | Failure or success condition |
|---|---|---|
| Hold the line | Close a living hero's activation adjacent to a hostile after the first round | Progress once per round. Two qualifying rounds satisfy the goal. Offer only where contact is feasible. |
| Clean crossing | Complete a voluntary hero move without Tackle loss | Require a move and victory. First actual Tackle loss fails the challenge. Forced motion is excluded. |
| Silence the bell | Break a marked channel before its due activation | Success on a valid interrupt. A completed hostile pulse fails it. Restricted to the boss encounter. |

Show each constraint near the timeline with progress, the next relevant timing edge and the exact bonus. Forecast a violation on hover. Never forbid a legal move just to protect the challenge. Record the first failure event and keep it available in the log. Both co-op seats see the same progress.

**Proposed +25% XP / Loot.** Give the party a choice of one reward track before Ready. The first completed objective earns the selected track. A second completed objective unlocks the other track. Each track caps at +25% per victorious encounter, independent of order. For XP, use `base + floor(base / 4)` with widened checked arithmetic for each eligible recipient. A 45 XP victory becomes 56 XP.

For loot, increase the number of ordinary drop units by 25% over qualifying victories. Store quarter-drop credit per character and region. On loot-track success add one quarter per base drop and give one extra regional material each time four quarters accrue. Show the credit and next threshold on the result screen. Four qualifying single-drop victories yield five items. The bonus does not increase equipment rarity or guarantee 25% more market value. Currency, seals, the base gear rotation and win count remain unchanged. Failure preserves base victory rewards. Defeat and retreat grant no bonus.

Use a durable unique receipt per encounter and character. Stage both party awards, partial credits and challenge receipts in the same persistence transaction through the single-writer database reactor. Publish final state only after success. A replay returns the prior receipt, preserving zero duplicate credits. The existing room's staged action and party award path provide the integration point. This payout policy is original to Solvane.

## 8. Phase C. Bell Archon and formal verification

### 8.1 Encounter contract for `Mob_BellArchon`

**Current [S].** The client rig catalog references this mesh. The inspected `MobKind` and enemy-turn resolver contain only Bell Hound, Tide Sentinel and Thorn Wisp. A renderable model is insufficient to identify a working boss. Add a distinct encounter definition, typed boss phase, pattern counter, pending channel, public danger cells and an interrupt event. Keep rendering names out of the rules.

**Proposal.** One round must contain a real player response window. The existing enemy loop can process multiple enemy turns before sending a snapshot. Publish the channel in the resulting player-facing frame and defer resolution until the next boss activation after every eligible hero has had a chance to act. Never start and detonate a lane inside the same automatic enemy sequence.

| Phase and entry | Telegraph | Counterplay and transition |
|---|---|---|
| First toll, above two thirds HP | Mark one traversable row or column crossing the chosen hero. Stop at hard sight blockers. Place a strikeable bell anchor on a reachable edge. | Leave the lane, break the anchor with one direct hit or displace the boss one legal cell. A break skips that pulse. |
| Counterpoint, at or below two thirds HP | Alternate row and column. Mark a second parallel lane only when at least one escape route survives. Display pulse order and due activation. | Interrupt the shared channel or reach a safe tile. A body blocking a movement path is included in escape checks. |
| Final peal, at or below one third HP | Cross two visible lanes. Mark the intersection once. Use a stronger rim and countdown independent of color. | One eligible impact per occupant per pulse, including at the intersection. A valid interrupt cancels both lanes. |

Track thresholds with widened integer comparisons of `3 * current_hp` against `2 * max_hp` and `max_hp`. Anchor the thresholds to encounter-start maximum HP. A single large strike can skip the middle phase. Advance monotonically after the current reaction queue drains. Healing never rewinds the phase. Defeat cancels the channel immediately. On a threshold transition discard the earlier telegraph and require a fresh warning window before replacement damage.

**Channel state.** An idle boss selects a pattern in fixed order and commits the exact lane cells, anchor, channel ID, due activation and eligible responders. A pending channel becomes interrupted, resolved or cancelled once. A duplicate interrupt, stale ID or late input is inert. On the due activation, resolve against current occupancy of the announced cells without retargeting. An interrupt grants a recovery activation. Never combine a recovery with an unannounced pulse. Reconnect restores the same visible mask and countdown. If the actor is eliminated during a start tick, skip its action.

**Fairness check.** For each threatened hero at warning time, search the public response set using projected starting budgets, LoS, current occupancy, Tackle and status ticks. Require a safe reachable cell or an affordable interruption. Check party conflicts on shared landing cells. Provide a universally usable, typed adjacent anchor interaction if the party lacks offensive tools. If no joint response exists, try a narrower pattern, then a different axis, then skip the channel. The boss does not gain a free unavoidable hit. Preserve this condition at higher difficulty. A player can still choose a risky response.

### 8.2 Proof obligations and release sequence

**Every new effect needs its own verification entry.** Pair a scalar or bounded transition harness in Kani with a finite Stateright scenario that includes the event's interactions. Link both to the production operation, its forecast fixture, its domain bounds and the saved counterexample or passing receipt. An uncovered operation blocks its own release. Where allocation or ECS prevents a direct proof, extract the pure transition used by production and prove that function. Test the adapter against it.

| Effect or transition | Kani safety property | Stateright interaction property |
|---|---|---|
| Damage, healing, shield, drain and erosion | HP below effective cap, no negative shield, absorption plus HP loss bounded by incoming damage, drain bounded by credited loss, safe maximum changes | One defeat, no postmortem drain or double reaction, deterministic shield and heal order |
| AP, MP, LP, range and withdrawal | Clamp boundaries, no underflow, transfer conservation and rejected-action identity | A replay cannot spend twice. Failed validation and stale owners leave budgets unchanged. |
| Push, pull, swap, teleport and portals | Coordinates in bounds, unique live occupancy, atomic swap, legal landing, one collision and bounded transit | No duplicate entry, collision or portal cycles. Simultaneous endpoint veto leaves positions intact. |
| Flags, delayed hits, poison, burn and dispel | Remaining count decreases only on its declared clock. Refresh, immunity and suppression respect all active sources. | Cleanse before tick, lethal opening tick, stacked veto removal and turn rollover each have a unique result. |
| Glyphs, traps, summons and dismissals | Capacity and generation checks, valid placement, nonnegative charges, stable owner and source | A one-shot trap fires at most once. No new summon acts early. Hidden state does not change public previews before revelation. |
| AI and encounter modifiers | Bounded score, legal chosen action, consistent tie order | Reordered candidates produce identical actions. A modifier cannot bypass the action validator. |
| Challenges and rewards | Checked bonus, cap and rounding, no seal multiplication | Disconnect, duplicate messages and failed party writes produce zero or one credit per eligible participant. |
| Boss and interrupts | Monotone thresholds, valid mask, unique intersection hit and valid response predicate | Warning precedes resolution. Interrupt and pulse are mutually exclusive. No pending channel survives death. |

**Model bounds.** Begin with a 3 by 3 reduced board, two heroes, one foe, one summon, one trap, one portal pair, up to two state sources, two activation cycles and duplicate, reordered and disconnected inputs. Split hazard, channel and reward models to keep each state space inspectable. Include sequences crossing a threshold at the same time as defeat. Report actual reachable states, transitions, bounds and counterexamples. Liveness claims require a stated fair-turn assumption. A bounded pass cannot prove unbounded network delivery. Add differential tests on the production 9 by 9 board, including native versus WASM event order and final state.

| Phase | Delivery order | Future acceptance gate |
|---|---|---|
| A | Cancel reducer and raw pick, camera and tactical view, move quote, hit breakdown, threat and bars | All-cell equivalence and input tests, five locales, projection and occlusion checks, then `just pr-ready`, `just check` and `just wasm-build` |
| B | Preserve current kits, add source-attributed events and bounded actors, then ground effects, AI, challenge monitors and receipts | Per-operation proof matrix from the first new op, replay parity, hidden-information tests, full-party fifth actor and failed-commit retry. Add `just verify-formal`. |
| C | Channel protocol, one lane, joint response checks, phase transitions, then difficulty variants | Full gates including `just verify-formal`, Kani, Stateright and Lean coverage review, bounded model receipts and production battle stress cases |

Retain the workspace function-size, dependency, production error-handling, i18n and WASM size ratchets. Keep simulation scalar helpers free of IO, timers and RNG. Use EN, FR, ES, PT and JA keys for each new action, gate, objective and event. Record architecture decisions and gate receipts in their normal project locations during implementation. This report is the only file commissioned for the study.

## 9. Verification receipt

The following checks ran during this study. The inline probes ran from the install parent with bytecode and module cache writes disabled. No game code was executed. The checks concern the data and this document only.

| Command and check performed | Observed result |
|---|---|
| `node --input-type=module -` loading REA's local TypeScript source via a memory-only loader | 213 Dofus and 7 Waven headers passed declared-length and completeness checks. Dofus includes 212 Data bundles and one UI bundle. |
| Same invocation, REA ZIP end-directory checks | 114 binary archives with 114 entries, four language archives with eight entries, one data archive with eight entries and one GUI archive with 22,940 entries, including directory entries. |
| `python3 -B -` with D1 tree traversal, D2 enum coverage, per-array counts and key assertions | PASS. 35,553 levels, 105,736 normal instances, 26,413 critical instances, 575 previews. Zero unknown level bits, shape values or normal and critical action-key misses. 559 differing preview shape pairs. |
| `python3 -B -` with reference and language assertions | PASS. Waven 44 policies, 386 custom definitions, 73 distinct directly referenced rules across 107 links, 528 equippable spells and 119 equippable companions. Both Wakfu languages returned three orientation entries with the same two percentages. |
| Source-only inspection using `rg` and `sed` | Confirmed the selected world module, active protocol, two Escape paths, once-per-move tax, four visual slots, hero and monster budgets, and current reward fields. |
| `python3 -B -` reading the finished Markdown against the measured arrays | PASS. 27 rectangular tables, nine internal links, zero forbidden dashes. All 22 operation rows, 12 veto counts, eight timing clusters and seven primary shape rows matched the data. The 27 normal shape counts sum to 105,736. |

**Limits.** No reference-game server formula, live challenge selection, boss rotation, input latency, graphical contrast or actual camera occlusion was measured. Trigger interpretations are qualified where only expression patterns and descriptions are available. No game launch, browser QA, Rust compilation, formal proof run or project gate was part of this read-only study. The release gates above describe future implementation work.
