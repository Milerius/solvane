# What makes a regional equipment set worth finishing?

**Solvane | Clean-room REA study | 2026-12-20 | Worker 25R**

A family can supply several recipes without forcing a player into a single outfit. Of 534 noncosmetic Dofus 3 Unity sets, 495 have a monster family represented in the ingredients of **every** member recipe. The most common size is three. Wakfu gives a second useful signal. There are 91 distinct English fragment descriptions with a quantity of 100, corroborated at the same 91 French IDs. Design for a useful pair, a recognizable third piece, and visible progress to an optional chase item.

[ADR-0027](../adr/ADR-0027-full-paperdoll-rarities-relics-and-regional-panoplies.md) specifies the original Solvane rules. Its item names, budgets, Ways, odds, twelve positions and ten-token price are decisions. This study measures local static structure. Neither client ran. No browser, network service, game code, decompilation, gameplay capture, imported media or copied text was used as evidence in the documents.

## Measurement boundary

Run from `/Users/s/orca/projects/Gaming` against `~/Library/Application Support/Ankama/Games/{wakfu,dofus}`. The adjacent `/Users/s/orca/projects/rea` source readers ran through Node 22.22.0 with `--experimental-transform-types` and an in-memory relative module resolver. REA validated the containers. Separate `python3 -B -` probes on standard archive members, unencrypted Unity data blocks, numeric records and in-memory concept matches produced the counts below. No extracts written. Keep the distinction between **row**, **cue** (a concept match, possibly obsolete), **inference** and **policy**.

| Local cohort | Files | Stored bytes | REA result |
|---|---:|---:|---|
| Wakfu `contents/bdata/*.jar` | 114 | 27,001,064 | 114 entries |
| `contents/gui_jar/*.jar` | 1 | 729,719,492 | 22,940 entries, directory only |
| `contents/i18n/*.jar` | 4 | 23,103,514 | 8 entries |
| `contents/data/*.jar` | 1 | 6,518 | 8 entries |
| Dofus `DofusContent/Content/Data/*.bundle` | 212 | 5,772,398 | 212 complete UnityFS v8 headers, flags 579 |

* **REA receipt.** In `src/domain/zipEndOfCentralDirectory.ts` require a single volume, matching entry counts and directory end equal to end-record offset. Result 120/120 archives, 23,070 entries including directories. In `src/domain/unityfsFormat.ts` require complete `observeUnityFsHeader` and declared size equal to file size. Result 212/212. No header count below is an item count.
* **W probe.** Read the standard EN and FR properties, split on the first equals sign and fold case, 159,392 distinct keys each. Select positive or zero numeric suffixes in the four content groups below. Use whole-word probes unless a stem is indicated. Inspect clear position tags and directory counts separately. No attempt to reconstruct protected payloads.
* **D probe.** Under the same Content root, check LZ4 directory size and each stored, LZMA or LZ4 block length. Bound the version 22 serialized objects by the file extents. Walk the type trees, aligned arrays and managed references. Require exact object end, dictionary size, unique keys and key equality to row ID or recipe output ID. Parsed nine data roots this way. For English concepts only, use the primary index at byte 3 of `I18n/en.bin`, 346,594 numeric offset pairs, with bounded length-prefixed values. Count matches without retaining labels.

## Positions, hands and rings

### Dofus 3 Unity

The 25 supertype rows contain **27 distinct position codes**. The requested combat slice uses **16 positions**, 0 through 15. Other contexts and overlapping eligibility masks exist. Do not count every enum entry as another simultaneous combat slot. Follow item to type to supertype to permitted positions. Use the narrow categories below, excluding broad multi-category masks. Item counts include all records of that category, without a playability filter.

| Position codes | Role | Supertype | Item rows |
|---|---|---:|---:|
| 0 | Amulet | 1 | 339 |
| 1 | Weapon | 2 | 782 |
| 2, 4 | Ring 1 and Ring 2 | 3 | 397 |
| 3 | Belt | 4 | 367 |
| 5 | Boots | 5 | 376 |
| 6 | Hat | 10 | 387 |
| 7 | Cloak | 11 | 314 |
| 8 | Pet or mount family | 12 | 455 |
| 9 through 14 | Six Dofus or trophy positions | 13 | 326 |
| 15 | Shield | 7 | 134 |

There are **21,881 items**, 238 types, 782 weapon-shaped records and one item with no matching type row, excluded from category counts. Every weapon-shaped record joins to supertype 2. These masks indicate where a record can go. They do not prove which combinations the server will accept.

**Two rings are meaningful.** 295 distinct ring IDs belong to the noncosmetic sets. 254 sets contain none, 266 contain one, 13 contain two different rings and one contains three. No set repeats a member ID. One English entry under 600 bytes co-matches the concepts of same, ring, set, equip, prohibition and twice. This supports a same-set-ring duplicate restriction. It does not imply a ban on two different rings from the same set, or establish a universal ban on repeating an ordinary ring. Two short entries co-mention two-handed weapons, shields and equipping. Neither position masks nor these matches determine automatic removal, inventory effects or present shield policy.

### Wakfu

**Count the scope first.** The brief groups pet and mount, yielding 13 logical positions. Counting their separate roles gives **14**. There is direct evidence for a 12-role group plus separate mount and accessory signals. Neither 13 nor 14 is a measured count of simultaneously active server slots. Cosmetics, storage and alternate pages are outside this comparison.

| Role in the brief | Local evidence | Interpretation |
|---|---|---|
| Helmet, Amulet, Breastplate, Epaulettes, Cloak, Belt, Boots | Seven separate body locations in the grouped tags and one type-label match each | Seven different armor and neck roles |
| Left Ring, Right Ring | Two lateral hand tags, one ring type match, one left and one right ring cue outside numeric content | Two targets can share a type |
| Main hand, Offhand | Two ordered weapon tags. Six one-handed and seven two-handed type matches, one dagger and two shield matches | Distinguish hand occupancy from weapon family |
| Pet | One pet tag in the group | Twelfth role in that group |
| Emblem, Mount | Accessory and mount tags occur separately. One emblem, five pet and two mount type matches | A plausible emblem mapping and distinct mount concept. Companion eligibility and concurrency unresolved |

For reproduction, the member of `bdata/37.jar` spans 10,245 bytes. In its final 4,421 bytes, count runs of three or more uppercase ASCII letters or underscores. Of 63 runs, the 12 starting at relative offsets 2,825 through 2,947 form the group above. These tags identify roles. Screen coordinates remain unknown. Group 14 has 150 numeric type entries. Group 15 has 20,422 candidate item labels, group 16 has 19,907 descriptions, group 20 has 354 candidate set labels of which 344 match the set concept and 340 also occur in group 15. The GUI directory contains 11,277 numeric 64-size item icons. These populations differ. None is a verified count of equippable Wakfu items or active sets.

One non-content English cue combines a two-handed weapon and the left hand. Two combine identical items, equipping and prohibition, zero explicitly combine a whole-word ring with identical, duplicate or same in this slice. This supports communicating conflicts in advance. **Not established** are the exact duplicate exceptions, the order of hand replacement, treatment of displaced gear and the amount of two-hand compensation. The ADR defines these at the transaction boundary.

## Wakfu rarity and chase evidence

The short indexed rarity family gives the following normalized concepts. Keep the indices local to this comparison.

| Index | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| Concept | Common | Rare | Mythic | Legendary | Epic | Relic |

The same key shape also has 6 and 10. The GUI rarity-border directory contains nine files. No whole-value English match for Uncommon appeared. The seven requested Solvane grades therefore need their own mapping. There is one non-content English limit cue for Epic and one separate cue for Relic combining only one and at a time. Both corresponding FR entries contain the matching rarity and a single-limit cue. This supports budgeting **one of each**. Client text alone cannot enforce the limit or demonstrate simultaneous wear.

**Stat test.** A defensible equal-level comparison needs item ID, level, slot, handedness, quality, magnitudes, conditions and effect type on the same row. The Wakfu item candidate archive `35.jar` has a 3,182,543-byte member. The available structural reader did not establish that join. There are zero validated matched equipment cohorts. In particular, a higher border index cannot establish a flat AP, MP or damage multiplier.

A useful negative control is the 25 long EN entries with a rarity key stem and more than 440 bytes. Each contains HP and damage concepts, followed by sequences of ten numeric triplets. Group by first numeric key component and take the third integer of each triplet. The ranges below are across the three distinct paired profiles, with **no confirmed link to equipment level**.

| Sequence position | HP field range | Damage field range |
|---:|---:|---:|
| 1 | 70 to 70 | 60 to 70 |
| 5 | 310 to 400 | 200 to 210 |
| 10 | 1,100 to 1,400 | 260 to 280 |

Groups 0, 1, 2, 3, 4 have 3, 3, 6, 11, 2 entries. Groups 1 and 2 have identical paired sequences, as do 3 and 4. Group 3 ends below group 1 on both fields. The meaning of the key prefix remains unverified. A monotone gear curve inferred from this sample would be misleading.

**Signature effects.** Among group 16 descriptions, 116 match both Relic and the sublimation stem and 78 match Epic and that stem. Across all English values, zero containing either grade also contain a standalone AP, MP or passive token. This does not exclude effects stored in other tables. Neither a guaranteed +1 nor its incidence follows. Price a signature explicitly and keep it outside ordinary stat rolls.

**Fragments.** Match the fragment stem and a standalone integer 100 in description group 16. EN and FR return the same 91 IDs. All 91 English values are distinct, all match creation and have a corresponding fragment label, 90 also match collection. The other explicit standalone amounts in fragment entries are 5 on one, 10 on four and 50 on five. None of the 91 explicitly matches the Relic term in English. A separate 129 descriptions match Epic, Relic and token together and contain the digits 100, but **zero** contain 100 as a standalone word in that subset. Do not treat formatting numbers as a price. A 100-fragment assembly pattern is well supported. Universal Relic cost, exchange equivalence, fragment drop rates and a maximum number of runs remain unknown.

## Dofus set thresholds and supply

Of **961** set rows, 427 carry the cosmetic flag. The other **534** reference **1,870** distinct item IDs. All resolve and point back to the same set. A subset of 103 sets has every member at level 45 or lower. There are 437 individual members at level 45 or lower across all sets.

| Members | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Noncosmetic | 96 | 267 | 85 | 31 | 16 | 27 | 11 | 1 |
| Entire set at most level 45 | 38 | 31 | 8 | 2 | 8 | 9 | 6 | 1 |

**The bonus ceiling follows available slots.** For each set, connect each distinct member to its allowed positions through type and supertype. Find a maximum matching by trying each member and reassigning earlier matches along augmenting paths. Each position accepts at most one member. This is a static upper bound that ignores level, hidden prerequisites and runtime exclusions. In **534 of 534** noncosmetic sets, the matched count equals the number of effect lists.

| Conflict within a set | Sets | Listed members above capacity per set |
|---|---:|---:|
| None | 525 | 0 |
| Two weapons | 5 | 1 |
| Two hats | 1 | 1 |
| Two weapons and three rings | 1 | 2 |
| Four weapons | 2 | 3 |

This explains every short list without assuming missing content. For example, four alternatives for one position can supply just one credit. It is also a reason to show Vanguard as five wearable positions even with six catalog entries.

For threshold measurements require an empty first list. Two exceptions have one and eight references respectively. The remaining **532** include alternative slots. Count list references, without assigning magnitudes or assuming distinct stats.

| Candidate worn count | Eligible sets | Nonempty lists | Median references | Range |
|---|---:|---:|---:|---|
| 2 | 532 | 532 | 4 | 1 to 21 |
| 3 | 434 | 434 | 5 | 1 to 22 |
| 4 | 165 | 165 | 6 | 1 to 22 |
| 5 | 82 | 82 | 7 | 1 to 22 |

An increasing median does not distinguish replacement from accumulation. A member count also need not be wearable, as the three-ring example shows. Validate reachability with actual slot constraints before publishing bonuses.

### Recipe joins

Join **4,768** recipe outputs, **5,205** monsters, **274** monster families, **590** subareas and **373** skills. Use direct ingredients only. All 1,808 matched member recipes have parallel ingredient and quantity lengths and all ingredient IDs resolve. Of the 1,870 members, 62 lack a direct recipe here. The distribution of distinct inputs for 2, 3, 4, 5, 6, 7, 8 inputs respectively is 131, 118, 313, 120, 89, 135, 902.

1. For each ingredient follow its ordinary drop monster IDs. Ignore seasonal links. Union positive monster race codes as a family proxy, separately union listed subareas resolving to the subarea table. Deduplicate monster IDs per distinct ingredient. Of 8,256 links, 10 miss the monster table and are excluded. All 266 positive family codes used in this join resolve. A drop link shows a possible source.
2. For each output take the union over ingredients. For each set with a recipe for every member, intersect those unions across members. Do this separately for family and subarea. The two witnesses need not be the same monster.
3. Independently collect the 118 distinct skill gathering outputs resolving to item IDs. Require one such input and a **different** family-linked input for a mixed recipe. This misses processed harvests and indirect recipe chains.

| Measurement | All | Output level at most 45 |
|---|---:|---:|
| Set members with recipes | 1,808 | 394 |
| At least one family-linked input | 1,808 | 394 |
| Two distinct ingredients sharing a family | 1,649 | 272 |
| Direct gather plus separate family ingredient | 29 | 9 |

**521** sets have full recipe coverage. Of those, 495 share a family and 437 share a subarea across every piece. Relax to two pieces with any recipe coverage and the figures become 510 and 490 of 534. Broad drop lists can inflate overlap. No exclusive biome, crafting dependency order or live probability is implied.

**Early progression.** Of the 103 sets fully within levels 1 to 45, 93 have complete recipe coverage. Of those 93, 81 share a family and 63 share a subarea. Across all 521 fully covered sets the median intersection contains two family codes or three subareas, computed separately.

**Equal-level control.** Sort the 1,808 recipe-bearing members by numeric ID within exact item level. Rotate each level's source lists by one, two, three, four and five places cyclically, leaving membership fixed. Keep the 15 singleton levels unchanged. Recompute the same intersections for the same 521 sets. The five family counts are 305, 273, 288, 277 and 270, all below 495. Subarea counts are 196, 163, 184, 172 and 172, all below 437. Matching levels alone does not reproduce the observed overlap under these substitutions. IDs may cluster by release. Treat the result as a sensitivity check.

## Implications for Solvane

* Make a regional family visible in the recipe and show the next attainable threshold. Direct harvest plus drop is a deliberate stronger link than the 29 direct matches above.
* Use quick, independent 2pc and 3pc benefits. Pay for deeper specialization with real occupied slots. Give a hammer and a buckler alternative paths to the same final threshold.
* Preview the actual post-swap stats, locked hand, lost threshold and returned item. Two distinct rings can complete one set. A second copy cannot supply another credit.
* Publish token progress in remaining guaranteed clears, separately from any early drop. Preserve existing receipts and explain which reward policy applies before a player spends a key.

