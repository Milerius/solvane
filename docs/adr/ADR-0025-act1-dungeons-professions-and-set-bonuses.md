# ADR-0025 | Act I dungeons, professions and set bonuses

- **Status** Accepted design for Worker 21B. Runtime changes and balance tests remain implementation work.
- **Date** 2026-12-19
- **Scope** Solvane, Chronicle of the Broken Chorus, Act I. Extends [ADR-0019](ADR-0019-combat-ux-tactical-mode-and-systems.md) B and C, [ADR-0018](ADR-0018-ithare-db-reactor-inventory-and-authoritative-stats.md) and [ADR-0024](ADR-0024-dawnbreak-v2-grand-sanctuary-and-realism-engine.md).
- **Canon** [Lore bible](../lore/SOLVANE_LORE_BIBLE.md), [quest registry and rulings](../lore/ACT_1_STORYLINE_AND_QUESTS.md), [combat study, sections 7 and 8](../design/ANKAMA_COMBAT_MECHANICS_DEEP_DIVE.md).

## Decision and compatibility boundary

Keep the story accessible. A first descent teaches a response, records a personal answer and leaves the path home open. A **Resonance** run repeats the mechanism for materials and equipment. Only this repeatable contract consumes a crafted key, offers tiers and guarantees a chest. A key never replaces a missing impression. The Bell-Archon is the brass brake tender. The Archon of Stillness speaks on the recording. The physical Dawn-Clapper stays in the island keel.

Use the current free-world room and one authoritative battle per party. Reuse its signed seats, placement, 1 m grid, previews and turn arbitration. Keep the overworld avatar at the gate under a combat lease. Load one chamber subtree per active board. No separate combat server, client settlement, tradable story gate or browser clock. Database keys below refer to the saved character in the authenticated realm, even when the room remaps a live actor ID.

The source baseline is the local working tree on the date above. Paths in this paragraph are relative to `crates/`. In particular, `server-db/src/workshop.rs` has 15 orders, `server-db/src/sets.rs` projects bonuses, and `sim-core/src/world/combat` has a rehearsal, a three-room Crypt, eight operations and six objectives. Preserve their catalog identities. The deltas here are normative for the next protocol. Do not fork either formula or grant a legacy and a new settlement for the same victory.

## A. Professions and the workshop ledger

### Stations

Profession bytes in persisted order are **0 Harvester**, **1 Alchemist**, **2 Artificer**, **3 Runesmith**. A profession belongs to a character. All four start at level 1 with zero XP. No exclusive selection. Harvester supplies every bench and prepares the second tonic at the fishing table. Other columns below identify the profession paid for each order.

| Stand | Exported Dawnbreak key | Field lesson | Work orders by number |
|---:|---|---|---|
| 0 | `herbalist_still` | Ley herb | 01 |
| 1 | `farmers_mill` | Sunwheat | 02, 03 |
| 2 | `lumber_bench` | Windwood | 04, 05 |
| 3 | `miners_sorter` | Limestone | 06, 07 |
| 4 | `smiths_anvil` | Dawn ore | 08, 09, 10, 11 |
| 5 | `tailors_frame` | Windwood | 12, 13 |
| 6 | `fishing_table` | Skyfin | 14, 15, 16 |

Resolve these by `dawnbreak_map::WORKSHOPS[index].key` and `workshop_in_reach`. Assert the order against the v2 export on build. `UseWorkshop(u8)` keeps its non-consuming discovery lesson and receipt. Lesson names, discovery bits and `harvest_total` cannot be spent. For example, the mill can teach a braid from sunwheat evidence while its cape order debits actual inventory.

Add three mainland work surfaces to `zone_registry`. These are proposed bindings to existing landmarks in Exterior. Use signed (x,z) mm, sample terrain height, require same space, horizontal squared distance at most 2,250,000 mm² in i64 and a walkable approach. No aboard, busy, pending-write or guest use. The authenticated station byte selects a whitelist of island stand families. Resolve the matching family from the recipe before the writer rechecks it.

| Station | Landmark and centre | Accepted stand families |
|---:|---|---|
| 7 | Valdoria Tally Altar, (-4250,-2750) | 1, 3, 4 |
| 8 | Solmere quay by the Waystone, (17050,-870) | 0, 6 |
| 9 | Aethelwood Waystone workbench, (850,-26700) | 2, 5 |

### Deterministic XP

Preserve `character_professions(char_id,profession_id,level,xp)` with unique first two fields. Read absent rows as (1,0). A successful harvest transaction, including each one-time sample, pays Harvester 20 once regardless of stack size. Each committed order pays exactly 40 to its listed job. No bonus from tier, quantity, rarity, first discovery or hero level. A rejected or repeated receipt pays zero additional XP.

For level L below 20 spend `100*L` to advance. Total required to enter L is `50*L*(L-1)`. Add in u32, repeatedly subtract the old level cost, increment, save remainder as u16. At 20 discard all remainder. Check `1 <= L <= 20` and `xp < 100*L` with `xp == 0` at cap. The exact cumulative thresholds in level order are

~~~text
 1..10       0    100    300    600   1000   1500   2100   2800   3600   4500
11..20    5500   6600   7800   9100  10500  12000  13600  15300  17100  19000
~~~

For example, (1,80) plus 40 becomes (2,20). No minimum job level on the original fifteen orders. Level 2 Harvester unlocks 16. Higher ranks are mastery records for Act I. A key is always reachable from renewable materials without a dungeon drop.

### Canonical recipe catalog

Read `character_inventory(char_id,item_id,quantity)`. H = `mat_ley_herb`, P = `mat_tide_pearl`, A = `mat_amber_shard`, also the Valdoria, Solmere and Aethelwood patrol fallbacks respectively. Earning a regional pick still skips owned gear before falling back. All rows mint **one** item. Recipe ID equals output ID. Number is the stable one-based wire code. No fee, recycling or success roll. Rows 01 through 15 retain the existing order bindings.

| No. | Stand | Job paid | Inputs | Output ID | Use |
|---:|---:|---|---|---|---|
| 01 | 0 | Alchemist | 2H + 1P | `tonic_sundew` | Heal 36 |
| 02 | 1 | Artificer | 3H + 1A | `cloak_warden_cape` | Cloak |
| 03 | 1 | Artificer | 3H + 1P | `helm_ranger_hood` | Head |
| 04 | 2 | Runesmith | 2H + 3P | `weapon_astral_staff` | Weapon |
| 05 | 2 | Artificer | 3A + 1H | `offhand_aegis_tower` | Offhand |
| 06 | 3 | Runesmith | 2A + 1P | `key_silent_crypt` | Crypt replay |
| 07 | 3 | Runesmith | 3P + 2A | `helm_astral_crown` | Head |
| 08 | 4 | Artificer | 3A + 2H | `weapon_bell_hammer` | Weapon |
| 09 | 4 | Artificer | 3A + 2P | `weapon_crescent_blades` | Weapon |
| 10 | 4 | Artificer | 2A + 1H | `helm_sun_crest` | Head |
| 11 | 4 | Runesmith | 3A + 3P | `key_bell_belfry` | Belfry replay |
| 12 | 5 | Artificer | 3H + 2P | `cloak_guild_mantle` | Cloak |
| 13 | 5 | Runesmith | 4H + 3A | `cloak_rune_pack` | Cloak |
| 14 | 6 | Artificer | 2P + 2A | `offhand_sun_buckler` | Offhand |
| 15 | 6 | Runesmith | 3P + 2H | `offhand_spirit_orb` | Offhand |
| 16 | 6 | Harvester | 3H + 2P | `tonic_saltleaf` | Heal 60 |

Both tonics, keys and `token_boss_relic` are stackable, bound, zero-stat, non-equippable items. Register them in inventory validation and catalog responses. Neither tonic is a permanent lesson. Use either once per hero per **run**, on that living hero's active turn in Resonance only. Cost 2 AP, 0 LP. Reject full HP, Incurable, spent use or insufficient stock before charge. Heal `min(missing, listed)`. Stage inventory decrement, use bit, AP, HP, event and battle checkpoint together. Preserve use across retries. The Initiate Charm and six mainland unlocks keep their existing costs, slots and separate receipts.

### Atomic order

1. For a new order the room validates owner, current character, station and lease. `GET /api/catalog` exposes recipes, family aliases and jobs. `GET /api/professions` returns all four. Keep `POST /api/craft` as an adapter to the same typed order, with `character_id, station_id, recipe_id, request_id`. Require a positive u64 request ID represented as a decimal string over JSON. Leave the separate altar transaction route unchanged.
2. Hold that character's movement and inventory lease until the correlated writer reply. Lookup durable `(char_id,request_id)` and compare the normalized operation and payload first. Same payload returns the saved reply even after moving away. Different payload under the same ID is a conflict. Persist permanent receipts independently of the bounded altar cache. Apply this rule to every mutating request below.
3. In one `DbReactor` savepoint recheck ownership, whitelist, job and both materials. Until `quest_done:Q0.4 == 1` reserve one per matching `dawnbreak_sample_mask` bit H=1, P=2, A=4. Require stock at least required plus reserved. Debit both, delete zero stacks, checked-add output up to u32::MAX, advance XP, save receipt and resulting revision. Any failure rolls back everything. Never delete an equipped row through inventory cascade.
4. Commit before publishing. Refresh satchel, summary and job together. A delayed reply cannot overwrite a newer revision. A known rollback releases the lease. On uncertain commit query the receipt before retrying. Other characters continue ticking. Spending the last available herb twice can yield at most one success.

## B. Set bonuses from equipped IDs

The catalog above is also the ID codebook. `GearId(u8)` admits 02..05, 07..10 and 12..15 only. Translate saved text IDs at the boundary, check owned quantity and socket against `auth::ITEM_CATALOG`. Unknown, wrong-socket or duplicate nonempty IDs reject the entire equip change. Slot order is Head, Weapon, Offhand, Cloak. Empty slots are `None`. Visual bytes 1..3 repeat across sockets. Cosmetic presets, inventory copies and charm unlocks contribute zero set pieces.

| Set ID and display | Three members (recipe numbers) | 2pc | Additional 3pc |
|---|---|---|---|
| `dawnbreak_initiate` Dawnbreak Initiate | 10, 09, 02 | +15 HP, +4 Dodge | +1 MP, +5 Mastery |
| `sun_dew_artisan` Sun-Dew Artisan | 07, 15, 12 | +6 Mastery, +6 Dodge | +18 HP, +1 MP |
| `valdoria_vanguard` Valdoria Vanguard | 03, 08, 14 | +25 HP, +8 Tackle | +1 AP, +4 Mastery |
| `bell_archon_relic` Bell-Archon Relic | 04, 05, 13 | +8 Mastery, +6 Tackle | +20 HP, +1 AP |

~~~rust
pub struct GearId(pub u8);
pub struct SetBonus {
    pub max_hp: u32, pub mastery: u16, pub ap: u8, pub mp: u8,
    pub lock: u16, pub dodge: u16,
}
pub struct SetView { pub pieces: [u8; 4], pub bonus: SetBonus }
pub enum GearError { Unknown, WrongSocket, Duplicate }
pub fn equipped_sets(slots: [Option<GearId>; 4]) -> Result<SetView, GearError>;
~~~

Put GearId in `kernel`, immutable membership, thresholds and the pure reducer in `sim-core`. Count each listed member once in catalog order. Add each reached column once. A 2+2 split is legal. No fourth threshold. Mastery adds percentage points independently to [Solar,Tide,Gale,Root]. Tackle maps to `lock`. Sum widened, saturate once to the listed field widths. Example [10,09,05,13] gives counts [2,0,0,2], +15 HP, +4 Dodge, +6 Lock, +8 each mastery and zero points. [03,08,14,None] gives 25 HP, 8 Lock, 1 AP and 4 each mastery.

Replace the DB arithmetic in `sets::with_sets` with one projection at the `server-zone` boundary from the raw auth sheet. Keep storage free of derived stats. Route catalog, fresh summary, legacy receipt rehydration, equip preview and battle creation through the same reducer. Cut over in one release. Feeding a previously projected summary into it doubles bonuses. Add to ordinary gear, allocated stats and permanent charms exactly once. Freeze `HeroStats` at first Ready. Apply `points=[ap,mp]` on every refill and room reset to base 6/3. LP still caps at 6. Base hero HP is `140+12*(level-1)` before bonuses. Lock equipment during the run. Outside combat changing capacity never grants free healing.


## C. Two descents and the Resonance loop

### Admission and exit

| Entry | Who and where | Charge | Settlement |
|---|---|---|---|
| Q0.C rehearsal, mob 15 | Solo level 2+, Q0.4 at the Menders' Crypt gate | Free, no tier | Knot evidence only |
| Silent Crypt, mob 14 | Solo level 4+ at the same gate | Free, no tier | Existing one-time clear |
| Belfry story | 1 or 2, Q2.4 and impression mask 7 on each charm, Valdoria hatch, levels 9 to 10 suggested | Free, no tier | First pick and personal Q3.1 answer |
| Crypt Resonance | Solo level 4+, `dawnbreak_crypt_clear` | One 06 | Personal chest |
| Belfry Resonance | 1 or 2, Q3.1 and mask 7 for both if paired | One 11 per seat | Personal chest each |

Use `at_crypt` on v2, including `FIXTURES[1]` and the Latchback marker. The old (98,58) is a story address. Place the proposed Belfry hatch interaction at the Valdoria Waystone's lower landing (-1750,-4680) mm, radius 1500 mm in Exterior. Use an explicit descend action distinct from travel. A party stays in one realm. Tier 1 opens at replay eligibility. Tier n requires every seat to have cleared n-1 in that dungeon. No party bypasses an individual gate.

`Lobby -> Ready -> EnterPending -> Room(1) -> Room(2) -> Room(3) -> SettlePending -> Answer or Chest -> Exit`. The rehearsal and Lesson jump to 3 and both start after Q0.4. Lesson requires level 3 or higher. Free Crypt victories go straight to Exit after settlement. Only Belfry Story enters Answer. Only Resonance enters Chest. Host opens, optional second hero joins during Lobby, host locks roster and track before Ready. Revalidate each seat and proximity on last Ready. Freeze saved IDs in seat order, host first then other, seed, gear, job-independent combat stats, mode and tier. Reserve one lease per member. Atomically consume all keys, allocate durable run and create the first checkpoint. Failure returns to Lobby with zero debits. No intermediate loot.

Start each new room at full HP, fresh AP/MP/LP, no guard, statuses, summons or hazards. Heroes at (4,7),(5,7) face north, enemies face first hero. Ready precedes round 1. Turns follow seat order then enemy list order, skipping defeated units. Apply explicit mechanism timing below. Between rooms persist clear and carry the cylinder, track, objective history, tonic bits and original roster. A retry restarts only the current room, preserving spent keys and consumables. Mark active challenges failed on wipe or retreat. No reward for an incomplete run. Abandon ends the run without refund. Return everyone to their gate with full overworld HP on exit.

Serialize each accepted action and checkpoint change under `(run_id,revision)`. Pause on disconnect, resume from the last committed boundary without rerolling or applying another start tick. Preserve story answers independently. Allow a remaining seat to abandon a suspended party, freeing both leases. No substitution or silent conversion to solo HP. Persist run mode, seed, tier, room, attempt, seats, phase, challenge state, board, initiative, channel and next event ID. Freeze the rules revision for replay. A rejected or duplicate action never increments it. The initial committed room starts at attempt 1. Increment attempt on Retry, reset to 1 after room advance. A duplicate of a committed room clear returns the recorded outcome. Only entry from an unpaid lobby can debit keys.

### The Silent Crypt

Use north at row 0, (column,row) in 0..8. Hard cover excludes movement and blocks sight. A walkable stripe is dangerous terrain. Resolve each room's enemies to zero HP. Retain the current species resistance and attack profiles unless overridden below.

| Room | Placement | Tactical rule |
|---|---|---|
| 1. Drying Racks | Echo Wisp (4,4), 54 HP, 1..4 range, 10 hit | Columns 2 and 5 deal 10 once at hero end before AI. Freeze and display at turn start. |
| 2. Clamp Walk | Cloister Sentinel (4,4), 105 HP, 1..3 range, 18 hit. Chalk Beetle (5,4), 88 HP, melee 14 | Posts (4,3),(4,5). Protectors may shield a wounded companion. Separate them around the posts. |
| 3. Latchback | (4,4), 190 HP, 40 Lock, 15 Dodge, 2 AP, 2 MP, 1..3 range, 23 hit | Odd rounds column 2, even rounds row 4. At hero end take 24 if still marked, otherwise the shell vents for 12 neutral damage to Latchback before AI. |

Gate every hostile stripe with the response check below. On unsafe skip, suppress both snap and vent. First full clear grants exactly 125 hero XP, 40 Sunmarks and `cloak_rune_pack` once under `dawnbreak_crypt_clear`. Set `dawnbreak_crypt_won` for Q0.C. Keep rehearsal separate. Retain the current 80 HP short rehearsal and offer the lore's returning level 3+ lesson as `Lesson` at the same gate. For Lesson use 144 HP, zero Lock, neutral resists, stationary, no attacks, open the shell by leaving test column 4 and refill MP once. Then telegraph the hero's column on odd rounds and row on even ones, 28 at hero end. Both teaching routes set only the same win evidence. Grant `dawnbreak_crypt_knot` once on Q0.C settlement. No seal, departure dependency, patrol counter or repeat lesson payout.

### Belfry of the Bell-Archon

Use [dungeon_belfry_meta.json](../../assets/runtime/dungeon_belfry_meta.json) in exported glTF metres, +X east, +Z south. `tile_origin + [x,0,row]` is a cell centre. The room root translation is already included. Quantize once to signed mm. Generate masks from the following constants in simulation. Check the asset against them offline. Never load JSON from the simulation. Each board contains 81 laid tiles before cover. Hide `Shattered_Oculus` in tactical mode. Braziers and overhead pendulums have no collision.

| Room and visual node | Setup and escalating rule | Clear |
|---|---|---|
| Dry Wheel, `Navigators_Nave` | Cover (2,3),(6,3). Bell Hound leader (4,4) 72 HP and pup (6,4) 48 HP. At Ready warn column 4. After both hero opportunities, before hounds, snap for 18 once per occupant including hounds. Next round alternate row then column through first living seat. No interrupt here. | Both hounds defeated |
| Two Weights, `Pendulum_Gallery` | Drum (4,4). One active weight, first west (0,7) across row 7, then north (6,0) down column 6. Telegraph 22. Wait for heroes, pulse, repeat the same weight until released. No enemies. An unsafe pulse leaves its anchor usable. | Both anchors individually interrupted. Save wax cylinder |
| Brake House, `Spire_Crown` | Cover (2,4),(6,4). `Mob_BellArchon` at (4,3), M = 360 solo or 600 duo before tier. Zero Lock, Dodge and resistance, displaceable, no passive strike. | H = 0 after reactions |

These visual roles share one channel machine. The rope and weights warn before heroes and resolve at the next mechanism edge after heroes. The tender uses a dedicated activation after the heroes. Its first activation only publishes a warning. A resolution or recovery spends an entire activation. No retargeting. The cylinder distinguishes the recorded Archon from the living mechanism.

| Phase | Test using u64, locked starting M | Announced attack | Neutral hit |
|---|---|---|---:|
| 1 Resonance Choir, First Toll | 3H > 2M | First row, then alternate axes through the chosen hero | 28 |
| 2 Chime Shield, Counterpoint | M < 3H <= 2M | Continue alternating. Second parallel line offset two toward centre, lower coordinate on a tie. Drop it if blocked or unsafe | 36 |
| 3 Shattered Spire, Final Peal | 0 < 3H <= M | Row then column through chosen hero. Union masks before hit dispatch. Heavy rim at crossing | 44 once |

- At root completion drain required reactions, then prioritize party defeat, boss defeat, highest phase crossed, then ordinary progression. Record minimum HP reached within the root. Healing never rewinds. A large strike may skip 2. Discard a pending warning on transition, remove its protection, require a new window. Solo H = 241/240/121/120/0 gives 1/2/2/3/defeat. Duo uses 401/400/201/200/0.
- On successful publication rotate the target to the next living seat for the following pattern. Extend each axis both ways from its seed up to hard cover or edge. An offset seed must be open. Choose a reachable marked rim endpoint by shortest legal approach, then row then column. The anchor occupies no cell. If no endpoint on the rim is reachable, try the next pattern. A channel locks one ID, ordered masks, anchor, damage, due activation and responder bits. Only heroes currently in these masks take boss damage.
- **Counterpoint puzzle in Resonance only.** Index `Resonant_Bell_0..3` in metadata order west, east, north, south. The last two are outside the board at (4,-1),(4,9). Their playable pads are [(2,5),(6,5),(4,0),(4,8)] in that order. On entering phase 2 light west and north on odd run IDs, east and south on even IDs. Set those two bits. While either remains, halve incoming direct damage after resistance, rounding down. Striking a lit pad with a legal direct damaging spell or using Release there clears that bit permanently and interrupts any current warning. Displace the tender or break the rim anchor to interrupt without clearing a pad. Normal damage stays possible, phase 3 shatters remaining protection. In story the lights teach the same direction with no damage reduction or required pad actions.
- Release costs 1 AP, 0 LP at Manhattan distance 0 or 1 to an active pad or anchor. A targeted strike uses normal spell range, LoS, AP and LP. Substitute the fixture for enemy occupancy, consume the cast, omit actor damage, secondary ops and procs. An ordinary targeted cast still hits an actor on the same tile. No collision, poison or splash interrupt. Any successful displacement of the tender by at least one tile interrupts. A zero-step push fails. For a skipped weight warning the current west or north fixture remains interactable with its most recently published ID. If no safe warning exists at first activation publish an inert zero-hit anchor with both masks empty and no countdown. Release or Strike on this anchor clears the weight without challenge credit. Only a live matching channel can enter Interrupted, Resolved or Cancelled once. Interrupted channels get one recovery activation. Defeat cancels all future pulses.
- **Response invariant.** Before publication enumerate seats in initiative order on staged public state. Apply actual refill, start ticks, remaining HP, tackle, flags, occupancy, sight, AP/MP/LP and legal paths. Search wait, legal destination and optional affordable interrupt in stable order. Simulate both seats sequentially. Accept a shared interrupt or distinct coexisting safe endpoints for all survivors. An accepted candidate may use a legal teleport or displacement. A single shared exit fails. With no witness try primary alone, orthogonal alone, then skip. Fixed lessons and weights skip without changing geometry. Recheck if the sole responder loses eligibility involuntarily. A voluntary risky choice spends the opportunity. No pulse before every eligible living seat has had a full opportunity and a player-visible warning frame. Never chain warning and resolution in a single automatic batch.
- Story defeat of the tender settles one Valdoria pick per hero once, seeded by current mainland wins. Save cleared chamber even on disconnect. No patrol payout. Each player takes the mallet and independently chooses `quest_q3_1_knock` or `quest_q3_1_lift` without a timer. Only then settle Q3.1 for 900 XP and 40 Sunmarks and save the personal memory. The Keeper releases the load. Leave all three Sanctuary Bells silent and open Tomorrow's Waterline.

### Resonance economy

Apply these multipliers only to keyed runs. Multiply enemy HP at creation and hostile base attack or mechanism power before ordinary damage math. Use `floor(base*percent/100)` in u64, minimum 1 for positive bases. Keep player stats, attack frequency, AP, MP, collision 8, self-vent 12, warning windows and board unchanged. Boss thresholds use scaled M.

| Tier | HP | Power | Hero XP | Ordinary loot | Objectives |
|---:|---:|---:|---:|---:|---:|
| 1 | 100% | 100% | +0% | +0% | 1 |
| 2 | 125% | 110% | +25% | +25% | 1 |
| 3 | 150% | 125% | +50% | +50% | 2 |

Final chest only. For each admitted participant including a fallen partner, grant 120 XP and two H in Crypt, or 300 XP and four H in Belfry, before extras. Add **one Boss Relic Token** (`token_boss_relic`) and **one Rare set piece**. Ordered Rare pools are [07,15] and [04,14] respectively. Start at `(run_id XOR saved_char_id) % 2`, prefer first unowned scanning cyclically, otherwise stack the start item. No Epic substituted for Rare. Three tokens may be exchanged at either gate after a clear for one chosen code from that gate's pool, in a separate receipted redemption with zero profession XP. No seal, money, patrol win, new story grant or additional chest on reopen.

Let `q = tier-1`. A completed XP track contributes x=1 else 0, loot track y likewise. Award `base_xp + floor(base_xp*(q+x)/4)`. For ordinary material quantity B compute `t = old_quarters + B*(q+y)`, grant `B + floor(t/4)` and persist `t%4` per saved hero and pool. Use separate island and mainland buckets. Tokens, equipment and currency never scale. Example, T3 Belfry with both tracks grants 525 XP, 7 H, one token and one Rare. T2 Crypt with loot only gives 150 XP and 3 H. Store `UNIQUE(run_id,char_id,grant_kind)` and full result, with both awards, progression, tier unlocks and terminal checkpoint in one transaction. Reopening the chest reads its receipt. On overflow or capacity failure keep SettlePending, repair capacity and retry the same award without refighting.


## D. Worker 21B contract

### D1. Wire ownership and revisions

Extend `proto::WorldClientIntent` and `WorldServerEnvelope`, leaving the independent starter protocol alone. Bump `WORLD_PROTOCOL_VERSION` from 10 to 11, retain upgrade token `world.v8`. Append `Act1(Request)` and `Act1(Reply)` respectively as the last variant. Append `tactics: Option<Tactics>` to `BattleSnapshot`, including Welcome and BattleUpdate. Keep old fields in order. The first challenge projects into the two old bytes. The pair 255/0 means absent. For dungeons let `Tactics` carry progress and the private receipt carry loot. Leave the legacy seal-bearing `outcome` empty. Determine terminal victory by `stage` and `result`. No invented seal byte.

All D1 types derive Clone, Debug, Eq, PartialEq, Serialize, Deserialize. Use the existing postcard envelope, declaration order for fields and zero-based enum indices. No raw Rust memory layout. Numbers below are checked after decode. Reject trailing bytes, unknown tags, duplicate IDs and invalid list lengths before mutation. `CharId`, `Facing`, `Element` and `BattleUnitSnapshot` retain existing definitions. Share scalar IDs via `kernel`, serialize public views in `proto`, map to simulation values in the room. Keep static op programs off the socket.

~~~rust
pub struct Actor { pub slot: u8, pub generation: u16 }
pub struct Cell { pub x: u8, pub row: u8 }
pub struct Mask(pub [u16; 9]);
pub enum Dungeon { Crypt, Belfry }
pub enum Mode { Rehearsal, Lesson, FirstClear, Story, Resonance(u8) }
pub enum Track { Xp, Loot }
pub enum Stage { Lobby, Ready, EnterPending, Room, SettlePending, Answer, Chest, Exit }
pub enum ResultKind { Playing, Victory, Wipe, Retreated, Abandoned }
pub enum Phase { Choir, Shield, Shattered }
pub enum Fixture { Rim(u32), Bell(u8) }
pub enum Answer { Knock, Lift }
pub struct Request {
    pub request_id: u64, pub run: u64, pub revision: u64, pub cmd: Cmd,
}
pub enum Cmd {
    Craft { station: u8, recipe: u8 },
    Open { dungeon: Dungeon, mode: Mode },
    Join, Lock(Track), Ready, Retry, Abandon,
    Act { actor: Actor, action: Action },
    Answer(Answer), Chest, Exit, Redeem { dungeon: Dungeon, piece: u8 },
}
pub enum Action {
    Move(Cell), Cast { slot: u8, to: Cell }, Face(Facing), End, Retreat,
    Release(Fixture), Strike { slot: u8, fixture: Fixture }, Drink(u8),
}
pub enum Reject {
    BadRequest, WrongOwner, Busy, Stale, OutOfReach, Locked, ShortStock,
    WrongPhase, WrongTurn, InvalidTarget, Veto, Cost, Capacity, Overflow, Store,
}
pub struct Reply {
    pub request_id: u64, pub run: u64, pub revision: u64,
    pub result: Result<Receipt, Reject>,
}
pub struct Receipt {
    pub changed: Vec<Stack>, pub jobs: [Job; 4], pub xp: u32,
    pub sunmarks: u64, pub quarters: u8, pub progression: ProgressionSnapshot,
}
pub struct Stack { pub item: u8, pub after: u32 }
pub struct Job { pub level: u8, pub xp: u16 }
~~~

`run=revision=0` for Open, Craft and Redeem. Allocate a nonzero run ID on Open, start revision 1. Other commands supply current run ID and expected revision. Enforce monotone socket seq independently of durable request IDs. Cache successful response correlated by saved character plus request ID, including original run and expected revision. Check ownership before receipt lookup and before disclosing a revision. A stale nonduplicate gets current revision and a fresh private snapshot. Receipt lists absolute changed stacks in increasing item order, maximum 20, zero for deletion. Item bytes 1..16 use the output table in section A. The remaining bytes are 17 H, 18 P, 19 A (shard), 20 token. XP and Sunmarks here are deltas. Jobs and progression are postcommit values. Empty accepted actions return unchanged values and empty changes. Send a filtered BattleUpdate after Reply to each eligible seat, each using its own view. No partner inventory.

Allow only Crypt Rehearsal/Lesson/FirstClear, Belfry Story and either Resonance(1..3). Host Lock freezes roster, selected track, objectives and deployment. Use Xp for unbonused routes. On standard patrols accept only `Cmd::Lock(track)` from the host with the battle ID as run during placement and the current tactics revision. Starting Ready closes that choice. Each Ready sets its seat bit once, also between rooms. Lobby Join requires same realm, gate, mode eligibility and free second seat. Host may abandon before payment. Wipe or Retreat requires Retry or Abandon. Retry returns to Ready for the same room and roster, with no second key. After victory Exit acknowledges personal Chest or leaves a resumable Answer. No fresh award on Chest. Gate all dungeon actions through Cmd. Reject legacy combat and workshop mutations that bypass leases. Standard encounters retain `CombatMove`, `CombatCast`, `FaceDirection` and `CombatEndTurn`. A move resolves the server's canonical shortest legal path. Spell slots 0..3, Drink 01 or 16. Target Rim by live channel ID, Bell by lit index 0..3 at current revision.

~~~rust
pub struct Tactics {
    pub run: u64, pub revision: u64, pub encounter: Option<Encounter>,
    pub seats: Vec<CharId>, pub mob: Option<u8>,
    pub actors: Vec<ActorMeta>, pub hazards: Vec<Hazard>, pub states: Vec<Status>,
    pub goals: Vec<Goal>, pub track: Track, pub events: Vec<Event>,
}
pub struct Encounter {
    pub dungeon: Dungeon, pub mode: Mode, pub stage: Stage, pub room: u8,
    pub result: ResultKind, pub ready: u8, pub used_tonics: u8, pub weights: u8,
    pub phase: Option<Phase>, pub lit: u8, pub channel: Option<Channel>,
    pub recovery: bool, pub activation: u32, pub attempt: u16,
}
pub struct Channel {
    pub id: u32, pub lanes: [Mask; 2], pub anchor: Option<Cell>,
    pub due: u32, pub eligible: u8, pub waiting: u8, pub hit: u32,
}
pub struct ActorMeta {
    pub id: Actor, pub summoner: Option<Actor>, pub initiative: u8,
    pub join_round: u16, pub base_max_hp: u32, pub vetoes: u16,
    pub range_delta: i8, pub expires_round: Option<u16>,
}
pub enum Edge { Enter, Start, End, Hit, Defeat }
pub enum HazardKind { Glyph, Trap, Portal }
pub struct Hazard {
    pub id: u32, pub source: Actor, pub kind: HazardKind, pub shape: Mask,
    pub trigger: Mask, pub edge: Edge, pub program: u16, pub left: u8,
    pub charges: u8, pub pair: Option<u32>,
}
pub struct Status {
    pub id: u32, pub spec: u16, pub source: Actor, pub target: Actor,
    pub clock: Actor, pub left: u8, pub edge: Edge, pub suppressed: u8,
}
pub enum GoalStatus { Active, Completed, Failed }
pub struct Goal {
    pub id: u8, pub status: GoalStatus, pub count: u8,
    pub last_round: u16, pub first_failure: Option<u64>,
}
pub struct Event {
    pub seq: u64, pub root: u64, pub cause: Option<u64>, pub source: Option<Actor>,
    pub target: Option<Actor>, pub spell: Option<u8>, pub op: u8, pub fact: Fact,
}
pub enum Fact {
    Hit { hp: u32, guard: u32, factor: u16, element: Option<Element> },
    Heal(u32), Shield(u32), Points { pool: u8, delta: i16 },
    Leave(Cell), Step { to: Cell, forced: bool }, Enter(Cell), Stopped(Cell),
    Displaced(u8), Defeat, Spawn(Cell), Remove, Turn(Facing),
    State { id: u32, active: bool }, Hazard { id: u32, active: bool },
    Warn(Channel), Interrupt(u32), Pulse(u32), Cancel(u32), Phase(Phase),
    Bell(u8), Goal(Goal), Tackle { ap: u8, mp: u8 }, HeroEnd(u16),
}
~~~

Grid bit x of row r, upper seven bits zero. Missing second lane is all zero. `due` counts mechanism activations, starting at 1. While waiting is nonzero defer rather than auto-resolve. Initialize waiting = eligible, bit i = seat i, clear on opportunity end or verified loss of eligibility. Revalidate before clearing an involuntary loss. `ready` and `used_tonics` use the same seat bits. `weights` is a cleared bitset west=1, north=2. At most two seats, host at index 0. Room zero before entry, then 1..3. Use existing mob IDs 14/15 for Crypt and 15 for Lesson. Reserve encounter ID 16 for Belfry. Mirror this in BattleSnapshot.mob_id. For the tender append BellArchon as MobKind 12, followed by BronzeSentinel, TideLurker and ThornStalker. The two weights belong to the mechanism, never to the enemy array. Suppress the ordinary empty-enemy victory test there. Phase only on tender. `encounter=None` denotes a standard battle. Channel IDs increase from 1 without reuse per run. History uses a monotone private event sequence per viewer, root = accepted revision, optional cause = earlier visible sequence. Redact invisible causes, filter before numbering, no gaps exposing traps. Environment has no source or spell, synthetic op 255. Reconnect sends current state, no replay of stale animations.

Pair actors with units by `unit.id == slot`, never by vector offset after removals. Up to 12 occupied slots, 32 hazards, 16 timed instances per actor, 2 goals, 256 visible events per root. Bound lengths before allocation. Allocate lowest free slot and increment generation starting at 1. Hold freed slots until root ends. Reject generation, turn, counter or revision overflow. HUD, picking, threat, animation and event consumers must handle all twelve before enabling summons. Public forecasts and commit both call `ActiveBattle::after_for` on a staged copy. The sim-side adapter consumes `Actor` plus `Action`, returns the candidate battle and ordered events or `Reject`, and performs no I/O. Only the authenticated room can commit that result. Hidden hazards are absent from unauthorized views, errors and scores. Show generic uncertainty for the entire applicable action class.

### D2. Static simulation programs

Retain `ClassSpell` and the existing `StateFlag` values Burned 1, Wet 2, Shocked 4, Rooted 8, Guarded 16, Hasted 32, Weakened 64, Poisoned 128. `UnitStatus.flags` remains u8. Use a separate capability mask. The following is the target Rust shape, with D1 value enums mirrored or re-exported by proto. Static tables live in `sim-core`. IDs index validated constant tables, no dynamic script evaluator.

~~~rust
pub enum Pool { Ap, Mp, Lp, Range }
pub enum Who { Caster, Enemy, Ally, Any, Ground }
pub enum Shape { Point, Cross(u8), Diamond(u8), Ray(u8) }
pub enum Occupancy { Empty, Unit, Either }
pub enum StackRule { Refresh, Replace, Independent(u8) }
pub struct TargetSpec {
    pub min: u8, pub max: u8, pub boost: bool, pub axis_only: bool,
    pub occupancy: Occupancy, pub team: Who, pub sight: bool, pub forbidden: u16,
}
pub enum EffectOp {
    Damage(u16), Heal(u16), Shield(u16), Push(u8), Pull(u8), Teleport,
    ApplyState(StateFlag), ConsumeState(StateFlag),
    Drain { power: u16, permille: u16 }, Swap,
    Modify { pool: Pool, delta: i8 }, Steal { pool: Pool, amount: u8 },
    MaxHp(i16), Erode(u16), Grant(u16), Clear(u16), Suppress(u16,u8),
    Place { kind: HazardKind, spec: u16 }, Summon(u8), Dismiss,
}
pub struct Step { pub who: Who, pub shape: Shape, pub op: EffectOp }
pub struct SpellSpec {
    pub id: u8, pub ap: u8, pub lp: u8, pub element: Element,
    pub aim: TargetSpec, pub steps: &'static [Step],
}
pub struct StateSpec {
    pub veto: u16, pub lifetime: u8, pub expiry: Edge, pub stack: StackRule,
    pub dispellable: bool, pub on: Option<Edge>, pub priority: u8, pub program: u16,
}
pub struct HazardSpec {
    pub area: Shape, pub trigger: Shape, pub on: Edge, pub turns: u8,
    pub charges: u8, pub who: Who, pub program: u16, pub private: bool,
}
pub struct SummonSpec { pub species: u8, pub rounds: u8 }
pub enum AiArchetype { Pursuer, Skirmisher, Protector, Controller }
pub struct Plan {
    pub actor: Actor, pub path: Vec<Cell>, pub skill: u8,
    pub target: Option<Actor>, pub end: Facing, pub after_shot: bool, pub score: i32,
}
~~~

**Migration.** Keep `ClassSpell.ops` as the source for legacy spells until all 24 pass differential replay. Lower point and CrossAoe to enemy Point and Diamond(1). Lower Heal, Shield, Teleport and support-only ApplyState to Caster. Preserve existing per-enemy slot order, op order per target, then caster pass for these programs. Snapshot caster and reaction bonuses before each legacy strike. Preserve existing target validator, collision and status clocks. Never execute summary fields (damage, shield, heal) a second time. New programs use the following order.

1. Validate actor generation, turn, footprint, range, sight, vetoes, stock and capacity. Reserve costs on a staged copy only. `min..=max` is Manhattan, boost modifies max only, axis requires same row or column. Allies include caster. Point = centre. Cross = centre plus cardinal rays. Diamond = Manhattan radius. Ray begins at centre along dominant caster-to-centre direction and includes up to n cells. Clip to board, stop rays at hard cover. Recompute recipients at each Step start, sort row, column, slot, generation. Dead actors are ineligible. A veto on a required cast rejects before cost. Vetoed secondary effects skip independently.
2. Veto bits 0..11 in order mean CantMove, CantPush, CantPull, CantSwap, CantTeleport, CantCast, CantDamage, InvulnerableMelee, InvulnerableRanged, Incurable, CantTackle, CantBeTackled. OR unsuppressed sources. CantMove affects voluntary walking. Check movement veto on the displaced actor, swap on both. CantDamage is a source restriction, Incurable blocks healing only. Melee is distance 1, ranged at least 2. Neutral mechanism, self, collision and tick damage ignore directional immunities. Shocked also excludes a tackler. Maximum adjacent eligible Lock determines legacy `lock_dodge_loss` once per voluntary move.
3. **Facing.** Wire North/East/South/West = 0/1/2/3. Pass `Facing::axis()` to `sim_math::facing_multiplier_permille`, whose order is South/East/North/West. Compute (source minus target) dot target forward at impact. Positive or same cell gives **100%**, zero with distinct cells **110%**, negative **125%** including diagonals. A north-facing target (4,4) hit for 40 before resistance from (3,3),(3,4),(3,5) takes 40,44,50 respectively. Walking turns along last step, cast toward selected centre, dominant axis with row on ties. Self and forced motion retain facing. Free Face only on own active turn before End.
4. Start from op power. Apply whole percentage damage plus matching mastery, then Weakened 750 permille if present, then `1000+250*k` for k distinct matching ConsumeState flags in that strike, then facing, then resistance clamped to [-50,75] percent, then Chime Shield. Floor each scale separately with widened products and u32 saturation. Consume Weakened once after a damaging cast. No implicit crit roll. Environmental and collision hits use 1000, no mastery or resistance. Apply guard before HP. Report both actual deltas including shield-only hits. A lethal hit suppresses subsequent push. Drain heals caster by floor(actual HP removed * permille / 1000), permille <= 1000. Heal caps at effective max, Shield adds up to u32::MAX. Erode consumes the previous hit's actual HP loss on that recipient times its permille, floored, once. Signed MaxHp and erosion clamp living maximum to at least 1, clamp current HP down, never heal. Direct changes last to room reset.
5. Modify affects current AP/MP/LP or range offset until next own refill. Clamp AP 0..12, MP 0..9, LP 0..max_lp, range offset -8..8. Steal is the minimum of request, removable amount and receiving space. No range steal. For each displacement emit Leave, Step, Enter, then drain entry reactions before next step. Push away, pull toward source along dominant axis, stop at first obstruction. One neutral 8 collision on the moved target for a blocked push or pull. Emit Stopped then hit then Displaced(actual steps), even zero. Forced motion skips Tackle. Swap reserves both landings together. Teleport requires an empty legal destination and triggers entry once.
6. Grant uses target clock, duration 1..255, Start or End expiry. Refresh same spec/source/target, Replace all same spec on target, Independent up to specified count then reject. Clear removes dispellable matches. Suppress pauses capabilities and subscriptions for n owner ends, lifetime still ticks. Refill resources, consume Hasted (+1 MP) and Shocked, add 1 LP to cap, then existing Burning 8 Solar, Poisoned 7 Root and Rooted zero MP. Stop on death. Run Start subscriptions, expire Start instances. End subscriptions precede End expiry. Count the next matching edge strictly after grant, including current turn's future closing edge.
7. Glyph fires at declared edge. Trap spends its charge before emitting its Enter program. A portal pair consists of the same caster's two successive placements of that spec. First end dormant, second links both by first object ID. Transit once per pair per root to the other empty centre. Expiry removes both. Durations tick on owner End. Summon indexes SummonSpec, uses the species nonleader base profile and requires rounds 1..255. Summons inherit team, store owner ID, start at next round tail and expire immediately before `join_round+rounds`. Despawn on owner death, expiry or Dismiss. Dismiss targets own summon only. Remove owned board objects on defeat. Recheck life and occupancy before every continuation.
8. Sort subscriptions by ascending priority, source actor, instance ID, operation index, insertion ordinal. Drain FIFO before next primary op, no host recursion. One dispatch per (root,subscriber,trigger event). Validate acyclic programs and maximum expansion offline. Stop the entire staged action including automatic turns on 257th event, cycle, overflow or invalid required placement. Revert cost and log, return typed failure and quarantine broken content outside simulation. Resolve simultaneous elimination as party loss after mandatory reactions. Only a committed root advances objectives.


### D3. Utility search

Run in native deterministic simulation only. Use public occupancy and the same staged path, casts, LoS, hazards, vetoes and resource tests as a hero. Search Hold, walk only, skill only or shortest legal walk then one skill. For a Skirmisher also consider one shortest retreat after a legal stationary shot. Set `after_shot` only for a retreat following that shot. Expand equal paths South, East, North, West. Remove duplicate plans. No wall-clock budget. Candidate skill IDs are 0 Hold/walk, 1 Strike, 2 Guard, 3 Push strike, 4 Pull strike. Each attack costs 1 AP. Use `turns::attack` range and power. Guard grants 18 at range 1..2 to a wounded unshielded ally in sight. Controls strike first, then apply Wet, Rooted and Weakened and displace one tile if alive. No unannounced extra skill. Boss scripts preempt utility.

All features are integers 0..10. Let f(d,c) = min(10, floor(10*d/max(1,c))). Use actual losses after guard. K = 10 on hostile defeat, I = 10 on interrupt, otherwise zero. D and A are capped sums of f(HP plus guard lost, starting effective max HP) for foes and friends including self. C is positive reduction of nearest living foe distance. S is nearest foe distance if in own firing band with clear sight, else zero. E counts distinct opposing (actor,skill) pairs able to hit the endpoint on a fresh opening without moving. T is AP plus MP forfeited to Tackle. P is f(reduction in the highest visible incoming single hit to one ally, ally max HP), maximize over allies. G uses the same denominator for newly granted guard the hit would consume. L counts previously open hostile straight shots newly occluded by this actor. N counts distinct previously safe enemy walk endpoints newly threatened by this plan's hazards. X is hostile displacement steps. Clamp counts and differences before multiplication. Empty maxima are zero.

| Role | Maximize in i32 | Fixture |
|---|---|---|
| Pursuer | `5*K + 3*D + 2*C - E` | Bell Hound takes lethal flank over closer nonlethal hit |
| Skirmisher | `4*D + 3*S - 4*E - 2*T` | Echo Wisp keeps sight without losing attack AP |
| Protector | `5*P + 3*G + 2*L - 2*E` | Cloister Sentinel interposes or guards the wounded beetle |
| Controller | `5*I + 3*N + 2*X - 5*A` | Latchback displaces onto a warned stripe only if legal |

For Controller, N also includes newly marked next-stripe endpoints and the actual landing when a push or pull moves a foe from safety into the frozen stripe. If no positive plan, choose legal Strike with greatest D, else first shortest approach to a cell in legal firing range and sight, truncated to available steps, else Hold. Break equal utility by less friendly HP loss, lower AP+MP spent, skill ID, target slot then generation (None last), final row, column, path in expansion order, before-shot first. Final facing minimizes sum over visible foes of `angle*(11-min(10,distance))` using front/flank/rear angle 0/4/10, ties North, East, South, West. Retain the species map for existing fights until parity tests pass. For the new cast assign Bronze Sentinel Protector, Tide Lurker Skirmisher and Thorn Stalker Pursuer. A model name alone never spawns a combatant.

### D4. Challenges

Preserve legacy challenge IDs 0 Untouchable, 1 Backstabber, 2 Blitz, 3 ElementalFinisher, 4 FirstBlood, 5 Vanguard and status order Active/Completed/Failed. New IDs are 6..8. Existing standard patrols use one from 0..7. Resonance uses only 6..8, monitored in room 3. No new modifier on story, rehearsal, first clear, lessons or Ring. Apply the new track payment in place of the old XP and money uplift. Never add a currency bonus.

| ID | Monitor from committed event facts | Failure |
|---:|---|---|
| 0 | Finish without party HP loss | Any positive hero HP loss even when healed later |
| 1 | At least one hero rear strike with positive contact | Missing on victory |
| 2 | Finish by end of round 3 | Round 4 opens |
| 3 | Last enemy defeated by direct elemental hero cast | Different final cause |
| 4 | First defeat is hostile during round 1 | Hero first or round 2 without kill |
| 5 | Each living hero ends within Manhattan 2 of a living hostile | Any violating HeroEnd before victory |
| 6 Hold the Line | End adjacent to a hostile in two distinct rounds after round 1, count party once per round | Fewer than two on victory |
| 7 Clean Crossing | At least one voluntary path of positive length with no Tackle loss | Any actual AP or MP loss to Tackle, or zero walks at victory |
| 8 Silence the Bell | Interrupt a tender warning before due, by a hero | First resolved hostile pulse, even if it missed, or no interrupt at victory |

Filter 8 outside Belfry. Filter 6 without a reachable orthogonal contact tile, 7 without a legal opening walk and 8 without a possible channel interrupt. Use initial board templates, legal path search ignoring other heroes for contact feasibility, actual opening budgets for walk and interrupt. Reject incompatible pairs (0,5) and (2,6). Freeze sorted eligible IDs before Ready, select index `seed % len`, remove it and incompatible IDs, select second by `(seed / first_len) % remaining_len` if required. Empty list ends selection. Store server-assigned u64 seed and chosen IDs across retries and reconnects. Never accept a client seed.

Keep the first failure event, display the precise failed action and allow legal play. Hover uses staged facts to warn. Success remains provisional until final victory. First completed goal pays chosen track, second pays the other, each at most +25%. No stacking twice on one track. Standard patrol track defaults to XP unless host selects Loot before Ready. Use C with q=0, one ordinary base pick and regional material for extra units. Four successful one-pick loot victories yield one extra material. 45 XP with XP success yields 56. Retreat, defeat and abandonment grant no challenge credit.

## E. Local REA comparison

**Question.** How much progression and encounter complexity should be visible before a first key craft, and which numbers can the installed clients actually substantiate?

Read-only census 2026-12-19 under `~/Library/Application Support/Ankama/Games/`. Loaded local `../rea/src/domain/unityfsFormat.ts` and `zipEndOfCentralDirectory.ts` in memory. All 212 Dofus content data bundles reported complete UnityFS v8 headers, flags 579, aligned headers and matching declared lengths. For five selected data roots, inspected ordinary size-checked compressed blocks and serialized type trees, resolved dictionary references and checked full object consumption. Wakfu had 114 bdata, four language and one data JAR with single-volume ZIP end records. Counted the standard English and French property indexes separately, 159,397 distinct keys each. No game launched. No method bodies, assets, strings or source imported. [Evidence register D1, K1 and K2](../design/ANKAMA_COMBAT_MECHANICS_DEEP_DIVE.md) provides the matching install context.

| Measure and denominator | Dofus 3 Unity | Wakfu | Solvane decision |
|---|---|---|---|
| Job curve and recipe width | 23 jobs, 15 job IDs across 4,768 recipes. Result levels 1..49, 50..99, 100..149, 150..199, 200 have 1,420 / 883 / 826 / 817 / 822 recipes and median input widths 3 / 5 / 7 / 8 / 8. Job XP thresholds absent in those rows | 125 English craft namespace entries, 21 table entries and 12 level or XP related keys. No authenticated numerical XP table in this sample | Four jobs, 20 levels, 19,000 XP to cap. Two material types per order. Players can price a key immediately |
| Set tiers | 961 definitions, 534 non-cosmetic. Counting nonempty effect buckets from 1, 269 have exactly tiers 2 and 3, 98 only tier 2, 83 exactly 2 through 4 | Five keys with a dedicated set segment and trailing field, two concerning bonus or pieces. No reliable tier distribution from these labels | Four disjoint triplets with additive 2pc and 3pc previews. A 2+2 mix still works |
| Room depth and access | 207 dungeon definitions. Map list lengths 1..15, mode 5 (75), length 2 (50), length 1 (42), length 3 (8). 128 with nonempty required-object lists. Map count is a proxy for room count | 112 dungeon namespace entries. English and French content family 89 each have 3 / 5 / 4 / 1 numbered room mentions for indices 1 / 2 / 3 / 4. No proven per-dungeon join. 54 dungeon Stasis keys, six numbered labels, 27 bonus tooltip variants | Three playable rooms each, two permanent clear routes and three paid replay tiers. No key needed for a story beat |
| Challenge bonus rate | 866 records, seven categories, zero fixed XP or loot multiplier fields. A separate ten-level intensity series spans 0.50 to 3.00 and cannot establish a challenge rate | Nine challenge reward keys and five dungeon challenge keys in each language, zero literal numeric percentages in either subset. Live rate unknown | One success gives +25% on one track. Two give +25% on each. Show exact quarter credit |

For reproduction, Dofus uses the jobs, recipes, item sets, dungeons and challenges data roots in `DofusContent/Content/Data`. Count recipe ingredient ID array length by result level, including all definitions. Count map array entries without entrance or exit fields. For Wakfu use `contents/i18n` standard members only, unique keys split at the first equals sign. Match craft and dungeon prefixes followed by a dot. Within craft match level, xp or exp case insensitively. For room evidence count single-digit room or salle markers in family 89. For rate evidence match challenge followed by reward anywhere in the key and the dungeon challenge subgroup separately. Retro was a pacing cross-check only. Its installed challenge clip directory contained 50 SWF files. Clip count cannot establish objective count or payout. Unknown server rates stay unknown. All Solvane formulas above are design choices.

## Delivery and falsification

1. **Persistence first.** Test zero stacks, malformed slots, protected samples, two simultaneous last-stack spends, failed second debit, identical retry after restart, both-seat rollback, 19,000 XP cap, one-shot awards and every 4-slot combination (4 choices per slot including empty, 256 loadouts). Compare client preview, persisted roster and battle refill.
2. **Protocol next.** Reject v10 on v11 endpoints. Round-trip all variants, invalid widths and trailing bytes. Compare all six Orders x four slots x 81 targets with the existing resolver, including state ticks, guard, reaction, collision, death and cast cost. Exercise fifth actor, stale generation, 32/33 hazards, 256/257 events, directed immunity and hidden-trap indistinguishability. Permute AI storage order.
3. **Run safety.** Test solo and duo phase boundaries above, skipped phase, zero-distance wall push, paired release, conflicting last safe tile, lethal opening tick, skipped weight, phase cancellation, disconnected responder, post-boss reconnect, both personal endings, repeated chest and receipt replay. Verify 81 tile centres per chamber, cover masks and the four pad bindings independently of rendering.
4. **Future Rust gates.** Scalar math stays zero-dependency in `sim-math` with Kani and Lean-targetable bounds for costs, drain, tier arithmetic, facing, thresholds and score extrema. Use Stateright for stage, response, payment and exactly-once transitions. Require `just pr-ready`, `just check`, `just verify-formal` and `just wasm-build` under the current ratchets. These are acceptance criteria for 21B. This ADR records a design and offline asset checks only.

## Offline verification receipt | 2026-12-19

Blender 5.3.1 built both GLBs from `tools/blender/build_belfry_and_act1_cast.py`. Cycles photographed fresh imports, with roots arranged for the camera. The arena uses authoring metres and 1 m cells. The cast ships in display positions 3 m apart. Spawn one named root with its display translation reset. Forward is glTF -Z for the six cast models. Three NPCs use individual 24-joint skins with rigid part weights and hand sockets. The three creatures are posed meshes. Animation and runtime integration are outside this delivery.

Both `python3 tooling/check_coplanar.py assets/runtime/dungeon_belfry.glb` and `python3 tooling/check_coplanar.py assets/runtime/act1_cast_pack.glb` exited 0 with empty stdout. The CLI globs a directory. The file-level checks below used its `scan_glb(Path)` and counted all triangles with `parse_glb_triangles`, cross-checked against the GLB index accessors.

~~~text
=== dungeon_belfry.glb: 0 coplanar overlapping triangle pairs ===
triangles 57488 bytes 3329636
=== act1_cast_pack.glb: 0 coplanar overlapping triangle pairs ===
triangles 38980 bytes 1857096
~~~

Both [Belfry](../../assets/runtime/textures/dungeon_belfry_preview.png) (1600 x 900) and [cast](../../assets/runtime/textures/act1_cast_preview.png) (1800 x 1000) plates passed visual inspection. All three bounds, 243 centres, five cover cells and 12 lights matched the export. Every cast root reaches the floor at y = 0. Python AST inspection found 44 functions, longest 57 lines. Catalog comparison matched seven stations, the first 15 orders, four sets and eight thresholds. Enumerated 256 loadout counts and checked all 20 cumulative job thresholds.
