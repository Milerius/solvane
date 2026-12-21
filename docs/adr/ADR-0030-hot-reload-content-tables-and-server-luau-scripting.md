# ADR-0030: Publish content atomically and isolate server Luau from the room tick

Status: Proposed, 2026-12-20. Design only. No live loader, metered VM or new gameplay hooks ship with this record.

```decision
status: proposed
```

Extends [ADR-0025](ADR-0025-act1-dungeons-professions-and-set-bonuses.md), [ADR-0026](ADR-0026-tactical-arenas-group-fights-elemental-ways-and-12-spell-kits.md) and [ADR-0027](ADR-0027-full-paperdoll-rarities-relics-and-regional-panoplies.md) for rule ownership and content revisions.

Preserves [ADR-0018](ADR-0018-ithare-db-reactor-inventory-and-authoritative-stats.md) commit authority, [ADR-0020](ADR-0020-dual-currency-economy-and-settlement-rail.md) settlement restrictions, [ADR-0022](ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md) ordering and [ADR-0028](ADR-0028-idiomatic-ecs-purity-and-privy-social-wallet-auth.md) ECS boundaries. Uses the proposed regional leases, reliable lanes and shutdown barrier in [ADR-0029](ADR-0029-ithare-multi-region-webtransport-aoi-and-anti-bot-security.md).

## Executive Summary

A spell edit currently crosses Rust rule arrays, server text and client forecasts. Publish one validated generation of declarative rules and optional event scripts, with an immutable digest on each encounter, receipt and replay. Keep the 100 ms room tick independent of the loader, interpreter and disk. Allow event scripts only after hard execution limits are demonstrated.

## Context

The following are source observations, with paths relative to `crates/`.

| Where rules live today | Consequence for migration |
|---|---|
| `sim-core/src/world/combat/ways.rs:8,84,166` and `server-zone/src/auth_http/spells.rs:6,161` | 72 rows of 21 bytes for public IDs 32..103, four opcode pairs and separate names. Preserve IDs, targeting, self mask, program order and UI names together. |
| `combat/spells.rs`, `talents.rs`, `effects.rs:58` and `forecast.rs` under the same world module | An all-zero ten-slot `Book` selects old four-spell kits. Current slots use 255 for empty. Both interpreter-free execution and forecasts need the same rules. The live combat module is `combat/mod.rs`. |
| `combat/species.rs`, `patrol.rs`, `packs.rs`, `belfry.rs:76` and `walking.rs` | Rust owns targeting, pack generations, phase transitions, hazards and room geometry. A table may select an allowed behavior. |
| `auth/src/items.rs` and `economy.rs`, `server-db/src/registry.rs:57,148`, `sets.rs`, `builds.rs`, `family.rs` and `workshop.rs` | Legacy 15-item catalog, 44 current gear rows, eight panoplies and legacy set projections coexist. Distinguish inventory keys, stable gear codes, visual bytes and recipe outputs. |
| `server-db/src/encounter.rs`, `dungeon/chest.rs`, `achievements.rs` and `visits.rs` | Existing rotation, quarter carries, per-seat rewards, 23 achievements and one-time claim/reveal semantics are durable. A reload must never reroll a grant. |
| `server-zone/src/quests.rs`, `quests/{chapter0,errands,mainland,steps}.rs` and `auth_http/{discovery,equipment,workshop}.rs` | Quest evidence and dialogue, zone bands, family descriptions and catalog revision `act1.27.1` are compiled separately. Step codes are positional. |
| `sim-core/src/world/schedule.rs:36,96,140` and `server-zone/src/world_room.rs:324` | Existing `WorldEvent` includes zone, harvest, battle start/end and emote. One drain currently selects battle endings. Five proposed hooks require explicit producers and routing. |
| `server-zone/src/world_room/{dungeon,roster}.rs` | Checkpoint JSON pairs the wire version with `ActiveBattle`. Restore accepts 12 or the current protocol. A wire bump alone could strand an existing run. |

Sergey Ignatchenko's IT Hare book *Development and Deployment of Multiplayer Online Games* discusses [server-side scripting](https://6it.dev/blog/mmog-server-side-programming-languages-1114) and [replaying deterministic reactors](https://6it.dev/blog/production-crashes-post-factum-debugging-logging-replayable-deterministic-reactors-1413). Our application is to persist the reactor inputs, selected generation and accepted effects. The language, process isolation and numerical limits are Solvane decisions.

**Threat model.** Treat player inputs, edited files, malformed output, runaway loops, stale builds and even a compromised script worker as untrusted. A valid content signature proves provenance only. Rust remains responsible for authorization, economic bounds, determinism and availability. Defend against torn multi-file updates, unbounded allocations, capability leaks, amplified events, version skew, double awards and late replies after travel.

## Decision

### 1. Assign three execution layers

| Layer | Owns | Runtime contract |
|---|---|---|
| 1. Compiled Rust and Bevy 0.20.1 ECS | Motion, collision, pathfinding, AOI, AI primitives, turn legality, `EffectOp`, forecasts, rendering in `client-web`, `postcard` in `proto`, SQLite WAL in `server-db` | Zero interpreter calls in hot loops. Only the regional writer touches gameplay persistence. |
| 2. Immutable content tables | Descriptions, parameters, references and bounded programs from `data/content/*.toml` | Parse and lower off-thread into indexed typed arrays. Borrow a single revision for a tick or a longer pinned operation. |
| 3. Server-only Luau | Rare story and encounter reactions from `scripts/*.luau` | Typed snapshots in, proposed commands out. No mutable World, DB handle, direct network or client execution. **0 Luau WASM bytes.** |

Keep `sim-math` zero-dependency and scalar. `kernel` contains branded IDs and compact domain values only. `sim-core` accepts pure rule views using its existing dependency boundary. `server-zone` owns filesystem watching, TOML decoding, validation, compilation, publication, script supervision and policy. `server-db` accepts immutable typed writer terms and independently enforces receipts and ownership. No reverse dependency on the zone. Keep `client-web` independent of both server crates and the optimized **raw WASM <= 768 KiB**. Rendering never waits for a script.

### 2. Make tables the single authoring source

Use UTF-8 TOML arrays of tables, `schema = 1` per file, explicit IDs and named fields. Deny unknown fields on every nested type. Reject duplicate keys or IDs across files, implicit coercions, fractional mechanics, out-of-range narrowing, noncanonical identifiers and unresolved references. Schema changes require a versioned reader. Sort by stable ID for lookup and hashing. Preserve explicit sequence order for effects, dialogue choices and weighted ranges.

```rust
struct ContentId([u8; 32]);
struct SpellId(u8);
struct WeightBp(u16);
struct SpellRow { id: SpellId, rule: [u8; 21], name: TextId }
struct DropRow { item: Option<ItemId>, weight: WeightBp, min: u16, max: u16 }
struct ZoneBand { zone: ZoneId, low: u16, high: u16, unlock: Option<QuestId> }
struct ContentBundle {
    id: ContentId, schema: u16, rules: Arc<SimTables>, terms: Arc<WriterTables>,
    public: Arc<PublicCatalog>, hooks: Arc<ScriptSet>, abi: u16,
}
struct ContentStore { active: ArcSwap<ContentBundle> }
```

These are proposed shapes. `ContentId` covers canonical tables, script source and compiled artifact digests, analyzer/compiler/VM versions, budgets, ABI, localization revision and deterministic rule version. Store a separate monotonically increasing activation number for rollout ordering. Use a domain-separated SHA-256 digest over a length-delimited canonical representation. The same bytes must produce the same ID in all regions. Exclude the ID field itself, build paths and timestamps from the digest.

| Files under `data/content/` | Required validation and lowering |
|---|---|
| `spells.toml` | Validate Order, unlock level, deck, elemental branch, AP/MP/LP, sight, min/max range, center, aim, footprint, cooldown and casts. At most four ordered typed operations from `EffectOp`, checked operand widths and valid self mask. Lower to the current 21-byte layout, round-trip it. Reject unreachable targets and unsupported state flags. |
| `monsters.toml`, `families.toml` | Stable species and family IDs, AI archetype enum, bounded stats, zone, patrol, spawn anchor and loot references. Validate board capacity, walkable origins and existing pack generations. Do not equate public family tags with achievement bit positions. |
| `drops.toml` | Distinguish guaranteed, existing deterministic rotation and weighted pools. For a weighted roll use 0..10,000 basis points, 1% = 100 bp. Require exactly 10,000 including explicit no-drop, positive bounded quantity for an item, no zero-weight entries, at most 32 entries and 4 rolls. Reject overflow and production value-cap violations. |
| `items.toml`, `panoplies.toml`, `relics.toml`, `recipes.toml` | Unique stable code and inventory key, legal slot, visual variant, two-hand conflicts, rarity limits, bound flags, one membership per piece per set, achievable ascending thresholds, station inputs, protected materials and checked costs. Reject free positive-value cycles. Preserve `token_boss_relic` as bound. |
| `quests.toml`, `dialogues.toml` | Stable quest, step and choice IDs, explicit prerequisite DAG, reachable start and terminal nodes, registered NPC/landmark, server evidence type and one-time reward key. Reject unbounded cycles, mutable receipt IDs and reassigned step codes. Keep `quest_done:Q0.5` authoritative. |
| `achievements.toml` | Allowlisted evidence predicates, bounded thresholds, unique immutable claim key, legal XP, Sunmarks and title. Never grant from a client counter. |
| `zones.toml` | Stable IDs, inclusive 1..200 ordered level bands, valid unlocks, space, music and navigation references. Preserve shared endpoints such as Dawnbreak 1..15 and Valdoria 15..25. Charted-only zones stay closed. |
| `hooks.toml` | Hook name, module, entry point, allowed subjects, effect programs, flags, doors, packs, localized banners, cinematic IDs and fallback policy. No arbitrary command permissions. |

Require every public text key in EN, FR, ES, PT and JA. Fail builds on missing assets, aliases to deleted rows, unknown currency, costs without a sink, or changes to stable wire discriminants. A codebook change, new opcode, altered collision mesh, widened mask or destructive migration needs a binary/schema deployment. Tombstone retired IDs until references in inventory, active quests, receipts and archived runs have migrated.

For example, the first public spell can be authored as follows. Its existing row is the first parity fixture, including the Burned application.

```toml
schema = 1

[[spell]]
id = 32
name_key = "spell_cinder_bell"
order_index = 0
unlock_slot = 0
ap = 2
mp = 0
lp = 0
range = [1, 4]
branch = "Solar"
sight = true
aim = "Free"
center = "E"
area = "Single"
cooldown = 0
casts = 2
ops = [
  { kind = "Damage", amount = 20, target = "recipient" },
  { kind = "ApplyState", flag = "Burned", target = "recipient" },
]
```

Lower to `[2,0,0,1,4,0,1,0,0,0,0,2,0,1,20,7,1,0,0,0,0]`. Resolve the unlock slot against the versioned deck codebook. Resolve names into owned catalog storage. Replace static string and slice lifetimes with IDs and borrowed slices, never leaked allocations.

The writer allocates a unique entitlement per encounter, seat and roll index, freezes the applicable content ID and private draw input before any result is observable, and records the result with inventory and receipts. For new percentage pools use an audited seeded sampler with unbiased draws in `0..10_000` and cumulative half-open ranges. Derive a private per-entitlement seed in the trusted server layer once and persist it or the reserved draws for crash retries. Existing rotation and carry policies remain separate. Only validated integer results enter the simulation. Neither scripts nor clients select rolls. Replaying a chest, quest or achievement returns its stored receipt even after a balance change.

### 3. Publish one generation at a tick boundary

**Build and stage.** Use [notify](https://docs.rs/notify/latest/notify/) on both parent directories so save-by-rename is observed. Coalesce hints for 100 ms into a capacity-one dirty flag, rescan on overflow and reconcile hashes every 30 s. Permit one builder and one replacement candidate. Limit the input to 256 files, 8 MiB total, 256 KiB per TOML and 64 KiB per script. Read only regular files in an immutable staging root with no symlinks, path traversal or arbitrary imports. Changes during a build invalidate the candidate.

1. Development may watch a local tree directly. Production accepts only an immutable release manifest signed by the content release key with an increasing deployment sequence, exact path list, lengths and hashes. Verify against pinned public keys before validation. Require reviewed release approval for rewards or script capabilities. No authoring endpoint in the gameplay process.
2. On a bounded background worker parse and validate the **entire** dependency graph. Build compact rule arrays, writer terms, public catalog, localization maps and scripts together. Run reference simulations and output-size checks. Persist the content-addressed artifact with its source manifest, toolchain and validation report. On any failure keep serving the previous generation and report file, row, field, rule and rejected digest. No partial table swap.
3. Stage identical bytes on the regional writer, zone processes and script workers. Verify digest, ABI, memory allowance and archive readability. Require Ready from each participant before scheduling an activation at the next available tick. Persist `Activation { serial: u64, content: ContentId, tick: u64 }` before announcing it. A lagging process stops new admissions until caught up. Regions can canary separately because they own separate ledgers.
4. At tick start the regional coordinator publishes the prepared `Arc<ContentBundle>` with [ArcSwap](https://docs.rs/arc-swap/latest/arc_swap/type.ArcSwap.html). Use one `load_full()` for the applicable generation per shard tick, pass the same handle through ingest, simulation, serialization and queued writer terms. Use the activation tick and retained previous handle for a delayed shard. A pointer swap is process-local. Cross-process consistency comes from the durable activation record, versioned messages and admission fences. A background reclaimer holds the last strong reference to retired bundles until no tick, writer or pin can see them, then drops them off-thread.
5. The **live reload target is < 5 ms** for the measured tick-boundary publication including handle installation, cache pointer replacement and event routing. No parsing, compiler startup, file read, database wait, network barrier or bulk drop inside this interval. Measure edit-to-ready and ready-to-visible separately. A 100 ms tick cannot guarantee sub-5 ms visibility from arbitrary filesystem edits.

**Pinning and recovery.** New spawns and unpinned world events use the active bundle. Existing entities retain stable IDs, HP, positions, statuses, timers, quest facts, cooldowns and reservations. Pin a battle from placement, an entire dungeon from formation through chest reveal, and each accepted quest contract, craft, offer and pending hook through resolution. Freeze existing pack stats to respawn. Preserve committed quest steps and reward terms until completion or an explicit migration. Re-evaluate idle equipment and stats through a versioned Rust projection at a safe boundary. Do not silently invalidate worn gear. Require compatible IDs for travel or defer it.

- Writer requests carry `(operation_id, digest, content_id, lease, expected_version)`. Check prior receipt and matching terms before current-version validation. Execute a new command only against a registered active or legitimately pinned generation. A client cannot request an older payout schedule. Resolve stale previews with `content_stale` and refreshed terms.
- Persist `SaveHeader { save_schema: u16, rules: ContentId, script_abi: u16, tick: u64, revision: u64 }` independently of wire schema. Migrate 12/13 checkpoints to an archived matching legacy generation with golden replays before the protocol change. Restore exact bytes or stop that run in a recoverable state. Never substitute latest rules. Keep active, rollback and up to two other pinned generations resident, maximum 16 MiB per lowered bundle. Archive every referenced generation. Page dormant contracts in off-tick, delay new activation if all resident slots remain pinned.
- Serve a digest-keyed, allowlisted public projection through the existing catalog, spells, quest and discovery endpoints. Extend the reliable handshake with `ContentRef { id: ContentId, schema: u16, public_hash: [u8;32] }` and a pinned revision on encounter entry. Fetch the sanitized binary rule view through HTTPS, verify length and digest, install at a client tick and acknowledge. Serve old views while pinned. Disable prediction and dependent edits on mismatch, permit authoritative observation, require a client upgrade for unsupported ABI. No TOML, bytecode, private drop state or script dependency in WASM.
- Replace global static rule lookups in `way_spell`, `spell_rule`, `ClassSpell::program`, `Book`, AI, `forecast` and `proto/src/world/validation.rs` with explicit versioned views borrowed for the duration of each operation. Public forecast and server execution consume identical lowered numeric rows. Separate structural wire checks from rule-aware validation. A background optimizer may not change stable ordering.

**Rollback.** Issue a new signed activation referencing the last known good digest. Refuse stale deployment sequences. Route new work back at the next boundary. Keep legitimate in-flight terms pinned. For an unsafe generation, immediately suspend affected hooks, new grants and instances, retain receipts, review and migrate with explicit idempotent compensation. Rolling back a pointer cannot reverse inventory transactions.

### 4. Contain Luau in a server worker

Use `mlua` with default features disabled and `features = ["luau"]` only in the native `server-zone` package. Pin the reviewed crate and its matching Luau source in the implementation lockfile. No native code generation or JIT. Ship a separate worker executable from that package. Keep compiler, analyzer and runtime independent of `client-web`, `kernel`, `proto`, `sim-math`, `sim-core` and the DB writer.

```rust
#[derive(Resource)]
struct ScriptHost {
    submit: BoundedSender<HookRequest>,
    completed: BoundedReceiver<HookReply>,
    pending: BTreeMap<EventId, PendingHook>,
    policy: Arc<HookPolicy>,
}
struct EventId {
    shard_incarnation: u64, aggregate: u64, revision: u64, ordinal: u16,
}
struct HookRequest {
    event: EventId, content: ContentId, lease: u64, due_tick: u64, input: HookInput,
}
struct HookReply { event: EventId, content: ContentId, result: HookResult }
```

`ScriptHost` is a server-only Bevy Resource containing thread-safe bounded channel endpoints and metadata. No `Lua` value crosses threads or enters a shared schedule. A regional supervisor runs four isolated processes, one callback at a time per process, with a 64 MiB process RSS limit each, restricted user, no secrets, no network, no child creation, no file access after initialization and only framed local IPC. Use platform process controls and an external watchdog. Reserve CPU for room tasks. Recycle a worker on a VM fault or deadline. Refuse production activation if isolation is unavailable.

**Compilation and sandbox.**

1. Require `--!strict` source. Run a pinned [Luau analyzer](https://github.com/luau-lang/luau#usage) in isolation against generated hook types and a typed entry-point assignment. Reject syntax/type errors, diagnostic suppressions, `any` escapes in the exported contract, unexpected globals, imports and unsupported builtins. Compile the exact checked text off-tick with the matching Luau compiler. Never accept uploaded bytecode. Bind locally produced bytecode to source hash, ABI, compiler identity and signed manifest. Recompile from verified source on mismatch.
2. Create a fresh isolated state for every invocation including module initialization. Apply [`luau.set_memory_limit(4 * 1024 * 1024)?`](https://docs.rs/mlua/latest/mlua/struct.Lua.html#method.set_memory_limit) before loading script data and `luau.sandbox(true)?`. Use an audited allocator with the same ceiling from construction, verify initial usage, and count the base state, loaded code, input, tables and output in the **4 MiB** VM limit. No shared mutable globals, caches, coroutines or retained closures. Destroy the state after copying bounded plain values. Rust buffers, stacks and process overhead have independent limits.
3. Supply a separate frozen environment with no fallback to host globals. Allow only pure, bounded integer helpers, typed constructors and read-only event fields. Remove `io`, `os`, `debug`, `package`, `require`, loaders, environment/metatable manipulation, raw writes, `collectgarbage`, `pcall`, `xpcall`, random/time functions and unbounded string or table helpers. Check reachable library tables and primitive metatables as well as direct names. No userdata, filesystem, native extensions, host callbacks into ECS, direct messages or unbounded iteration. Input IDs use opaque handles or canonical strings for `u64`, never lossy Lua numbers.
4. [Luau interrupts](https://luau.org/sandbox/#interrupts) and [mlua's `set_interrupt`](https://docs.rs/mlua/latest/mlua/struct.Lua.html#method.set_interrupt) are cooperative. They run at safe points such as calls or loops. **Counting interrupt callbacks cannot enforce 50,000 VM instructions.** Install a deadline/cancellation interrupt and require a pinned, reviewed metered interpreter build. Charge fuel **before** every executed opcode, including alternate dispatch, fused/fall-through operations, calls, nested closures and module initialization. A callback has one non-resettable `u32` balance of 50,000. Terminate before instruction 50,001, discard all output and poison the invocation. No yielding or catchable recovery. Native helpers must be bounded and separately charged. Verify against an independent dispatch trace on every VM upgrade, including the [upstream interpreter dispatch paths](https://github.com/luau-lang/luau/blob/master/VM/src/lvmexecute.cpp).
5. Limit call depth to 32. Interrupt at 2 ms elapsed and have the external supervisor kill a nonresponsive worker after 5 ms of execution, including a stuck native operation. Never depend on async cancellation of a blocking VM call. Keep gameplay scripts **disabled** on stock interrupt-only builds or when the meter, allocator or watchdog self-test fails. Native behavior and validated tables remain available.

### 5. Turn trusted events into bounded proposals

The zone owns one `drain_world_events` call after `step_free_world`. Route messages once to existing consumers and the event adapter. For accepted commands outside the schedule, stage the event with the authoritative change and dispatch only after commit. A request, preview, rejected transition, reconnect or replay of an old receipt cannot trigger a fresh event.

```rust
enum HookInput {
    BossPhase { battle: MatchId, from: u8, to: u8, boss: UnitRef },
    QuestStep { hero: HeroRef, quest: QuestId, step: StepId },
    NpcInteract { hero: HeroRef, npc: NpcId, choice: ChoiceId },
    WorldEventTick { zone: ZoneId, event: WorldEventId, tick: u64 },
    DungeonRoomClear { run: u64, room: u8, revision: u64 },
}
enum ScriptCommand {
    EmitEffectOp { program: ProgramId, target: UnitRef },
    SpawnPack { template: PackId, anchor: AnchorId },
    OpenDoor { door: DoorId },
    GrantQuestFlag { hero: HeroRef, flag: QuestFlagId },
    BroadcastBanner { key: TextId, audience: Audience },
    TriggerCinematic { cue: CueId, hero: HeroRef },
}
enum HookResult { Commands(Vec<ScriptCommand>), Failed(FaultCode) }
```

All references are scoped to one event. `UnitRef` includes generation and battle slot. `HeroRef` resolves to an admitted participant. The request explicitly supplies any handles its signature permits. Return an ordered dense array of plain tagged records. Empty means no change. Rust constructors resolve `ProgramId` to a prevalidated list of `EffectOp` values. Luau cannot supply arbitrary damage, targets, item IDs or grants.

| Hook | Producer and frequency | Maximum authority permitted by the manifest |
|---|---|---|
| `on_boss_phase` | Committed phase increase from `combat/belfry.rs::update_phase`, once per actual transition while boss lives | Listed effect program on scoped units, encounter banner or cue. Rust retains thresholds and phase safety. |
| `on_quest_step` | `story_action` or `complete_quest` commits a new step | One optional narrative flag from that quest, owner banner or cue. No completion receipt. |
| `on_npc_interact` | New reliable choice accepted by the owning actor after role, space, distance, dialogue node and lease checks | Owner cue or narrative flag. No direct client hook name or code. |
| `on_world_event_tick` | Integer clock every 100 ticks per active definition, stagger by stable ID, at most eight definitions per shard | One pre-budgeted ambient pack on an approved anchor and one zone banner. No private instance effects. |
| `on_dungeon_room_clear` | New committed room clear in `persist_descent`, once per run and room revision | Optional door on the cleared floor, party banner or cinematic. Mandatory exits and personal chest settlement stay in Rust. |

**Example.** The current Bell-Archon logic changes phase strictly below 65% and 30% HP. A committed transition from 1 to 2 can request a party banner using a proposed localized key. The server already chose the pillar. The hook cannot move it or grant a clear.

```lua
--!strict
type Phase = { from: number, to: number }
type Banner = { kind: "BroadcastBanner", key: string, audience: "party" }

local function on_boss_phase(e: Phase): {Banner}
    if e.from == 1 and e.to == 2 then
        return {{kind = "BroadcastBanner", key = "boss_bell_warning", audience = "party"}}
    end
    return {}
end

return on_boss_phase
```

**Validate the whole result before mutation.**

1. Decode at most 4 KiB input and 2 KiB output with a maximum of eight commands, four levels, 64 scalar fields and 96 UTF-8 bytes per string. Enforce limits during traversal, before allocation or recursion. Reject sparse arrays, cycles, metatables, extra fields, invalid tags, functions, non-finite, fractional or out-of-range numbers and foreign handles. Restrict the source subset to deterministic array traversal, integer operations with checked bounds and finite inputs. Exclude hash iteration, clocks and RNG. Reject duplicate object keys before the VM can collapse them.
2. Match the pending event, shard incarnation, content, lease, aggregate revision, due tick and capability set. Discard forged, stale or duplicate replies. Check party, instance, eligibility, phase, line of sight, collision, occupancy, target generation, program costs and projected state. Effects use at most four approved operations total per callback. Spawn at most one pack of four within a cap of 16 scripted ambient packs per field. Forbid recursive hook emission from script commands.
3. Only open a declared optional door after its clear predicate. Narrative flags can never write `quest_done:`, `_success:`, certification, inventory, cooldown, economy or eligibility data. Restrict banners to localized keys and derived recipients, one per audience per 10 s. Resolve cues to existing allowlisted assets, no supplied URL or markup. Cinematics are skippable and cannot gate progression.
4. Stage all commands on a copy in order using Rust reducers. Verify outgoing event count, valid boards, bounded encodings and the existing 4,096-byte battle limit. On any failure apply **zero** commands. Publish ECS changes and owner-filtered reliable events only after required durable commits. Scripts cannot create arbitrary entities, SQL, wallet operations or unreviewed content IDs.

### 6. Keep simulation replayable across faults

**At tick T**, sort triggers by stable aggregate ID, revision and ordinal. Assign `EventId` from a durable shard incarnation and originating transition. Allocate aggregate IDs from one namespace across entity kinds within each incarnation. Persist that ID across restart and handoff, even if a different task recovers it. For durable events append the trigger in the originating savepoint with `Pending` status. Only a genuinely new transition creates an ID. For purely cosmetic events a bounded volatile record is sufficient.

**Between ticks**, submit without waiting. Each shard admits at most 16 new callbacks/tick and 32 pending. The regional queue caps at 128 jobs and reserves a completion slot per admitted job. Limit a region to 128 callbacks per tick with fair rotation across actors. Serialize dependent work for a given aggregate, permit one outstanding gameplay proposal per aggregate. Retain the committed state while pending. Other entities keep moving. Full queue, expired deadline, missing script, process crash or invalid output selects the defined Rust fallback. No retries inside the same tick.

**At the next tick boundary**, collect replies due for T+1 in event order before `SimSet::Ingest`. Consume only matching results already available. Record timeout or overload as an explicit external input. Use a no-op for optional decoration and native continuation for required story, boss safety, access and rewards. If authority has moved, cancel pending work at the transfer barrier and persist the outcome. Never block the schedule on worker IPC, a join handle, an old generation destructor or a DB reply.

**Commit and replay.** For gameplay commands reserve the aggregate until the regional writer completes. In one savepoint compare expected state and `Pending`, record the normalized command list or fallback, script and table digests, input digest, target tick and revision, write resulting checkpoint/progression and outbox, then mark Applied or Skipped. Use a unique `(event_id, command_index)` constraint and preserve the original event ID on retry. For state unrelated to gameplay, publish cosmetics after the corresponding commit. Derive reliable delivery IDs from the event so duplicate delivery cannot replay a cinematic.

A crash before finalization recovers the durable Pending row and frozen state. Reuse an already journaled result or record fallback if none exists. A crash after commit replays the outbox only. Simulation replay feeds the recorded accepted commands and decisions at recorded ticks, without running Luau or consulting a timer. Live timeout choices can differ across machines. The journal makes that difference explicit. Compare state hashes for replay and periodically re-evaluate successful pure hooks offline for drift.

**Fault policy.** Open a per-module, per-digest circuit breaker after three faults in 60 s. Disable it for 10 min, require isolated health probes before reentry and keep native fallback active. Quarantine a generation immediately on evidence of a containment breach. Export build latency, rejection reasons, active digest, pinned count, IPC depth, fuel used, VM bytes, execution time, late results, command rejects and fallback counts. Bound labels, redact inputs and never log authentication or wallet data.

### 7. Roll out with reversible boundaries

1. Export a signed parity generation from current static definitions. Compare old and lowered tables for every active spell, legacy kit, set, starter item, quest, drop policy and dungeon reward. Add standalone save-schema readers and archive fixtures first. Reject unexplained differences.
2. Enable read-only catalog projection and digest negotiation. Migrate one consumer family at a time behind an explicit feature switch. Require agreement across server execution, client forecasts, HTTP preview and writer before a family accepts edits. Remove duplicate authoring sources after parity. Never run two writers.
3. Activate signed table reload in one canary field, then a realm, then all regions. Hold each for 24 h with clean telemetry and exercise rollback. Run Luau in observation mode with no authorized mutations, then enable approved banners and cues. Permit other commands one hook at a time after the sandbox and recovery gates. Keep a server kill switch independent of script code.

**Explicit non-goals.** No player mods, remote REPL, live Rust replacement, per-frame Lua AI, scripted authority over rewards or settlement, shared VM global state, online save-schema rewrites or mandatory script for finishing Act I.

## Performance Sketch

| Resource | Normal cost | Burst or growth | Hard bound or acceptance target |
|---|---|---|---|
| CPU | One version snapshot per shard tick, indexed rule access, sparse hooks | At 128 callbacks/tick, 6.4 million VM instructions before native work | 50,000 instructions/callback, 4 workers, p99 script handling on room thread below 1 ms/tick |
| Memory | Immutable arrays shared across readers, one state per active worker | Four resident generations and one background candidate | 80 MiB lowered content, 4 MiB VM per invocation, 256 MiB worker processes in aggregate |
| Disk/DB | One content archive per digest, durable event and result with existing transitions | Batch via ADR-0018, checkpoint dormant runs and retain referenced versions | 8 MiB inputs/build, 2 KiB normalized reply per event, no tick filesystem operations |
| Network/IPC | Public digest on reliable admission, versioned HTTPS catalog cached by hash | 128 jobs times 6 KiB at maximum per tick | 768 KiB IPC payload/tick, 256 KiB public rule view, zero script or TOML delivery to clients |

Reserve 128 MiB for the isolated builder, set a 5 s build timeout and separately monitor archive growth. Pause publication on storage pressure. Never collect a generation still referenced by an active save, pending receipt, recovery journal or supported replay. Archive deletion requires a reachability check.

## Alternatives Considered

- Compiled tables alone preserve simple deployment and performance but require a new release for dialogue fixes and balance changes. Keep compiled primitives and a parity fixture instead.
- A general scripting interface inside the room would expose live ECS references and let a long native operation monopolize the tick. The isolated proposal protocol costs an extra tick and requires explicit fallback.
- Swapping files or scripts independently reduces rebuild work but can combine a new drop table with an old item codebook. Publish one validated generation and retain old versions.
- An unrestricted custom rules language would require a type checker, diagnostics and runtime maintenance. Use bounded declarative rows for common cases and Luau's gradual type system for the small event surface. The metered VM still requires maintenance.

## Consequences & Trade-Offs

Designers can tune recognized content without a WASM build or a room restart. Existing battles remain predictable and replayable. Archive retention, release signing, a reviewed VM modification and isolated workers cost operational effort. A new mechanic still requires Rust work. Scripts can respond a tick later or be skipped under overload, so essential game progress always has a native path.

## Verification & Honesty Gate

These are proposed tests and release thresholds. No loader, sandbox, performance or WASM result is asserted here.

| Gate | Reproducible acceptance condition |
|---|---|
| Parity | Compare all 72 current spell rows byte for byte, all 24 legacy spells, ten-slot decks, 44 gear rows, eight panoplies, 23 achievements and every recipe/quest. Replay 12/13 checkpoints and compare native and WASM forecast vectors. Require zero unintended behavior changes. |
| Rejection | Inject duplicate IDs, missing JA translation, dangling anchor, 10,001 bp total, overflow, unknown operation, cyclic prerequisites, stale signature, partial replacement, analyzer error, forbidden global and bad ABI. Active digest and live state must remain unchanged. |
| Sandbox | Run boundary fixtures at 49,999, 50,000 and 50,001 opcodes, nested calls, straight-line code, infinite loops, huge allocation, deep output, primitive library access and wedged workers. Demonstrate the forbidden instruction never executes, VM allocations never exceed 4 MiB, worker termination and zero partial changes. |
| Authority | Inject forged target, stale revision, wrong run, duplicate clear, reserved flag, reward-like command, invalid final command and reply after travel. Require zero unauthorized rows. Race SIGTERM, writer failure and process kill before/after each event commit. Compare inventory, receipts, event hashes and all resumed battles. |
| Activation | Replay 10,000 swaps including editor rename storms, missed events, mixed regional readiness, long-lived dungeons and rollback. On 8 vCPU, 16 GiB, local NVMe, use a 1 MiB fixture with 32 scripts, 2,000 sessions and 100 dungeons. Measure p50/p95/p99/max. Require p99 build below 1 s, every measured publication under 5 ms, next-boundary adoption for ready shards and zero mixed generations. |
| Runtime | Run 30 min each at 16, 64 and 128 callbacks/tick plus 10x offered load, including worker death. Require p99 successful callback below 1 ms, p99 room overhead below 1 ms, p99 full tick work below 50 ms, no worker-induced 100 ms stall and bounded memory. Track fallback rate separately, below 0.1% at nominal load. |
| Build | Run `just pr-ready`, `just check`, `just verify-formal` and `just wasm-build` at implementation. Check `cargo tree -p client-web --target wasm32-unknown-unknown -e features` for absence of server crates, `mlua`, Luau, `notify` and TOML loading. Compare optimized client bytes with server scripting enabled and disabled. Require identical hashes and size at most 786,432 bytes. |

Use virtual time in unit tests. Add Stateright cases for activation, event finalization and ownership fencing. Prove scalar range and weight arithmetic with Kani and the project's Lean checks. Retain existing rollbacks and receipt tests. Record actual outputs before changing this decision's status.

**Document check, 2026-12-20.** Parsing the TOML example with `tomllib` and lowering its fields against `combat/ways.rs` returned `PASS: TOML fixture matches 21 bytes for live spell 32`. The UTF-8 byte scan found zero forbidden dashes. This checks the example and document hygiene only.
