# IT Hare audit: optimization, networking and fraud prevention

**Solvane | 2026-12-21 | Server crates only. `client-web` was read, never changed.**

Method: 83 articles from the five requested `6it.dev` tracks were downloaded. About 50 were read in full or skimmed, by track. Every quotation below was matched against the downloaded text, normalizing only quote marks and spaces. Where IT Hare is silent, this report says so and labels the rule as Solvane's own.

## 1. What IT Hare says, and what it does not

| Track | Rule | Source |
|---|---|---|
| Fraud | False positives must be "below 0.01%". | [War on Clones I](https://6it.dev/blog/war-on-clones-part-i-ip-based-non-identification-identifying-pcs-and-macs-1263) |
| Fraud | "NEVER EVER use IPv4 for long-term bans". Any address block must be "Very Temporary". | same |
| Fraud | Until real stats exist, "DON'T implement any automated bans". Collect evidence from day one. | [War on Clones II](https://6it.dev/blog/war-on-clones-part-ii-identifying-mobile-and-browsers-social-and-payment-based-identification-putting-it-all-together-1268) |
| Fraud | "giving an explicit feedback about protection is rarely a good thing". Look for "grinding-bots playing 24/7". | [Bot Fighting 104](https://6it.dev/blog/bot-fighting-104-known-bots-and-environment-scans-1572) |
| Fraud | Fresh accounts funnel goodies "to a consolidation account". | [On Cheating](https://6it.dev/blog/on-cheating-p2p-and-non-authoritative-servers-from-dd-of-mmog-book-1109) |
| Network | "avoid multiple send() calls for the same logical message at all costs". "You DO need a limit on your message sizes". | [TCP and WebSockets](https://6it.dev/blog/tcp-and-websockets-for-games-1218) |
| Network | A slow reader's stale coordinate update "MAY (and SHOULD)" be dropped from the queue. | same |
| Network | "be moderate and go for 1200-1400 UDP payload". Acknowledge ticks and delta against them. | [UDP from MOG Perspective](https://6it.dev/blog/udp-from-mog-perspective-1208) |
| Network | "keep all the dirty data as-close-to-recv()-call as possible". | [64 Network DO's, VIIb](https://6it.dev/blog/part-viib-security-concluded-of-64-network-dos-and-donts-for-multi-player-game-developers-971) |
| CPU | A mispredicted branch costs "15-25 cycles", and a 50-50 branch cannot be predicted. | [On CPU Physics](https://6it.dev/blog/on-cpu-physics-and-cpu-cycles-80730) |
| CPU | "order of magnitude of 200 CPU clocks per allocation/deallocation pair". | [Allocations and Data Locality](https://6it.dev/blog/c-for-games-performance-allocations-and-data-locality-1233) |
| CPU | Use arrays when size is "known or very limited". Micro-optimize only an identified bottleneck. | [C++ Performance](https://6it.dev/blog/c-performance-common-wisdoms-and-common-wisdoms-1238) |
| Recent | "delaying reply to the client until WAL write+fsync() is completed". | [RE2OCC](https://6it.dev/blog/radical-mvcc-and-replay-based-rebasing-occ-re2occ-80742) |
| Tips | Bound every queue. Start "between 100 and 1000". | [Implementing Queues](https://6it.dev/blog/implementing-queues-for-event-driven-programs-1248) |

**Not in the articles read.** Honey-traps, shadow penalties, timing-variance thresholds, velocity checks, token buckets, slow-client eviction limits, WebTransport and HTTP/3. The one ban-wave remark is a footnote that favors acting right away. Those parts of Solvane are our own design and must not be cited to IT Hare.

## 2. Where Solvane already meets the standard

| Rule | Evidence |
|---|---|
| One owner per mutable world, message passing only | `world_room.rs` actor, bounded mailbox, 512 sessions |
| Replace stale poses, never drop a receipt, evict a stalled reader | `server-zone/src/delivery.rs:13,85,94` |
| Deltas against an acknowledged tick, bounded history | `server-zone/src/delta.rs:12-14` |
| Datagrams far below the MTU advice: at most 670 bytes, refused at accept otherwise | `delta.rs:14`, `webtransport.rs:281` |
| Cheapest check first: handshake cap, then address budget, before any crypto | `webtransport.rs:227-240` |
| Message ceiling before decode | `world_ws.rs:71-72`, `proto/src/world.rs:358` |
| Group commit, savepoint per command, reply only after commit, `synchronous=FULL` in production | `server-db/src/reactor.rs:23,346,352`, `schema.rs:243` |
| Compact interest grid with reused storage | `aoi.rs`, `aoi/bucket.rs` |

`server-db`, `auth`, `kernel`, `sim-math` and `proto` needed no change. The reactor already follows the group-commit article closely. Editing it for its own sake would add risk without a measured gain.

## 3. Findings and fixes

| # | Finding | Fix |
|---|---|---|
| F1 | **Detector oracle.** Production `/health` is public and exposed `bot_score`, `antibot_audited`, `antibot_throttled` and `shadow_muted_total`. A bot author could poll it and tune until nothing moved. | Fields stay, values read 0 in production (`main.rs:119,144-147`). Transitions go to the operator log. |
| F2 | **Slow macros were invisible.** Regular cadence was only detected below a 10 ms mean. A click every 2.5 s forever scored 0. | `Routine` (`antibot/signals.rs`) finds loops of 1 to 8 steps that repeat the same choices within 2 ms, 64 times running. |
| F3 | **Crafting bypassed detection.** HTTP and RPC orders never reached the monitor. | `Monitor::crafted`, called from both craft paths. |
| F4 | No endurance signal, although IT Hare names 24/7 play. | 16 hours without a two-minute pause raises an audit. It can never throttle. |
| F5 | The throttle granted one gather exactly every 3.000 s, a recognizable signature. | Wait drawn once per grant from a process-random key, 2 to 3 s. |
| F6 | **Guest creation shared the login budget:** 86,400 durable rosters per day per address. | Separate budget for new rosters only, 64 at once then one per 10 s, about 8,640 per day. Resuming a guest is free. |
| F7 | WebTransport logins skipped the per-account budget that WebSocket logins paid. | One `Session` budget across both transports, 16 then one per 2 s. The client reconnects only on a click. |
| F8 | WebSocket frames had no rate ceiling before decode, and excess datagrams were ignored forever. | `Flood` in `quota.rs`: 480 frames/s, burst 960, then disconnect. Above a 360 Hz display. |
| F9 | A quota was forgotten after 120 s even if it needed longer to refill, which would hand back a full burst. | A bucket is dropped only once it is full again (`quota.rs:82`). |
| F10 | Every gather attempt, even an invalid one, copied the whole room's `HarvestLedger`. One key press cost 55 us at 512 heroes. | `stage_harvest` validates read-only, `commit_harvest` publishes after the database confirms. |
| F11 | Each QUIC record used two writes, length then body. | One write from a reused buffer (`webtransport/wire.rs:30`). |
| F12 | Interest ranking compared tuples through unpredictable branches in a heap, then sorted a second list. | Priority, distance, identity and row packed in one `u128` (`aoi.rs:126`). |

### Abstractions

- `quota.rs`: one token bucket replaces two separate implementations (`limits::Bucket`, `budget::Credit`).
- `world_room::ask`: one request-reply helper replaces four hand-written channel exchanges.
- `Auth::edit`: authorize, lock, then parse. Replaces the same preamble in ten handlers, so the order cannot drift.

## 4. False positives

- Simulated: 10,000 people pressing one key 200 times each at an even tempo with 3 percent error (at least 8 ms), 80 percent of them delivered on a 7 to 50 ms grid. **0 audited, 0 throttled.** The 27B set of 500 varied traces also stays at 0.
- This is a simulation, not production data. It supports the 0.01 percent target and does not prove it.
- Any mismatch restarts the loop count, so a script that adds 2 ms of noise evades F2. That is deliberate. Widening the tolerance trades missed bots for accused people.
- People who use turbo or switch hardware for accessibility can look scripted. The only effect is a reversible gather delay and a muted broadcast, and support can see the log line.

## 5. Measurements

Release `perf_bench`, both binaries alternated for 15 rounds on a busy machine (load 25 to 45). Lower is better.

| Row | Before, min / median | After, min / median | Median change |
|---|---:|---:|---:|
| Interest grid, 200 viewers | 924 / 982 us | 625 / 672 us | **-32%** |
| Anti-bot update per intent | 100 / 117 ns | 45 / 66 ns | **-44%**, with two more signals |
| Gather attempt, 512 heroes | 55,439 / 62,412 ns | 156 / 214 ns | **about 290x** |

The interest digest is unchanged, so every viewer sees the same peers in the same order. Rows whose source did not change moved between -32% and +12% at the median, which is the noise of this machine. Line of sight went from 8 to 9 ns and tactical BFS from 1,366 to 1,471 ns. In a 20-round rerun their quartiles overlapped, but the compiler did inline BFS differently, so a small real cost there cannot be excluded.

## 6. Open decisions

1. **Launch in observe mode?** Production defaults to enforcing the throttle. IT Hare advises no automation before real data, and ADR-0029 section 8 says the same. `SOLVANE_ANTIBOT=observe` does this today without a code change.
2. **Client addresses behind a proxy.** The zone serves plain HTTP, so TCP players arrive from the TLS proxy. The guest budget (F6) skips private and loopback peers so it cannot lock everyone out, which also means it only protects directly exposed deployments. A proxy with a public address would still pool its players. Trusted client addresses need the PROXY protocol or an authenticated header.
3. **WebSocket encoding.** The fallback path still copies 32 rows per viewer per tick (`world_ws/encode.rs:68`). Worth fixing only if fallback traffic proves significant.
4. **Item transfers.** No trading exists, so there is no consolidation to detect. Add velocity limits together with the first transfer feature.
