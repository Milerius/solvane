# Wave 27C server verification

Local measurements on 2026-12-21. The [operator guide](OPERATIONS-27C.md) lists the deployment settings. The [wire guide](WEBTRANSPORT-27C.md) describes the optional protocol 13 extension. No browser, client change, remote deployment or public load generator was used.

## Gates

| Command | Observed result |
| --- | --- |
| `just pr-ready` | Passed in 1,957 ms after scratch cleanup. Ratchets, workspace laws, i18n and formatting all passed. |
| `just check` | Passed. The embedded `pr-ready` took 1,819 ms. Workspace Clippy passed with warnings denied and nextest passed all 793 tests with zero skipped. |
| `cargo clippy -p server-zone -p server-db --all-targets -- -D warnings` | Passed with zero warnings. |
| `cargo test -p server-zone -p server-db` | 246 server-zone unit tests and 46 backend integration tests, 292 total. All 81 server-db tests passed across nine test binaries. 373 passed overall. |
| `just replay-formal` | 24 passed, comprising four model replays, four writer replays, eleven actor checks and five process checks. |
| `node --test --test-concurrency=2 crates/client-web/*_test.mjs` | 124 passed. Three more live client contracts passed with a temporary copy of the Node harness. Its module paths and scratch directory were adjusted to keep the client tree read-only. |
| `just wasm-build` | With the default server setting and with `SOLVANE_LUAU=off`, the optimized WASM was byte-identical at 778,635 B of 786,432 B. Both outputs were redirected via `GAME_WASM_OUT_DIR` under the server scratch directory. SHA-256 was `bd01c1b5369d401bcc34c7b847bf42a803c2a53ee2d7cde249cceee1713b8fa8`. |

The client feature tree for `wasm32-unknown-unknown` contained no mlua, Luau, wtransport, Quinn, server-db or server-zone dependency. `cargo tree --locked -p sim-math -e normal --depth 1` printed only sim-math. The workspace gate confirmed deterministic simulation, client and server separation, five locales with 420 keys each, no bare allows, no production unwraps and no test sleeps. The largest server-zone file was 491 lines and the largest server-db file was 493 lines.

## Coverage

| Concern | Real path exercised |
| --- | --- |
| Regional admission | Three independent loopback processes, the same master key and overlapping account IDs. Six foreign-region combinations denied. Unknown regions, mixed ledgers, a second writer, stale tokens and malformed endpoint settings fail closed. |
| Handoffs | Two simultaneous journeys with ten unique receipts, two live seats, replacement and restart. Private runs stay separate, party seats reconnect to the same board and a blocked field writer does not prevent an independent private actor from ticking or answering a ping. |
| Durability | Replayed and conflicting source generations, obsolete position flushes, stale party rollback and a receipt insert failure after the pose and lease update. The failed write leaves the old version, pose and owner intact. Recovery plans use indexed lookups. |
| AOI | Signed 16,000 mm cells, 35,000 mm entry, 42,000 mm retention, 48 remote peers plus self, affiliation before distance and stable character ID on ties. Dense and collocated crowds are checked against exact ordering. Neighbor pages expire after two ticks and cannot enter private worlds. |
| Transport | Real HTTP/3 and pinned QUIC on loopback. Authentication and Join, ordered replies, steering sequence 42, pose acknowledgement, live logout, stale bearer denial, v13 WebSocket coexistence and SIGTERM exit 0. Production PEM settings and development leaf rotation are covered separately. |
| Bot controls | 500 deterministic varied-play traces of 180 actions each. Zero audit or throttle transitions. A 7 ms repetitive loop reaches both tiers and recovers. High refresh steering alone cannot trigger a penalty. A live test checks sender-only chat and aggregate counters. This is synthetic calibration. Production enforcement requires explicit opt-in. |
| Luau | Nine legal ambient inputs and three boss transitions, typed proposal validation, read-only tables, no standard libraries, independent process, memory and loop probes, stopped child, invalid live edits and successful replacements. A WebTransport client checks the actual cue delivered after a failed edit. Only cosmetic outcomes are authorized. |

## Live QUIC measurements

Both optional tests passed. Clippy also passed with `--all-targets --features plaza-load -- -D warnings`. With 200 simultaneously moving clients in Valdoria, the measured interval was 59,999 ms. Every client received 600 poses with changes. Per-client downlink including IPv4, UDP and QUIC was 5,228 B/s at p50, 5,252 B/s at p95 and **5,273 B/s maximum**, below the 15,000 B/s target.

The three impairment trials ran concurrently for ten seconds each with 0 to 20 ms of added jitter in both directions.

| Scheduled loss | Dropped packets | Ordered pongs | Poses received | p95 gap |
| --- | --- | --- | --- | --- |
| 1% | 6 of 648 | 20 of 20 | 97 | 113 ms |
| 2% | 13 of 685 | 20 of 20 | 98 | 111 ms |
| 3% | 19 of 658 | 20 of 20 | 95 | 114 ms |

The [causeway travel test](src/tests/travel.rs) now requires nearby peers to remain visible across the crossing and the return warp. Its previous disappearance check used the old, shorter cell window.

## Measurements from the combined server suite

| Test | Result |
| --- | --- |
| 200 deterministic viewers in Valdoria | 7,020 B/s maximum framed application data at 10 Hz. The initial flight was 2,816 B. All 65 entities changed every field on each measured tick. Each datagram was 670 B. |
| Allowance calculation | 10,520 B/s with a 3,500 B/s network allowance. A full 4,000 B/s of reliable updates in place of measured reliable traffic would give 14,200 B/s. These are budget calculations, separate from the live receiver counters. |
| Dense 512-player cell | The exact group index examined 53,781 candidates for 512 queries, down from 162,216 with the original group hints. At identical positions it examined 24,960 candidates. Exhaustive search would examine 262,144. |
| 1,000 fresh VM invocations | 57,875 ns median, 145,542 ns p99 and 236,083 ns maximum. Zero fallbacks. Maximum post-call VM allocation was 428,392 B. The timing includes state creation and teardown. |
| Supervised worker | The startup infinite loop was interrupted and reported in 2,186 µs. The median for 12 successful end-to-end validations was 141 µs, including compilation and IPC. |
| Direct watchdog and memory probes | The loop probe finished in 2,134 µs including teardown. The allocation bomb failed at 3,114,995 B after 827 µs. A separately stopped worker was killed and reaped. The full HTTP rejection took 6,788 µs. |
| Transport failures | Unreachable UDP to `world.v8` Welcome took 1,503 ms including the 1,500 ms negotiation attempt. Authentication failure closed the session. |

These observations came from `cargo test -p server-zone -p server-db -- --nocapture`. Both packages reported zero failures. The VM timing includes every attempt. A separate earlier run under build contention triggered the intended deadline fallback. Wall-clock measurements depend on host scheduling.

## Reproducing the measurements

Run these commands from the workspace root with both script files installed. The optional QUIC test feature only exposes Quinn connection counters to the test harness. The real server admission quotas still apply.

```sh
cargo test -p server-zone --bin server-zone -- luau_host:: aoi:: delta:: antibot:: sharding:: --nocapture --test-threads=1
cargo test -p server-zone --test backend -- quic:: luau:: shards:: --nocapture --test-threads=1
cargo test -p server-zone --features plaza-load --test backend -- measured_plaza --nocapture
cargo test -p server-zone --features plaza-load --test backend -- real_udp_loss --nocapture
```

The [live plaza load generator](tests/backend/quic/egress.rs) places 200 distinct accounts at the Valdoria waystone, opens authenticated connections at 255 ms intervals and starts movement after all joins. It waits two seconds for bindings to stabilize and measures a further 60 seconds. Rates are rounded up using the actual elapsed microseconds. The receiver counts QUIC bytes and adds 28 bytes per datagram for UDP and IPv4. There is no injected loss during this measurement. The [impairment test](tests/backend/quic/impairment.rs) separately forwards encrypted packets with 0 to 20 ms of jitter and deterministic two-way loss. It measures the gap between received poses, which differs from one-way latency.

## Formal checks

- The in-package [Stateright handoff model](src/sharding/tests.rs) explores 56 states, tests four deliberately defective variants and replays three traces against SQLite and the router. The workspace models explored 149, 168228, 220, 15036 and 69038 unique states respectively under `just statechart-all`.
- `just kani` verified all 22 simulation harnesses. The two additional harnesses in [scalar.rs](src/delta/scalar.rs) check exact reconstruction or rebase, half-range serial order and circular yaw error. Defective offset and serial comparisons failed both harnesses. Run `RUSTFLAGS='--edition=2024' kani ../src/delta/scalar.rs` from a disposable directory directly beneath this crate.
- `cargo mutants` on an isolated byte-matched copy of `src/delta/scalar.rs` and [its scalar tests](src/delta/tests/scalar.rs) caught all 16 production mutations. The unfiltered run also emitted 12 mutations inside inactive `cfg(kani)` proof bodies. Normal Rust tests cannot exercise these. The production-only rerun with `--file src/scalar.rs --exclude-re 'proofs::'` reported 16 tested and 16 caught.
- The workspace Lean specification built all 15 jobs from a temporary copy under this crate to keep the shared testing tree read-only. [Delta.lean](proofs/Delta.lean) checks the wire arithmetic and bandwidth bound with Lean 4.37.0. Mutating subtraction, the half-range boundary, rounding or the peer cap in a temporary copy broke the corresponding proof. The unchanged file passed again.

## Limits on verification

The 27C pilot preserves the existing `world.v8` client and its 32-player WebSocket envelope. The WebTransport connection tests use a native reference peer. They do not install automatic transport selection in the browser. The load figures cover local steady traffic. They exclude connection setup, chat bursts and cross-region WAN conditions. The larger ADR capacity and human moderation trials remain release work.

Script authors have a finite, typed, acyclic subset of Luau. The host conservatively charges the entire compiled artifact against 50,000 instruction words and rejects call sites and loops. It cannot safely be widened to arbitrary Luau without per-opcode metering. The fixed supervisor deadline covers queueing, IPC and VM work. Process reaping and HTTP round trips can take longer. A missed deadline disables the worker and leaves native gameplay available.

`just formal-sync` identified 28 stale paths in the shared formal manifest. The manifest is outside the assigned write scope. `just anneal` exited 2 because the installed toolchain lacks the matching schema 5 `anneal-rustc-capture` executable. An isolated setup attempt reported that the downloadable alpha requires x86-64 Linux with glibc. This host runs Darwin arm64. The installed development package also has no pinned remote archive. `just mutants-sim` tested 333 mutants on unchanged simulation math, with 322 caught, 2 unviable and 9 missed at the existing comparison and interpolation boundaries in `lib.rs` lines 38, 79, 99, 100, 118, 213 and 215. The existing Lean module `GamingProofs.MutationEquivalence` covers the surviving comparison variants and passed. The aggregate formal gate remains incomplete.
