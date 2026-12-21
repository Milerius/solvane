# Ankama content and animation deep dive

**Solvane design study | Local macOS snapshot, 19 December 2026 | Read-only, clean-room**

## The production decision

Invest first in one character contract, a reusable action library and a way to validate combinations. Keep six Orders until each can change how a player approaches the same encounter. The clearest evidence comes from three different kinds of reuse.

- **Dofus 3** repeats the same 496 shared animation bindings across all 20 breed records. A breed adds 17 to 34 dedicated entries. Forty default looks, 116 bodies and 658 heads sit behind a six-color interface. The default bodies are part of the 116.
- **Wakfu** has 38 character-choice portraits in 19 pairs and matching player animation containers. All 38 reference the same 183 external animation filenames. Of 687 spell-related label strings, 655 occur in just two of those containers.
- **Waven** marks five of 12 class definitions selectable. Their weapons add four unlock references each to a class pool of 12. Its character bundles have 42,482 animation entries, yet only 1,386 distinct animation names. An action can have a much smaller public vocabulary than its artwork.
- **Retro** has 12 breed artwork IDs, 24 paired slide and sprite files and 122 shared export names across those sprites. Its 9,310 local map files each have a distinct map ID.

For Solvane, the first useful test is a single fight in which changing a loadout changes a decision, every equipped part survives a cast and a hit, and the same result replays on the headless server. A larger inventory can follow that proof.

## 1. What the numbers mean

**Question.** How much content is packaged, how much is explicitly player-facing, and which animation, costume and combat rules let a small roster support a large number of combinations?

Use [the measurement method](#2-evidence-and-reproducible-counting-method) to audit the census. For production planning, jump to [character construction](#3-character-construction-and-color), [animation](#4-animation-pipeline-and-state-taxonomy), [combat](#5-combat-depth-monster-behavior-and-class-balance) or [the Solvane blueprint](#6-solvane-implementation-blueprint).

**Record** means a unique table key or a typed definition in a named container. **Link** means a reference or a field-based subset. **Proxy** means a counted file, label, icon, key or archive member. **Unknown** means the inspected source did not establish the gameplay total. A proxy is exact in its own unit. Reuse, alternate presentations, test content and missing live data can make it either larger or smaller than the playable count. None of these totals measures concurrent memory, released content, server eligibility or play time.

### Comparable questions, different denominators

| Question | Dofus 3 | Wakfu | Waven | Dofus Retro |
|---|---|---|---|---|
| Classes and specializations | 20 breeds with spells and both looks. Six lineage rows all link to one breed | 19 paired choice IDs. Specialization total unknown | 5 selectable of 12. 26 available weapon paths and 5 preview paths on those five | 12 breed art IDs with 24 body presentations. Subclasses unknown |
| Spells, variants, passives | 17,702 spells. 440 breed choices cover 880 IDs. No separate class-passive total | 1,165 spell icons. Passive UI keys exist. Spell and passive totals unknown | 1,211 spells, 528 player-equippable. 73 passive-modifier definitions | 675 foreground spell icons, 288 top-level spell SWFs. Variants and passives unknown |
| Monsters and families | 5,205 monsters, 274 races, 36 super-races | 1,263 monster illustrations, 119 family icons | 750 summoning definitions and 27 families. Enemy-only count unknown | 1,069 loose sprite SWFs across roles and 147 monster achievement SWFs. Family count unknown |
| Dungeons, bosses, dimensions | 207 dungeons. 146 link to 146 distinct monster IDs. Five area names match the dimension filter | 197 boss illustrations, 112 dungeon UI keys. Instance and dimension totals unknown | 145 dungeon zones, 881 fight definitions. Boss and dimension totals unknown | No typed dungeon, boss or dimension table identified |
| Items and sets | 21,881 items including 782 weapons. 961 sets including 427 cosmetic sets | 11,277 item icons, 6,514 equipment animation members. Set total unknown | 166 player-equippable equipment definitions. 36 generic ownable sets. Gear-set count unknown | 6,965 item SWFs in 128 numeric folders. Sets unknown |
| Companions, pets, mounts, cosmetics | 122 pet and 25 rideable-pet items, 266 mounts, 2,204 ceremonial-category items | 447 pet animation members, 20 mounted-player animation filenames. 714 creation assets | 43 pet customizations, 2,066 character skins, 268 companions. Mount total unknown | 38 riding-folder SWFs, 12 accessory SWFs. Pet and cosmetic totals unknown |
| Quests and achievements | 1,998 quests and 2,857 achievements | 4,296 quest-prefixed keys and 577 achievement art members | 280 quests, 208 daily quest definitions and 2,649 achievements | 81 direct achievement SWFs. Quest total unknown |
| Professions and recipes | 23 jobs, 15 referenced by 4,768 recipes | 14 craft illustrations and 19 skill icons. Recipes unknown | 18 resource definitions. Professions and recipes unknown | 38 job SWFs. Recipes unknown |
| Maps, areas, zones, islands | 15,686 verified map IDs, 590 subareas, 70 areas, 10 superareas, 42 world maps | 983 matching map archive stems across four layers. 118 area icons | 1,133 maps, 24 world zones, 13 distinct monster-island references | 9,310 distinct map filename IDs. Area and island totals unknown |

## 2. Evidence and reproducible counting method

All game paths below are relative to `/Users/s/Library/Application Support/Ankama/Games/`. File sizes of each title's `manifest.cytrus` are included as lightweight snapshot checks. They do not authenticate the installs.

| Key | Local source | Snapshot |
|---|---|---|
| D | `dofus/DofusContent/Content/` | 23,439,955-byte manifest. App streaming version 3.8.4.9, built 15 December 2026 |
| A | `dofus/Dofus.app/Contents/Resources/Data/StreamingAssets/aa/StandaloneOSX/` | App bundle version 3.0.0.0. The sibling streaming `version` file is more specific |
| K | `wakfu/contents/` | 6,243,250-byte manifest. No reliable gameplay build number assigned |
| V | `waven/Waven.app/Contents/Resources/Data/StreamingAssets/AssetBundles/` | 8,637,636-byte manifest. App version 0.23.7 |
| R | `retro/Dofus Retro.app/Contents/Resources/app/retroclient/` | 3,896,396-byte manifest. Wrapper version 1.0.0, game revision unresolved |

1. **Identify containers.** Used the checkout at `/Users/s/orca/projects/rea` version 7.1.0, including its CLI and supported-target references. Loaded `src/domain/unityfsFormat.ts` and `src/domain/swfSignature.ts` in memory with Node 26.13.1 and cached TypeScript 5.9.3. Called REA's header observation, layout flag and signature readers directly. No packaged REA CLI, game executable, script or client bytecode ran.
2. **Verify coverage.** REA reported complete version 8 UnityFS headers with matching declared file lengths for 21,909 D bundles, 26 A bundles and 156 of 157 V files. V also has an `OSX.xmanifest` sidecar. Headers report revision `0.0.0` and flags 579, so the revision-dependent encryption flag is indeterminate. The inspected tables parsed with normal alignment, block decompression and size checks. No protection was bypassed. R has 18,144 CWS and 2,925 FWS signatures. A wrapper dependency outside R is excluded.
3. **Count Unity data.** Read-only `python3 -B` probes used in-memory LZ4 or LZMA block reads, Unity serialized-file version 22 object directories and type trees. D table names below expand to `D/Data/data_assets_<name>dataroot.asset.bundle`. Count unique 64-bit keys in `objectsById.m_keys`, check equal value-array lengths, then decode selected managed references by type. All 211 tables passed, totaling 291,324 keys across unrelated domains. The 212th Data bundle contains script metadata. Embedded references can inflate raw row counts. For example, the items container holds 67,616 references including 45,735 effect instances.
4. **Count Waven definitions.** Resolve each `V/core/data` MonoBehaviour's script reference to its local MonoScript type. Parse its serialized JSON and read the separate work-in-progress flag. All 21,650 objects resolve across 67 types, with 21,650 distinct type and ID pairs. IDs alone are unsafe across types. Counts include flagged work unless a filter is stated. Definition names below omit the common `Definition` suffix.
5. **Count archives and symbols.** Enumerate ZIP directories excluding folder entries, inspect only structural keys and animation label metadata, and read selected SWF export tags. No ActionScript, Lua, Java or native code analysis. All probes ran from the install parent or REA with output in memory. No artwork, motion files, source, audio, narrative or localization values were exported. Technical identifiers below are short schema and state labels.
6. **Bound the claims.** This is an offline package census. It cannot establish server AI, patch completeness, entitlement, active boss rotations, shader instructions, exact runtime blends or frame delivery. Unknown table semantics are left unresolved. There was no network research, live instrumentation or browser testing.

### Dofus 3 | app and content packages

A has 26 bundles including `data_assets_all`, `graphics_assets_all`, `gameassets_assets_all`, `uielements_assets_all` and `dofus_unity_monoscripts` with the `.bundle` suffix. The first exposes style and component data. Counting it alone misses the character library.

| D subdirectory | Bundle count | Counted unit |
|---|---:|---|
| `Characters/Bones` | 9,316 | 9,018 numeric packages, 46 root-1 packages, 249 emote packages, three index or event packages |
| `Characters/Skins` | 5,704 | Numeric `skins_assets_skin_<id>.bundle` files |
| `Characters/Vfx` | 9 | Effect packages |
| `Data` | 212 | 211 keyed roots and one metadata bundle |
| `Map/Data` | 564 | World shards |
| `Map/Textures/1x` and `Map/Textures/Effects` | 1,020 and 5,033 | Texture packaging only |
| `Picto/UI`, `Spells`, `Items`, `Monsters`, `Worldmaps` | 43, 3, 2, 2, 1 | Picture packages, independent of gameplay rows |

| D table handles | Measured result and interpretation |
|---|---|
| `breeds`, `breedroles`, `breedlineages` | 20, 8, 6. Every lineage points to breed 21 and has six spell entries. This supports a specialization mechanism specific to that breed. |
| `spells`, `spelllevels`, `spelltypes`, `spellstates`, `effects` | 17,702, 35,553, 3,569, 6,574, 899. Levels and states are separate catalogs. |
| `spellvariants`, `spellpairs`, `companions`, `companionspells` | 454 variant groups, 654 pair records, 52 companions, 312 companion-spell entries. Every current breed has 22 groups of two, each with exactly one of its listed spells. All 880 IDs resolve. The other 14 groups use an unmatched breed key. No authoritative passive flag was established. |
| `monsters`, `monsterraces`, `monstersuperraces` | 5,205 rows with 27,096 nested grades. Of 273 distinct race references, 272 resolve against 274 races. The broader table has 36 entries. Only 1,746 monsters have nonempty subarea lists. |
| `dungeons`, `monsterminibosses`, `breachbosses`, `fightscenarios` | 207 dungeons reference 802 distinct map IDs. Boss-list lengths are zero in 61, one in 139, two in 3 and four in 4. All 161 boss links resolve to 146 distinct monsters. Mini-boss, breach-boss and scenario tables hold 306, 131 and 30 records. Overlap is possible. |
| `items`, `itemtypes`, `itemsupertypes`, `itemsets` | 21,099 item objects plus 782 weapon objects. 238 types, 25 supertypes. 427 of 961 sets carry the cosmetic flag. The full 961-set catalog links 3,730 distinct item IDs. |
| `mounts`, `mountfamilies`, `mountbehaviors`, `rides`, `ridespecies` | 266, 6, 10, 308, 3. Ride and mount tables have different structures. Adding them would risk double counting. |
| `quests`, `queststeps`, `questobjectives`, `questobjectivetypes` | 1,998 quests, 2,249 steps, 15,729 objectives, 18 objective types. |
| `achievements`, `achievementcategories`, `achievementobjectives`, `achievementrewards` | 2,857 achievements, 138 categories, 9,173 objectives and 6,704 rewards. |
| `jobs`, `skills`, `recipes` | 23 jobs and 373 skills. 4,768 recipe result keys use 15 distinct job IDs. Eight jobs without matching recipes remain in the census. |
| `mapsinformation`, `mapscoordinates`, `mapreferences` | 15,686, 6,792, 630. Across all 564 map bundles, 15,686 objects named with a numeric map suffix also match their serialized ID. Their ID set equals the information keys exactly. One other behaviour was excluded. |
| `subareas`, `areas`, `superareas`, `worldmaps` | 590, 70, 10, 42. A case-insensitive dimension word-stem search matched 4 subareas, 5 areas and 1 world map. The island stem matched 13 areas. These are naming proxies, with no attempt to sum overlapping levels. |

**Category joins.** Matched type and role name IDs through the local offset index in `D/I18n/en.bin` in memory. Only category classifications and counts are retained. The item-type join gives hats 387 (16), cloaks 314 (17), shields 134 (82), pets 122 (18), rideable pets 25 (121) and costumes 106 (199). A case-insensitive ceremonial substring matched types 246 to 252, 304 and 324. Their 2,204 rows include 1,401 head, back or shield items, 196 weapon items and 546 pet or mount items. The residual 61 are retained in the total. These counts describe the item catalog and do not imply ownership or compatibility with every body.

### Wakfu | archive evidence and limits

K contains 4,172 JARs. The 114 numbered `bdata/*.jar` files each contain one correspondingly numbered binary table. Their table identities and row schema were unresolved. No encryption conclusion follows from an opaque header. In the separate `bdata/indexes.bdat`, reading a four-byte table ID, two length-prefixed fields and an eight-byte offset per entry consumed all 68,056 bytes. Index 62 has 1,238 distinct IDs and 1,238 challenge flags, all set. This establishes one indexed population only.

| Exact source under K | Count and boundary |
|---|---|
| `gui_jar/gui.jar` under `breeds/characterChoiceIllustrations` | 38 numeric stems form 19 pairs ending in 0 and 1. The group IDs are 1 to 16 and 18 to 20. Both members of each pair have corresponding player animation entries. This is strong roster evidence without a selectability flag. |
| Same JAR under `breeds/creation` | 649 hair and 65 dress members. These are UI resources. No per-class cross-product or dye-channel count inferred. |
| Same JAR under `icons/` | `spells/64` 1,165, `states` 1,370, `items/64` 11,277, `monsterIllustrations` 1,263, `monstersFamily` 119, `bossIllustrations` 197, `areas` 118. These count member paths, including alternate artwork. |
| Same JAR under `icons/` | `achievements` 577 including 209 categories, 113 illustrations and 9 rewards. `craft/illustrations` 14, `craft/passport` 37, `skills` 19, `emotes` 313. |
| `animations/<group>/<group>.jar` | Count only `.anm` members. Players 681, NPCs 1,685, equipment 6,514, pets 447. Actual group spellings are `players`, `npcs`, `equipments`, `pets`. Equipment has 6,560 separate Atlas entries. There is no reliable one-file-per-item rule. |
| `maps/{tplg,env,gfx,light}/*.jar` | Each has the identical 983 numeric stems. Across topology archives there are 33,678 non-manifest members. `maps/paper` adds 103 archive files on a different layer. Counting four presentations of a map as four maps would quadruple the estimate. |
| `i18n/i18n_en.jar` member `texts_en.properties` | Unique keys before the first equals sign, ignoring comments. 145,897 distinct content-prefixed keys, 4,296 quest-prefixed, 112 dungeon-prefixed, 125 craft-prefixed and 4 recipe-prefixed. The quest keys include multiple steps and UI prompts. |
| `scripts/scripts.jar` | Directory entries only. 2,441 scenario, 9,375 animation and 323 emote members under `scenario/`, `anm/`, `emotes/`. No scripts read or executed. |

The binary tables cannot safely be assigned from the numeric translation namespaces by size or ID overlap. Multiple namespaces match the same icons. The archive data cannot settle exact spells per class, item sets, mount species, live dungeon counts, dimensions, island counts or recipe totals.

### Waven | eligibility is a field

| V source | Records and joins |
|---|---|
| `core/data` God and Weapon | 12 gods, 5 with `selectableByUser` true. The other seven are flagged work in progress. Of 79 weapons, 48 are hidden with god key zero. Among the 31 linked to selectable gods, 26 have available and 5 have variant-preview conditions. The available distribution is 6, 5, 5, 5, 5. Count these as weapon paths within the five class roots. |
| Spell, Skill, UnlockableSkill, PassiveModifier | 1,211, 603, 2,888, 73. The nested player-equippable flag selects 528 spells. Their PvP conditions split into 436 available and 92 hidden. There are 92 skills and 148 equipment definitions with nonempty passive-modifier lists. These counts cannot establish a passive total per class. |
| Summoning, Family, Companion | 750, 27, 268. Of the summons, 732 have family links, with 48 distinct referenced numbers but only 18 matching Family IDs. Of the companions, 119 are flagged player-equippable. A dedicated enemy or boss catalog was unresolved. |
| Fight, FightRules, CustomRule, DungeonZone | 881 fights use 447 distinct, resolved map IDs. 102 have custom rules. There are 44 fight-rule definitions, 386 custom rules and 145 dungeon zones. Five fights and one dungeon zone are flagged work in progress. |
| Quest, DailyQuest, Achievement, SubAchievement | 280 quests, 208 daily definitions, 2,649 achievements, 3,464 sub-achievements. A recursive walk of quest definitions gives 3,840 chapter objects with a monster level, split into 2,661 arena and 1,179 dungeon chapters. The latter span 96 quests and reference all 145 dungeon zones. Chapters can repeat across ranks. |
| Equipment, OwnableSet, Resource | All 166 equipment definitions carry the player flag. The 36 generic sets expose exclusions. Without a verified piece-to-bonus relation they cannot be called equipment sets. Resources number 18. No typed profession, recipe or all-items denominator was established. |
| CharacterSkin, CharacterCustomisation, Emote | 2,066 skins, 540 customizations, 1,240 emotes. Of these skins, 164 are flagged work in progress. Pet payloads account for 43 customizations including three flagged work in progress. |
| Map, WorldZone, Nation | 1,133 maps, 24 world zones (19 available, 5 preview). Seven nations reference seven distinct main-island IDs and 13 distinct monster-island IDs. All 13 match world-zone numbers. Distinct ID domains can overlap, so the two island lists are kept separate. |
| `level/definitions` | 1,387 Level and 1,142 ExtendedLevel objects. Keep these separate from gameplay maps. The 16 files each under `level/scenes` and `level/resources` are packaging units. |

### Dofus Retro | Flash catalog

| Exact source under R | Measurement |
|---|---|
| `clips/artworks/breeds/*.swf`, its `slide/` folder and `clips/artworks/symbols/` | 12 direct numeric breed entries, 24 slides forming 12 pairs and 12 symbols. Each paired slide ID has a matching direct sprite SWF. |
| `clips/spells/` | 288 direct SWFs, 286 with numeric stems. `icons/up/` has 675 foregrounds, `icons/back/` has three backgrounds. All 966 spell-folder files are accounted for. |
| `clips/sprites/` | 1,069 direct SWFs, 38 in `chevauchor/` and 12 in `accessories/`. Sprite IDs mix player bodies and other entities. |
| `clips/items/*/*.swf`, `clips/jobs/`, `clips/emotes/` | 6,965 item files, 38 job files and 21 emote folder entries. Numeric item directories classify artwork. They do not prove the number of item definitions. |
| `clips/achievements/` | 249 SWFs split into 81 direct, 147 under `monsters/`, 11 under `categories/` and 10 under `artworks/`. |
| `data/maps/` | All 9,310 SWFs match a numeric ID, underscore, numeric revision and trailing X. The prefix is unique in each case. The marker alone does not establish encryption. No map payload interpretation was required. |

The local map and presentation catalog does not resolve monster families, spell eligibility, gameplay passives, encounters, dimensions, set membership, pets, quest chains, recipes or zone boundaries. No missing value is treated as zero.

## 3. Character construction and color

### Dofus 3 | what six channels actually buy

**Observed.** All 20 `breeds` records have male and female looks whose first numeric field is 1. Their next fields identify 40 distinct default skins, all present among the bodies. Each of the 40 color arrays has exactly six entries. Both `heads` and `bodies` cover the same 40 breed and gender keys. Each record links to one distinct numeric skin within its table. All 774 links resolve to different skin packages. Each decoded skin has one texture reference. That is a count of references per skin, independent of atlas dimensions and runtime material instances.

| Measured population | Total | Channel 1 | Channel 2 | Channel 3 | Channel 4 | Channel 5 | Channel 6 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Default bodies, subset | 40 | 38 | 8 | 40 | 40 | 40 | 38 |
| All bodies | 116 | 110 | 23 | 116 | 116 | 116 | 109 |
| Heads | 658 | 658 | 647 | 269 | 387 | 204 | 312 |

Each channel cell counts a skin once when at least one part key begins with `ColorGray_<number>_` for that channel. The type tree includes part names, symbol IDs, 2D transforms, draw chunks, texture indices, masks, positions, UVs and multiplicative and additive vertex-color fields. Their presence does not identify the shader formula.

**Interpretation.** Channel 1 is strongly associated with skin and face parts. Channel 2 concentrates in heads and hair. For example, 8,015 of 10,162 head keys matching hair-related stems (`cheveu`, `meche`, `natte`, `coiff`, case-insensitive, after the numbered prefix) use channel 2. Channels 3 to 6 recur on clothing pieces and trim. Some hair and limb keys carry other indices. The likely model assigns a palette index to a part and uses its grayscale values for light and shadow. The art retains its shading while a palette changes. The counts support a six-entry color contract with optional use per part. They cannot distinguish CPU recoloring, shader lookup, masks or a combination.

**Combinations.** Head counts per breed and gender are 10, 16 or 18. Body counts are one or three. Summing head count times body count within each matching key gives 1,934 candidate pairings before exclusions. Multiplying the entire catalogs would imply incompatible combinations. All records have the creation flag, yet 38 heads and 38 bodies also carry a payment flag. Creation visibility and entitlement need separate checks. There is no independent haircut count in these head records.

### Visible equipment and attachments

| Observation | Supported interpretation | What remains open |
|---|---|---|
| Across 46 root-1 packages, the exposed-node prefixes `Tete`, `Bassin`, `Cape` and `Bouclier` occur in 46 each, `Chapeau` in 43 and `Arme` in 42. Each match required a following underscore. | A common attachment vocabulary can cover locomotion, combat and body variants. Directional subparts can change in front of and behind the body. | Missing prefixes may use another layer or inherited data. Universal attachment and draw order were never demonstrated. |
| `skinslotsrules` has 986 keys, 21,707 grouped rules and 105,718 nested slot ID and mask pairs. 980 outer keys match local skin numbers. The nested skin ID is zero in every record. | Use the dictionary key for analysis. Masks and part suppression are credible tools for handling hair under hats or collars under cloaks. | Exact mask bit meanings and the resolution order are unknown. |
| 475 items carry the colorable flag, 1,081 have a nonzero appearance field and only 109 have both. Of the 2,204 ceremonial-category items, 324 are colorable. | Appearance, dye permission and combat stats are separate concerns. An appearance ID alone cannot enumerate all visible gear. | A direct socket assignment for every item was not recoverable. |
| `mountbones` has 144 keys and `riderbones` four. 142 and three respectively join to animation-manager bone keys. Every matched mount and rider has idle, walk and run entries. | Paired rider and mount movement is better supported than a single rigid mount prop. | Pet following, saddle alignment and blend synchronization are runtime questions. |

**Wakfu.** Body presentation, hair and dress previews, equipment, pets and player motion have separate directories. Shared filenames across presentation pairs suggest reuse. Independent atlas members also let equipment grow on its own schedule. Neither the number of dye channels nor a rig-binding algorithm follows from that layout.

**Waven.** All 31 class-linked weapons have two default skin fields. All 62 distinct IDs resolve to character skins. Among 2,066 skins, 96 point to 52 distinct, resolved chroma parents. That is direct evidence of a variant relationship. It does not specify texture sharing. The 540 customization payloads split into 94 dialogue, 71 body aura, 59 head aura, 60 foot trail, 59 body trail, 43 pet, 44 companion-spawn, 37 character-spawn, 37 defeat-effect and 36 critical-effect entries. The body, trail and combat presentation can therefore be counted separately. The 17 `core/customizations` packages include 16 boat shards and a haven-island props package. They are a poor proxy for avatar options.

## 4. Animation pipeline and state taxonomy

The tables below give exact technical labels or explicitly marked patterns. They cover the observed action families relevant to play. Custom and numbered variants are grouped. `N` denotes a run of digits, `d` a direction suffix. Counts distinguish semantic bindings, repeated labels and packaged directional entries. They are not frame counts. A folder called Bones alone cannot establish a 3D humanoid skeleton.

### Dofus 3 | named, directional display parts

In `D/Characters/Bones/`, `bones_assets_bonesdatamanager.bundle` contains both `breedsAnimations` and `bonesAnimations`. The latter has 9,017 keys and 38,086 animation rows including one empty name. The former contains 20 breed keys matching the class catalog. Companion files `bones_assets_boneindexdata.bundle` and `bones_assets_bonesanimlabelevents.bundle` describe name-to-file mapping and frame labels.

- Every breed contains 496 shared entries. The intersection and union of the 20 sets of (animation name, file, direction list) both have size 496. This accounts for 9,920 references to 496 combinations, with 495 distinct names. Of the 496, 418 names start with the emote prefix. One name repeats with different binding data. A name-only cache would lose information.
- The 20 dedicated lists total **480 entries** across 40 filenames. They include 351 numbered attacks, 40 combat-stance entries or transitions, 76 exploration-stance entries or transitions and 13 other bindings. Of the 480, 388 list directions (1, 5), 90 list (0, 1, 2, 5, 6), and two list (0, 1, 2, 5, 7). The direction codes do not fix a compass mapping or prove mirroring.
- The dedicated entries have 1,019 sound-event markers across 419 bindings. Marker start frames span 0 to 58. The same schema allows shake, visual effects, playlists and spawned bones. Dedicated visual-effect lists were empty. Other effect paths remain possible. No sound content was inspected.
- Logical bindings and packed files differ. Of 281 distinct shared filename values, 255 resolved by lowercasing the value and testing `bones_assets_bone_<value>.bundle`. Aliases, stale names or different storage could explain the rest. The six common packages below and all 40 numbered breed packages were decoded separately. All 46 report a default rate of 30 and together contain 1,470 animation entries and zero Unity class-74 AnimationClip objects.

| Package suffix after `bones_assets_bone_` | Entries | Exact state examples or patterns |
|---|---:|---|
| `1-movement` | 25 | `AnimMarche_d`, `AnimCourse_d`, `AnimCourse_End_d`, `AnimNageMarche_d`, `AnimNageCourse_d`. Five directions each. |
| `1-static` | 39 | `AnimStatiqueCombat0_d`, `AnimStatiqueExplo0_d`, `AnimMarche_to_AnimStatiqueExplo0_d`, transitions back from swimming and work. |
| `1-static-explo` | 21 | `AnimIdle6_0`, `AnimStatiqueExploN_d`, `AnimStatiqueExplo0_to_AnimStatiqueExploN_d`. |
| `1-combat` | 64 | 56 `AnimAttaqueN_d` entries plus `AnimHit_d`, `AnimMort_d`, `AnimTacle_d`, `AnimVanish_d` in pairs. |
| `1-combat-armes` | 26 | `AnimArmeN_d` for weapon actions. |
| `1-metier` | 12 | `AnimCueillir0_d`, `AnimFaucher_d`, `AnimHache_d`, `AnimPeche_d`, `AnimPioche_d` and entry into fishing. |
| `1-<breed>-combat` | 811 | 24 to 64 per file. 751 match `AnimAttaqueN_d`. Also `AnimPickup_d`, `AnimThrow_d`, `AnimDrop_d`, `AnimHitCarrying_d` and dash start, posing and end phases. |
| `1-<breed>-static` | 472 | 10 to 29 per file. `AnimStatiqueCombatNa_d`, `AnimStatiqueExploNewAgeN_d`, `AnimStatiqueExploRetroN_d` and explicit transitions. |

The broader bone catalog also contains `AnimSpawn`, `AnimStatique_Assis` and teleport start and finish labels. This does not prove a seated state on every class. The gameplay catalogs separately contain 39 `idles` and 327 `emoticons`, 25 of the latter flagged for eight directions. A spell ID need not own an animation. Likewise an emote can need several phases.

**Art reading.** Symbol references, transforms with two planar axes and translation, atlased parts, masking, direction sets and a custom animation array are consistent with a layered 2D character presented in an isometric world. Technical polish can come from art-directed silhouettes per direction, dedicated stops, anticipation and timed effects. No evidence here establishes Blender, a specific authoring tool, a full 3D skeleton or the engine's exact interpolation strategy.

### Wakfu | shared includes and paired spell labels

For each of the 38 numeric choice stems, scanned the matching member in `K/animations/players/players.jar` in memory. Counted distinct ASCII filename references ending in `.anm` followed by a null byte and separate null-terminated `Anim` tokens with 1 to 70 letters, digits, underscores or hyphens after the prefix. Each label counts once per member. These are string occurrences in animation metadata, which may include inactive references.

| Label family | Evidence |
|---|---|
| File reuse | 289 distinct referenced filenames, all present in the archive. 183 referenced by all 38. Of 48 `AnimSort_*` archive files, 47 appear in these references and each of those 47 occurs in two base members. Five further filenames begin with `AnimSortCommun`. |
| Shared movement and combat | 2,730 distinct tokens, 1,670 seen in all 38. All include `AnimStatique`, `AnimMarche`, `AnimCourse`, `AnimCourse-Fin`, `AnimCombat-Entree`, `AnimCombat-Sortie-Win`, `AnimHit`, `AnimMort` and `AnimMort2`. Only two have the exact `AnimStatique-Combat` token. |
| Casting | 687 distinct `AnimSort`-prefixed tokens. 27 appear in all 38, 655 in exactly two. This supports a shared base plus specialized casting vocabulary. The 687 tokens cannot be treated as spell IDs. |
| Mounted movement | `AnimStatique-Mnt1`, `AnimMarche-Mnt1` and `AnimCourse-Mnt1` occur across all 38. The archive has 20 `AnimPlayerMontilier*` files. |
| Work and social | All 38 contain 21 profession and 18 craft tokens in common. Examples include `AnimMetier-Taille-Fin` and `AnimCraft-Cuisine-Debut`, `-Boucle`, `-Fin`. Six `AnimAssis` tokens are shared. 964 of 966 `AnimEmote` tokens are shared, including victory and defeat. |

### Waven | movement phases and event timelines

Across all 16 hexadecimal shards `V/core/characters/0` through `f`, the serialized animation arrays of 2,068 objects contain **42,482 entries** and 1,386 distinct names. The same bundles contain 42,480 TextAssets and 57 Unity AnimationClips. Treating either object type as the semantic animation denominator would be misleading. Default rate fields are 15 on 2,050 objects, 24 on 11, 12 on five, 16 on one and 30 on one. They do not measure display FPS.

| Layer | Exact observations |
|---|---|
| Action labels | Counts of animation-bearing objects containing the exact name include `idle1` 1,947, `idle5` 1,732, `run1` 1,708, `run5` 1,707, `attack1` 1,675, `hit1` 1,801 and `rangedattack1` 155. |
| Transitions and variants | `dashantic1`, `dash1`, `dashturn31`, `dashzig75`, `run_idle1`, `idle_run1`, `custom_idle_a1`, `custom_clic_a1`. The run-to-idle label occurs on 1,617 objects versus 461 for idle-to-run. |
| Timeline dictionary | 15,352 keys across objects, 507 distinct. All 16 keys outside the custom prefix are `ally_activation`, `attack`, `dash`, `dashantic`, `dashturn`, `dashzig`, `death`, `detection`, `hit`, `idle`, `idle-to-run`, `opponent_activation`, `rangedattack`, `run`, `run-to-idle`, `spawn`. |
| Separate responsibilities | Death appears as 1,800 timeline keys and spawn as 1,754. No animation-array name contained the death stem. There was no general cast, sit, mount or harvest key in the 16-key set. A missing label cannot establish a missing action. |

The attached graphics schema references atlases, vertices, UVs, triangles and animation asset references. Explicit dash anticipation, turn and zig phases make changes of direction legible. A brief anticipation can signal who will act, while the actual tile change remains quick. Playback timing was outside the measurement.

**Retro control case.** Scanning SWF ExportAssets tag 56 names, including nested sprite tags, in the 24 numeric class sprite files gives 160 distinct symbols and 122 shared by every file. The intersection contains `static`, `walk` and `run` each with B, F, L, R and S suffixes. `hit`, `die` and `bonus` have L and R. It also includes 25 numbered action pairs, 20 emote pairs, five static-emote pairs and a linking symbol. Several exported names could share a motion. The sample deliberately excludes arbitrary creature sprites.

## 5. Combat depth, monster behavior and class balance

### What the client data can support

| System | Measured structure | Design consequence |
|---|---|---|
| Dofus class identity | Every breed has eight ordered role records with a role ID, value, order and description reference. The 160 values span 0 to 12. Positive entries per breed range from five to eight. Complexity levels 1 through 5 have 4, 5, 4, 4, 3 breeds respectively. | A role profile can describe a hybrid. Breadth alone is a poor measure of strength. Keep a separate learning-difficulty axis. |
| Dofus spell economics | Restrict `spelllevels` to the 440 IDs in `breedSpellsId`. There are 1,220 rows across grades 1, 2 and 3 (440, 440, 340). AP costs 1 through 5 occur 81, 401, 565, 157 and 16 times. 352 rows have a positive minimum interval, 885 a nonzero per-turn cap and 217 a nonempty state criterion. | 966 of 1,220 rows cost 2 or 3 AP. Grade repetitions weight this distribution. Range, targeting, repetition and state gates are separate tuning controls. |
| Dofus effects and states | Ordinary effect lists on those rows use 165 action IDs. Effect records distinguish targets, masks, duration, trigger, delay, zone and element. The element byte is 255 on 4,445 entries, so treating every effect as elemental damage would distort the mix. | Separate effect operation, applicability, timing and scaling. Preserve the difference between state and visual effect. |
| Dofus restrictions | Among 6,574 state rows, 5 prevent casting, 23 prevent movement by others, 25 prevent pushing, 19 prevent switching places, 9 prevent healing, 14 mark melee invulnerability and 15 mark ranged invulnerability. Flags can overlap. | A status can veto one kind of movement or damage without disabling the whole turn. Explain that restriction in targeting previews. |
| Dofus monsters | 4,817 of 5,205 monsters have spell links. Of 7,934 distinct linked IDs, 7,925 resolve. 4,248 rows have a nonzero aggression-zone field. Fields also cover aggression level differences, immunity criteria and delay. Grades include AP, MP, HP, initiative, tackle, evade, summon cap, starting spell and push damage. | Separate world engagement, encounter loadout and turn choice. An aggression radius says little about what a monster chooses in combat. |
| Wakfu role and stat surfaces | 46 filenames under `K/gui_jar/gui.jar` in `miscellaneous/characteristics` distinguish AP, MP, WP, range, tackle, dodge, armor given and received, healing, back attacks, berserk, single-target, area, indirect, melee and ranged damage. Build and tutorial keys distinguish passive slots. | Build identity has several independent axes. A tank can deny space or protect allies. A healer can invest in prevention or recovery. Icon names alone establish no damage formula or AI policy. |
| Waven target selection | Of 1,211 spells, 987 have one-target definitions, 169 two-target and 55 conditional. 412 have nonempty tags spanning 26 numeric values. 598 have gauge changes, 468 permit critical hits and 73 are ephemeral. Selector and filter types include line-of-movement clearance, armor and elemental conditions. | Surface selection count, preview conditions and resource changes directly on the card. Do not equate tags with distinct schools or effects. |
| Waven unit behavior | 750 summoning definitions include action type, movement, range, life, action value, critical and scaling fields. 111 specify action range and 25 specify custom action targets. Companion costs include 178 element-point cost objects. | A small action vocabulary can support varied units through targeting and payment rules. These rows cannot establish enemy priorities. |

**Role translation.** Dofus role IDs 1 to 8, classified by the local name index, correspond broadly to weakening, tanking, protection, healing, damage, positioning, summoning and strengthening. Positive values appear on 20, 13, 15, 14, 20, 20, 20 and 19 breeds respectively. Weakening overlaps only part of the requested Entrave pillar. AP or MP denial, locking and movement vetoes deserve separate tests. Protection remains visible alongside tanking. The seven pillars below are an analytical framework for Solvane. An identical seven-role enum across the three products was never established.

**Elements and variants.** Dofus monster grades distinguish earth, fire, water, air and neutral offense and mitigation, including flat and percentage reductions. Wakfu has four named elemental damage and resistance pairs plus a light damage icon. Waven has four PrimaryElement rows with IDs 1 to 4. Each of those IDs occurs on exactly 86 player-equippable spells. The other 184 use ID 6 and match the union of 60 class unlocks and 124 weapon unlocks. This is a useful split between widely distributed options and identity-specific choices. The numeric ID alone provides no name for that fifth group.

**Waven costs.** All 31 class-linked weapon paths, previews included, specify a constant six player AP. In the 184 linked spells, 145 use a constant AP value, 34 use one of two PvM/PvP-dependent value types and five use a sum. The target distribution is 156 single, 10 double and 18 conditional. The data supports separate mode tuning. It cannot establish effective damage per AP without resolved targets, side effects, resource generation, resistances and server rules.

**AI limit.** No server turn evaluator, pathfinding heuristic, aggro order, probability, win rate or boss script was observed. In particular, a monster's spell list does not demonstrate kiting, focus fire or ally rescue. The following policies are original proposals that can be tested against explicit board positions.

## 6. Solvane implementation blueprint

### Start with the existing roster

This comparison uses the supplied Solvane baseline. No implementation audit was performed. The comparisons use the existing roster and inventory as stated in the brief. Counts in the final column are proposed production targets, subject to measured costs.

| System | Solvane today | Useful scale comparison | First expansion |
|---|---:|---|---|
| Orders | 6 | Dofus has 20 breed records. Waven exposes 5 selectable class roots with 26 available weapon paths. | Keep 6. Give each a primary role, a supporting role and one visible vulnerability. |
| Spells | 24 | Four per Order versus 22 choice slots per Dofus breed. Waven has 12 class and 4 weapon unlocks per linked path, alongside shared spells. | Add two alternatives per Order for 36 authored spells. Two binary choices yield four possible four-slot loadouts per Order before restrictions. |
| Monster types | 4 | Dofus has 274 race records. Waven uses family, action and target metadata. | First give the four distinct behavior tests. Then build 3 families of 4, reusing the original four where they fit. Boss variants count separately in production estimates. |
| Regions | 3 | World zones, tile maps and regions are different units. Dofus reuses a map catalog. Waven repeatedly references dungeon zones. | Keep 3. Give each one three-room route and one three-step quest. Budget nine rooms, three boss variants and nine objective steps. |
| Equipment | 12 | Dofus separates item, set, appearance and colorability. Waven separates weapon identity and character skin. | Validate all 12 pieces. Author three four-piece sets if slot compatibility allows, with two-piece and four-piece thresholds. |
| Charms | 6 | Passive definitions, modifiers and ceremonial skins solve different problems. | Keep 6. Give each a testable trigger, a limit and a preview. No hidden stat changes from cosmetic swaps. |

### A. Original Blender character kit

1. **Freeze the deformation contract.** Author one neutral rest pose, a stable bone hierarchy, named left and right limbs, root and pelvis, spine, head, hands, feet and optional cloak chain. Keep control bones and authoring constraints in Blender. Export only deformation bones and required anchors. Record units, forward axis, bind matrices, joint order and rig revision. Use the same joint schema for two pilot body proportions independent of Order and presentation.
2. **Make sockets explicit.** Head and hair deform with the head. Hats use a crown anchor and a hair coverage mask. Cloaks use upper-back attachment plus a short weighted chain. Shields bind to the off-hand forearm. Weapons use a grip and optional second-hand target. A sheath gets a separate rest socket. Each piece declares coverage, permitted body revisions, dye zones and conflicts. Keep a clipped-hair substitute for tall hats. Resolve visibility before batching.
3. **Separate appearance from inventory.** Render an approved cosmetic override in a compatible slot, otherwise the equipped visual, then the base body. The server validates ownership, slot and conflicts. Only equipped gameplay IDs contribute stats and set thresholds. A pet is a separate follower with a leash and idle offset. A mount owns the saddle frame. Sync the seated rider to stride phase and solve hands and feet against authored targets. Test boarding, turning, dismount and a missing mount asset.
4. **Retarget offline.** Bake constraints onto the neutral skeleton. Transfer rotations in rest-pose space, correct pelvis height and stride for each body, then rebake foot locks and grip targets. Start from the shared clip. Add an Order-specific upper-body pose or a short timing override only where silhouettes collide. Keep root motion in place. The simulation owns tile transitions.
5. **Validate in a turntable contact sheet.** Check front, back, both sides and four diagonals at gameplay zoom, including crouch, recoil, overhead cast, shield raise and seated poses. Compare hand-to-grip drift, foot sliding, head clipping, cape intersections and left-right readability. Reject broken bind poses, wrong joint order and missing sockets during content compilation.

### B. Six dyes without six texture sets

Start with skin, hair, cloth primary and cloth secondary. Reserve indices 5 and 6 for trim and accent from day one. Index 0 preserves authored color. Use an integer per vertex on hard-separated panels or a single linear-data mask for curved boundaries. A practical mask stores a zone ID in red and coverage in green. Sample the ID without interpolation and generate category-preserving mip levels. Smooth only the coverage. Split vertices at material boundaries if using vertex IDs.

Store an original shaded neutral base and a per-instance six-color palette. In linear light, keep the shadow pattern by multiplying neutral luminance by the selected dye and an authored gain. Blend the base toward that result using coverage. Keep linework, eyes, metal highlights and emissive details in an undyed layer. Clamp extreme values and check dark skin, white cloth and saturated team colors under three lighting conditions. Preserve tactical team cues through silhouette and an independent marker.

With eight choices per channel, four channels yield 4,096 palette tuples and six yield 262,144. A six-entry RGBA8 palette has 24 raw bytes before GPU alignment. This count excludes masks, geometry, material state and draw calls. Invisible zones reduce the number of visually distinct looks. Cache models by rig, body and visible parts, with palette data supplied per instance. Changing a dye should upload only palette data and leave geometry, texture requests and stat hashes unchanged.

### C. Animation budget and browser delivery

| Authoring unit | Pilot budget | Acceptance condition |
|---|---|---|
| Shared humanoid actions | 18 clips covering world and combat idle, walk, run, stop, turn, dash, melee, ranged, channel, release, hit, stagger, fall, rise, sit, gather and greet | Every Order and both pilot proportions can play every action. Use held frames for seated and downed loops. |
| Identity | One stance and one cast accent per Order, 12 additions | A blinded observer can distinguish Order and action at normal camera distance without reading text. |
| Mount pilot | Rider sit and mount idle, walk and run, four more clips | Defer until foot-based play passes. A moving seat stays attached, with deterministic snap-back after correction. |
| Effects | Separate start, contact, release, recovery, trail and sound markers | A missing optional effect never stalls a turn. Critical telegraphs are present in the base pack. |

The initial library has 30 source clips before mount work. Two bodies by six Orders by 18 shared actions by eight camera views create 1,728 review cases, with gear combinations tested separately. Generate the views from the original rig. Reserve hand-authored direction overrides for foreshortening and asymmetric grips. Mirror only after checking handedness, markings, shield side and weapon arcs.

**Timing experiment.** Try a 100 ms anticipation, 70 ms travel to contact and 150 ms recovery for a light strike. Show target confirmation immediately. Let movement recover into locomotion. Use a longer anticipation for heavy or displacement attacks. Gameplay applies at the authoritative tick even if playback skips frames. Present each cue once per action sequence and marker ID, discard superseded cues on correction and skip expired windups for late snapshots. Reduced-motion mode removes camera impulses while retaining danger tiles and impact timing.

**Delivery experiment.** Export original geometry and clips through a versioned offline build. Strip editor data, check duplicate tracks, quantize only within pose-error tolerances and atlas materials shared by a visible outfit. Keep camera-facing detail in the silhouette. Start with one visible hero rig, the four local enemies and essential effects. Stream distant Orders, emotes, alternate outfits and mounts after control is available. Pack by dependency and play frequency. Avoid fetching a separate network file for every tiny cosmetic.

Use provisional targets of 3 MiB compressed for the incremental first-fight art pack, 128 MiB of resident character textures and buffers, and 2 ms of character animation CPU time at the 95th percentile for 24 visible actors on a named reference laptop. Measure an integrated-GPU laptop and a lower-end mobile device separately. These budgets still need profiling. Log cold transfer, decode peak, GPU residency, draw calls, frame percentiles and first controllable turn. Reduce distant update frequency and cosmetic complexity before dropping essential telegraphs. Keep the existing WASM size ratchet independent of streamed art.

### D. Deterministic content registries

Use an offline compiler to resolve authored tables to stable typed IDs, validated integer values and sorted, versioned data. Generate an immutable simulation catalog and a separate visual manifest joined by stable IDs. Do all file access and deserialization requiring extra dependencies outside the pure simulation. Pass the validated catalog into both worlds at startup. The following names describe proposed records. Before accepting a catalog, reject duplicate IDs, dangling links and missing English, French, Spanish, Portuguese or Japanese keys. Keep display text in locale resources.

| Record | Minimum fields | Build-time or replay invariant |
|---|---|---|
| Order and spell | Role weights, slot, alternative group, AP and resource costs, min/max range, line of sight, area, target filters, per-turn cap, cooldown, ordered effect IDs | Alternatives are exclusive. Targets, landing tiles and costs are calculated by the same rule functions as execution. |
| Effect and status | Operation, element, magnitude, trigger, duration unit, stacking key, cap, immunity tags, dispel priority | Resolve triggers in a declared order with a bounded chain length. Cover push immunity, healing prevention, ties and simultaneous defeat. |
| Monster and grade | Family, level band, stat template, resistances, spell IDs, AI archetype and encounter tags | No unresolved spell or grade. A change to a cosmetic cannot affect initiative or resource totals. |
| AI archetype | Candidate action types, legal-target rules, preferred distance, integer weights, phase overrides and fallback | Use stable candidate ordering. A no-target case always returns a legal wait or reposition. |
| Dungeon and encounter | Region, room graph, map, entry and exit, spawn cells, group budget, boss phases, telegraph and reward IDs | Reachable exit, legal spawn positions, bounded transitions, phase trigger fires once and rewards are idempotent. |
| Quest and recipe | Prerequisite IDs, event predicates, objective counters, reward keys, job, input quantities and output ID | Detect unintended cycles and unreachable objectives. Apply inventory changes and quest credit once per authoritative event. |
| Equipment, set and charm | Slot, modifier IDs, set ID, thresholds, charm trigger and limit, appearance handle | No duplicate piece credit. Recompute set effects from equipped IDs. Reject impossible thresholds and circular modifier chains. |
| Appearance, client manifest | Rig revision, compatible body, socket, coverage bits, palette use, animation overrides and fallback handles | Every required action resolves, every slot has a safe fallback, all locale keys exist and gameplay records remain asset-free. |

**Project boundaries.** Keep ID newtypes, coordinates and fixed-point domain values in `kernel` with zero Bevy or IO. Keep scalar math in dependency-free `sim-math` and require Kani and Anneal-compatible proofs for new functions. `sim-core` uses only `bevy_ecs`, `kernel` and `sim-math`. Use integer scoring, stable iteration and an explicit deterministic seed for any sanctioned encounter variation. No wall clock, unseeded randomness, network stack or renderer enters simulation.

The web client submits typed `proto::ClientIntent` choices. The zone server validates version, turn, ownership, AP, range and collision against its in-memory room. It selects authoritative AI actions, commits results and emits interest-filtered `proto::ServerSnapshot` data. On reconnect, restore the current state and action sequence and skip expired cosmetic frames. Keep the client and zone crates mutually independent. A catalog version mismatch should prevent prediction until matching data is loaded. Visual fallbacks can still display a neutral silhouette.

### E. Make four enemies teach seven roles

Use the original four types as a first behavioral test set. Evaluate reachable cells and legal actions with shared targeting rules. Give each candidate a signed integer score for expected damage, prevented loss, healing without overheal, objective pressure, displacement and future resource value. Subtract exposure, friendly fire, wasted distance and scarce-resource cost. Use consistent units and a bounded search. Resolve ties by action ID, target ID and grid coordinate. Record the winning components in development traces.

| Proposed profile | Board fixture and expected choice | Player response |
|---|---|---|
| Pursuer | An injured target behind a blocker competes with a reachable target. Refuse an illegal strike and close along a safe lane. | Tank by intercepting or use placement to break the approach. |
| Skirmisher | A shot is legal from two cells. Prefer the cell outside tackle range unless the objective requires staying. | Entrave removes the retreat lane. A summon can occupy it. |
| Protector | A vulnerable ally faces lethal damage. Prefer prevention when it saves the ally, then return to pressure. | Switch targets, separate the pair or time burst damage after the shield. |
| Controller | A push can move an opponent off an objective. Avoid immune targets and friendly hazards. Telegraph the next area before committing. | Reposition, cleanse a restriction, heal or buff an ally through the threatened turn. |

For a first boss variant, reuse one profile and add a single phase at half life. Telegraph a lane one turn early, permit displacement to redirect the attack, then expose the boss for one turn. Test threshold crossing by several simultaneous hits, immunity, occupied landing cells, defeat before release and reconnection mid-warning. Give the other two regions different objectives before adding more status types.

**Balance review.** On fixed boards, compare damage after mitigation per AP, damage prevented, effective healing, safe tiles gained, enemy actions denied, summon turns contributing and extra allied output from buffs. Charge repeated effects for setup and cooldown turns. Compare equal equipment budgets and vary start distance, cover, resistance and initiative. Run mirrored seeds and store outcomes by Order, loadout and encounter. A high win rate warrants reviewing the specific board and action trace before adjusting a global coefficient.

### F. Delivery gates

1. **Prove one vertical slice.** One rig, two bodies, one Order, one hat that suppresses hair, one back item, two enemies and one route. Test palette changes without texture churn and replay identical inputs on client and server. Stop expanding if the weapon misses the hand or a telegraph misses the authoritative outcome.
2. **Prove reuse.** Bind all six Orders, 24 existing spells, four enemies, 12 pieces and six charms. Check all 1,728 base views, then pairwise coverage across high-risk slots and poses. Record render and network budgets before increasing unique assets.
3. **Prove depth.** Introduce the 12 alternatives, family variants, three routes and set thresholds in small batches. Require deterministic replay hashes, legal AI choices, no duplicate rewards and complete EN, FR, ES, PT and JA keys. Measure first-fight download separately from the executable.
4. **Only then expand production.** A future implementation needs a typed architecture decision, tracked work and actual receipts for `just pr-ready`, `just check`, `just verify-formal` and `just wasm-build`. Respect the 85-line limit, production error-handling rules and existing ratchets. Browser and GPU acceptance belongs to that future implementation. The only deliverable here is this design study.

## 7. Verification receipt and residual risk

A separate read-only `python3 -B` assertion pass rechecked keyed totals and value lengths, six-entry color arrays, two-option breed groups, matching customization groups, Waven definition totals and Wakfu icon counts. It exited successfully. Its output follows.

```text
D3 roots OK | breed pairs 440 | body/head groups 40 | gross compatible-key pairs 1934
Waven definitions 67 types | equipable spells 528 | selectable 5
Wakfu GUI OK | choice 38 | player ANM 681
Retro map IDs 9310 | item SWFs 6965
```

The independent map-object comparison found 15,686 matching IDs with zero differences in either direction. The main uncertainties are live availability, opaque table identities, the exact runtime color and blend operations, and server-side behavior. The proposed Solvane budgets, action scores and visual tests require implementation evidence. No build, formal gate or live game test was run for this report.
