# ADR-0027 | Full paperdoll, rarities, relics and regional panoplies

- **Status** Proposed implementation contract. No runtime or save was changed by this decision.
- **Date** 2026-12-20
- **Scope** Solvane Act I, hero levels 1 to 45. Equipment rules version 2, catalog revision `act1.27.1`.
- **Evidence** [Local REA study](../design/ANKAMA_ITEMS_RARITIES_AND_PANOPLIES_REA_STUDY.md). Balance numbers below are Solvane design choices.
- **Extends** [Direction B](ADR-0017-midnight-teal-bottom-console-and-slotted-workspace.md), [DB authority](ADR-0018-ithare-db-reactor-inventory-and-authoritative-stats.md), [workshops and dungeons](ADR-0025-act1-dungeons-professions-and-set-bonuses.md) and [Elemental Ways](ADR-0026-tactical-arenas-group-fights-elemental-ways-and-12-spell-kits.md).

## Decision

Wear twelve item IDs. Render four model choices. Give each family a reliable two-piece benefit, then let the player choose depth or a second set. A level 25 tank can wear the Vanguard hammer, finish Vanguard with a charm and wear both Bell chase items. Switching to a shield costs the hammer, preserves the five-piece bonus with the buckler and opens a different main hand. Show that exchange before confirmation.

This replaces the four-item authority in `auth/src/items.rs`, `auth/src/stats.rs`, `kernel/src/gear.rs`, `server-db/src/{repository,gameplay,sets}.rs` and `server-zone/src/auth_http.rs`. Paths here are under `crates/`. Preserve the existing text keys, fixed model indices, first four slot numbers and workshop output codes. Model indices already repeat across sockets and will repeat inside a socket. Never recover gameplay identity from a visual after migration.

## 1. Kernel types and screen geometry

~~~rust
#[repr(u8)]
pub enum EquipSlot {
    Head = 0, MainHand = 1, Offhand = 2, Cloak = 3,
    Amulet = 4, Breastplate = 5, Belt = 6, Boots = 7,
    Ring1 = 8, Ring2 = 9, Charm = 10, Companion = 11,
}
#[repr(u8)]
pub enum Rarity {
    Common = 0, Uncommon = 1, Rare = 2, Mythic = 3,
    Legendary = 4, Epic = 5, Relic = 6,
}
#[repr(u8)]
pub enum Hands { None = 0, One = 1, Two = 2 }
pub type Worn = [Option<GearId>; 12];
pub struct GearRule {
    pub id: GearId, pub slot_mask: u16, pub hands: Hands,
    pub rarity: Rarity, pub level: u8, pub piece: u8,
    pub set: Option<u8>, pub passive: u8,
}
~~~

Reuse `kernel::GearId(pub u8)`. Add Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd to the enums. Implement checked integer conversions and `EquipSlot::ALL` in discriminant order. Re-export from auth. No native struct layout on the wire, unchecked casts, Bevy or IO in kernel. Use numeric codes in the server rule table. Text keys, locale resources, drop tables, serialization and catalogs stay server-side. The pure reducer consumes typed inputs without a DB or clock.

| Byte | JSON key | Slot mask | Weight | Mount |
|---:|---|---:|---:|---|
| 0 | `head` | 1 | 100 | Head |
| 1 | `main_hand` | 2 | 100 for Main1, 180 for Main2 | Weapon |
| 2 | `offhand` | 4 | 80 | Secondary |
| 3 | `cloak` | 8 | 90 | Back |
| 4 | `amulet` | 16 | 80 | None |
| 5 | `breastplate` | 32 | 120 | None |
| 6 | `belt` | 64 | 80 | None |
| 7 | `boots` | 128 | 90 | None |
| 8 | `ring1` | 256 | 60 | None |
| 9 | `ring2` | 512 | 60 | None |
| 10 | `charm` | 1024 | 70 | None |
| 11 | `companion` | 2048 | 0 | Reserved pet or mount |

Both ring targets accept every Ring definition, mask 768. `weapon` remains an input alias for `main_hand`. Only Main1 and Main2 have hand values 1 and 2. Shields, foci and every other slot have 0. Crescent Blades occupy one hand despite their name. Companion stays visible, locked and empty for Act I. No item or AI companion supplies stats there. Charm holds one physical shard or emblem. Keep `character_charms`, the Initiate Charm, story impressions and permanent unlocks separate and applied once.

### Direction B at 1440x900 CSS pixels

Keep `#paperdoll` as outfit, bag and comparison. Place the two rails **inside** `#outfit` around the live hero. Replace the old four `nth-child` placements with explicit coordinates. Order from top to bottom is also keyboard order within each rail.

| Row | Left | Middle | Right |
|---:|---|---|---|
| 1 | Head | Live | Amulet |
| 2 | Cloak | rotating | Breastplate |
| 3 | MainHand | hero | Offhand |
| 4 | Ring1 | spans | Ring2 |
| 5 | Belt | all | Boots |
| 6 | Charm | rows | Companion |

* Centre a border-box 1060 x 676 at (190,112), 2 px border and 16 px padding. Available 1024 x 640. Heading 48, gap 12, body 580. Outer columns 352 + 16 + 376 + 16 + 264 = 1024. Set zero minimum sizes. Bag and comparison scroll internally. No dialog scrollbar at this size.
* Outfit stacks identity 52, stage 408, summary 48 and customization 36 with three 12 px gaps = 580. Stage width 8 + 56 + 8 + 208 + 8 + 56 + 8 = 352. Height 16 + 6 x 56 + 5 x 8 + 16 = 408. Hero viewport 208 x 376, fit the full rotating bounding sphere including hands with an 8 px inner margin. Use the existing preview, pointer drag and focused Left/Right rotation, 15 degrees per key press. Preserve angle through swaps.
* Each 56 px icon is a single button with inset focus ring, grade numeral, accessible localized slot, item and state. No inline item labels or separate remove row. Move remove and explicit Ring1/Ring2 targets to comparison, support Delete on focused occupied slots. Clamp popovers inside the viewport. A locked hand announces the weapon and how to unlock it. Keep a focused explanation for Companion.
* `C` opens equipment, `I` opens the bag. Show before/after totals, caps, displaced gear, counts and next bonus. Require one confirmation for displacement. A locked offhand offers a switch to an owned Main1 or an empty hand first. At narrower widths keep the rails together and tab the other panes. The arithmetic is a layout budget. Browser verification remains a release gate.

## 2. Deterministic power and limits

| Code | Rarity | Token | Color | Factor | Limit per wearer |
|---:|---|---|---|---:|---|
| 0 | Common | Ivory | `#d8d5c8` | 100 | Slot rules |
| 1 | Uncommon | Emerald | `#3ad29f` | 110 | Slot rules |
| 2 | Rare | Sapphire | `#4ea8ff` | 120 | Slot rules |
| 3 | Mythic | Amber | `#f59e0b` | 130 | Slot rules |
| 4 | Legendary | Imperial Gold | `#fbbf24` | 140 | Slot rules |
| 5 | Epic | Crimson | `#f43f5e` | 155 | 1 |
| 6 | Relic | Violet-Gold | `#c084fc` | 170 | 1 |

Equip one Epic **and** one Relic if sockets permit. Neither is required to activate a set. No duplicates of the same text ID anywhere, including both ring positions even if quantity is two. Count caps on the final state. A same-slot replacement may trade one Relic for another. Rune Pack changes from historical Epic to Legendary. Never reinterpret the old four-grade ordinal as v2.

~~~text
base = 7 + (item_level - 1) / 3
B = base * factor[rarity] * slot_weight / 10000
ordinary = B - reserve
primary = (3 * ordinary + 4) / 5
secondary = ordinary - primary
~~~

All arithmetic above is checked u32 with floor division. Reject level outside 1..45, invalid rarity, weight mismatch, reserve underflow or an unknown profile. Maximum numerator 642,600. Default reserve zero. In profile order each H unit gives 3 max HP, L gives 1 Lock, D gives 1 Dodge and S, T, G, R give one mastery point in Solar, Tide, Gale, Root respectively. All other item contributions are zero. No random suffixes, hidden level scaling, rolled percentages or implicit armor. Set additions and the four signatures below are separate. `00` is valid only on the disabled zero-budget preview.

At level 25 a weight-100 item has B = 15, 16, 18, 19, 21, 23, 25 by grade. Bell Hammer at level 22 has base 14, B 32, +20 Root and +12 Solar. Equal-level Mythic Main1 plus Offhand gives 18 + 14 = 32. In general rounding may give Main2 one extra unit. It still supplies one member. The higher hand budget buys back the missing slot, never a second passive.

## 3. Act I registry

Each row defines code, group, immutable inventory ID, English display, slot, minimum hero level, rarity, visual piece, stat profile and **pre-reserve** budget. Leading zeros are decimal display only. For visible slots reuse the stated existing model in that socket. Other slots must use model 0. Ring has two targets. Rows with `+` have a source group but zero membership. Kit and future also have no set. There are 36 ordinary set definitions, four chases, four starter definitions and one disabled preview.

| Code | Group | Item ID | Display | Slot | Lv | R | Model | Pair | B |
|---:|---|---|---|---|---:|---:|---:|---|---:|
| 21 | meadow | `helm_thistledown` | Thistledown Cap | Head | 1 | 0 | 1 | HG | 7 |
| 22 | meadow | `boots_hopstep` | Hopstep Boots | Boots | 2 | 0 | 0 | DG | 6 |
| 23 | meadow | `belt_pollen` | Pollen Sash | Belt | 4 | 1 | 0 | HS | 7 |
| 24 | meadow | `ring_first_chime` | First Chime | Ring | 6 | 1 | 0 | GS | 5 |
| 10 | initiate | `helm_sun_crest` | Helm Sun Crest | Head | 5 | 1 | 1 | SH | 8 |
| 09 | initiate | `weapon_crescent_blades` | Crescent Blades | Main1 | 7 | 1 | 3 | SG | 9 |
| 02 | initiate | `cloak_warden_cape` | Warden Cape | Cloak | 8 | 2 | 1 | HS | 9 |
| 25 | initiate | `boots_dawnbreak` | Dawnbreak Boots | Boots | 10 | 2 | 0 | SD | 10 |
| 07 | artisan | `helm_astral_crown` | Astral Crown | Head | 8 | 2 | 2 | TD | 10 |
| 15 | artisan | `offhand_spirit_orb` | Spirit Orb | Offhand | 10 | 2 | 3 | TR | 9 |
| 12 | artisan | `cloak_guild_mantle` | Guild Mantle | Cloak | 12 | 2 | 2 | HT | 10 |
| 26 | artisan | `amulet_sun_dew` | Sun-Dew Amulet | Amulet | 14 | 2 | 0 | TG | 10 |
| 27 | hollow | `belt_crypt` | Crypt Belt | Belt | 10 | 2 | 0 | LH | 9 |
| 28 | hollow | `ring_echo` | Echo Ring | Ring | 11 | 2 | 0 | GT | 7 |
| 29 | hollow | `boots_mender` | Mender Boots | Boots | 13 | 3 | 0 | DT | 12 |
| 30 | hollow | `plate_resonance` | Resonance Breastplate | Breastplate | 15 | 3 | 0 | HL | 17 |
| 03 | vanguard | `helm_ranger_hood` | Ranger Hood | Head | 15 | 2 | 3 | RL | 13 |
| 08 | vanguard | `weapon_bell_hammer` | Bell Hammer | Main2 | 22 | 3 | 1 | RS | 32 |
| 14 | vanguard | `offhand_sun_buckler` | Sun Buckler | Offhand | 18 | 2 | 2 | HL | 11 |
| 31 | vanguard | `belt_vanguard` | Vanguard Belt | Belt | 16 | 2 | 0 | LR | 11 |
| 32 | vanguard | `boots_vanguard` | Vanguard Greaves | Boots | 19 | 3 | 0 | HR | 15 |
| 33 | vanguard | `charm_watch_knot` | Watch Knot | Charm | 21 | 3 | 0 | RL | 11 |
| 04 | bell | `weapon_astral_staff` | Astral Staff | Main1 | 20 | 3 | 2 | GT | 16 |
| 05 | bell | `offhand_aegis_tower` | Aegis Tower | Offhand | 21 | 3 | 1 | HL | 13 |
| 13 | bell | `cloak_rune_pack` | Rune Pack | Cloak | 23 | 4 | 3 | DG | 17 |
| 34 | bell | `plate_carillon` | Carillon Breastplate | Breastplate | 25 | 4 | 0 | HG | 25 |
| 35 | bell+ | `amulet_unrung_heart` | Heart of the Unrung Bell | Amulet | 25 | 6 | 0 | SH | 20 |
| 36 | bell+ | `ring_stillness` | Clapper-Ring of Stillness | Ring | 24 | 5 | 0 | GD | 13 |
| 37 | tide | `weapon_eddy_crook` | Eddy Crook | Main1 | 25 | 2 | 2 | TG | 18 |
| 38 | tide | `boots_salt_skip` | Salt-Skip Boots | Boots | 27 | 3 | 0 | DG | 17 |
| 39 | tide | `ring_foam_seal` | Foam Seal | Ring | 29 | 3 | 0 | TD | 12 |
| 40 | tide | `ring_ebb_loop` | Ebb Loop | Ring | 32 | 4 | 0 | GT | 14 |
| 41 | tide | `cloak_wake_silk` | Wake Silk | Cloak | 35 | 4 | 2 | TH | 22 |
| 42 | root | `helm_amber_bough` | Amber Bough | Head | 35 | 3 | 3 | RH | 23 |
| 43 | root | `plate_heartwood` | Heartwood Cuirass | Breastplate | 37 | 3 | 0 | HL | 29 |
| 44 | root | `belt_sun_graft` | Sun-Graft Belt | Belt | 40 | 4 | 0 | SR | 22 |
| 45 | root | `weapon_canopy_maul` | Canopy Maul | Main2 | 43 | 4 | 1 | RS | 52 |
| 46 | root | `charm_resonance_shard` | Resonance Shard | Charm | 45 | 4 | 0 | RL | 20 |
| 47 | tide+ | `charm_tideglass` | Tideglass Prism | Charm | 35 | 6 | 0 | TG | 21 |
| 48 | root+ | `offhand_bark_sun` | Bark Sun | Offhand | 45 | 5 | 1 | RL | 26 |
| 58 | kit | `weapon_practice_mallet` | Practice Mallet | Main2 | 1 | 0 | 1 | HS | 12 |
| 59 | kit | `weapon_reed_rod` | Reed Rod | Main1 | 1 | 0 | 2 | TH | 7 |
| 60 | kit | `weapon_ferry_knife` | Ferry Knife | Main1 | 1 | 0 | 3 | GD | 7 |
| 61 | kit | `offhand_pier_board` | Pier Board | Offhand | 1 | 0 | 2 | HL | 5 |
| 49 | future | `companion_lantern_moth` | Lantern Moth | Companion | 1 | 0 | 0 | 00 | 0 |

**New characters.** The server grants 21, 58, 59, 60 and 61 once each. Default wear 21 and the practice weapon matching the class default weapon model (1/2/3 maps to 58/59/60). Equip 61 only with 59 or 60. All other slots start empty. Allow a creation preset to omit or substitute from that kit subject to the same rules. A legacy creation preview conveys weapon preference only, never inventory entitlement. Update the server kit whitelist and creation preview together. Existing characters retain their inventory and receive no kit grant. Spells remain usable without a weapon.


## 4. Panoplies and signatures

Use set indices 0..7 in the order below. Group is the short key in the registry. The stable public ID is in the second column. The first four indices stay in their current order. Replace fixed triplets with slices and `SetView.pieces` with `[u8; 8]`. Every ordinary member contributes exactly one to its own set. Count by item ID after validation. A code can belong to at most one set. No credit from inventory, alternate looks, permanent unlocks, chase items, pets or a blocked slot.

| Index and group | ID and name | Origin and level | Way and role | Legal full wear by code |
|---|---|---|---|---|
| 0 initiate | `dawnbreak_initiate` Dawnbreak Initiate | Dawnbreak 5 to 10 | Solar burst | 10 09 02 25 |
| 1 artisan | `sun_dew_artisan` Sun-Dew Artisan | Dawnbreak 8 to 14 | Tide support | 07 15 12 26 |
| 2 vanguard | `valdoria_vanguard` Valdoria Vanguard | Valdoria 15 to 22 | Root tank | 03 31 32 33 and either 08 or 14 |
| 3 bell | `bell_archon_relic` Bell-Archon Relic | Belfry 20 to 25 | Gale controller | 04 05 13 34 |
| 4 meadow | `sun_meadow_kin` Sun-Meadow Kin | Dawnbreak 1 to 6 | Gale kiter | 21 22 23 24 |
| 5 hollow | `hollow_echo` Hollow Echo | Silent Crypt 10 to 15 | Tide controller | 27 28 29 30 |
| 6 tide | `solmere_tide_caller` Solmere Tide-Caller | Solmere 25 to 35 | Tide/Gale kiter | 37 38 39 40 41 |
| 7 root | `aethelwood_root_woven` Aethelwood Root-Woven | Aethelwood 35 to 45 | Root/Solar tank | 42 43 44 45 46 |

**Vanguard has two hand branches.** The five requested pieces include a two-hander and its offhand alternative. Those five alone can occupy only four slots. Watch Knot is the additional craftable fifth slot. Six catalog choices, five wearable at once. Sun Buckler is an Offhand for the 1H path, never a main-hand weapon. Any Main1 may accompany it. Bell Hammer and buckler cannot coexist. The full-set display reads 5/5 on either path. Show the alternatives as a single choice. Never count an invisible shield.

At catalog validation enumerate all subsets of each set, at most 64 here, and all compatible slot assignments. Enforce hand conflict, masks, uniqueness, reserved slots and rarity limits. Reject a set unless the largest legal count equals its advertised ceiling and every member occurs in at least one full build. The [Dofus slot matching result](../design/ANKAMA_ITEMS_RARITIES_AND_PANOPLIES_REA_STUDY.md) motivates this check. Solvane also needs the cross-slot hand test because individual masks alone accept the hammer and buckler.

### Cumulative grants

Each cell is an independent delta added exactly once when count reaches or exceeds the header. Zeros throughout a missing tier. Numbers below are **actual stat additions**, with no H conversion. M adds to all four masteries. S/T/G/R are individual mastery points. Res is percentage points of elemental resistance. The table already includes the specializations of ADR-0026 and the initial grants of ADR-0025. Retire both old additive passes.

| Group | 2pc | Additional 3pc | Additional 4pc | Additional 5pc |
|---|---|---|---|---|
| initiate | 15 HP, 4 Dodge, 6 S | 1 MP, 5 M, 6 S, 8 Solar Res, Ember | 8 S, 4 Dodge | None |
| artisan | 6 M, 6 Dodge, 6 T | 18 HP, 1 MP, 6 T, 8 Tide Res, Dew | 8 T, 12 HP | None |
| vanguard | 25 HP, 8 Lock, 6 R | 1 AP, 4 M, 6 R, 8 Root Res, 8 Lock | 15 HP, 6 R | 8 S, 6 Solar Res |
| bell | 8 M, 6 Lock, 6 G | 20 HP, 1 AP, 6 G, 8 Gale Res, 8 Dodge | 8 G, 6 Lock | None |
| meadow | 6 HP, 3 G | 4 Dodge, 3 G | 6 S, 6 HP | None |
| hollow | 8 Lock, 5 T | 6 G, 8 Tide Res | 12 HP, 1 MP | None |
| tide | 7 T, 5 Dodge | 7 G, 8 Gale Res | 10 T, 6 Dodge | 1 MP, 8 G |
| root | 15 HP, 7 R | 7 S, 8 Root Res | 10 Lock, 8 R | 1 AP, 8 S |

Ember adds 2 base damage to each Burned tick sourced by the wearer before tick scaling. Dew grants 5 neutral shield to the first patient actually healed by the wearer each own turn. Resolve ties by effect order then ascending actor ID. Zero effective heal never consumes Dew. Reset its used bit at the wearer's turn start and include it in checkpoints. Other threshold effects are static. Neutral shield grants use the ADR-0026 half-max-HP cap, grant no Guard and trigger no heal or damage rider.

### Chase rules

Only the four rows below have a reserve, point or passive. Passive code 0 means none. Reserve 6 pays for AP plus its signature, 5 for MP plus its signature. Codes 35 and 47 explicitly compete for Relic. Codes 36 and 48 compete for Epic.

| Code | Reserve | Ordinary contributions | Point | Passive code and deterministic rule |
|---:|---:|---|---|---|
| 35 | 6 | 9 S, 15 HP | +1 AP | 1, Unrung. At each own start with twice current HP at most max HP, grant self 8 neutral shield. |
| 36 | 5 | 5 G, 3 Dodge | +1 MP | 2, Stillness. At each own start adjacent to an enemy, grant self 4 neutral shield. |
| 47 | 5 | 10 T, 6 G | +1 MP | 3, Backwash. At each own start with no adjacent enemy, grant self 6 neutral shield. |
| 48 | 6 | 12 R, 8 Lock | +1 AP | 4, Barkskin. At each own start adjacent to an ally other than self, grant self 6 neutral shield. |

Resolve once on each living wearer's activation including the first, after start damage and refill, before voluntary actions. Snapshot conditions once, orthogonal Manhattan distance 1 to living units of the stated team including summons. Use widened HP comparison. Apply ascending passive ID, publish actual deltas, never recurse. Resume from the committed activation phase without retriggering. Caps on points do not suppress a signature. No gear effect executes on the render thread.

### Stat and replay boundary

`auth` computes base, allocated points and permanent unlocks once. Replace its visual-byte gear loop and `server_db::sets::with_sets` with one typed projection from raw state. Use the same reducer for summary, preview, login, room admission and fresh combat stats. Keep immutable item facts, validation and arithmetic in a server-side module shared by auth and server-db using kernel scalars. Pass the finalized totals and bounded passive flags to sim-core. Implement triggered effects only in the pure simulation. Preserve the client/server dependency split.

Add ordinary stats, then threshold deltas in table order, then chase points. Sum checked in u32 before field conversion. Base HP `140 + 12 * (level - 1)`. Add class Lock and Dodge once. For each Way clamp mastery to 150 after `2 * invested + individual gear + matching set + M`. Keep power capped at 50 and resistances within -50..75. Reject representation overflow, never wrap. AP and MP at each refill are `min(10,6 + gear_ap)` and `min(6,3 + gear_mp)` before temporary effects. LP cap remains 6. No free healing from swaps, clamp current HP to the new maximum. Display uncapped contributions and wasted points.

Freeze version, IDs, totals and passive flags on Ready. Reject changes during a fight, reservation, active dungeon or unsettled reward. Resume old checkpoints with their saved policy and original snapshot, including old four-slot bonuses. If a legacy checkpoint needs a missing sheet, recover it from the frozen v1 catalog and original IDs before normalizing the live sheet. Fail migration before touching tables if recovery is impossible. Do not mix v1 and v2 bonuses or recalculate a past reward.

**Examples.** 10 + 09 + 15 + 12 earns two pairs. The set-only contribution is 15 HP, 10 Dodge, 6 M, 6 S and 6 T. The third Initiate member adds 1 MP, 5 M, 6 S, 8 Solar Res and Ember. At level 25 wear 03/08/31/32/33/35/36. The sheet has 8 AP and 4 MP before temporary effects, a locked offhand and both signatures. Replacing 08 with 04 lowers Vanguard to four but retains its 3pc AP. Adding 14 restores five. Wearing 39 and 40 together is legal. Two copies of 39 are not.

## 5. Where equipment comes from

The public guide already groups species via `server_db::FAMILY_BY_KIND` and `auth_http/discovery.rs`. Keep these family IDs. A source also needs a region and an encounter. A visiting Bell Pup in Aethelwood cannot pay Meadow materials. Numbers below are encounter or pack IDs, separate from species codes. Reward once per eligible human per won encounter, never per monster. A qualifying roster must include the stated kind and finish under the indicated policy. Preserve existing admission and quest credit. Exclude spectators, bots, abandoned seats, losses, tutorial echoes and rehearsals.

| Group | Family ID | Qualifying victory and kind | New material code and ID | Gather | Stand / job |
|---|---|---|---|---|---|
| meadow | `sun_meadow` | Dawnbreak 17, BellPup | 50 `mat_meadow_down` | H | 1 / 2 |
| initiate | `sun_meadow` | Dawnbreak 18, BellPup | 51 `mat_bridge_bell` | A | 4 / 2 |
| artisan | `hollow` | Dawnbreak 18, EchoWisp | 52 `mat_dew_filament` | P | 6 / 3 |
| hollow | `hollow` | Crypt 14 replay final, Latchback | 53 `mat_echo_shell` | H | 3 / 3 |
| vanguard | `clockwork` | Valdoria 0 or 1, BellHound | 54 `mat_tally_brass` | A | 4 / 2 |
| bell | `clockwork` | Belfry 16 replay final, BellArchon | 55 `mat_muted_bronze` | A | 4 / 3 |
| tide | `salt_reef` | Solmere 2 or 3, TideSentinel | 56 `mat_reef_thread` | P | 6 / 3 |
| root | `briar_thorn` | Aethelwood 4 or 5, ThornWisp | 57 `mat_sap_braid` | H | 5 / 2 |

**Source ledger.** Grant one of each matched material, including both on 18. New policy explicitly adds renewable bound materials to ADR-0026 practice encounters while leaving one-time XP and zero currency intact. No completed gear drop on practice packs. Respawn and normal eligibility still apply. Include these stacks in the existing party or dungeon receipt and pay once. The issue key is (saved character, room, battle) or (run, saved character) for final chests. Persist the exact deltas with the terminal result. Extra members, stars, loot objectives and champions never multiply the new materials. A retry or chest reopen returns the saved result.

**Other sources.** Preserve legacy workshop orders 01..16, costs and outputs exactly, including their original job and station gates. Keep their recipe IDs equal to output IDs. Preserve the original mainland patrol rotation explicitly as [10,08,05,02], [07,04,14,12], [03,09,15,13] for Valdoria, Solmere and Aethelwood respectively. Start at prior wins modulo four, scan cyclically for the first unowned member, otherwise give one H, P or A respectively. Apply only when an ordinary rotation pick is due. Keep story rewards unchanged. Region of origin in this ADR denotes the family recipe, independent of legacy secondary sources. Never derive new drops from visual index or an unfiltered catalog scan.

**Family recipe.** For every ordinary member, including those with a legacy order, add `family/<item_id>`. At the row's stand spend `1 + floor(rarity/2)` of its family material plus `1 + floor((level-1)/10)` of its listed gather. Mint one bound item. Minimum job level 1, minimum hero level equals item level, 40 job XP once. No roll, currency, recycling or equipment consumption. Retain mainland station aliases 7 accepts 1/3/4, 8 accepts 0/6, 9 accepts 2/5. Job 2 is Artificer and 3 Runesmith. H, P, A are `mat_ley_herb`, `mat_tide_pearl` and `mat_amber_shard`, item codes 17..19. Use ADR-0025 harvest sources and sample reserves. Consume unreserved normal stock first, then the existing 1:1 chest substitutes for P or A only. Family materials and tokens require exact IDs. Register them in inventory validation and extend the current three-material `consume` dispatch. Every stack stays in 1..4294967295, delete on zero. Reject a debit of any equipped ID.

For example, new Echo Ring costs two shells and two H. Two qualifying Crypt clears supply the shells. A full Tide-Caller costs 2 + 2 + 2 + 3 + 3 = 12 reef threads and 3 + 3 + 3 + 4 + 4 = 17 P. Choose which ring to finish first. One provides Tide and Dodge, the other Gale and Tide.

### Tokens and bad-luck protection

Version the reward contract with admission. Existing `server-db/src/dungeon/chest.rs` pays tier tokens and may add a duplicate fallback on Tier 3. Preserve that for in-flight old runs only. For new paid runs apply ADR-0025 base XP, tracks and quarters as amended by ADR-0026, one family material and **exactly one** bound `token_boss_relic` (code 20) on every completed Crypt or Belfry replay, tiers 1..3.

Award one Rare from [07,15] in Crypt or [03,14] in Belfry. Code 03 replaces ADR-0025's 04 because 04 is now Mythic. Index by `(run_id XOR saved_char_id) % 2`, prefer unowned cyclically, else stack the starting piece. The optional three-token choice uses the same updated pool. No old Tier 3 automatic set grant or bonus token on a new run. Retain the existing one of each chest substitute on tiers 2 and 3. Leave prior balances and unrelated first-clear awards alone.

| Code | Recipe ID | Exact spend | Eligibility and location |
|---:|---|---|---|
| 35 | `chase/amulet_unrung_heart` | 10 tokens | Level 25, one paid Belfry clear, stand 4 or 7 |
| 36 | `chase/ring_stillness` | 6 tokens | Level 24, one paid Belfry clear, stand 4 or 7 |
| 47 | `chase/charm_tideglass` | 10 tokens and 5 reef threads | Level 35, stand 6 or 8 |
| 48 | `chase/offhand_bark_sun` | 6 tokens and 5 sap braids | Level 45, stand 5 or 9 |

All four are zero-XP Runesmith orders, minimum profession level 1. One bound output, no additional price. Use a variable length ingredient list of one or two positive stacks instead of a zero filler. Validate level, committed Belfry replay progress where required, profession, station, ownership and absence of the output under the writer lock. Duplicate chase craft fails without debit. Count eligible historical paid Belfry clears. Story, practice and rehearsals never roll chase loot. Codes 35 and 36 do not extend the four Bell thresholds.

**Early Heart.** Only a paid Tier 3 Belfry victory gives an additional personal 1/50 chance for 35, independent of the guaranteed awards. No level check to loot. Wear still requires level 25. On paid admission the server obtains an unbiased uniform integer 0..49 per human from its server-side random source. Persist it privately in the run checkpoint with the policy and saved seat before key debit commits. Never send the draw or accept a client seed. On terminal success a zero grants one Heart if absent, otherwise no extra item or compensation. Reuse the draw through retries. No reroll on rollback, reconnect or chest reopen. Do not place RNG in simulation or expose the draw in public snapshots.

Show current tokens, unfulfilled gates and `max(0, price - balance)` more paid clears if no other spending, with a minimum of one Belfry clear if still needed. From zero, at level 25, ten clears including one Belfry guarantee the Heart. Sixteen cover both Bell items without a lucky drop. Ten eligible Tier 3 attempts give `1 - (49/50)^10`, about 18.29% early-drop probability before redemption. Progress survives failures. Never auto-spend on the three-token pool. Require explicit selection and show how many clears it adds to the chosen target.


## 6. SQLite upgrade

Use `server-db/src/schema.rs::open` with foreign keys ON. Keep its existing `BEGIN IMMEDIATE`, `SCHEMA` and one final commit. For bootstrap keep the existing four-slot `CREATE TABLE IF NOT EXISTS` until this migration has run. The empty DB follows the same path. No nested transaction, schema string replacement, live database editing or foreign-key toggle. Stop old writers before rollout.

Create this component marker after `SCHEMA` in the same transaction. Read the row in Rust. On 2 verify the v2 shape and skip the rebuild. On any unknown value fail closed. On no row require the known v1 shape and no staging table. Run any one-time legacy account import through the v1 adapter before the copy. A later permitted v1 import into an empty marked database uses the same mapping, level exemptions and hand normalization per imported character in its import transaction.

~~~sql
CREATE TABLE IF NOT EXISTS equipment_schema (
    singleton INTEGER PRIMARY KEY CHECK(singleton = 1),
    version INTEGER NOT NULL CHECK(version >= 1)
);
SELECT version FROM equipment_schema WHERE singleton = 1;
~~~

**Preflight.** Verify `PRAGMA foreign_keys` returns 1 and `PRAGMA foreign_key_check` no rows. Validate all source rows against the v1 ID map and positive stock, including the offhand about to be displaced. Reject missing, duplicate, noninteger, out-of-range or wrong-slot identities and unexpected dependent views, triggers or foreign keys targeting the old table. Reject an unknown unmarked schema. Do not silently drop bad rows. Preserve a v1 snapshot for any active run as in section 4.

For legacy JSON visual bytes only, 0 means empty. The mapping for pieces 1, 2, 3 in each row is Head [10,07,03], Weapon [08,04,09], Offhand [05,14,15], Cloak [02,12,13]. Resolve text keys with the registry. Never overwrite SQLite IDs from the appearance blob. Preserve `characters.appearance` (12 bytes), owner, level, progression, historical JSON receipts and inventory quantities. A missing position has no row.

Run the following block only on the unmarked v1 path. Read and verify the counts and foreign keys before the outer commit. The sole intentional removal is an equipped offhand beside Bell Hammer. Ownership remains in inventory. The exemption table preserves access to previously owned gear even below its new level and never relaxes a structural rule.

~~~sql
CREATE TABLE equipment_legacy_access (
    char_id INTEGER NOT NULL,
    item_id TEXT NOT NULL,
    PRIMARY KEY (char_id, item_id),
    FOREIGN KEY (char_id, item_id)
        REFERENCES character_inventory(char_id, item_id) ON DELETE CASCADE
);

INSERT INTO equipment_legacy_access(char_id, item_id)
SELECT char_id, item_id FROM character_inventory
WHERE item_id IN (
    'helm_sun_crest', 'helm_astral_crown', 'helm_ranger_hood',
    'weapon_bell_hammer', 'weapon_astral_staff', 'weapon_crescent_blades',
    'offhand_aegis_tower', 'offhand_sun_buckler', 'offhand_spirit_orb',
    'cloak_warden_cape', 'cloak_guild_mantle', 'cloak_rune_pack'
);

CREATE TABLE character_equipment_v2 (
    char_id INTEGER NOT NULL,
    slot INTEGER NOT NULL CHECK(typeof(slot) = 'integer' AND slot BETWEEN 0 AND 11),
    item_id TEXT NOT NULL CHECK(length(item_id) > 0),
    PRIMARY KEY (char_id, slot),
    UNIQUE (char_id, item_id),
    FOREIGN KEY (char_id, item_id)
        REFERENCES character_inventory(char_id, item_id) ON DELETE CASCADE
);

INSERT INTO character_equipment_v2(char_id, slot, item_id)
SELECT e.char_id, e.slot, e.item_id
FROM character_equipment AS e
WHERE NOT (e.slot = 2 AND EXISTS (
    SELECT 1 FROM character_equipment AS w
    WHERE w.char_id = e.char_id AND w.slot = 1
      AND w.item_id = 'weapon_bell_hammer'
));

INSERT INTO character_milestones(char_id, milestone_id, progress)
SELECT e.char_id, 'equipment_v2_offhand_returned', 1
FROM character_equipment AS e
WHERE e.slot = 2 AND NOT EXISTS (
    SELECT 1 FROM character_equipment_v2 AS n
    WHERE n.char_id = e.char_id AND n.slot = 2
)
ON CONFLICT(char_id, milestone_id) DO UPDATE SET progress = excluded.progress;

SELECT
    (SELECT count(*) FROM character_equipment),
    (SELECT count(*) FROM character_equipment_v2);
SELECT char_id, slot, item_id FROM character_equipment_v2 ORDER BY char_id, slot;

DROP TABLE character_equipment;
ALTER TABLE character_equipment_v2 RENAME TO character_equipment;

CREATE TABLE equipment_orders (
    char_id INTEGER NOT NULL REFERENCES characters(char_id) ON DELETE CASCADE,
    request_id TEXT NOT NULL,
    expected_version INTEGER NOT NULL CHECK(expected_version > 0),
    catalog_rev TEXT NOT NULL,
    slot INTEGER NOT NULL CHECK(slot BETWEEN 0 AND 11),
    item_id TEXT,
    reply TEXT NOT NULL,
    PRIMARY KEY (char_id, request_id)
);

INSERT INTO equipment_schema(singleton, version) VALUES (1, 2);
PRAGMA foreign_key_check;
~~~

Before dropping the old table require `new_count = old_count - conflicting_offhands` and compare ordered rows to the preflight normalized map. Step the final pragma to completion and require zero rows. Perform a full v2 validation pass before commit. No level exemption is issued on a new grant. Delete the exemption on loss of the last copy via the composite foreign key. Keep it through unequip and upgrades of quantity. Surface an explicit legacy-access badge and a one-time migration notice when `equipment_v2_offhand_returned` is 1. Acknowledge via the existing milestone writer by setting progress to 2.

On any failure roll back the entire outer transaction, including marker, grants and imports. Flush precompiled v1 statements, serve only v2 readers after commit and refetch live sheets. Old receipts remain immutable, decode with the corresponding historical format. A receipt without v2 IDs is historical evidence only. Fetch live state separately. Never replay a historical summary through a v2 save. Rolling back the release requires restoring the matching pre-upgrade backup before opening to writes. After new writes prefer a forward repair.

## 7. Authoritative equip operation

`server-zone` converts the authenticated HTTP request to a typed room command. The live room owns the movement, combat and inventory lease. Route online mutations through its mailbox with saved account, realm and character, never a transient actor number. A dormant character uses the same serialized writer after exclusive ownership is established. No direct mutation in the HTTP handler. Preserve typed intents and interest filtering. A server-side preview is read-only and uses the same transition.

~~~rust
pub struct EquipChange {
    pub slot: EquipSlot,
    pub item: Option<GearId>,
}
pub struct EquipResult {
    pub worn: Worn,
    pub auto_removed: Option<GearId>,
    pub visuals: [u8; 4],
}
pub enum EquipError {
    Unknown, NotGear, Reserved, NotOwned, Level, WrongSlot,
    OffhandLocked, Duplicate, RelicLimit, EpicLimit, InvalidSave,
}
~~~

Use `Result<EquipResult, EquipError>` for the pure transition from a validated current loadout, change, catalog rules and immutable ownership/level view. Validate the existing state even when replacing an invalid position. Distinguish invalid saves from player errors.

1. Authenticate, bind owner and realm, parse syntax, normalize aliases and request ID. Inside one `DbReactor` command savepoint, check ownership again. Look up `equipment_orders` by saved char and request ID **before** checking revision, lease or current catalog. Compare original expected version, catalog revision, numeric slot and nullable text ID by value. Matching replay returns the stored success with no write, lease acquisition or broadcast. Mismatch gives `request_conflict`. Recheck after lease acquisition if lookup preceded queuing.
2. On a new request require the current catalog revision, room lease, no active dungeon seat and the exact `characters.version`. Load inventory and all equipment rows under the writer lock. Validate historical access from the DB. No client quantity, stats, grade, model or hand flags. Reject non-null Companion. Require a known, enabled gear ID, quantity at least one, minimum level or legacy access, and `mask & (1 << slot) != 0`. Null clears exactly the target. An explicit clear of an already empty position is a successful no-op.
3. Copy the twelve entries, replace the target. A non-null Offhand while Main2 is worn fails `offhand_locked`, without changing either hand. A new Main2 clears position 2 in the candidate and records that ID as `auto_removed`. Main1 or a cleared main unlocks the hand but never restores an old item automatically. An empty main permits an offhand. All unequips, including displacements, remove references only. Never add, deduct or move a stack.
4. Scan the candidate in slot order and recheck all IDs, masks, access, ownership, Companion, hand exclusion and uniqueness. Then reject more than one Relic, then more than one Epic. Compare canonical IDs across both ring targets. Validate before writing any slot. A normal replacement need not unequip the old item first. Failures leave version, inventory, slots, receipts and derived stats untouched.
5. For a changed loadout delete that character's existing slot rows then insert all nonempty candidate rows in ascending slot order within the same savepoint. Increment version once with `UPDATE characters SET version=version+1 WHERE char_id=? AND account_id=? AND version=? AND version<9223372036854775807`. Require exactly one row. Do not also invoke the old `save_character` increment. A no-op keeps the version. Compute the summary once from resulting IDs, serialize it and insert the success receipt in both cases. Response serialization, constraint or commit failure rolls back the complete operation.
6. Publish only after the enclosing writer commit. On uncertain outcome check the receipt before retry. Update private inventory, totals, sets, version and public visual tuple together. Ignore replies older than the current version. Release the lease on commit or definite rollback. Never leak another player's inventory.

**Close alternate paths.** `Character` and `CharacterSummary` carry `Worn`. `equipment_bytes` is always a derived four-element projection, never indexed at positions 4..11. Replace the old `repository::character` byte assignment, save diff, `require_idle` byte comparison, auth roster mutation, starter grants and stats loops. A same-model change and a ring-only change both require validation and revision bumps. Generic saves compare full IDs, cannot mutate equipment without the same transition and must not delete an equipped inventory stack through cascade. Keep account deletion cascade. Reject direct visual loadout writes from creation, customizer, legacy REST or world handlers outside the designated v1 import and kit adapter.


## 8. HTTP and WASM contract

Extend the existing `auth_http/workshop.rs::catalog` and `auth_http/discovery.rs::encyclopedia` read models. Both GETs remain public. Both return `schema_version: 2` and `catalog_rev: "act1.27.1"`. Pin one immutable revision through preview, craft, equip and Ready. Use distinct per-route ETags incorporating revision and locale. A mismatch invalidates the pair, refetch before submission. Never merge partial catalogs. Prices, eligibility and combat always resolve again on the server.

**GET /api/catalog** keeps `items`, `recipes` (altar), `workshop_recipes`, `workshops`, `equipment_sets` and `professions`. Add `slots`, `rarities`, `passives` and `reward_policy`. Arrays use increasing numeric IDs, except recipes sorted by recipe ID bytes. For the 63-row Act I item registry use the codes in section 3, ADR-0025 output codes 1..16, H/P/A/token at 17..20, family inputs 50..57 and existing resonant pearl and chiming amber at 62 and 63. Overlapping legacy gear codes designate one record. Do not assign new numbers from array positions. Later additions append. Publish disabled 49 for preview only.

* Slot rows carry `code,key,mask,weight,model_index,enabled`. Weight is the base slot weight, add `two_hand_weight:180` only to MainHand. Model index is 0..3 or null. Rarity rows carry `code,key,color,factor,limit` with lowercase keys and null unlimited. Passive rows carry `code,name_key,desc_key,trigger,amount` from section 4. Use triggers `low_hp`, `enemy_adjacent`, `enemy_absent`, `ally_adjacent` in code order.
* Gear rows carry the fields shown below. `slot` is the first legal key or `ring1` for either ring. `slot_mask` is authoritative. `stats` contains all eight existing auth fields, including zeros. Points, passives and thresholds appear separately. A chase has null set ID. Materials, keys, tonics and tokens have null slot, zero mask, hands, model, item level, budget, stats, points and passive, null set, existing kind and rarity. Newly added family materials are Common. No item-level gate on consumption. `drop_region` retains the old rotation value only, otherwise null. `source_ids` are stable recipe IDs. Direct rewards are separate guide edges.
* Set rows carry `index,id,name_key,pieces,required_count,choice_groups,thresholds`. Pieces are all member text IDs in numeric order. Choice groups are arrays of mutually exclusive text-ID arrays, empty except Vanguard's pair. Thresholds ordered by count contain `count,hp,lock,dodge,mastery,way,resist,ap,mp,rider`. Both vectors are four integers in Solar, Tide, Gale, Root order. Zero-fill missing numbers. `rider` is `ember`, `dew` or null. `required_count` is the highest reachable threshold. Retain the old `name,two_piece,three_piece` as projections of the same deltas for older readers. Never add those aliases twice.
* Workshop rows use the existing `recipe_id,station_id,profession_id,minimum_level,xp,ingredients,output` plus `hero_level` and `requires_belfry_clear`. Ingredients are ordered [text ID, quantity] pairs, family then gather, token then optional family. Stand 4, job 3 for both Bell chases. Zero-XP chases preserve the current profession row. Keep the existing `workshop_orders` replay key and charge only in the receipted writer path. Update the HTTP whitelist and the DB lookup together.

**POST /api/craft** retains the station adapter. Require `character_id,station_id,recipe_id,request_id,catalog_rev` for family and chase recipes. Use the same number formats as equip. Retain the old altar and legacy order syntax. For a known workshop request check ownership and match station and recipe before replay, returning the saved result even after the player moved. Never reuse a recipe ID for a different price. On new orders reject a stale revision, check reach against the actual station and authenticate the saved character in the room. One writer savepoint covers all debits, the single output, XP, revision and receipt. After commit return the fresh sheet and resulting profession. No client-supplied ingredient, output or success fields.

Example item object from `items`, with English convenience fields. Item locale keys are `item_<id>_name` and `item_<id>_desc`. Use the same key pattern for sets with prefix `set`. All UI text, error codes, labels and accessible states require EN, FR, ES, PT and JA entries at release.

~~~json
{
  "code": 35, "id": "amulet_unrung_heart", "name": "Heart of the Unrung Bell",
  "desc": "The silent bell shields a wounded bearer.",
  "name_key": "item_amulet_unrung_heart_name", "desc_key": "item_amulet_unrung_heart_desc",
  "kind": "gear", "enabled": true, "item_level": 25, "rarity": "relic",
  "rarity_code": 6, "slot": "amulet", "slot_mask": 16, "hands": 0,
  "piece_index": 0, "budget": 20, "set_id": null, "passive": 1,
  "points": [1, 0], "drop_region": null, "source_ids": ["chase/amulet_unrung_heart"],
  "stats": {"max_hp": 15, "damage_pct": 0, "lock": 0, "dodge": 0,
            "solar_pct": 9, "tide_pct": 0, "gale_pct": 0, "root_pct": 0}
}
~~~

**GET /api/encyclopedia** remains a superset of the catalog, with `zones,families,monsters` plus `equipment_sources`. Keep `panoply_id` as the prior primary family selection, add `panoply_ids` in set-index order using section 5. Empty array for families without sets. Match champion records by base kind. Generate `monsters[].drops`, guide links and dungeon tier quotes from the same versioned reward policy as the writer. Explicitly replace any hardcoded `tokens=tier` on v2 quotes. No owner inventory, unclaimed progress or private seat draws here.

Every source edge has `zone_id,family_id,encounter_ids,kind,mode,item_id,qty,chance_bp,condition`. Use base species byte, integer basis points, mode `practice`, `patrol` or `replay`, condition `win`, `final` or `tier3_unowned`. Use 10000 for guaranteed materials and tokens, 200 for Heart. Expand the two possible dungeon tokens as separate sources with quantity one. Preserve rotation and story records in the existing drops view. Join output to recipe ingredients and source edges by text ID. If an item has both a recipe and a direct chance show both.

~~~json
{"zone_id":"valdoria","family_id":"clockwork","encounter_ids":[16],
 "kind":12,"mode":"replay","item_id":"amulet_unrung_heart",
 "qty":1,"chance_bp":200,"condition":"tier3_unowned"}
~~~

**POST /api/character/equip** keeps `char_id,slot,item_id`. Require every field below for new writes. Accept slot integer 0..11 or canonical string plus the legacy alias. Require explicit JSON null to clear. Missing item ID is malformed. `char_id` remains an integer, also accept its canonical positive decimal string for IDs above the JS safe range. Request IDs are canonical decimal strings 1..u64::MAX and versions 1..i64::MAX without sign or padding. Parse before comparison. Reject unknown mutation fields. A v1 writer lacking revision or request ID receives `409 upgrade_required` and a refresh path. Save compatibility does not authorize stale writes.

~~~json
{"char_id":7,"slot":"main_hand","item_id":"weapon_bell_hammer",
 "expected_version":"41","request_id":"9001","catalog_rev":"act1.27.1"}
~~~

Return 200 with `character` as today plus `request_id`, `catalog_rev` and `auto_removed` (nullable offhand text ID). Extend the existing character JSON with `version` as a decimal string, `worn` of length 12, `legacy_access` sorted text IDs, `offhand_locked` and `equipment_sets` in index order for positive counts. Each set entry has `id,count,required_count,next_count` with null at completion. Preserve `equipment` and `equipment_bytes` as the four visual numbers and `equipment_items` as the first four nullable text IDs. Stats are final and include a breakdown by source. Example response projection after replacing a main hand beside Sun Buckler, with unrelated sheet fields omitted.

~~~json
{
  "request_id":"9001","catalog_rev":"act1.27.1","auto_removed":"offhand_sun_buckler",
  "character":{
    "version":"42","worn":["helm_ranger_hood","weapon_bell_hammer",null,null,
      null,null,null,null,null,null,null,null],
    "equipment":[3,1,0,0],"equipment_bytes":[3,1,0,0],
    "equipment_items":["helm_ranger_hood","weapon_bell_hammer",null,null],
    "offhand_locked":true,"legacy_access":[],
    "equipment_sets":[{"id":"valdoria_vanguard","count":2,"required_count":5,"next_count":3}]
  }
}
~~~

Use `POST /api/character/equip/preview` with the same body minus request ID, current authenticated owner and expected version. No receipt or mutation. Return the projected character at the original version, `catalog_rev` and `auto_removed`. The client computes displayed differences from the corresponding original sheet. The commit revalidates everything. Error body `{"error":"offhand_locked"}` illustrates the shape. Use 400 for malformed syntax including slot, 401 for invalid session, 404 for inaccessible character, 422 for unknown item, non-gear, reserved or wrong slot. Use 409 for stale version, stale catalog, upgrade, request conflict, busy, ownership, level, hand, duplicate or tier limits. Domain codes use lower snake case from `EquipError`. Invalid saved state is a server fault, no partial sheet. Refresh on stale state and never resubmit a different payload under the same ID.

**Size boundary.** Keep catalog generation, localization, SQLite, validation and the reducer out of `client-web`. Browser JS fetches JSON lazily and reuses the current four-socket preview and existing model assets. Public world snapshots keep the same four-byte appearance tuple. Owner HTTP handles the extra eight slots. No new WASM strings, lookup tables, meshes, enum deserializers or snapshot fields. Execute signature processing on the authoritative side using existing combat deltas for display. If a shared simulation path retains extra bytes, isolate server-only projections and measure again. Do not fork combat calculations.

`tooling/xtask/src/main.rs` checks raw optimized `client_web_bg.wasm` despite the historical `wasm_gzip_kib_max` key. Build parent and candidate using the same pinned toolchain and `just wasm-build`, with no unrelated edits between measurements. Require candidate bytes <= 786432 **and** candidate minus parent < 500 bytes. Target zero. HTTP payload, JS transfer and WASM are separate measurements. Do not claim a size result until code exists.


## 9. Playtest fixtures and release gates

The table gives expected totals for unallocated heroes without permanent bonuses, before class Lock/Dodge bases, temporary effects or shield triggers. HP includes level growth. Masteries are ordered Solar, Tide, Gale, Root. Use the rows as regression tests for preview, successful equip, reload and first Ready.

| Level and worn codes | Sets | HP | AP / MP | Added Lock / Dodge | Masteries | Resistance additions |
|---|---|---:|---|---|---|---|
| 25, 03 08 31 32 33 35 36 | Vanguard 5 | 510 | 8 / 4 | 32 / 3 | 33 4 9 67 | Solar 6, Root 8 |
| 25, 03 04 14 31 32 33 35 36 | Vanguard 5 | 531 | 8 / 4 | 36 / 3 | 21 10 19 47 | Solar 6, Root 8 |
| 45, 37 38 39 40 41 27 30 47 48 | Tide-Caller 5, Hollow 2 | 734 | 7 / 5 | 28 / 26 | 0 70 43 12 | Gale 8 |
| 45, 42 43 44 45 46 22 24 35 36 | Root-Woven 5, Meadow 2 | 785 | 8 / 4 | 29 / 7 | 60 0 13 81 | Root 8 |

The shield branch trades 20 Root and 12 Solar for 21 HP, 4 Lock, 6 Tide and 10 Gale. Tide-Caller uses both distinct set rings, so adding Stillness would cost the fifth threshold. Its offhand Epic keeps both rings. Root-Woven already occupies Charm and both hands, making Heart and Stillness the compatible chase pair.

**Document verification on 2026-12-20.** Ran `python3 -B -` via stdin using only the two Markdown files and repository source as inputs. Parsed all registry rows, recomputed budgets and signatures, enumerated legal subsets per group, parsed the JSON fences and executed the SQL statements with the current `crates/server-db/src/schema.rs` DDL in SQLite memory. The old fixture is the Cartesian product of empty or three original models per socket. Forced rollback immediately after dropping the v1 table, then migrated and reopened the version gate in the same connection. No real save touched.

~~~text
forbidden_dashes=0 links=OK tables=OK
json= 4
meadow 4 initiate 4 artisan 4 hollow 4 vanguard 5 bell 4 tide 5 root 5
item_rows=45 set_members= 36
SQLite 3.54.1 fresh=OK legacy=256 old= 768 new= 720 notices= 48 inventory=unchanged rollback=OK rerun=skipped foreign_key_check=0
SQL guards=6/6 distinct rings=OK
combat fixtures 4
geometry=OK tide_recipe=OK chance=OK
legacy_model_bindings=12/12 full_set_member_coverage=36/36
~~~

SQL rejected a duplicate ring ID, slots -1 and 12, an unowned ID, an occupied slot and fractional slot 8.5. Cross-row hand and rarity rules belong to the writer. Rust, live UI and WASM verification remain open until implementation.

**Before enabling new writes**

1. Ship the versioned registry, reader, guide, kit and v1 checkpoint adapter together. Test fresh, populated, legacy JSON, active dungeon, corrupt slot and crash-reopen WAL paths. Verify no character loss or free stack. Drain v1 writers and validate the marker before enabling v2.
2. Test same-model swaps, both ring orders, duplicate stacks, second Relic or Epic across different slots, same-slot replacement, blocked hand, auto-removal, nested rollback, expired lease, two racing revisions, receipt replay after reconnect and terminal reward failure. Assert full loadout and stock after every rejection.
3. Exercise every attainable threshold, missing membership, exact mastery clamps, per-seat start effects, AP/MP refills, both Tide rings, every recipe and every station alias. Verify 10 paid token grants and one craft, draw 0 versus 1, duplicate redemption, chest retry, tier quotes, one-time story grants and every five-locale string key. Never count achievement family completion as inventory.
4. Run `just pr-ready`, `just check`, `just verify-formal` and the paired `just wasm-build` comparison on implementation. Cover the scalar budget and cap invariants with bounded proofs. At 1440x900 inspect both tabs, long translations, both hand states and all twelve keyboard targets. Assert zero outer scroll overflow, no overlapped targets and a full hero rotation within bounds. Record actual bytes and QA results before changing this ADR's status.

