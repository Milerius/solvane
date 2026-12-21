# ADR-0026 | Tactical arenas, group fights, elemental ways and 12-spell kits

- **Status** Proposed for Fleet 23B, 23C and 23D. Design only, pending implementation and playtests.
- **Date** 2026-12-20
- **Owners** Combat design and simulation, zone and persistence, client and content QA
- **Context** [Evidence and current defects](../design/ANKAMA_CLASS_SPELLS_ARENAS_AND_GROUP_FIGHT_REA_AUDIT.md), [ADR-0019](ADR-0019-combat-ux-tactical-mode-and-systems.md), [ADR-0022](ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md), [ADR-0025](ADR-0025-act1-dungeons-professions-and-set-bonuses.md)
- **Changes** Supersedes world deployment, ordinary joins, turn order, decks and new-run seat limits. Retains the world reactor, Chronicle gates, legacy run entitlements and shared deterministic combat. Leaves the starter match alone.

## Decision and tradeoffs

Use authored 13x13 instances. Choose a firing lane, a flank or cover before Ready. Allow one to four heroes against one to four visible monsters. Commit a roster and a ten-slot deck at admission. Use one compact rule table for prediction and authority. Publish names, art references and longer explanations separately.

The 7-tile guarantee is a Solvane choice. Dofus median nearest markers measured 5. Extra space costs opening tempo, so every Order gets a ranged or positional option at level 1. Instances cost a transition and new room art, but remove dependence on overworld cliffs. Arbitrary terrain crops cannot guarantee usable lanes. Equipping all twelve would remove a late deck decision. An executable JSON interpreter would add size and another source of truth.

## 1. Board contract

One cell is one metre. North is decreasing z. Columns x and rows z run 0..12, index 13z+x, center (6,6), camera extent 6.5 m. Use bit x in each u16 row, high three bits zero. Carry BoardId, rotation 0..3, anchor and room revision. Rotate all masks, directions, spawn facing, warning paths and art by repeated (x,z) -> (12-z,x). Keep overworld position, facing, space and return lease per participant. Ignore world collision inside an instance.

| Glyph | Ground | Enter or target center | Blocks LoS | Forced entry |
|---|---|---|---|---|
| `_` | Floor | Yes | Living actor | Move one step |
| `B` / `R` | Blue / Red starting floor | Own side during placement, ordinary floor thereafter | Same as floor | Same as floor |
| `#` | Solid pillar | No | Yes | Stop before it, 8 neutral collision |
| `~` | Pit or chasm | No | No | Stop on lip, 12 neutral damage and Rooted next activation |
| `.` | Cut edge or void | No | No | Stop before it, 8 neutral collision |

Board boundary and occupied destination also stop with 8. Charge once per displacement to displaced actor, shield first, no facing, reaction, resistance or further displacement. No actor falls off the roster. Voluntary movement, teleport and ordinary cast centers require floor. BFS visits South, East, North, West at one MP per step. Charge tackle once per accepted walk.

Trace the open segment between centers using integer boundary crossings, comparing odd boundary numerators by cross multiplication. Step both axes on exact ties. At a corner block only if both flanking cells are opaque. Exclude endpoints, test intermediate living actors and pillars, ignore corpses. Shooter is excluded even for hypothetical moves. Test reversal. Footprints clip to floor and cannot spread through a pillar from the center. For this secondary ray ignore units, preserve the corner rule.

### Seven authored templates

Each block has 13 rows in world order. Both teams have six candidate pads. Numerical checks use all 36 cross-pairs per board, without units. Distances are Manhattan. Route bounds are the minimum and maximum of shortest walks.

| Board | Floor incl. pads | Solid | Pit | Min | Mean | Route bounds |
|---|---:|---:|---:|---:|---:|---:|
| 1 Dawnbreak Meadow | 132 | 5 | 6 | 7 | 402/36 = 11.17 | 10..16 |
| 2 Sun-Dew Bridge | 123 | 6 | 15 | 7 | 406/36 = 11.28 | 10..16 |
| 3 Silent Crypt | 126 | 8 | 6 | 7 | 398/36 = 11.06 | 7..16 |
| 4 Valdoria Plaza | 139 | 8 | 5 | 7 | 416/36 = 11.56 | 7..16 |
| 5 Solmere Marsh | 112 | 5 | 19 | 7 | 404/36 = 11.22 | 10..18 |
| 6 Aethelwood Ruins | 127 | 10 | 7 | 7 | 406/36 = 11.28 | 9..17 |
| 7 Belfry Chambers | 129 | 6 | 6 | 7 | 402/36 = 11.17 | 7..16 |

#### 1. Dawnbreak Meadow

Broad north approach, two central fissures for ranged cover.

~~~text
...______....
.__________..
____________.
_B__#______R_
__B__#____R__
_______#____.
_BB___~_~R_R_
______~_~____
._B_____#_R__
_B_#_______R_
.___~~______.
.._________..
....______...
~~~

#### 2. Sun-Dew Bridge

Broken water channels divide two inner crossings and the outer banks.

~~~text
.._______....
.____~~~___..
.____~~#____.
__B___~___R_.
_B_#____#__R_
_B____~______
__B___~__R___
______~____R_
_B__#____#_R_
__B___~___R_.
.____#~~_____
..___~~~____.
....._____...
~~~

#### 3. Silent Crypt

Paired sarcophagi interrupt side aisles around a clear central shot.

~~~text
..._______...
.___________.
._____~_____.
_B__#___#____
_B____~___R__
._B_#___#__R.
._B______R__.
__B_#___#__R.
______~___R__
_B_~#__#___R_
.____~~_____.
..________...
...______....
~~~

#### 4. Valdoria Plaza

Use the fountain enclosure for short flanks or fire down the avenue.

~~~text
.._________..
.___________.
_B__#___#___.
__________R__
__B~_______R_
___~_#_#___R_
_BB______R___
.____#_#_~___
__B______~_R_
______~___R__
_B_#____#____
.__________..
.._______....
~~~

#### 5. Solmere Marsh

Central pools protect shots but lengthen the walk around the reeds.

~~~text
....____.....
..________...
___~~_______.
_B_#~~_~~__R.
__B__~#___R__
.__~____#____
__B~__~~~R___
_B______~_R_.
_B_#_~__~__R_
._B__~_#___R_
.____~__~~__.
.._________..
...._____....
~~~

#### 6. Aethelwood Ruins

Staggered walls reward diagonal attacks across the upper breach.

~~~text
....______...
.___________.
___#_#______.
__B____#__R__
_B__~__#_#_R_
_B__~_~______
._B_#____R__.
______~~_~_R_
__B__#____R__
_B___#__#__R_
.__~_____#__.
._________...
..______.....
~~~

#### 7. Belfry Chambers

A central line of fire competes with side routes to the bells.

~~~text
...._____....
.___________.
.____~_~____.
_B__#___#__R_
__B_______R__
._____#__~__.
_BB______R_R_
.__~__#_____.
__B_______R__
_B__#___#__R_
.___________.
.__~____~__..
...______....
~~~

**Opening test.** On the canonical boards, against the stationary leader alone, walk from (2,6) until a free-aim shot has LoS and is within range. A range-4 starter needs 3 steps on boards 1,2,3,4,7 and 5 on boards 5,6. At range 5 the costs are 2 and 4. At range 6 they are 1 and 3. Within 3 MP, the number of floor positions outside the leader's direct ray is 5,6,13,14,4,4,11 respectively, counting the start if covered. This gives Meadow a same-turn shot for all six Orders while Marsh and Ruins reward positioning. Cover from one stationary leader cannot guarantee safety from a moving pack.

**Assignment.** Ring and Meadow use 1, Bridge 2, Crypt 3, mainland patrols 0/1 use 4, 2/3 use 5, 4/5 use 6, Belfry uses 7. Ring remains a private tutorial. Place Red leader at (9,6), Blue initial at (2,6). Fill other Red pads by greatest distance from nearest occupied Red then ascending cell index. Fill Blue joins by shortest distance to (2,6) then index among vacancies. Face nearest opponent, tie by actor ID. Use canonical unrotated indices for ties.

**Room bindings.** Rotate Crypt 0/1/2 quarter-turns by room. Compute stripes before rotation. Room 1 warns columns 4 and 8, room 2 uses pillar cover, room 3 alternates column 4 and row 6. Preserve current damage and tell duration. Belfry uses rotations 0/2/0. West, east, north, south bell pads are (3,6), (9,7), (6,1), (6,11). Bells are nonoccupying devices on those pads, target by device ID through the same range, pattern and LoS validator. Replace the old outside-board exception. Start lanes at (9,1) south or (0,8) east, stopping at solids. Compute boss patterns in canonical space, reject any with no joint legal escape and publish before affected activations. Preserve phase thresholds, interaction cost, reward tracks and tier ownership from ADR-0025 except explicit changes here. Reauthor 9x9 support surfaces and move every socket before enabling new rooms.

**Reject** illegal glyphs, overlapping or fewer than six pads per side, unreachable floor, either blocker missing, fewer than two cardinal exits per empty pad, Blue x Red distance <7 or disconnected deployment. Verify rotations, reversible LoS, movement and inverse picking. Simulate all occupied subsets up to four pads per side. Require a team route, a protected approach and productive action by round two for a level-1 deck. Revise any failing layout or encounter. Never fall back to adjacent spawns.

## 2. World packs, placement and admission

**PackSpec** holds pack ID, generation, space, realm, anchor route, board, roster of (actor ID, species ID, level, leader bit), region, encounter credit ID, reward policy and last victory tick. World pose, hover, combat and rewards refer to the same frozen generation. Move the leader along a checked loop, followers trail by 0.8 m of path distance using earlier valid samples. At corners keep the last valid pose. Show each distinct silhouette, a count badge on overlap and a single selectable footprint. Pause at reservation. Victory advances generation after 25 seconds. Retreat or defeat returns the same roster without payment.

| First profiles | Members in leader order, number is level | Pack Level | Purpose |
|---|---|---:|---|
| Meadow | Bell Pup 1 | 1 | First open fight beside tutorial exit |
| Bridge | Echo Wisp 2, Bell Pup 1 | 3 | One pursuer, one ranged threat |
| Plaza | Bell-Hound 2, Bell-Hound 1, Chalk Beetle 2 | 5 | Protector and two routes |
| Marsh | Tide Sentinel 3, Thorn Wisp 2, Wild Bell Hound 3 | 8 | Push across the pool |
| Ruins | Thorn Wisp 4, Briarback 3, Echo Wisp 3, Bell Pup 2 | 12 | Pin, peel and break cover |

Use additional island pack IDs for Meadow and Bridge. Pay practice XP only, 15 and 25 per eligible hero respectively, once per saved character per profile. No coins, seals, gear or Chronicle substitutions. Preserve original island single-species quest fights as joinable story variants with personal one-time gates. Mainland even IDs use these regional profiles, odd IDs retain the two-member legacy lineups at levels (2,1), (3,3), (4,3) respectively. Keep the 0/1 hound leader distinction explicit per member. Preserve quest evidence for IDs 1,3,4. No regional, starter, render or AI lookup may assume a contiguous species range.

Hover, keyboard focus or touch inspection shows every name, role and level, summed Pack Level, recommended seats equal to member count, board thumbnail, possible item pool, personal XP, Sunmarks, first-clear eligibility and star breakdown. Each member level above 1 adds 5% of species base HP and 2% of base attack before group scaling for mainland and new practice packs. Display level from the roster.

### Authoritative state machine

`Roaming -> Placement -> CommitPending -> Active -> SettlePending -> Finished -> Respawn`. New rooms return to Placement with the committed party. Writer failure before first commit returns to Placement with no charge while time remains. Never race actions with pending writes.

1. Activate a reachable pack and confirm Fight. Zone verifies session, same realm, space and generation, no travel, other fight, occupied lease or incompatible quest. Ordinary reach is 3,500 mm in 3D inclusive. Keep Ring at 2,500 mm and gate interactions at their authenticated stands. Reserve once. Publish crossed swords in the overworld and team pads in the instance at the same revision.
2. **Phase::Placement.** Blue filled diamond and ring, Red hatched triangle and chevron, visible team symbols on units. Empty allowed Blue tiles pulse. Click or focus and confirm any free Blue pad for a snapped relocation, zero AP/MP, no walk, tackle, field trigger or attack. A ghost marks a pending selection. Only accepted state becomes solid. Occupied, Red, stale or outside clicks leave the actor in place with a reason. No unrequested swap. Red positions are visible and fixed.
3. Server deadline **300 ticks at 100 ms = 30 seconds** from reservation, no join extension. Show seconds rounded up, amber at 10 and a discreet sound at 5. Space or Ready sets that seat's bit. Unready unlocks only that seat before commit. Bind readiness to the roster revision. A join, leave, bot change or material roster change clears all bits. Moving an unready actor changes snapshot revision only. All enrolled humans ready starts immediately and closes joining atomically. Warn that solo Ready closes joining. Do not carry key repeat or held Space into End Turn.
4. **Join Fight.** Up to three more seats via the marker or nearby list. Show count, time left, difficulty after joining and access reason. Same realm, eligibility, range and free pad required. Host modes Open, Friends, Invite and Closed. Changes apply to future entries. Friends uses a verified relationship or explicit invitations if unavailable. Bind invitations to saved guest, battle and deadline. Same-account duplicate, bot impersonation and fifth seat fail. Host may add or remove a server companion before commit in ordinary fights. Companions use level-1 kits, host-level stats without gear, deterministic AI and auto-Ready. Resolve one best legal action at a time, prioritizing lethal hits, saving a below-quarter-health ally, then highest damage after a walk. Break ties by least movement, lowest slot, actor ID and cell index. If no attack is possible, approach the closest reachable target safely then pass. Never take more than six actions per activation. Never silently replace a human.
5. Host independently enables or disables spectators, default off. Require same realm and nearby admission. Watchers receive a delayed one-round public frame, never private stats, deck, chat, loot, hidden fields or action capability. Cap eight viewers. Revocation clears pending frames. Show open count until lock, then Watch or Locked through resolution. Remove icon on release.
6. Ordinary timeout commits connected occupied seats at last legal position after removing disconnected seats. No humans means cancel. Paid or consent-bearing modes require every explicit Ready including each new room. On timeout before debit cancel without charge, after debit suspend at checkpoint. Transfer a departing host to earliest remaining human seat. Freeze participants, decks, stats, gear, challenge, board, scale and quotes. Atomically recheck prerequisites before debit. Publish turn one only after success.
7. Order races by mailbox. Process expiry before commands stamped at the deadline. Reject stale revisions with the current view at zero cost. On active disconnect keep a seat for 300 ticks, auto-pass after its 200-tick turn budget, then mark absent at grace expiry. A returning owner reclaims at the next turn before expiry. All gone suspends paid progress or ends ordinary combat without reward. Voluntary retreat forfeits that seat only, final human retreat ends the party. Paid abandon requires unanimous full human roster consent, otherwise retain checkpoint. Never grant a second action on reconnect.

### Initiative, scaling and settlement

- Sort each side descending Initiative, then ascending stable actor ID. Compare mean Initiative by cross multiplication. Higher side starts, Blue wins ties. Interleave queues then append remainder. Freeze schedule for the room, repeat it each round, skip defeated and absent actors. The round increments on queue wrap, even with its first actor dead. Example Blue 82,50,45 against Red 72,40 yields B82 R72 B50 R40 B45. Monsters use 40 + 2 x level + archetype bonus (Pursuer 6, Skirmisher 10, Protector 0, Controller 4). Unrated legacy dungeon monsters use level 1 for ordering only. Separate round-start warning, per-actor refill/ticks, action, end and round-end pulse. Resolve pending deaths before selecting a seat. Publish next two rounds and reasons for skips.
- Let N count committed heroes including companions. Multiply leveled enemy HP by (100 + 45 x (N-1))%, attacks by (100 + 8 x (N-1))%. Four seats give 235% HP and 124% damage. Floor each stage, minimum 1 for positive amounts. Do not add enemies on join. Freeze through withdrawal. For new Crypt and Belfry instances admit 1..4 humans, zero bots, validate every key, use identical seat factors on solo base instead of the old duo override, then existing tier factors 100/120/145/175%. Never multiply a hazard twice. Keep Ring and rehearsal solo. For four heroes in Crypt replace room transitions that truncate to the first hero. Carry all seat IDs, refill each survivor and revive defeated participants only between cleared rooms as in the full-room reset.
- **Mainland only.** Stars = min(3,floor(idle eligible ticks/6000)), one per ten active roaming minutes since last victory. Freeze at reservation, reset on victory. Track idle time on server. For region r = 0,1,2 let X=45+10r and M=25+10r. For H human seats at lock, c=1 on challenge success else 0, pay each eligible hero floor(X x (100+5 x stars+5 x (H-1)+25c)/100) XP, M Sunmarks, one seal and one existing deterministic personal regional item. Preserve the current skip-owned rotation and material fallback. No challenge coin bonus. Example Valdoria, two humans, two stars and success gives 63 XP, 25 Sunmarks, one seal and one roll each. Show base and conditional amounts separately.
- Death alone does not forfeit. Include committed humans who acted or whose turn was never reached before victory, including temporary disconnect within grace. Exclude voluntary leavers, expired absences, bots and watchers. No payout without an eligible human. Track action eligibility from server events. One-time island awards and dungeon receipts replace mainland payment entirely. Freeze already admitted runs on their saved policy, including the current paid 140/175/210% XP and currency policy where applicable. For new v12 runs use ADR-0025 track XP and material quarters, no currency multiplier. Show policy version and exact amounts before key commitment. No star, group payout or second settlement there. Filter First Blood unless a round-one kill is legal. Start Vanguard at each hero's second activation. Do not roll impossible tutorial objectives.
- Transaction key (durable room, battle, saved character, grant kind) or (run, saved character, grant kind). One writer transaction verifies frozen owner set, updates progression, personal quest evidence, inventory, receipts and terminal checkpoint for all. Store full terms, effective item, results and roster fingerprint. Identical replay reads prior result, changed terms fail. Roll back all on one failure and retry the staged settlement. Publish terminal frames only after durable success. Keep paid admission and use of tonics revisioned. Terminal status Victory, Defeat, Retreat or Suspended is independent of loot presence.

## 3. Elemental Ways, progression and [C]

Names and indices stay Solar [Fire] 0, Tide [Water] 1, Gale [Air] 2, Root [Earth] 3. Each Order has three Ways. Each Way has a starter, setup or movement option, and payoff. Order utilities are neutral, use the same resource pool and cannot receive mastery. Two passive unlocks are always active at levels 4 and 12 and consume no bar slots.

**Budget.** Keep +5 per level above 1 including multi-level gains. Allow one-point or batch allocations and a reversible preview before confirm. One point buys Vitality +5 HP, Solar/Tide/Gale/Root +2 matching mastery, Initiative +3, Lock +2 or Dodge +2. Keep universal Power from equipment and charms. On migration refund spent character Power one for one, retain other investments and unspent balance. Once per character and rules version record the refund and old value. Preserve points above the soft caps for free redistribution. Free full reset out of combat at an altar. No change during a lease. Reject a new spend on a missing Way or a capped stat. Show any inherited inactive points and a reset link.

| Order (ClassId) | Ways A / B / C | Base Lock / Dodge / Initiative | Build question |
|---|---|---|---|
| Aegiswarden (0) | Solar / Root / Gale | 45 / 10 / 42 | Burn, hold or counterpush? |
| Riftweaver (1) | Tide / Gale / Solar | 15 / 45 / 54 | Prime, reposition or detonate? |
| Hearthdruid (2) | Solar / Tide / Root | 25 / 30 / 46 | Trade healing for pressure or restrain? |
| Golemsmith (3) | Solar / Root / Tide | 45 / 10 / 40 | Heat, fortify or displace around a cairn? |
| Briarhex (4) | Root / Tide / Solar | 30 / 25 / 48 | Spread poison, drain or cash out burning? |
| Galeblade (6) | Gale / Tide / Solar | 15 / 45 / 58 | Open a flank, mark or execute? |

**Authoritative calculation.** Carry total stats and their breakdown, never add class bases a second time. Base HP 140 + 12 x (level - 1), then flat bonuses. AP/MP 6/3 plus gear, LP 6 maximum, start full and regain 1 at each own start. Cap effective starting AP at 10 and MP at 6 before temporary effects. Match the existing Lock versus Dodge tax in the audit. Initiative uses the table plus points and gear. Attribute spend cap 50 per mastery, 20 per Initiative, Lock or Dodge, no Vitality soft cap. Keep checked storage bounds. Mastery M = min(150,2 x invested + matching equipment + universal set mastery + specialization). Power P = min(50, universal damage bonuses).

1. Direct damage D = floor(base x (100 + P + M)/100). Then floor independently after Weakened x 0.75, reaction x (100 + 25 per matching consumed flag)/100, facing x 100/110/125%, boss vulnerability and resistance x (100 - clamp(R,-50,75))/100. Immunity zeroes damage before these steps. Shield before HP. Use wide intermediates, saturate final storage, display actual capped loss.
2. Elemental heal and shield scale by (100 + floor(M/2))%, ticks by (100 + floor(source M/2))% with source mastery frozen on application. Neutral aid stays flat. No facing or reaction on these. Total shield cap floor(max HP/2), excess discarded. Heal caps at missing HP. Monster resistance uses the existing species vector. Hero resistance is equipment plus set by affinity, same clamp. Assign enemy hit elements by species profile, baseline Pursuer physical, Protector Root, Controller Solar, Skirmisher Tide, overrides explicit per species. Physical and collision ignore elemental resistance. Show each override.
3. Keep ADR-0025 triplets, pieces and current cumulative bonuses. Add one Way specialization per set as follows. Two pieces add +6 matching mastery. Third adds another +6 and +8% resistance to that element, plus the listed rider. Distinct slots only. A 2+2 split grants both smaller bonuses. Count by worn piece ID, never inventory quantity.

| Existing set | Specialization | Additional third-piece rider |
|---|---|---|
| Dawnbreak Initiate | Solar | Burned ticks +2 base for owner |
| Sun-Dew Artisan | Tide | First effective heal each own turn adds 5 neutral shield to patient |
| Valdoria Vanguard | Root | +8 Lock |
| Bell-Archon Relic | Gale | +8 Dodge |

**Level 11 Warden comparison.** Hold other gear modifiers at zero for isolated arithmetic. Spend 40 Solar and 10 Vitality for 310 HP, M80 and D36 on a base 20 front hit. Burn ticks for 11. Or 30 Root and 20 Lock gives M60, Lock 85, 260 HP, a base 20 Root shield becomes 26, and a Dodge 25 opponent loses 1 AP and 3 MP leaving. Or 30 Gale and 20 Initiative gives M60 and Initiative 102, a base 18 Gale hit becomes 28 before push and 12 more at a pit. Equipping the Solar three-piece adds the existing +5 universal mastery plus 12 Solar on top of M80, yielding M97 before piece stats and floor(10 x 1.48) = 14 per burn tick. [C] shows the precise per-item contributions, caps, affected spells, resistance, next initiative rank against the inspected pack and escape cost versus the selected enemy. Confirm and reload must match the next battle snapshot.

## 4. Executable spell specification

All numbers below are original balance candidates. Table order is the unlock sequence, repeated for each class. Public SpellId is 32 + 12 x **row index in the Order table** + ordinal 0..11. Thus IDs 32..103, with 0..23 reserved for old saves and 255 for empty wire slot. Passive IDs are 128 + 2 x row index + ordinal 0..1. Names below are English design labels. Generate keys from stable IDs, never from translated names or current slot.

| Column | Meaning |
|---|---|
| Way | Solar, Tide, Gale, Root or Order (neutral utility) |
| Cost | AP/MP/LP. Pay once after validation. No borrowing or partial debit |
| Range | Inclusive min..max Manhattan to center. 0..0 self. Diagonal distances are even |
| LoS | Y requires the shared ray. N skips the center ray only |
| Aim | Free, Linear (same row or column), Diagonal (equal absolute deltas, nonzero) |
| Center | E living enemy, A living ally including self when in range, S self, V vacant floor, G any floor |
| Area | Single center. Cross-1 center plus four neighbors. Circle-2 Manhattan <=2. Ring Manhattan exactly 2. Line-3 center and next two along the cast axis. Cone-3 begins on the adjacent center with rows of width 1,3,5 at forward distances 1,2,3. Directed shapes require Linear aim. |
| CD/CPT | CD is own future turns skipped after use. 0/2 means twice this turn and no skipped turns. 1/1 used on activation 4 returns on 6. Counters per actor and SpellId reset each activation, cooldowns reset on new room. |
| Ops | Ordered EffectOp program. Default recipient is each living enemy in area for E/G, each living ally in area for A/S, caster for V. Explicit self, allies or foes overrides that default for the following single op only. |

**Operation key.** Dn Damage(n), Hn Heal(n), Sn Shield(n), Pn Push(n), Ln Pull(n), T Teleport caster to V. Shove along dominant axis away from caster, pull toward caster, vertical wins ties. A moved target encountering an obstacle uses section 1. Self is never displaced by its own radial push. Q places a nonblocking one-charge cairn at V for two caster turns. First ally ending a move on it gains 18 neutral shield, or first enemy ending a move on it takes 14 neutral damage. Either consumes it. Include forced movement and teleport. One per owner, replace previous on cast. Cannot overlap devices or other cairns. No new actor or turn.

Treat the recipient qualifier as part of the opcode. Unqualified H, S, T and +flag on a V cast address the caster. A self-centered area otherwise applies each support op to all allied occupants. A source qualifier on a damage program keeps the op outside the target loop. For Q, expire the charge immediately before the owner's second subsequent activation.

**State key.** +flag is ApplyState, -flag ConsumeState. Keep the current bit values Burned 1, Wet 2, Shocked 4, Rooted 8, Guarded 16, Hasted 32, Weakened 64, Poisoned 128. Shield sets Guarded while positive. At the target's next two activation starts Burned deals base 8 Solar and Poisoned base 7 Root in that order. Wet lasts through the end of the target's next activation. Shocked suppresses outgoing Lock through its next activation. Rooted zeroes that activation's MP after Hasted adds 1. Weakened scales the next damaging cast, expiring at end of next activation. Reapplication refreshes duration and source without stacking. Resolve current start ticks, then decrement used durations. After Rooted resolves, ignore reapplication until that activation ends and the following activation starts, ensuring one free refill. Consume matching flags even on lethal damage for reaction accounting. Absent flags give no bonus. For support programs -flag only cleanses. A missed window still advances on an automatic pass. An attack with multiple recipients consumes Weakened once after the whole cast. If a cast encounters an immune enemy, suppress hostile ops on that enemy while allowing other legal recipients. Apply paid tier amplification to monster base power once before facing. D, H, S, P, L, T, + and - lower to the existing EffectOp variants with a recipient field. Add PlaceCairn for Q. Encode passive resource grants as capped deltas. Update a recipient's state before testing the next op.

**Execution.** Snapshot valid recipients at confirmation, sorted by stable actor ID. Each damaging row gets its reaction count from matching minus flags on that same recipient before the first op. D runs once, then consume, move or apply in printed order, skipping dead recipients except reaction bookkeeping. Self ops run once per cast even when the target dies. Require at least one valid primary recipient for G damage, including rings. S and A aid may be used for a rider even at full health. Teleport and Q use V. A row with no flag changes has only the documented Guarded and hazard side effects. A self-centered damaging ring or pull requires a living enemy on its footprint. Heal and shield passives described as flat or neutral use no mastery. No coin, shield or status event is allowed to trigger a second instance of the same passive in one resolution. Passives execute in ID order after the triggering op, cannot recursively trigger passives, cannot resurrect and never undo a debit. An explicit LP gain is a subsequent capped grant. A turn trigger counts from the start of one owner activation through the instant before the next, including intervening reactions. Round triggers reset at queue wrap. Record trigger usage in checkpoints.

### Aegiswarden | Use a guard turn to set up a counterattack

| ID | Spell | Lv | Way | Cost | Range | LoS | Aim | Center | Area | CD/CPT | Ops |
|---:|---|---:|---|---|---|---|---|---|---|---|---|
| 32 | Cinder Bell | 1 | Solar | 2/0/0 | 1..4 | Y | Free | E | Single | 0/2 | D20 +Burned |
| 33 | Stone Vow | 1 | Root | 2/0/0 | 0..2 | Y | Free | A | Single | 0/2 | S20 |
| 34 | Crosswind Bash | 1 | Gale | 2/0/0 | 1..3 | Y | Linear | E | Single | 0/2 | D18 P2 |
| 35 | Keep Watch | 2 | Order | 2/0/0 | 0..0 | N | Free | S | Cross-1 | 1/1 | S12 -Weakened |
| 36 | Kiln Arc | 3 | Solar | 3/0/0 | 1..1 | Y | Linear | G | Cone-3 | 0/1 | D27 +Burned |
| 37 | Gate Weight | 5 | Root | 3/0/0 | 1..4 | Y | Free | E | Single | 1/1 | D25 +Rooted |
| 38 | Rebuff | 7 | Gale | 2/1/0 | 2..4 | Y | Diagonal | E | Single | 0/1 | D22 L2 +Shocked |
| 39 | Rallying Step | 9 | Order | 2/0/1 | 1..3 | N | Free | V | Single | 1/1 | T self S12 |
| 40 | Resonant Furnace | 11 | Solar | 4/0/2 | 1..4 | Y | Free | G | Cross-1 | 1/1 | D38 -Burned |
| 41 | Keystone | 13 | Root | 4/0/1 | 1..4 | Y | Linear | G | Line-3 | 1/1 | D32 +Rooted self S16 |
| 42 | High Reversal | 15 | Gale | 4/0/1 | 0..0 | N | Free | S | Ring | 1/1 | foes D32 foes P2 foes +Shocked |
| 43 | Last Rampart | 18 | Order | 3/0/2 | 0..0 | N | Free | S | Circle-2 | 2/1 | S24 -Burned -Poisoned |

- **128 at Lv 4.** Banked Heat. First Burned application to an enemy each turn grants self 6 neutral shield.
- **129 at Lv 12.** Counterweight. First time own shield absorbs damage per round, gain Hasted. If the living attacker is adjacent, push it 1 away immediately.

### Riftweaver | Set a wet line and choose the exit

| ID | Spell | Lv | Way | Cost | Range | LoS | Aim | Center | Area | CD/CPT | Ops |
|---:|---|---:|---|---|---|---|---|---|---|---|---|
| 44 | Astral Thread | 1 | Tide | 2/0/0 | 1..6 | Y | Free | E | Single | 0/2 | D19 +Wet |
| 45 | Slip Horizon | 1 | Gale | 2/0/0 | 1..3 | Y | Free | V | Single | 0/2 | T self +Hasted |
| 46 | Glass Spark | 1 | Solar | 2/0/0 | 1..4 | Y | Free | E | Single | 0/2 | D20 +Burned |
| 47 | Still Point | 2 | Order | 2/0/0 | 0..3 | Y | Free | A | Single | 1/1 | S14 -Rooted |
| 48 | Moon Current | 3 | Tide | 3/0/0 | 1..5 | Y | Linear | G | Line-3 | 0/1 | D24 +Wet |
| 49 | Fold Inward | 5 | Gale | 2/1/0 | 2..6 | Y | Diagonal | E | Single | 0/1 | D18 L2 |
| 50 | Binary Flare | 7 | Solar | 3/0/0 | 1..5 | Y | Free | E | Single | 0/2 | D28 -Wet +Burned |
| 51 | Far Door | 9 | Order | 2/0/1 | 2..5 | N | Free | V | Single | 2/1 | T self -Weakened |
| 52 | Tidal Lens | 11 | Tide | 4/0/1 | 1..5 | N | Free | G | Cross-1 | 1/1 | D30 -Burned +Wet |
| 53 | Orbital Fault | 13 | Gale | 4/0/2 | 1..5 | Y | Free | G | Circle-2 | 1/1 | D31 -Wet -Burned +Shocked |
| 54 | Corona | 15 | Solar | 4/0/1 | 1..4 | Y | Free | G | Ring | 1/1 | D34 -Burned +Weakened |
| 55 | Parallax | 18 | Order | 3/0/2 | 0..0 | N | Free | S | Cross-1 | 2/1 | S18 +Hasted |

- **130 at Lv 4.** Phase Shelter. First successful T each turn grants 8 neutral shield to self.
- **131 at Lv 12.** Afterimage. First Wet consumed on an enemy by this hero each turn gives self 1 MP immediately, capped at 7.

### Hearthdruid | Alternate burning pressure and rescue

| ID | Spell | Lv | Way | Cost | Range | LoS | Aim | Center | Area | CD/CPT | Ops |
|---:|---|---:|---|---|---|---|---|---|---|---|---|
| 56 | Ember Seed | 1 | Solar | 2/0/0 | 1..5 | Y | Free | E | Single | 0/2 | D18 +Burned |
| 57 | Rain Cup | 1 | Tide | 2/0/0 | 0..4 | Y | Free | A | Single | 0/2 | H21 -Burned |
| 58 | Barklace | 1 | Root | 2/0/0 | 1..4 | Y | Free | E | Single | 0/2 | D19 +Poisoned |
| 59 | Hearth Mat | 2 | Order | 2/0/0 | 0..2 | Y | Free | A | Cross-1 | 1/1 | S12 |
| 60 | Coal Fan | 3 | Solar | 3/0/0 | 1..1 | Y | Linear | G | Cone-3 | 0/1 | D24 +Burned |
| 61 | Dewfall | 5 | Tide | 3/0/0 | 1..5 | Y | Free | G | Cross-1 | 0/1 | D22 +Wet |
| 62 | Vine Latch | 7 | Root | 3/0/0 | 2..6 | Y | Diagonal | E | Single | 1/1 | D22 L1 +Rooted |
| 63 | Fresh Start | 9 | Order | 2/0/1 | 0..4 | N | Free | A | Single | 1/1 | -Poisoned -Weakened +Hasted |
| 64 | Sun Cupping | 11 | Solar | 4/0/1 | 1..4 | Y | Free | E | Single | 1/1 | D36 -Burned self H16 |
| 65 | Spring Table | 13 | Tide | 4/0/2 | 0..4 | Y | Free | A | Circle-2 | 1/1 | H24 -Burned -Poisoned |
| 66 | Old Orchard | 15 | Root | 4/0/1 | 1..5 | Y | Free | G | Ring | 1/1 | D29 -Poisoned +Rooted |
| 67 | Home Circle | 18 | Order | 3/0/2 | 0..0 | N | Free | S | Circle-2 | 2/1 | H18 S14 -Rooted |

- **132 at Lv 4.** Nursery. First effective heal on another hero each turn heals the caster for 6 flat HP.
- **133 at Lv 12.** Seed Coat. First removal of Burned or Poisoned from an ally each turn gives that patient 10 neutral shield.

### Golemsmith | Control a crossing with a single cairn

| ID | Spell | Lv | Way | Cost | Range | LoS | Aim | Center | Area | CD/CPT | Ops |
|---:|---|---:|---|---|---|---|---|---|---|---|---|
| 68 | Forge Tap | 1 | Solar | 2/0/0 | 1..3 | Y | Free | E | Single | 0/2 | D22 +Burned |
| 69 | Cairn Toss | 1 | Root | 2/0/0 | 1..5 | Y | Free | E | Single | 0/2 | D18 P1 |
| 70 | Quench | 1 | Tide | 2/0/0 | 1..4 | Y | Free | E | Single | 0/2 | D19 +Wet |
| 71 | Set Golem | 2 | Order | 2/0/0 | 1..4 | Y | Free | V | Single | 1/1 | Q |
| 72 | Furnace Rail | 3 | Solar | 3/0/0 | 1..4 | Y | Linear | G | Line-3 | 0/1 | D25 +Burned |
| 73 | Runic Plate | 5 | Root | 3/0/0 | 0..3 | Y | Free | A | Single | 1/1 | S30 -Weakened |
| 74 | Hydraulic Draw | 7 | Tide | 2/1/0 | 2..5 | Y | Linear | E | Single | 0/1 | D20 L2 +Wet |
| 75 | Hammer Vault | 9 | Order | 2/0/1 | 1..3 | Y | Free | V | Single | 1/1 | T self S10 |
| 76 | Tempered Burst | 11 | Solar | 4/0/1 | 1..4 | Y | Free | G | Cross-1 | 1/1 | D36 -Burned +Weakened |
| 77 | Quarry Drop | 13 | Root | 4/0/2 | 1..3 | Y | Free | G | Circle-2 | 1/1 | D32 P1 |
| 78 | Steam Valve | 15 | Tide | 4/0/1 | 1..4 | Y | Free | G | Cross-1 | 1/1 | D32 -Wet +Shocked |
| 79 | Recast | 18 | Order | 3/0/2 | 1..5 | N | Free | V | Single | 2/1 | Q self S22 |

- **134 at Lv 4.** Iron Chorus. First time own cairn triggers per round give the smith 10 neutral shield.
- **135 at Lv 12.** Hot Rivet. First direct hit each turn within Manhattan 2 of own live cairn applies Burned to its surviving enemy recipient.

### Briarhex | Spend a poison stack now or wait for the tick

| ID | Spell | Lv | Way | Cost | Range | LoS | Aim | Center | Area | CD/CPT | Ops |
|---:|---|---:|---|---|---|---|---|---|---|---|---|
| 80 | Thorn Lash | 1 | Root | 2/0/0 | 1..5 | Y | Free | E | Single | 0/2 | D17 +Poisoned |
| 81 | Hollow Draught | 1 | Tide | 2/0/0 | 1..4 | Y | Free | E | Single | 0/2 | D16 +Wet self H6 |
| 82 | Bitter Sun | 1 | Solar | 2/0/0 | 1..4 | Y | Free | E | Single | 0/2 | D18 +Burned |
| 83 | Hedge Slip | 2 | Order | 2/1/0 | 2..4 | Y | Diagonal | V | Single | 1/1 | T self -Weakened |
| 84 | Briar Pulse | 3 | Root | 3/0/0 | 1..4 | Y | Free | E | Single | 1/1 | D24 P1 +Rooted |
| 85 | Sap Siphon | 5 | Tide | 3/0/0 | 1..5 | Y | Free | E | Single | 0/2 | D22 -Poisoned self H14 |
| 86 | Foxfire | 7 | Solar | 3/0/0 | 1..4 | Y | Linear | G | Line-3 | 0/1 | D23 +Burned |
| 87 | Thorn Veil | 9 | Order | 2/0/1 | 0..3 | Y | Free | A | Single | 1/1 | S18 -Poisoned |
| 88 | Bitter Orchard | 11 | Root | 4/0/2 | 1..4 | Y | Free | G | Circle-2 | 1/1 | D26 +Poisoned |
| 89 | Spirit Flood | 13 | Tide | 4/0/1 | 1..5 | N | Free | G | Cross-1 | 1/1 | D29 -Wet +Weakened |
| 90 | Ash Harvest | 15 | Solar | 4/0/1 | 1..4 | Y | Free | G | Cross-1 | 1/1 | D33 -Burned -Poisoned |
| 91 | Pale Bargain | 18 | Order | 3/0/2 | 0..0 | N | Free | S | Ring | 2/1 | foes L1 foes +Weakened self H16 |

- **136 at Lv 4.** Green Debt. First time this hero applies Poisoned each turn gain 5 neutral shield.
- **137 at Lv 12.** Cinder Tax. First damaging cast each turn consuming two flags on the same enemy restores 1 LP after payment, capped at 6.

### Galeblade | Buy an angle before spending the finisher

| ID | Spell | Lv | Way | Cost | Range | LoS | Aim | Center | Area | CD/CPT | Ops |
|---:|---|---:|---|---|---|---|---|---|---|---|---|
| 92 | Wind Step | 1 | Gale | 2/0/0 | 1..4 | Y | Free | V | Single | 0/2 | T self +Hasted |
| 93 | Crescent Cut | 1 | Tide | 2/0/0 | 1..2 | Y | Free | E | Single | 0/2 | D24 +Wet |
| 94 | Gleam Knife | 1 | Solar | 2/0/0 | 1..5 | Y | Free | E | Single | 0/2 | D18 +Burned |
| 95 | Feint | 2 | Order | 1/0/0 | 0..0 | N | Free | S | Single | 1/1 | S10 -Weakened |
| 96 | Gale Push | 3 | Gale | 2/0/0 | 1..3 | Y | Linear | E | Single | 0/2 | D18 -Burned P2 |
| 97 | Rill Slash | 5 | Tide | 3/1/0 | 2..4 | Y | Diagonal | E | Single | 0/1 | D30 +Wet |
| 98 | Red Wake | 7 | Solar | 3/0/0 | 1..1 | Y | Linear | G | Cone-3 | 0/1 | D26 +Burned |
| 99 | Second Shadow | 9 | Order | 2/0/1 | 1..3 | N | Free | V | Single | 1/1 | T self S8 |
| 100 | Tempest Finish | 11 | Gale | 4/0/2 | 1..2 | Y | Free | E | Single | 1/1 | D43 -Burned -Wet +Shocked |
| 101 | Silver Undertow | 13 | Tide | 4/0/1 | 1..4 | Y | Linear | G | Line-3 | 1/1 | D34 -Wet L1 |
| 102 | Daybreak Wheel | 15 | Solar | 4/0/1 | 0..0 | N | Free | S | Ring | 1/1 | foes D35 foes -Burned |
| 103 | Clean Exit | 18 | Order | 2/0/2 | 1..4 | N | Free | V | Single | 2/1 | T self -Poisoned self +Hasted |

- **138 at Lv 4.** Footwork. First flank or rear direct hit each turn grants 1 MP immediately, capped at 7.
- **139 at Lv 12.** Cold Steel. First rear direct hit each turn grants self 12 neutral shield after impact.

### Rotation and counterplay fixtures

All examples assume open LoS, front hits, no buffs, resistance, passives affecting damage or gear. Allied primers survive only for the specified state window. A single target needs enough HP for every step.

| Turn | Legal play | Expected observation |
|---|---|---|
| Aegiswarden, Lv 11 | Cinder Bell then Resonant Furnace at distance 3 | Spend 6 AP, 2 LP. 20 + floor(38 x 1.25) = 67. Burned is gone. Waiting instead permits its tick. |
| Riftweaver, Lv 13 | Astral Thread then Orbital Fault on an already burning enemy at distance 4 | 19 + 46 before resistance. Consume both states on this target only. Gain 1 MP once. Other targets use their own states. |
| Hearthdruid, Lv 13 | Rain Cup on a burning ally then Spring Table centered on that ally | 6 AP, 2 LP. Up to 45 HP for the patient and 24 for each nearby ally. Burned is removed once. |
| Golemsmith, Lv 2 | On open floor start at (5,5) next to a zero-Lock enemy at (5,6). Set Q on (6,6), walk via (4,5) to (4,6), use Cairn Toss | The diagonal sight check has one open flank. Spend 4 AP and 2 MP. Deal 18, push east and trigger Q for 14 more once. |
| Briarhex, Lv 15 | Ash Harvest on a target already poisoned by an ally, after Bitter Sun | 18 + 49, two states consumed, 1 LP restored. |
| Galeblade, Lv 11 | Crescent Cut then Tempest Finish at distance 2 | 24 + 53, Wet consumed, Shocked suppresses tackle. Compare flank before rounding. |

## 5. [K] spellbook, combat bar and feedback

- Three level-1 actives, then one unlock at 2,3,5,7,9,11,13,15,18. The tenth arrives at 13. At 15 choose one omission, at 18 choose two. Auto-fill unlocked spells into empty slots in unlock order until ten. Never overwrite an assigned slot after a level-up. Notify once per earned spell, including multiple levels at once.
- [K] shows All, the Order's three elemental tabs, Order utilities and Passives. Solar flame amber, Tide drop blue, Gale feather cyan and Root leaf green. Use text and shape as well as color. Locked cards show level and exact preview. Drag or select then press a digit, tap a destination or use keyboard focus and Enter. Swap if already assigned. Undo edits locally, reset to starter ordering or confirm the entire deck. Show two passive badges outside the bar.
- Store ten optional SpellIds per saved character and class. Exactly min(10,unlocked count) unique entries, at least one damaging action and one range >=4 starter or teleport. Require at least one attack compatible with every mandatory objective. Every class has a level-1 attack. Bell interactions accept any spell with Damage on the lit device in range, using the normal pattern, resource and sight gates without the ordinary enemy predicate. A device cast spends and starts cooldown normally, only shatters the bell and triggers no hit passives. Reject foreign, passive, reserved, repeated and locked IDs. Empty positions remain visible and disabled. Keep the saved deck immutable from reservation to lease release. [K] in combat is read-only. Edit on return.
- Physical codes Digit1..Digit9 map to slots 0..8, Digit0 to 9, likewise Numpad1..Numpad0. AZERTY uses physical codes and optional localized keycaps. No ambiguous character fallback. Ignore repeat, composition, modified shortcuts, chat, input fields and open dialogs. Space maps solely to Ready or EndTurn by permission. Escape and right click cancel selection. Require explicit confirmation for retreat. Second press confirms a self-cast, other spells need a legal target. Release key before next phase. Map toolbar, touch and keyboard through the same tagged action.
- Present ten 44 px minimum targets, one row when it fits, two rows of five on narrow screens. Keep cost badges, remaining casts and cooldown number visible, the timeline clear of the board and disabled reasons focusable. Tooltips show element, signed resource changes, range, aim, LoS, shape diagram, targets, limits and each operation in order. Separate base, build-adjusted value and hover outcome. Show actual loss, prevention, shield, overkill, reaction consumed, ticks and landing per actor. Display travel MP separately from tackle. Show current and next resources after the action. Never claim Power 0 for movement.
- Use emitted CastStarted, Relocated, Impact, StateChanged, Triggered and Defeated records with stable source, SpellId, target, cell, result and sequence. One brief entry snap, windup then impact at contact. Peer playback never guesses spell identity from AP. Reduced motion keeps the same impact order, state changes, safe tiles and input window. A reconnect starts with current state and last applied event number.

## 6. Single source of truth and authority

One build-time input per fact. Author stable numeric rules and board cells in a typed, validated content source outside runtime code. Keep one presentation manifest keyed by these IDs, plus five locale dictionaries. Use the existing host tooling to generate compact scalar tables and projections. CI regenerates deterministically and rejects drift. No human edits to generated files. No runtime rule scripts, asset decoding or filesystem work in simulation.

| Owner | Owns | Interface and invariants |
|---|---|---|
| kernel | Branded BoardId, PackId, BattleId, ActorId, SeatId, SpellId, RulesVersion, scalar coordinates, resource units, gear IDs and thresholds | Pure domain types. Class 5 stays reserved. Actor ID is stable across joins and defeat. Seat, actor, initiative position, render index and bar slot are independent. |
| sim-math | Scalar distance, ray comparisons, charge, scaling, caps, XP split, timer arithmetic | Zero dependencies or I/O. Fixed widths and checked intermediates. Every new scalar gets Kani coverage and Lean-targetable bounds. |
| sim-core | Generated numeric specs, board lookup, states, target legality, movement, initiative, enemy and companion policies, timers, immutable resolution plan | Same deterministic functions on native and WASM. No clock reads, JSON parser or random source. Use ordered SimSet::Combat before Interest and BusFlush. Split resources for board, seats, queue, actor state, ledger and pending effects. |
| proto | Typed world envelope, bounded codecs, viewer-specific data shapes | Extend WorldClientIntent and WorldServerEnvelope, preserving socket ownership. Keep protocol v11 and browser token world.v8 distinct during migration. Use world envelope v12 for new schema if still free at integration. |
| server-zone | Reactor serializes validation, deadlines, snapshots, writer continuations, /api/catalog, privacy | Bind saved identity and realm server-side. During a write retain expected revision and frozen plan. Continue world ticks, reject conflicting intents. Apply only matching durable completion. |
| server-db and auth | Character, inventory, sheet projection, deck, points, entitlements, reservations, personal receipts and checkpoints | Single writer. Share class base and gear projection with combat. Persist IDs and versions. No client-supplied stats or payout. |
| client-web and i18n | Inputs, localized labels, illustration refs, camera, shaders, indicators, accessibility, event playback | Use the shared plan for hover, threat, placement and cost. No second formula in JS. Original icons mapped by SpellId rather than atlas arithmetic. No server dependency. |

### Resolution path and wire

1. World requests carry envelope version and strictly increasing socket seq. Add typed actions Challenge(pack,generation), Join(battle,rosterRev), Access(mode,watch), Invite(friend), Companion(add/remove), Observe/LeaveView, Place(cell), Ready(bool), Move(cell), Cast(slot,target), Face, EndTurn and Withdraw. Battle changes carry battle, revision and rules version. Target is Cell or Device. Never accept damage, route, actor identity or reward. Outside combat accept SetDeck(expectedRevision,10 IDs), Allocate(expectedRevision,delta) and Reset through the same room mailbox and writer. Return stable reason codes.
2. Validate ownership, realm, phase, lease, revision and deck before resolving. Check costs, casts left and cooldown, then board, range, aim, LoS and occupant. Compute a bounded ordered plan on a copy. Apply the same plan to forecast and authoritative state. Fold counters, phase triggers, reactions and challenge exactly once. Reject illegal actions without charge. Replay uses accepted events and authoritative after-state. No native-only gameplay exception for bells, shields or exposure.
3. Build BattleSnapshot with board ID, transform, dynamic changes, rules hash, tick/deadline, generation, revisions, phase, access, public roster, ready bits, timeline, current actor, warning rows, fields, phase devices, unit totals, event cursor and explicit outcome. Owner-only extension contains permission bits, deck, counters, predicted next refill and personal receipt. Other participants receive public actions only. Spatial interest carries the marker and pack summary. Redact spectator payload before buffering. No catalog strings per tick.
4. Cap four heroes, four enemies, four cairns and 256 events per committed action. Emit automatic actors as separate transitions, never one unbounded end-turn batch. Bound units before allocation and reject invalid indices, overlapping living cells, out-of-bounds masks and trailing bytes. Preserve 4,096-byte inbound frame and message ceiling. Target outbound combat chunks <=4,096 bytes with revision, part index, count and event sequence. Apply only complete revisions, discard duplicates, recover gaps via a fresh owner snapshot. Budget overflow fails closed before mutation and emits a diagnostic. Prove worst-case valid turns fit before enabling a kit.
5. Persist (checkpoint schema, rules version, current room, original roster and ownership, frozen builds, masks, positions, flags, cooldowns, passive triggers, queue, deadline remainder, objectives, seed, spend bits, revision, receipt key). Keep a versioned v11 decoder and old rules for in-flight paid runs. Resume on a compatible worker or route to a legacy pool. No reinterpretation of 81 cells as 169 and no second debit. Migrate out-of-combat characters once with a transaction marker, initialize by class and level, preserve existing inventory and quest bits. Rollback routes new and old saves to the matching worker, never downgrades a live checkpoint.

### Catalog contract

Extend existing `GET /api/catalog` without removing current item, recipe, profession, station or set fields. Include schema version, rules hash, presentation revision, available locales, ID indexes and content-addressed spell, arena, pack, icon and locale URLs. Serve JSON per Order and locale, cached by immutable version with ETag. Manifest revalidates on login and version mismatch. Limit initial extra manifest to 8 KiB and one Order plus current locale to 48 KiB raw JSON, measure separately from WASM. Lazy-load other Orders and decorative assets.

- Spell display entry includes ID, name key, short and long description keys, accessible icon label, icon region, visual cue family and references to generated numeric fields. Board entry includes ID, title, biome, model URI, camera bounds, preview and device socket IDs. Pack entry includes species keys, silhouettes, animation family and policy ID. The server projects any displayed numbers from the same rule bytes. Locale strings use named placeholders, never alternate constants. [K], [C], creation, HUD and results consume the same rows.
- CI checks EN/FR/ES/PT/JA key sets, nonempty values, placeholder types, unique icon references, valid device meshes and every enum-to-display edge including missing keys in all five bundles. Cache the last matching immutable bundle. On stale gameplay hash reload once and prevent commitments if unmatched. On localization failure use matching cached data then matching English with a visible fallback label. During a live fight preserve known resources, bounded numeric targeting and exit controls. Never accept downloaded code.
- Record rules hash and presentation revision independently. Pure text changes need no protocol bump. A gameplay change requires regenerated native/WASM tables, identity check and admission pinning. Client cannot replace a table using JSON. Test corrupted cache, locale change mid-hover, reconnect and rollback.

## 7. Raw WASM budget

`ratchets.toml` calls the limit wasm_gzip_kib_max. `tooling/xtask/src/main.rs` checks the **raw** post-bindgen, post-`wasm-opt -Oz` file against **786,432 bytes = 768 KiB**. Three read-only samples of `dist/client_web_bg.wasm` were 786,156, 786,317 and 786,281 bytes during concurrent development. Smallest headroom was 115 bytes. These are existing artifacts, without a verified source association. Remeasure after Worker 22A lands. Reclaim bytes before relying on any growth allowance.

| Milestone | Raw target | Increment allowed from prior target | Required action |
|---|---:|---:|---|
| 23B entry after size recovery | 757,760 B (740 KiB) | Recover 28,557 B from largest observed sample | Split presentation and measure actual release result before adding features |
| 23B exit | 763,904 B (746 KiB) | 6,144 B | Board, ray, placement and codec changes |
| 23C exit | 772,096 B (754 KiB) | 8,192 B | Eight actors, schedule, roster views and result delivery |
| 23D exit | 782,336 B (764 KiB) | 10,240 B | Deck, state resolver, numeric content and preview |
| Absolute CI ceiling | 786,432 B | 4,096 B reserve | Preserve existing hard ratchet, hold release above wave target |

**Recovery order.** First measure shipped sections and retained strings. Current five-locale i18n build concatenates 49,773 bytes before packing and emits 407 x 14 = 5,698 bytes of row offsets. Neither is guaranteed removable size. Serve complete localized display rows as static JSON via catalog, retain a small bootstrap/error subset and pass numeric label codes to DOM. Avoid linking the complete translator from rare HUD fallbacks. Next remove redundant preview marshaling and repeated display data. If needed, load the already minified and packed shader sources as versioned same-origin static resources with a local fallback and matching integrity manifest. Keep compilation and all existing quality modes. Measure cost on cold and cached launch. Never count source bytes, switch to gzip accounting, strip rules, remove translations or raise the ceiling.

**Packed table target.** Emit byte arrays with explicit widths independent of Rust padding. The first six bytes of each active are class ID, unlock, affinity including neutral, AP, MP and LP. The remaining six are packed min/max nibbles, aim/LoS/center bits (2/1/3), area, packed CD/CPT nibbles, first-op u8 and count u8. Program order is row order. Each op uses one tag byte (recipient in high two bits, opcode in low six) and one unsigned operand for amount, distance or flag. 72 x 12 + 170 x 2 = 1,204 B. Passive descriptors 12 x 8 = 96 B (trigger, condition, scope, limit, two tag/operand pairs). Board masks floor, opaque, pit, Blue, Red cost 7 x 5 x 13 x 2 = 910 B. Total 2,210 B before metadata, alignment and executable code. Allow 2,560 B for these arrays and metadata. Validate offsets, op counts, flags, reserved bits and every recipient at build time. Never narrow silently. Server-only pack economics, art, flavor text and locale dictionaries remain outside this table.

## 8. Three-wave implementation and release gates

Each wave starts on a recorded Worker 22A baseline. Pin a feature cohort by realm and rules version. Do not mix schemas in one fight. Promote only after a solo control, the new path, disconnect recovery and an old-save replay pass. When a gate fails, disable new admissions for that cohort, drain live fights on their original worker and keep receipts. No account-wide rewind.

### Fleet 23B | Board, placement and visibility

1. **Tooling and protocol owner** recovers WASM space first. Freeze v11 fixtures, assign new envelope and checkpoint versions, generate board tables and catalog skeleton. Replace every 9/81/511, center 4, edge 4.5, cut radius 5.3 and hover sentinel in the tactical path. Use optional cells or sentinel 255. Preserve exploration dimensions.
2. **Simulation and world owner** implements independent masks, reversible sight, displacement hazards, placement permissions, 300-tick deadline, deterministic server seats, room remaps and rollback-safe legacy routing. Retain the current four-spell kits for this wave. Move old Vanguard and First Blood out of incompatible openings.
3. **Client and art owner** maps each terrain class to a distinct original prop, baked support plane, ground contact and shadow. Match hit testing, camera and inverse projection. Show both teams and countdown, snap placement, expose closed/full marker and implement device targeting. Keep 46 degree pitch as the initial view, fit distance to board and HUD. Render all species including Belfry or block that cohort.
4. **Exit** requires 7 x 4 rotations x 169 inverse picks per test camera, every cross-pair >=7, LOS reversal and BFS parity, pillar versus pit shots, no stuck starting tile, zero duplicate Ready debits and a two-client Belfry rehearsal. Validate all room sockets and test aim at old index 81 and new index 168. Pits must allow a shot and stop a push. Hold above 746 KiB.

### Fleet 23C | Packs, consent, initiative and receipts

1. **World and sim** add generation-bound roaming groups, island public markers, four stable seats per team, server companions, host transfer and delayed spectators. Replace array index as identity. Implement interleaved Initiative, timeout skip and seat scaling. Train AI to seek cover, avoid exposed lips and find alternate paths. Keep deterministic candidate ordering by utility, movement cost, cell index and actor ID.
2. **DB and zone** migrate the owner vector, every dungeon seat check, ready mask, disconnect state and challenge recipient. Unify durable victory response and explicit terminal status. Pin the existing paid reward version before changing any formula. Verify gate prerequisites separately for each hero. No XP duplication via practice or retries.
3. **Client** shows complete hover, invite and watch policy, four allies, four enemies, timeline and named per-member rewards. Stage every actor before enabling controls. Measure visibility at the join point from both directions.
4. **Exit** covers all 16 team sizes and all four profiles of connection failure (host at placement, ally at start, active player mid-turn, owner after DB commit). Exercise simultaneous last seat, cross-realm, stale generation, spectator revocation, queued death, tied means, 4v1 tail, 1v4 tail, bot payout exclusion, four-owner rollback and replay after restart. Compare worst-case outbound chunks and full-resync byte counts. Hold above 754 KiB.

### Fleet 23D | Elemental Ways, deck and presentation

1. **Content and simulation** publish the 72 programs, 12 passive descriptors, eight flags, equipment specialization, explicit recipients, triggers, cooldowns and [C] projection. Run the old action fixtures before switching catalogs. Document deliberate balance changes as new identities. Apply one-time refunds and initialize decks transactionally.
2. **UI, localization and animation** ship [K], [C], ten actions, all icon and translation rows, placement and combat guides, and explicit remote cast cues. Use one contrasting silhouette per element plus separate shapes for aim, hit and residual state. Preserve normal, tactical and reduced-motion readability.
3. **Exit** runs 72 x 7 x 169 = 85,176 spell/board/center probes per fixture before rotations. Compare typed rejection or exact ordered payment, targets, displacement, HP, guard, states, cooldown and counter between preview and authority. Exercise all 12 passives, all four sets at each threshold, class ID gap, level boundaries, full bar substitutions, conflicting saves, wrong locale, missing asset, cache mismatch and migration twice. Test QWERTY, AZERTY, keypad, touch, modal focus, cancel and repeat. Hold above 764 KiB.
4. **Balance gate** runs all six level-1 decks solo on Meadow and Bridge plus full parties of each role mix on all seven boards. Include both approach directions, no-input expiry, stall tactics and four identical Orders. Record first useful action, time to contact, winning rounds, damage prevented, paid resources and reasons for defeat. Reject an unavoidable melee hit before a positioned hero can act, an infinite control loop, a compulsory deck for story progress or an untelegraphed lethal. Tune profiles before reducing separation.

### Common verification and visual acceptance

Future implementation workers run `just pr-ready`, `just check`, `just verify-formal` and `just wasm-build` on each integrated wave. Record command output, source and rules versions, raw byte delta, replay seeds, save compatibility and failures in the project tracker. Keep current 85-line function, 500-line Rust, 450-line frontend, 14-field ECS struct and zero-debt ratchets. Use Stateright to cover concurrent join, timeout, rollback and exactly-once settlement. Prove scalar bounds and no coordinate alias in Kani and check the Lean spec. No browser performance or build result is asserted by this ADR.

Run the matched gameplay route in the audit with `just run` in the future QA lane. All living actors must have a visible silhouette and target proxy. Keep actor feet, heads, legal targets and threat area outside opaque HUD. Verify every elemental cue in grayscale with shape alone. Require no clipped controls, no false walks across gaps, no placement walk animation, no invisible impact and no stale arena on return. Compare p95 frame time against the same resolution, device and quality baseline, investigate any >10% regression before promotion. Measure cold load separately. Retain the previous verified cohort if any critical visual or authority check fails.

## 9. Design verification receipt | 2026-12-20

Ran a read-only `python3 -B -` probe against the two saved Markdown files. It parsed the tabular rows and seven text masks, checked links, column counts, allowed glyphs, IDs, costs, level sequences, three spells per Way, three utilities, two passive unlocks, legal shapes and op vocabulary. Recomputed all board figures. BFS counted free cardinal exits and paths. Integer ray reversal compared 113,064 ordered floor pairs on the seven unrotated boards, without actors. All returned symmetric results. The occupied-subset check enumerated (6 + 15 + 20 + 15) squared combinations per board. Every actor retained at least one free neighbor, and each team could approach an opponent. This tests static layouts, not AI or play balance.

~~~text
actives 72 passives 12 ops 170 unlock/way/fields=OK
boards=7 rotations=28 pairs=1008 occupied subsets=21952 OK
legacy ID/element/AP/LP/range/cross=24 locale spell keys=120 OK
table headers=OK byte arithmetic=OK
~~~

Both documents returned zero U+2013 and zero U+2014 characters. No Rust build, installed game execution, live combat, browser test, formal proof or release gate ran in this documentation-only task.

