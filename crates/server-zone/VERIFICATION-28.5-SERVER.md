# Wave 28.5 server verification

Measurements on 2026-12-21 used Rust 1.100.0 on aarch64-apple-darwin, base `6589fc7`. All times are elapsed wall time. The machine was shared. The release executable built before production edits included the new plaza, database and path benchmarks. The original AOI implementation produced the reference digest.

## Gate receipts

| Command | Result |
| --- | --- |
| `just pr-ready` | PASS in 6,701 ms in the live workspace after the final HTTP change. |
| `NEXTEST_TEST_THREADS=1 NEXTEST_RETRIES=2 just check` | PASS. The live PR gate passed in 12,144 ms, workspace Clippy passed, and 834 workspace tests passed in 89.823 s. All 834 passed on their first attempt. Zero skipped and zero retries used. |
| `cargo clippy -p sim-core -p proto -p server-db -p server-zone --all-targets -- -D warnings` | PASS in 23.15 s. |
| `cargo clippy -p sim-core --target wasm32-unknown-unknown -- -D warnings` | PASS in 0.33 s. |
| `RUST_TEST_THREADS=2 cargo test -p sim-core -p proto -p server-db -p server-zone` | PASS with 550 tests. 17 proto, 83 server-db, 310 server-zone and 140 sim-core. |
| `NEXTEST_TEST_THREADS=1 just test` | PASS with 833 workspace tests across 23 binaries in 141.853 s and zero skipped. |
| `just replay-formal` | PASS with 4 protocol, 4 SQLite, 11 actor and HTTP, and 5 process tests. |
| `cargo run --release -p server-zone --example perf_bench` | PASS. The final rerun used the same optimized binary as the paired runs. |
| `just statechart-all` | PASS with 35 properties over five models. The state counts were 149 for combat turn, 168,228 for combat lifecycle, 220 for dungeon rooms, 15,036 for craft and equipment, and 69,038 for revocation and reload. |
| `just kani` and `RUSTFLAGS='--edition=2024' kani scalar.rs` | PASS for all 22 sim-math harnesses and both server delta harnesses. |
| `just lean-check` and `lean Delta.lean` | PASS with 15 workspace build jobs and the standalone delta proof. Used temporary copies to keep shared proof sources read-only. |
| `git diff --check` over the four crates | PASS. |

The live ratchet reported zero production unwraps, bare allows, forbidden dashes, simulation zone leaks and test sleeps. Simulation files used at most 491 of 500 lines and simulation ECS structs used at most 11 of 14 fields. Workspace laws, formatting and all 420 keys in five locales passed. An earlier client-generated JavaScript file exceeded the frontend line limit. The live gate passed after the file disappeared from the shared tree.

Under contention, earlier test runs hit the existing Luau watchdog fallback, a rejected script reload or a timed-out QUIC cue. The complete rerun passed without modifying the watchdog, deadlines or those tests. Concurrent client changes account for the difference between the two workspace test counts. Earlier client lint and NPC test failures cleared in the shared tree with no client edits by this worker.

The HTTP deployment regression test first reproduced an incorrect 304 on a same-size rename between open and validation. The fixed path returns the body already opened and suppresses the ambiguous validator. Additional checks exercise conditional ranges, successful and rejected content reloads, and isolation of private data.

### Live loopback trials

`cargo test --release -p server-zone --features plaza-load --test backend -- measured_plaza_200_live_connections real_udp_loss_preserves_ordered_actions_and_pose_progress --test-threads=1 --nocapture` passed both tests in 130.65 s. The 200 moving sessions received 599 to 600 pose frames each over 59,999 ms, with at least 599 frames containing changes per session. IPv4, UDP and QUIC/H3 downlink measured 5,234 B/s at p50, 5,246 at p95 and 5,435 maximum. The budget was 15,000 B/s. All three impairment trials delivered 20 of 20 ordered pongs. The p95 pose gaps were 167, 138 and 147 ms under 1%, 2% and 3% scheduled loss with 0 to 20 ms of jitter. These tests use native loopback clients.

### Additional checks and limitations

- `just formal-sync` reported 51 stale file hashes against the Wave 27B manifest. Among files changed in the four crates, 34 were covered and 18 had matched the manifest at base commit `6589fc7`. The user excluded `testing/formal-manifest.toml` and the model sources from edits. Replays and state exploration ran against current code.
- `just anneal` stopped before capture because `anneal-rustc-capture` is missing. The checked-in manifest records the same unavailable toolchain. No Anneal proof is claimed.
- `cargo mutants -p sim-math --timeout 60 --jobs 4` on a byte-matched source copy tested 333 cases in four minutes. It caught 322, with two unviable and zero timeouts. The nine survivors match all nine equivalent mutations in the manifest, including both interpolation clamps. The raw exit status was 2, the same as the recorded baseline. No simulation math files changed.

## Release measurements

Run `cargo run --release -p server-zone --example perf_bench`. The table uses the median of each metric over 21 runs of each executable. The executable order alternated within two batches of 9 and 12 pairs, with the opposite first executable in the second batch. All 21 pairs are included. Speedup is the ratio of the two medians. A win means the new duration was lower in that pair.

| Metric | Before | After | Speedup | Wins |
| --- | ---: | ---: | ---: | ---: |
| 200-viewer AOI tick, us | 2536.37 | 1168.25 | 2.17x | 21/21 |
| Full turn, AI and snapshot, us | 18.48 | 6.59 | 2.80x | 21/21 |
| Line of sight, ns | 13 | 11 | 1.18x | 19/21 |
| Tactical BFS, ns | 4368 | 1368 | 3.19x | 21/21 |
| World path, ns | 6762 | 3752 | 1.80x | 21/21 |
| Postcard encode and decode, ns | 815 | 584 | 1.40x | 21/21 |
| Actor p50, us | 20.08 | 14.95 | 1.34x | 21/21 |
| Actor p95, us | 70.58 | 46.45 | 1.52x | 20/21 |
| Actor p99, us | 155.25 | 93.91 | 1.65x | 19/21 |
| Actor maximum per run, us | 488.87 | 368.12 | 1.33x | 14/21 |
| Session-guarded build read, us | 38.26 | 30.24 | 1.27x | 20/21 |
| Unchanged sim-math pair, ns | 2.86 | 2.86 | 1.00x | 12/21 |

The plaza covers moving players, group membership, index rebuild, selection, materialized views and ordered IDs. Each run has eight warmup ticks and 200 measured ticks. Every digest was `3e39ad4c3551b4fd`. The first batch's AOI medians were 7830.65 and 3101.20 us. The second batch's medians were 2314.59 and 953.82 us. The tactical path stayed at 20 steps and the world workload at 36,000 total steps.

The actor sends 10,000 commands through a mailbox, with a reset every fourth command. The new actor resets the same Bevy world. A second control in the new executable reconstructs the world on every reset, with median p50, p95, p99 and max of 21.50, 79.20, 148.25 and 505.45 us. The database measurement includes the reactor and session check in memory. It does not measure storage latency or WAL throughput.

### Individual release command output

| Metric | User baseline | Before with harness | First optimized | Final rerun |
| --- | ---: | ---: | ---: | ---: |
| Damage and transfer, ns/pair | 2.76 | 1.52 | 1.54 | 1.79 |
| Line of sight, ns/ray | 10 | 8 | 6 | 9 |
| Turn, us | 16.90 | 11.95 | 4.12 | 4.61 |
| Turns/s | 59,168 | 83,640 | 242,248 | 216,590 |
| Client and server bytes | | 8 / 85 | 8 / 85 | 8 / 85 |
| Postcard, ns/pair | 688 | 620 | 395 | 497 |
| Actor p50 / p95 / p99 / max, us | 16.41 / 33.33 / 68.04 / 228.66 | 17.20 / 43.25 / 93.25 / 334.12 | 13.37 / 20.58 / 34.66 / 134.79 | 14.37 / 24.16 / 44.54 / 184.00 |
| AOI, us/tick | | 2910.23 | 711.16 | 856.72 |
| Guarded build, us/read | | 44.15 | 67.19 | 18.85 |
| Tactical BFS, ns/path | | 3261 | 1142 | 1078 |
| World route, ns/path | | 6506 | 3094 | 2749 |

The first optimized run had a slower database sample. Alternating runs help account for scheduling and load changes. Historical timings in the request came from a separate run and were excluded from the ratios.

## Changes and invariants

| Area | Before | After and evidence |
| --- | --- | --- |
| Visibility | Borrowed peer scans, ordered tree membership, temporary queries | Six parallel columns, hashed cell and affiliation indices, sorted ID vector, shared heap and cell buffers. Existing priority, character ID ties, 35 m entry, 42 m retention and 48 remotes plus self are covered by unchanged AOI tests. |
| Room and ECS | Temporary broadcast vectors, repeated peer name copies and AI snapshots | Reused frames, displaced pose buffers and query state. A warm test checked stable buffer addresses across 800 views including all 49 row strings each time. The borrowed row index still allocates once per rebuild. Total allocator traffic was not instrumented. |
| Navigation and combat | Transient queues, target vectors and cloned occupancy state | Fixed 169-cell search with an extra queue slot, eight stack target slots with a larger-input fallback, and retained world routing storage. A reference checks all 28,561 directed rays on a 13 by 13 board plus extreme endpoints. |
| Static HTTP | No explicit Cache-Control or ETag on served files | SHA-256 strong validators, conditional GET and HEAD, byte ranges, 86,400 s for binary assets and 31,536,000 s immutable for versioned JS/CSS. HTML and unversioned scripts revalidate. |
| Read APIs | Content snapshot already held serialized guide, spells and catalog. Other handlers rebuilt responses. | One atomic content generation owns bodies and tags. Zone metadata and recipes share immutable bytes. Anonymous providers vary by authorization and realm listings follow current counts and drain state. Private professions validate owner and database state first and reuse serialized bytes by exact state. Private responses use no-store. |
| Runtime SQL | 52 cached sites and 71 uncached sites | 122 cached sites after consolidation. The audit excludes migrations and tests. Prepared statement capacity increased from 64 to 160. Savepoint tests verify reuse after rollback and parameter rebinding. |
| SQLite connection | WAL, NORMAL locally and FULL in production | Preserved these settings, 5 s busy timeout, 64 MiB page cache, 256 MiB mmap ceiling, memory temp store and foreign keys. A file-backed test checks the actual values. |

For 200 fully populated views with equal-length names, the old selection loop constructed 200 heaps, 200 cell lists, 200 result vectors and 9,800 nonempty name strings per tick. The warm reuse test checks the same heap, cell, result and visibility storage and all 9,800 name addresses per sweep across four sweeps. These are counts of operations and retained buffers. Growth, changing name lengths and churn can still require allocation.

The six refactored files `room.rs`, `content_reload.rs` and database `builds.rs`, `content.rs`, `dungeon.rs`, `travel.rs` shrank by 54 lines combined (89 additions, 143 deletions). New caching, scratch storage, tests and benchmark coverage increased the total across 73 changed Rust files from 17,170 to 19,352 lines.

<details>
<summary>All paired release readings</summary>

The CSV preserves execution order. Each row has time per operation, with actor columns in us. The extra fresh-world actor control is excluded from these matched columns.

```csv
batch,pair,build,math_ns,los_ns,turn_us,codec_ns,p50_us,p95_us,p99_us,max_us,aoi_us,db_us,bfs_ns,route_ns
1,1,before,7.55,40,53.62,2416,28.41,79.83,160.87,380.83,7757.36,87.37,9923,17971
1,1,after,6.81,30,18.3,1702,19.95,47.79,95.08,368.25,3048.11,66.51,3719,9619
1,2,after,7.98,29,17.68,1690,20,48.58,100.62,820.91,3188.8,67.01,3796,9319
1,2,before,7.67,40,54.38,2336,32.41,117.58,194.62,511.54,10454.47,443.26,13892,22861
1,3,before,12.04,38,66.09,2648,43.58,126.75,226.08,1276.12,8400.32,97.62,11063,20074
1,3,after,8.5,33,20,1784,20.16,61.75,118.95,498.54,3240.33,82.54,4061,12295
1,4,after,6.74,35,19.49,1795,20.08,56.58,114.12,368.12,3185.29,76.83,4048,11035
1,4,before,8.06,42,54.35,2422,31.41,103.16,182.83,488.87,8001.54,104.3,12247,19979
1,5,before,6.34,43,60.71,2384,28.45,94.91,175.04,772.75,7989.52,92.83,10319,18738
1,5,after,6.18,32,19.57,1798,20.29,60.58,120.7,376.83,3078.01,68.46,3957,9281
1,6,after,6.82,31,18.48,1731,20.04,52.5,107.7,277.5,3114.53,85.42,4147,9956
1,6,before,7.36,42,55.34,2375,28.45,84.41,167.33,377.75,7729.92,83.35,10134,17616
1,7,before,6.83,38,54.69,2381,28.62,82.16,155.33,620.33,7819.66,99.28,10981,18547
1,7,after,6.13,36,18.18,1738,19.95,50.16,95.75,257.37,3065.43,67.34,3840,9424
1,8,after,8.65,28,17.63,1705,20.16,52.79,107.33,329.37,3100.44,65.81,3747,9425
1,8,before,9.85,40,62.51,2539,29.37,92.91,178.66,619.25,7830.65,91.55,10134,17701
1,9,before,6.51,43,50.82,2341,29.7,91,170.58,424.29,7775.81,85.5,10093,17147
1,9,after,6.54,26,17.6,1719,20,46.45,90.45,201.45,3101.2,68.24,3788,8413
2,1,after,1.9,9,5.57,564,14.54,34.12,74.16,467.45,1168.25,27.57,1116,2883
2,1,before,2.53,12,16.13,753,18.16,48.16,97.58,269.5,2029.55,27.59,2988,5104
2,2,before,2.57,11,15.54,769,17.79,43.37,86.62,742.45,2183.29,32.82,2922,5121
2,2,after,2.36,9,5.04,434,13.58,21.83,41.08,353.04,842.79,20.97,1053,2720
2,3,after,2.21,9,6,560,13.45,21.75,43.75,276.37,1001.79,24.79,1072,2576
2,3,before,1.91,11,13.52,651,16.2,31.45,60.62,180.79,2186.15,28.66,3139,5305
2,4,before,2.02,14,17.19,715,16.33,30.29,67.54,307.91,2448.98,38.26,4368,6762
2,4,after,2.63,8,6.01,550,15.2,46.45,97.91,593.54,948.73,30.24,1653,4322
2,5,after,2.86,8,6.13,549,14.66,43.79,93.91,240.04,1022.23,24.8,1130,2593
2,5,before,2.34,13,13.6,717,18.2,55.25,102.25,359.5,2398.05,36.74,3655,6313
2,6,before,2.95,10,17.9,745,18.75,70.58,155.33,3893.79,2348.35,27.06,3081,5338
2,6,after,2.47,12,6.94,571,14.45,35.33,81.33,448.62,944.25,26.69,1368,3752
2,7,after,2.84,10,6.59,606,14.5,28.16,55.33,687.58,958.91,24.7,1348,3688
2,7,before,2.86,10,17.01,693,16.58,30.75,63.95,558.75,2207.34,29.3,3305,5821
2,8,before,2.08,12,14.66,683,16.58,30.58,62.29,311.25,2280.83,34.38,3427,5591
2,8,after,2.42,11,6.08,584,14.25,24.5,54.54,191.79,690.23,16.47,959,2513
2,9,after,1.64,8,4.61,444,13.83,22.41,45.12,402.62,894.55,24.03,1081,2779
2,9,before,2.38,11,15.57,666,16.08,30.33,66.87,334.29,2362.73,28.02,3012,4998
2,10,before,1.85,11,17.86,1079,21.58,54.04,96.83,683.91,2249.02,31.93,4076,6271
2,10,after,2.55,9,6.1,575,14.7,37,67.54,185.66,894.52,19.55,1120,2842
2,11,after,2.82,11,6.57,545,14.95,69.5,166.12,6088.75,1156.39,29.28,1332,3544
2,11,before,1.92,12,20.17,815,20.08,91.87,155.25,425.62,2536.37,35.02,3398,6364
2,12,before,2.76,11,18.48,754,16.41,34.29,72.45,573.29,2642.04,39.27,5121,9867
2,12,after,3,10,6.39,569,14.37,24.75,44,249.62,1231.11,30.68,1133,3052
```

</details>
