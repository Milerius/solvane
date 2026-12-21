# ADR-0029: Keep play regional, bound replication and fence every economic write

Status: Proposed, 2026-12-20. Design only. Public launch requires both waves below.

```decision
status: proposed
```

Amends [ADR-0004 section 3](ADR-0004-continuous-continent-and-transport.md) on interest and [ADR-0013](ADR-0013-living-crowd-bots-and-realistic-nature.md) on snapshots. Extends [ADR-0018](ADR-0018-ithare-db-reactor-inventory-and-authoritative-stats.md) with regional ownership and stronger durability for value.

Preserves the [ADR-0028](ADR-0028-idiomatic-ecs-purity-and-privy-social-wallet-auth.md) identity contract, [ADR-0022](ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md) schedule, and all [ADR-0020](ADR-0020-dual-currency-economy-and-settlement-rail.md) settlement gates.

## Executive Summary

One 128-session continent cannot host a 200-player plaza. Give each realm one regional authority, split its world into single-owner actors, and limit each viewer to 48 remote peers. Carry fresh poses on WebTransport datagrams and durable actions on ordered streams with the same authority over WebSocket. Close the public authentication, revocation and backpressure gaps before enabling scale or economic enforcement.

## Context

The source reviewed on 2026-12-20 has three realm labels and one live world. `server-zone/src/world_room.rs:36-37,104,201,324` sets 128 sessions, ticks at 100 ms and services ticks during a DB wait, but other mailbox requests wait for that command. `sim-core/src/world/interest.rs:9-11,42` already builds 4 m buckets with radius 6 in bucket units and returns 32 entries including self. The world path sends full postcard snapshots. The starter `/ws` path alone fans out a shared encounter to every joined session without a session count limit. Both socket paths already have bounded outboxes.

`proto/src/world.rs:14-17` distinguishes schema 13 from `world.v8`. `proto/src/delta.rs:121` has a separate 16-byte header and six-byte motion records using unsigned origin offsets, six yaw bits and gait. It has no acknowledged base tick and is absent from the live world writer. `world/validation.rs` validates outgoing battle structures. Inbound version, size and exact decoding cannot establish gameplay entitlement.

Sergey Ignatchenko's IT Hare book *Development and Deployment of Multiplayer Online Games* motivates [ownership of stateful objects](https://6it.dev/blog/scaling-stateful-objects-1467), [per-viewer publishable state and deltas](https://6it.dev/blog/mmog-world-states-and-reducing-traffic-1154), [datagram budgets](https://6it.dev/blog/udp-from-mog-perspective-1208) and [withholding unnecessary information from bots](https://6it.dev/blog/bot-fighting-101-dont-feed-the-hacker-1532). We apply the [Reactor and finite state machine model](https://accu.org/journals/overload/24/131/ignatchenko_2199/) to shard ownership and DB completions. All capacities, scoring thresholds and moderation policies below are Solvane proposals.

**Threat model.** Assume a modified browser, automation on many accounts, forged display fields, leaked bearers, hostile origins, slow readers and retries across reconnects. Also assume lost acknowledgements, process death between commit and publish, regional partitions and stale operators. Only the regional writer can grant inventory. Only the directory can assert identity. An authenticated player still has no authority over position, time, rewards, rates or drop seeds.

## Decision

### 1. Route identities globally and play locally

| Directory realm | Physical region | Gameplay authority |
|---|---|---|
| `vespera` (NA-East) | `us-east` | Local zone workers and Vespera ledger |
| `orelia` (EU-West, legacy default) | `eu-west` | Local zone workers and Orelia ledger |
| `kaelis` (Asia-Pacific) | `ap-northeast` | Local zone workers and Kaelis ledger |

Keep hosting region, realm, gameplay `RegionId` and `SpaceId` separate. Recommend a healthy realm by measured HTTPS probe RTT. Target p95 player to local ingress RTT `< 40 ms` for each supported catchment, measure remote opt-ins separately. Keep actor to DB RTT p99 below 2 ms. **Zero cross-ocean DB writes or remote RPC dependencies on the live gameplay path.** A lost region becomes unavailable. Never reopen the same ledger in a second region from cached summaries.

1. The thin global Auth and Realm Directory owns `AccountId`, credentials, verified identity links, revocation epochs, region assignments and admission. It holds no live game state. Each region publishes `Heartbeat { realm: RealmId, term: u64, seq: u64, humans: u32, capacity: u32, ready: bool, build: u32 }` over mutually authenticated TLS every 5 s. Accept strictly increasing term/sequence, mark stale at 15 s, remove draining or stale realms from admission. Exclude NPCs and load bots. Separate liveness from readiness.
2. Emit a transactional **local** outbox on roster changes. An asynchronous consumer projects `(account, realm, saved_char, version, name, class, level, deleted)` to an owner-only summary cache. Apply newer versions only, retain deletion watermarks, coalesce per character, expire display after 60 s without refresh or reconciliation. Rebuild by paged regional export. Show stale/unavailable on lag, never authorize from it. Inventory, precise locations, IPs, wallet keys and tokens stay out. Start with one active play region per account. Switching requires closing the previous admission and receiving its fence acknowledgement.
3. Give each regional `server-zone` a local `DbReactor` OS thread and local-disk SQLite WAL. Keep the 4,096-command bound, 65-command group commit, per-command savepoints and post-commit replies in `server-db/src/reactor.rs:19-20`. For production use `synchronous=FULL`. Current `schema.rs:10-11` uses NORMAL, which can [lose recent commits on power loss](https://www.sqlite.org/pragma.html#pragma_synchronous). No shared WAL over network storage. When writer queue delay p99 exceeds 10 ms for 5 min at target load, gate expansion on a regional PostgreSQL primary with synchronous local standby, equivalent transaction/receipt tests and one logical writer per realm. Fence the old writer, drain, copy, reconcile counts, balances, versions and receipts, then switch the term. Never dual-write.
4. Before splitting the existing DB, freeze writes and export by saved realm, preserving IDs, tombstones, selections, active runs and receipt keys. Map original accounts once in the global directory. Provision local account references without password hashes. Scope new character IDs and references by realm, retain `live_character` conversion for reserved bot IDs only at ECS boundaries. Validate foreign keys and compare per-owner ledger digests before routing. Roll back to the frozen source only before the first new commit.

### 2. Authenticate before allocating a player

- Follow [Privy's access-token contract](https://docs.privy.io/authentication/user-authentication/access-tokens) at `POST /api/auth/privy`. Pin ES256, P-256 signing keys and the ADR-0028 app JWKS at `https://auth.privy.io/api/v1/apps/<app_id>/jwks.json`. Validate that endpoint against the configured app during deployment and allow only an operator-pinned HTTPS override. Accept only `iss=privy.io`, `aud=PRIVY_APP_ID`, a valid `did:privy:` subject, unexpired `exp`, sane `iat` and `nbf` if present. Allow 30 s clock skew for future timestamps. Reject foreign key URLs, unknown algorithms and wrong token purpose. Cache keys 10 min, refresh once on unknown `kid` with one in-flight request per app, 30 s refresh cooldown and 2 s timeout. Fail closed on missing or expired trust. Verify linked data separately against the same subject or consume a fresh domain-bound wallet proof. Enforce unique provider/subject and canonical chain/address in the identity transaction. Guest upgrade retains the account and bumps its epoch.
- In `SOLVANE_ENV=prod`, fail startup **before bind** for absent or invalid production key material, development providers, legacy session acceptance or insecure public endpoints. Reject unknown environment names. Only explicit loopback development may use test keys. Directory signs Ed25519 with a managed private key. Zones receive a pinned public key ring. Use audited library verification, fixed algorithm and purpose, issuer, audience, `kid` and canonical bytes. Separate retry-cookie, challenge and session keys. Publish replacement public keys before signing, overlap 11 min for 10 min tokens plus skew, revoke compromised keys and connected sessions immediately.
- Mint `Session { account: AccountId, epoch: u64, sid: [u8;16], realm: RealmId, iat: u64, exp: u64 }` with 10 min TTL. Rotate a Secure, HttpOnly, SameSite=Strict refresh cookie at the directory, expire at 7 days, revoke on reuse. For either transport exchange via authenticated HTTPS for a 30 s, single-use signed `PlayTicket { session: Session, character: CharId, term: u64, nonce: [u8;16], attempt: u64, schema: u16, expires_at: u64 }`. Set `expires_at = min(session.exp, issued_at + 30 s)`. Consume the nonce once, compare epoch, realm, assignment term and ownership, and advance the highest admitted attempt atomically. Reject lower or equal attempts even with a distinct nonce. The new connection fences the old one. Transmit `Signed<T> { kid: KeyId, claims: T, signature: [u8;64] }` on the control lane, never in URLs, logs or subprotocols. Guest play first obtains a rate-limited signed guest session.
- Persist the regional epoch and active term. A logout, reset or upgrade increments the directory epoch, pushes a monotone fence to every admitted region, cancels old HTTP work and closes both transports. Recheck at ingress, actor dequeue and inside each writer transaction. Serialize fence and commits. Acknowledge logout only after all active fences commit or their short authority leases expire. Renew the signed regional revocation-feed lease every 2 s with a 6 s expiry, halt authorization on gaps or expiry and reconcile before reentry. Return pending on a partition. Instant global revocation without coordination is impossible. The local fence is effective immediately at commit. Reauthenticate before session expiry or close. No remote lookup per intent.

### 3. Give every mutable object one owner

```rust
enum Zone { Dawnbreak, Valdoria, Solmere, Aethelwood }
enum Shard { Field(Zone, u16), Dungeon(u64) }
struct ShardKey { realm: RealmId, shard: Shard }
struct Fence { account: AccountId, saved: CharId, epoch: u64, lease: u64, term: u64 }
struct TransferId([u8; 16]);
struct Travel {
    id: TransferId, from: ShardKey, to: ShardKey, fence: Fence,
    version: u64, source_tick: u64, destination: SpawnId, content: [u8; 32],
}
enum TravelState { Prepared, Committed, Aborted }
struct TravelReceipt { id: TransferId, state: TravelState, lease: u64, version: u64 }
```

One Tokio task owns one Bevy `World` per field shard and per active private dungeon run. Start one field actor per named zone, add numbered copies at 450 humans, cap at 512, keep parties together. Use five or more copies across the region for 2,000+ humans with spare capacity. Allocate a dungeon actor only after admission, at most four seats and 512 active instances per region initially. Checkpoint and unload empty instances after 60 s without losing durable seats. Admission queues or refuses excess. A shared regional tick drives deterministic skiff phase. One actor owns boarded passengers until docking. For continuous exterior crossings keep read-only, tick-stamped 42 m neighbor replicas with lease deduplication, expire after two ticks. A replica cannot validate interaction. Trigger handoff at the server-defined seam before accepting target actions.

Keep the 100 ms ordered `SimSet` schedule and integer inputs. Each shard has 512 bounded request slots, 16 control slots and 64 completion slots. Reserve one reply credit per outstanding DB command. Coalesce steering separately. Drain up to 256 reliable requests per tick fairly by account. The shard's QnFSM consumes ordered messages, stages a change, sends a command and resumes on `Committed` or `Rejected`. Freeze conflicting character, node, party or run keys only. Never hold a World borrow or wait for I/O across a tick. A timeout is an unknown result. Query the receipt before releasing a reservation.

**Travel is a local transaction protocol.** Use `character_lease(realm, char_id)` as primary key with owner shard, term, lease, state and active transfer. Persist `travel_receipt(realm, transfer_id)` unique with canonical request digest, status, destination and returned version. All durable mutations predicate on the current owner, active lease, epoch and expected version. Check affected row counts. Repeated IDs with different terms fail.

1. Source validates proximity, route, attunement, membership and no incompatible combat, escrow or pending edit. Reserve destination capacity for 5 s. Stop input, flush earlier commits, persist safe pose and mark lease Prepared by compare-and-swap. Neither side can spend. For party entry freeze all seats in saved-ID order.
2. Destination validates capacity, content and spawn, then sends Accept. One writer transaction verifies Prepared, advances lease and character version, replaces owner and pose, writes any entry debit, `dungeon_seats`, checkpoint and Committed receipt together. Preserve `one_active_run`, `party_results` and personal grants. Inventory stays in place. No copy or independent debit. Dungeon exit uses the inverse ownership move with the settled run revision.
3. After commit, target rehydrates by saved ID, source despawns and gateway switches route and baseline. Before commit, timeout may conditionally abort Prepared and restore source with a fresh fence. After commit only destination can recover. On restart scan unfinished receipts and reconcile both actors from the writer. Duplicate Accept, abort races, lost responses and old socket writes can never create a second owner. Cross-region travel is out of scope.

### 4. Bound who can see whom

1. Build `CellKey { domain: VisibilityId, x: i32, z: i32 }` once per tick from `tick_peers`. Use `div_euclid(16_000)` on signed millimeters. The domain includes realm, field copy or private run, space and phase. Check visibility and party privacy **before** ranking, also on Welcome, spectator updates and emotes. Index eligible read-only neighbors under the receiving domain. No public run identifiers or hidden drops.
2. Visit at most `7 x 7` cells (three either side). Use widened squared XZ distance. Enter at `d <= 35_000 mm`, retain an incumbent through `42_000 mm` and remove beyond that or immediately on lost permission. Select self separately and the first **48 remote** peers by `(!same_party, !shared_combat, distance_sq, saved_id)`. Eligibility hysteresis does not override the cap. Keep stable slots for survivors. Party UI outside range gets status only. Cap dynamic NPCs and packs at 16 combined, reserving priority for nearby interactables. Keep deterministic residents on the existing tick-derived routine.
3. Maintain direct character, session, emote, participant and checkpoint indexes. Bound each field copy to 512 humans plus 64 replicated synthetic actors. Restrict neighboring copies to one corresponding copy per adjacent zone. Use a fixed 48-entry heap and exact selection within these bounds. Network fanout is `O(48N)`. Grid queries alone can still scan quadratically in a packed cell. Measure candidate counts, split before shard saturation, and never raise the cap to absorb a queue. Only the capped shard population bounds the dense scan.

### 5. Encode from an acknowledged view

Introduce schema 14, `world.v9` and a distinct codec tag. Preserve v13 fixtures during migration. Do not reinterpret legacy `DeltaTickFrame`. Decouple checkpoint schema from protocol first, with explicit readers for saved 12 and 13. Keep `postcard` for reliable records and encode motion fields explicitly, little endian, without Rust padding or variable-width integers.

```rust
struct PoseHeader {
    tag: u8, flags: u8, count: u8, reserved: u8,
    view: u32, tick: u32, base_tick: u32, applied_steer: u32,
}
struct PoseDelta { slot: u8, mask: u8, mm: [i16; 3], yaw: u8, gait: u8 }
struct ViewAck { view: u32, tick: u32 }
struct Steer { seq: u32, mode: u32, dir: [i8; 2], ack: ViewAck }
```

- On join, reconnect, seam, version change or resync send reliable `Baseline(view,tick,content,bindings,absolute_poses)` in numbered chunks, maximum 16 KiB reassembled within 2 s. Bind slot 0 to self, 1..48 to peers, 49..64 to dynamics. Include stable identity, appearance, equipment and `i32` millimeters. Apply atomically and acknowledge after installation. Membership changes use a reliable patch against a named acknowledged view with removals and absolute entrants, increment view, require ack before using reassigned slots. Allow one outstanding patch, coalesce churn, stop sending revoked subjects immediately. Discard old-view traffic.
- Send one 20-byte header per 100 ms. For each changed slot write slot, mask, then only selected fields in bit order 0..4 for X, Y, Z, yaw, gait. Each positional difference is signed `i16` mm relative to the **acknowledged reconstructed pose**, computed wide and checked. Quantize yaw as `round(yaw_mrad.rem_euclid(6283) * 256 / 6283) mod 256` using integer rounding. Maximum angular quantization error about 0.71 degrees. Gait carries movement and skiff flags. An unchanged field inherits from the named base, never the last received frame. Overflow or teleport requires reliable absolute rebase, never clamping.
- Retain 32 reconstructed snapshots per viewer on each end. Use low `u32` ticks from the simulation `u64` with half-range serial comparison. Accept only newer acks of actually sent, retained frames in the same view. Piggyback on steer or send standalone at 10 Hz while idle. No delta chains through unacknowledged frames. Ignore reordered, duplicate or wrong-view packets. Reject unknown bits, nonzero reserved bytes, invalid or duplicate slots, checked-add overflow, count above 65, truncation or trailing bytes. Missing base requests resync once per second. After 500 ms without progress, send a reliable baseline, close after two failed installs. Reset history before view wrap.
- Keep poses ephemeral. Send owner inventory, emotes with expiry, battle state, pack generation, quest results, receipts and membership reliably on change. Interpolate two samples, extrapolate at most 200 ms, then hold. Reconcile only the viewer's predicted motion using `applied_steer`. Steer never acknowledges an economic command.

**Valdoria Plaza budget per viewer.** Even if all 65 entities move, `(20 + 65 * 10) * 10 = 6,700 B/s`. Allow 4,000 B/s of amortized reliable updates and rebinds plus 3,500 B/s for IP, transport, encryption and retransmission, totaling **14,200 B/s**. The target covers steady plaza play with 200+ players. Measure bursty chat, combat and churn as separate workloads. Count server egress at IP including losses. Report initial baseline and reconnect bursts separately. Coalesce cosmetics and reduce distant dynamics first. Never drop a durable result to meet the target.

### 6. Use two delivery classes on either transport

Use [wtransport 0.7.2](https://docs.rs/wtransport/0.7.2/wtransport/struct.Connection.html) in `server-zone` on UDP/443 with HTTP/3 and TLS 1.3. Keep Axum behind TLS on TCP/443. Use `Endpoint::server`, check `SessionRequest` path `/wt/world`, authority and exact allowlisted HTTPS Origin before acceptance, then `accept_bi` for control. Require binary messages, 3 s for Auth, 5 s for Join, no early-data mutations and no pre-auth player state. Only the bounded login, guest, provider and public discovery routes run without a session. Ticket issuance always requires one.

| Class | Browser and server mapping | Authority and ordering |
|---|---|---|
| Unreliable | Native `WebTransport.datagrams` reader/writer, `receive_datagram` and `send_datagram` | 10 Hz world and NPC/pack poses, `Steer` and view acks only. Newest input per tick, independent sequence, clear steering after three silent ticks. Reject stale mode after MoveTo, combat or travel. |
| Reliable control | First client-created bidirectional stream, ordered both ways | Auth, Join, renew, baseline/patch, resync, transfer and close. Wait for AuthOk before opening other lanes. |
| Reliable game | Client-created game stream with lane ID 1 | Ordered `MoveTo`, run mode, travel, harvest, `CombatCast`, `EngagePack`, Ready (`CombatReady` or `Deployment::Ready`), `OpenBossChest`, trade, crafting, quest progression and all responses. Require battle/run generation and revision. |
| Reliable social | Client-created social stream with lane ID 2 | Ordered Chat, moderation and delivery receipts, separate from gameplay. |

Each reliable frame has a `u16` little-endian length and 1..4,096 bytes of tagged postcard payload. Use stream prefaces `0=control, 1=game, 2=social`, independent of arrival order after AuthOk. On WSS use that byte before each reliable frame, or 3 before a motion/ack payload. Accept exactly one frame per message, limit the message to 4,099 bytes and disable compression. Reassemble partial reads, split coalesced frames, validate lengths before allocation, cap at three application streams and reject wrong lane, duplicate lane and unrecognized variants. No implicit order across streams. Bind game commands to view/lease, a monotonically increasing `u64` sequence and a durable 128-bit operation ID for mutations. Compare canonical payload digest on retry, replay the committed reply or reject a mismatch. Existing HTTP adapters feed the same admission, command and receipt path until retired. No parallel limiter per transport.

Use `transport.datagrams.readable.getReader()` and feature-detect [`datagrams.createWritable()`](https://developer.mozilla.org/en-US/docs/Web/API/WebTransportDatagramDuplexStream) with `datagrams.writable` for older implementations. Hold one writer and replace stale unsent input. Open reliable lanes with `createBidirectionalStream()`. Cap datagrams at `min(1_100, max_datagram_size(), browser_max)` bytes including tags. Exchange the browser's `datagrams.maxDatagramSize` and the server limit in Auth. Select WSS if unsupported or below 670 bytes, including after path changes. [RFC 9221](https://www.rfc-editor.org/rfc/rfc9221.html#section-5.4) datagrams avoid TCP head-of-line blocking under 1% to 3% loss. They share congestion control with reliable streams and can be dropped. Never retransmit poses.

**Fallback.** In the browser bridge feature-detect the [native API](https://www.w3.org/TR/webtransport/), try `new WebTransport("https://<realm>/wt/world", {requireUnreliable:true})`, and race `ready` against 1,500 ms. On absence, blocked UDP/443, negotiation failure or transport loss cancel the losing attempt and open `wss://<realm>/ws/world` with `world.v9`. Use the same HTTPS-origin checks, first binary Auth and a fresh ticket/attempt if consumption is uncertain. Reject auth, policy and schema failures on both paths without downgrade. WSS multiplexes identical tagged frames in binary messages with the same limits, prioritizes reliable writes and replaces unsent motion. TCP still blocks behind lost bytes. Fence late arrivals, restore the committed lease and send a fresh baseline. Retry unresolved durable IDs only. Cache UDP failure for 10 min per origin/network, reconnect with jittered 0.5 to 8 s backoff. No second login or concurrent active socket.

**Certificates.** For local development generate a self-signed ECDSA P-256 leaf with localhost DNS and loopback IP SANs, 10-day validity, listener `https://localhost:4433/wt/world`. From a trusted local bootstrap supply `serverCertificateHashes: [{algorithm:"sha-256", value: leafDerSha256Bytes}]` with exactly 32 raw bytes over leaf DER. Rotate on day 7 with current and next pins, no insecure bypass. The [certificate-hash mode](https://www.w3.org/TR/webtransport/#dom-webtransportoptions-servercertificatehashes) limits validity to two weeks. In production omit pins, use Let's Encrypt ACME DNS-01 with scoped credentials, full chains and normal hostname validation. Check [renewal information](https://letsencrypt.org/docs/integration-guide/#when-to-renew) twice daily, renew by one-third lifetime remaining as backstop, validate key/chain/SAN then atomically [reload the QUIC endpoint](https://docs.rs/wtransport/0.7.2/wtransport/endpoint/struct.Endpoint.html#method.reload_config) with `rebind=false` and the WSS terminator. Probe both, retain previous valid material on failure, alert at 14 and 7 days or earlier for short-lived certificates.

### 7. Make overload local and bounded

- One aggregate reliable FIFO budget per connection across all lanes, **32 frames** with at most 4,096 payload bytes each. Reserve capacity before accepting work. For unsolicited fanout without credit, mark that stream for resync from the committed cursor and stop producing for it. Never silently skip a receipt. A separate one-slot latest-pose buffer drops the oldest on replacement. Independent reader, writer and watchdog tasks isolate stalled writes. No blocking send from ECS, no spawned waiter per frame.
- Track continuous fullness with a monotonic timer starting when slot 32 fills. Close when full **> 2 s**, reset on real drain. Also abort an in-flight write stalled over 2 s, expire idle connections at 30 s with a 10 s heartbeat. Release membership and preserve reconnect leases. Fetch missed results by operation ID. Bound transport buffers independently and reject admission at the measured process memory watermark. Apply [WebSocket origin, lifetime and logging guidance](https://cheatsheetseries.owasp.org/cheatsheets/WebSocket_Security_Cheat_Sheet.html) equally to QUIC.
- At the edge use validated source address, trust forwarded IP only from authenticated ingress. Per IPv4 or IPv6 /64 start at 30 TCP SYN/s burst 60, 10 QUIC Initial/s burst 20, 3 new connections/s burst 10, 32 concurrent unauthenticated sockets, 10 auth attempts/min burst 5 and 3 guest creations/hour burst 3. Use SYN cookies, QUIC address validation under load, upstream flood filtering and a separate global 256 concurrent handshake cap per edge. NAT users receive retry guidance. IP never establishes guilt.
- Cap headers at 8 KiB, ordinary bodies at 4 KiB, provider proof alone at 16 KiB. Limit each socket to 40 frames/s burst 60 and 32 KiB/s burst 64 KiB before decode. Close after three malformed frames in 10 s. Hash login identifiers before lookup, use the same response for unknown credentials, keep four password workers and at most 32 waiters. Admission tables cap at 100,000 IP keys per edge, expire inactive keys after their full refill period and use a shared overflow bucket.

Apply `Bucket { credit_milli: u32, updated_ms: u64 }` with integer monotonic refill and saturation. Debit all applicable levels before expensive work, including rejects. A regional account owner shares budgets across characters, sockets, HTTP and reconnects. Auth uses directory account or normalized identifier. Avoid unbounded queues. Return `429` with retry time or one rate error/s, coalesce excess motion.

| Intent class | Refill per account | Burst | Additional gate |
|---|---:|---:|---|
| Auth | 5/min | 3 | Backoff after 5 failed attempts in 10 min |
| Chat | 6/min | 3 | World eligibility and spam window |
| Movement | 15/s | 5 | One steer applied per tick, MoveTo at most 3/s |
| Combat | 6/s | 8 | Current seat, revision, turn, AP and cooldowns |
| Harvest | 1/s | 2 | Node, distance, availability and durable cooldown |
| Craft | 10/min | 3 | Live station where applicable, recipe, stock, version |
| Trade | 6/min | 2 | Verification, escrow and rolling value limits |
| Quest/build/travel | 3/s | 4 | Server evidence and active lease |
| Read/control | 10/s | 12 | Cache public metadata, separate bounded ack lane at 12/s |

### 8. Separate invalid actions from evidence of automation

Hard-reject impossible movement, duplicate turns, early harvests and stale or foreign commands before mutation. Enforce `gameplay.rs` rules of 300 ticks per ordinary node, 1,200 or 1,800 ticks per shared renewable plot, and single-use protected samples. Persist cooldown deadlines and claim identity in the grant transaction across reconnect and shard changes. A turn's 20 s timeout in `combat/leases.rs` is no minimum human response time. Exclude retries, stale baselines, server-generated timeouts and batching after loss from scoring.

```rust
struct AntiBotScorer {
    account: AccountId, intervals: Ring<u32, 256>, turns: Ring<i16, 128>,
    active_minutes: [u64; 23], signals: [u8; 5], score: u8, state: Enforcement,
}
enum Enforcement { Clean, Watch, SoftThrottle, Resonant, Quarantine, Ban }
```

Every 5 min evaluate rolling windows of server-observed actions. Roll completed daily summaries into a three-day history. Sum independent evidence up to 100. Start in observe-only mode. Below are calibration hypotheses.

| Evidence | Minimum and test | Points |
|---|---|---:|
| Action-interval entropy | 64 comparable discretionary actions in 30 min, 100 ms bins plus overflow, Shannon entropy below 1 bit and dominant bin above 80%. Exclude paced tasks. | 20 |
| Path curvature variance | 128 successive heading changes over equal 1 m samples, variance below 4 square degrees over three repeated routes. Exclude skiff, forced corridors and server pathfinding. | 15 |
| Synchronized multibox commands | Same server tick, action, normalized target and sequence pattern on at least 24 of 30 independent inputs across 3+ accounts in 10 min, including different IPs or wallets. Exclude party coordination, shared prompts and common moves. | 30 |
| Continuous farming | Active in 22 of 24 hours on 3 successive days, at least 45 active minutes per counted hour. Ignore idle presence. | 15 |
| Impossible cadence | At least 10 fresh invalid node or out-of-turn attempts in 5 min with current revision and distinct sequences after latency exclusions. | 20 |

Use a regional 10 min index of keyed command fingerprints with at most 64 candidate accounts per rare pattern and 100,000 keys. Suppress popular patterns. No all-pairs scan, device fingerprinting, process inspection or client rootkit. Keep minute aggregates 7 days and access-controlled sanction evidence 30 days, pseudonymize address and wallet associations, exclude raw tokens and chat text. Missing telemetry cannot add suspicion. Record model version and explanations.

1. **Clean to Watch** at 30 for two windows. Increase sampling only. Require two independent signals and 60 for three windows for **SoftThrottle**. For 30 min credit 75% of repeatable farm yields, then 50% on a second episode in 24 h. Use integer carry for single-item drops, store withheld amounts and policy version with receipts, never reduce required quest items, unique drops, existing balances or teammates' awards. Hold new trades and withdrawals for 24 h. Provide review and idempotent restoration for errors.
2. **Resonant Verification** at 75 for three windows or repeated throttle. Offer an optional in-world bell sequence with keyboard, visual and audio alternatives or manual review before marketplace or settlement. Sign `(account, epoch, action_digest, nonce, puzzle_id, expires_at)` with a separate Ed25519 key. Keep solution server-side, TTL 120 s, two attempts, consume once in the writer, bind clearance to that action. Decline or timeout leaves settlement pending, normal adventuring available. Success clears the challenge only. No wallet signature, token approval or payment.
3. **Quarantine** at 85 for six windows with three signal families and moderator confirmation. Isolate market and chat pending review within 24 h. **Ban** requires corroborated evidence and independent second review with appeal. No automatic ban from a score, shared network or failed puzzle. Decay one tier after six clean windows below 20 subject to existing holds and manual cases. Disable penalties by policy version while retaining hard validation.

### 9. Protect communication and settlement

**Gate.** Use the live, owned character in this realm. Define Dawnbreak Certified as `quest_done:Q0.5 == 1`, matching `server-db/src/achievements.rs:169` (`prologue`). Certification **or** `level >= 5` is required for World Chat posting, either side of P2P trade and Auction House orders. Never accept a display badge, client region or generic milestone as evidence. Read-only help and party coordination remain available. Trade also requires both parties to be non-guest, bound to verified wallets unchanged for 24 h, free of holds and matched to the same regional ledger. Recheck at order and release.

**Chat.** Keep 140 Unicode scalar values and 50 public messages per realm. Escape rendered text. For comparison only normalize NFKC, case-fold, strip invisible formatting, collapse whitespace and group equivalent URLs. Keep the last 20 fingerprints per sender over 120 s. Three exact repeats or four messages with character trigram Jaccard similarity at least 0.85 in 60 s trigger a 15 min **silent shadow-mute**. For fuzzy matching require at least 20 characters. Exempt sanctioned quick chat. Correlated campaigns from five accounts in 2 min go to review. A muted message gets normal acknowledgement and sender-only echo/history, no public ID, pubsub, other clients or search entry. Keep a restricted moderation record and expire automatically. This slows account replacement but independent observers can detect it.

**Economy.** Start with 5 new listings/hour, 10 completed transfers/day, 3/day per counterparty pair, 10,000 Sunmarks gross/day and one withdrawal/day per verified account and linked wallet. Rolling 24 h, count both directions, include pending reservations and reject unpriced value. Keep wallet activity in one settlement home region, block region switch during open orders or rolling restrictions. Default all settlement features off.

`Escrow { id: TradeId, buyer: AccountId, seller: AccountId, terms: Digest, state: EscrowState, release_at: u64 }` moves `Offered -> Held -> Released` or `Held -> Refunded` by conditional transition. Hold items and funds in segregated ledger rows in **one transaction** with both parties' versions, velocity reservations and receipt. Require 24 h in Held independently of wallet age. A freeze delays release and triggers review. Cancel or reject returns exactly the locked amounts once. For ADR-0020 marketplace settlement, treasury takes `floor(gross * 5 / 100)` in checked wide integer units, seller receives the remainder. No combat token issuance. Use a uniquely keyed outbox for external settlement, reconcile unknown finality before retry or refund. Prove conservation including fees, escrow and pending settlement. No live chain bridge in either wave.

### 10. Drain without inventing a battle result

Enable Tokio signal support and supervise listeners, actors, writers and tasks. On SIGTERM start a 30 s grace period.

1. At 0 s publish draining, drop readiness, stop upgrades, new economic work, travel and encounters. Inform clients of resumable shutdown. Track accepted request IDs and stop new input at the next tick.
2. By 5 s finish or durably resolve accepted operations and Prepared transfers. Freeze schedulers at a barrier. Record tick, RNG state where applicable, content digest, combat revision, turn time remaining, seats including disconnected players, invitations, pending hooks and last committed operation. Snapshot **every** active battle including unpaid placement, overworld and managed runs. Keep stable encounter receipt keys across restart. Do not award or retreat on shutdown.
3. By 20 s stage every safe pose, last shore plus transit state for boarded riders, plot cooldowns, visit bits and pending checks. Flush each shard's dirty set and battle journal through its `DbReactor`. Require a committed per-shard watermark, then a final writer barrier covering every producer. On SQLite request and check a final WAL checkpoint after readers leave. WAL replay remains authoritative if checkpoint is busy.
4. By 25 s await actor exits, release clones and call `DbReactor::close` on the last handle. Report clean only with all acknowledgements. On failure remain fenced, alert with outstanding IDs and exit nonzero at deadline. On boot recover journal plus receipts and restore timers relative to resume. Never infer success from zero queued writes. A hard kill requires replay from committed state. Persist value and accepted battle transitions before acknowledging them, including between planned drains.

### 11. Source audit and implementation ownership

Paths are relative to the named `src/` root. Rows distinguish direct exposure, missing integration and invariants worth retaining. The inventory covers 29 zone files and 15 auth files, excluding tests. B and C denote Wave 27B and Wave 27C.

#### crates/server-zone/src

| File | Current evidence and change | Wave |
|---|---|---|
| `main.rs` | `main` serves TCP without a shutdown supervisor. `/health` always says ok and exposes DB metrics. Remove public starter `/ws`, separate readiness and private metrics, enforce ingress limits and drain. Add H3 later. | B, C |
| `room.rs` | `spawn` has no session ceiling. `broadcast` clones state for all joined sockets controlling a shared hero. Restrict to local tests. | B |
| `accounts.rs` | `queued_writes` counts wrapped futures only. Cancellation drops the counter ahead of possible commit. Add producer and writer barriers. | B |
| `auth_http.rs` | `from_env` warns and uses a public secret when unset. 30-day sessions, 128 local lock stripes, implicit legacy import, public `set_bots` and no global limiter. `session_json` fetches each build serially. Fail closed, disable bot controls and implicit import, project narrow session reads. | B |
| `auth_http/identity.rs` | Login and registration have no attempt budget. Logout revokes DB epoch without notifying existing sockets. Prevent silent fresh registration on invalid upgrade proof. Add revocation broadcast and commit fence. | B |
| `auth_http/sign_in.rs` | Guest retry cookie protects retries, but new guest allocation lacks quota. Only Google start is routed. Limit creation, finish verified provider exchange or disable incomplete flow. | B |
| `auth_http/realms.rs` | Even public listing waits for room `crowd` and select can create a starter. Cache counts, gate writes, replace shared-room lookup with directory heartbeats. | B, C |
| `auth_http/chat.rs` | Authenticated 50-row global deque, caller region tag and owned character choice, full-history clone on poll. Scope per realm, derive sender, add cursor, gate, fuzzy detection and mute. | B |
| `auth_http/characters.rs` | Generic milestone uses a denylist, equip retains an unstamped legacy path, direct select/delete/update and quest writes lack a shard fence. Allowlist cosmetic keys with fixed cardinality, require versions/IDs and route by lease. | B |
| `auth_http/workshop.rs` | `order` accepts optional request IDs for some recipes and dispatches a legacy path. Require receipts across both, share limits, cap mailbox wait. | B |
| `auth_http/spells.rs` | `change` awaits mailbox and reply without deadline. Gate deck edits by version, bound outstanding requests, cache catalog. | B |
| `auth_http/discovery.rs` | Locale and encyclopedia rebuild JSON on demand. Claims have owner checks but no shared rate budget. Cache by revision, meter reads and claims. | B |
| `auth_http/equipment.rs` | Static `REV` and repeated JSON expansion. Keep projection separate from grant authority and version the cached response. | B |
| `world_ws.rs` | Optional credentials, no Origin allowlist, handshake keeps only owner ID, no join timeout. Reads compete with awaited writes. Require ticket, expiry, watchdog and distinct lanes. | B, C |
| `world_room.rs` | One 128-slot actor, 16 synthetic bots on non-test spawn, same-space AOI across realm labels, cloned exterior mobs, per-viewer emote scan, mixed queue, disconnect on first full send. `wait_for_db` stalls mailbox. Disable production bots, isolate realms and fix pressure, then shard and delta encode. | B, C |
| `world_room/actions.rs` | Per-socket sequence only. Direct class change, whole-ledger clone for harvest and separate boarding evidence/pose updates. Validate saved build, reserve node and receipt, then implement fenced travel. | B, C |
| `world_room/roster.rs` | Missing owner creates a durable guest on Join. Replacement scans only local sessions and restore accepts schema 12/current. Require ticket, index leases and migrate checkpoints before schema change. | B, C |
| `world_room/persistence.rs` | Per-session linear peer search, every 100th tick or forced save, skips aboard, failed rows requeued without shutdown barrier. Index peers and flush fenced checkpoints. | B |
| `world_room/combat.rs` | `settle_party` protects victory but ordinary live turns remain in memory. Direct legacy intents coexist with stamped tactics. Journal transitions, require revisions, index recipients instead of scanning sessions. | B, C |
| `world_room/lobby.rs` | Eight guests and watchers are bounded. Watch reach checked at subscription, some close sends ignored. Revalidate each delayed publication, meter invites and recover missed closes. | B |
| `world_room/dungeon.rs` | Durable entry and checkpoint exist. Unpaid placement is volatile and checkpoint embeds wire version. Separate schema, persist all phases, assign an instance owner. | B, C |
| `world_room/exploration.rs` | Run privacy applied after AOI truncation. `tell` ignores full queue even for chest replies. Guarantee receipt recovery and filter before ranking. | B, C |
| `world_room/sanctuary.rs` | Live reach check and owner scan precede optional-ID craft. Bind reservation to actor lease, recipe revision and mandatory operation ID. | B |
| `world_room/story.rs` | Crossing and voyage proof live on Session, boarding changes before persistence. Stage and checkpoint server evidence with transfer. | B, C |
| `quests.rs` | Prefix reservations need manual upkeep. Talk completion alone satisfies Talk. Use typed evidence, require a server interaction for proximity-sensitive objectives. | B |
| `quests/chapter0.rs` | Q0.5 requires BOARD and Q0.4. Bind certification to committed completion, never attempted travel. | B |
| `quests/errands.rs` | Seven workshop lessons use milestone strings. Restrict writes to validated station receipts. | B |
| `quests/mainland.rs` | Chained evidence and payouts depend on stable keys. Validate their writer provenance and single settlement. | B |
| `quests/steps.rs` | Numeric codes index `STEPS` by order. Preserve proximity checks and bind codes to a catalog version. | B |

#### crates/auth/src

| File | Current evidence and change | Wave |
|---|---|---|
| `lib.rs` | Exposes Google and legacy signer interfaces. Add separate verified provider and play-ticket types, isolate migration APIs. | B |
| `session.rs` | Shared HMAC signer, v1 epoch-zero compatibility and v2 without audience, realm or key ID. Reject both in prod, use purpose-bound Ed25519 and rotation. | B |
| `crypto.rs` | Local SHA, HMAC, encoding and fixed 100,000-round PBKDF2 implementation. Use maintained libraries, preserve verification fixtures, version password policy and rehash on success. | B |
| `oauth.rs` | Single-use state, PKCE, 1,024 pending entries and caller-supplied Google RS256 verifier. No Privy verifier here. Keep provider rules separate, add app-bound ES256 trust and rate limits. | B |
| `realms.rs` | Three static entries advertise online. Separate stable IDs from live health, population and routing. | C |
| `store/mod.rs` | Local counters and a 64-entry recent transaction view cannot coordinate regions. Use directory account IDs and DB receipt authority. | B, C |
| `store/account.rs` | `is_guest` uses username and Google subject. Preserve dummy password work on misses, include verified links in upgrade and epoch logic. | B |
| `store/character.rs` | Recent transactions are truncated on decode. Keep receipt lookup durable and expose a minimal directory projection. | B, C |
| `store/persistence.rs` | Whole JSON snapshot/import has no regional fence. Restrict to explicit offline migration and verify identity uniqueness. | B |
| `store/roster.rs` | Name uniqueness is account/realm scoped and request replay returns an ID before terms comparison. Show stable identity on trade, bind terms, gate deletion on lease/holds. | B |
| `store/progression.rs` | Checked rewards and bounded recent craft history lack trade holds. Use persistent matching receipts and apply reviewed yield rules at commit. | B, C |
| `items.rs` | `initial_inventory` includes selected gear. Preserve `server-db/repository.rs::edit_roster` kit check. Deterministic rotation needs versioned, auditable award provenance. | B, C |
| `economy.rs` | Charm recipes and bonuses only. No escrow or velocity ledger. Supply tests before any activation. | C |
| `stats.rs` | Computed sheet is a projection. Require the current writer build version for combat and edits. | B |
| `dye_catalog.rs` | Kernel re-export and tests. No independent authority gap. Retain server byte validation and forged-loadout tests. | B |

**Supporting changes.** In `server-db/src` extend `schema.rs`, `api.rs`, `repository.rs` and `reactor.rs` with identity links, indexed epoch reads, fences and drain. Keep the four password slots in `api.rs`. Carry terms and revisions through `builds/orders.rs`, `gameplay.rs`, `workshop.rs`, `position.rs`, `encounter.rs`, `dungeon.rs` and `visits.rs`. A chest reveal reads an existing award. In `proto/src` add separate lane framing alongside `world.rs`, `world/tactics.rs` and `delta.rs`. Preserve `lib.rs` exact decoding. In `sim-core/src/world` keep `schedule.rs` deterministic, replace `interest.rs` selection and retain `combat/leases.rs` timeout semantics. No I/O, crypto or wall clock enters simulation.

### 12. Sequence and release

- **Wave 27B, secure the existing WSS path first.** B1 closes development routes and key fallback, adds directory identity verification, short tickets, revocation and edge limits. B2 introduces regional lease predicates and receipts in the single-region writer, separates checkpoint schema, closes legacy mutation paths, isolates realm visibility, bounds queues, gates chat and instruments scoring without penalties. B3 journals battles and rehearses SIGTERM, restart and DB failure. Ship only after the B tests below. Keep the public multi-region switch off. During B use a restricted v13 pilot client with first-frame ticket authentication and the new fencing contract. Release v14 clients before retiring the pilot. Unsupported clients must upgrade.
- **Wave 27C, scale behind those guarantees.** C1 partitions the roster, activates heartbeat routing, shard actors, transfer receipts and private runs. C2 ships AOI and v14 over WSS, then WebTransport at 1%, 10%, 50%, 100% per region with a 30 min hold each. C3 calibrates anti-bot policy, rehearses disabled escrow and enables reviewed moderation only after validation. Pause at any failed gate. Force v14 WSS on transport regression, freeze admission on ownership drift, turn off penalties on false-positive drift. No downgrade to development auth or unfenced writers.

**Explicit non-goals.** No global shared combat world, active-active inventory, automatic ocean failover, player migration across regions, intrusive client monitoring or approval of ADR-0020 settlement.

## Performance Sketch

| Resource | At 200 plaza viewers | At 2,000 per region and overload | Bound |
|---|---|---|---|
| Network | 2.84 MB/s budget | 28.4 MB/s, provision at least 500 Mbit/s egress | 48 peers, 16 dynamics, 10 Hz |
| Disk/DB | About 20 periodic pose rows/s | About 200/s plus travel and awards, stagger by ID | 65 commands/batch, cap position chunks at 128 rows |
| Memory | 25 MiB reliable payload ceiling | 250 MiB at 2,000, plus codec and transport state | 128 KiB FIFO, 1,100 B pose, 64 KiB history per socket |
| CPU | 2,000 viewer queries/s | 20,000/s, split crowded copies | 49 buckets/query, bounded actor population |

## Alternatives Considered

- A single replicated global SQL primary simplifies account reads but couples gameplay commits to ocean RTT and global outages. Keep asynchronous summary projection and explicit home ownership.
- WSS alone simplifies deployment but stalls fresh movement behind missing TCP bytes. Reliable-only QUIC still retains ordering delays within a stream. Independent datagrams justify a second adapter if measured under loss.
- Banning on a single automation score is inexpensive but makes shared networks, accessibility aids and practiced routes liabilities. Reserve irreversible penalties for review.

## Consequences & Trade-Offs

Field copies can separate strangers. AOI caps can hide a nearby stranger in a crowd. The directory lease favors safety over availability on long partitions. Durable battle records increase disk cost. Backpressure can require reconnecting to recover an acknowledged result. A transport release and economic release remain independently reversible.

## Verification & Honesty Gate

Design only. The numbers above are budgets. Existing tests such as `logout_between_verification_and_character_save_prevents_the_write`, `failed_party_commit_rolls_back_both_rewards_before_retry` and `exact_pose_survives_disconnect_and_room_replacement` are regression anchors. They do not prove this design.

- **B gate.** Add production boot failure, missing/foreign origin, bad provider claims, key rotation, consumed ticket, logout with live WS/WT and queued writes, shared quotas, private mute history, fraudulent milestone and writer-failure cases. Use virtual clocks at 2,000 and 2,001 ms. Stall 10% of readers, cap memory and verify no lost receipts for healthy readers. Send SIGTERM at every battle phase and inject failed commits. All accepted receipts and checkpoints must survive a clean restart within 30 s. Test WSS during B and rerun against WT in C2.
- **C gate.** Stateright checks loss, duplicate, reorder, abort, actor death and fence races. Kani checks signed arithmetic, tick wrap and codec bounds. Property-test AOI against brute force including negative cells, identical positions, both radii, private runs and ties. Test 1%, 2%, 3% loss, 20 ms jitter, UDP blocked and certificate rotation. Require zero unauthorized rows, double spends and concurrent leases. Verify PostgreSQL custom and generic query plans or SQLite `EXPLAIN QUERY PLAN` for indexed point mutations.
- **Capacity gate.** Release build on 8 dedicated vCPU, 16 GiB RAM and local NVMe per region, separate load generators. Warm up 5 min, measure 30 min each at 500, 1,000, 2,000 and 2,200 sessions including 240 moving plaza users, 100 dungeons and 5% peer churn/min. Repeat each transport with seeds 27, 271 and 272. Require p99 full tick work below 50 ms, missed ticks below 0.1%, writer commit p99 below 10 ms, steady plaza p95 per-client 60 s egress below 15,000 B/s, WT pose age p95 below 250 ms at 3% loss, blocked-UDP join p95 below 3 s, RSS below 8 GiB with no sustained growth. Record queue depth, oldest age, resync, close reasons, fallback, lease conflicts and recovery times. Avoid account IDs in metric labels.
- **Enforcement gate.** Observe for at least 14 days. Use moderator-labeled human and automation samples, including assistive input, shared households and high latency. Require at least 3,000 reviewed legitimate sessions, a 95% upper confidence bound below 0.2% false throttles and zero automated bans. Recheck weekly. Keep enforcement off on insufficient evidence. ADR-0020 still requires Kani, Stateright `trade_and_auction_escrow`, Lean 4 with `cargo anneal` as specified there, and an independent security audit before money moves.
- **Implementation gates.** Run `just pr-ready`, `just check`, `just verify-formal` and `just wasm-build` with the implementation. Preserve the 768 KiB raw optimized WASM ceiling. Capture benchmark distributions, fault seeds and real command results before moving status beyond Proposed.

**Document check, 2026-12-20.** A read-only filesystem comparison against the audit tables returned `PASS: server-zone 29 production Rust files mapped to wave(s)` and `PASS: auth 15 production Rust files mapped to wave(s)`. The UTF-8 byte scan found zero forbidden dashes. These checks cover source inventory and document hygiene only.
