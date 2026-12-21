# Solvane database reactor

Open one `DbReactor` per database during startup. Pass the database path and
`Some(PathBuf::from("data/accounts.json"))` to import a legacy file. Opening
waits for the writer to finish schema setup. For an already running async
server, call the synchronous constructor on the blocking pool. The import
runs only when the accounts table is empty, leaves the source file intact
and rolls back all rows on failure. Use `in_memory()` for isolated tests.

Clone the handle for each caller. Queue capacity is 4,096. A drain takes the
first command and up to 64 already waiting. Writes run in order under one
immediate transaction, with a savepoint per command. A party award is one
command. All replies wait for commit, including reads of tentative changes.
An accepted write can complete after the caller disconnects. Drop all clones
and await `close()` on the last handle to wait for SQLite shutdown.

## Integration

- Use the verified account ID for every owner argument. Keep the full
  `get_account` result private because it contains the password hash.
  `character_sheet` returns the public `CharacterSummary`.
- New characters can select gear from their class kit, including its spare.
  Migration preserves legacy custom outfits. Equipment references inventory
  by character and item ID. The four visual bytes are derived from those rows.
- `award_party` takes ordered `(CharId, AccountId)` pairs, XP, kamas and a
  `RegionId`. Apply each victory once. The result contains one sheet per
  member in input order. Harvest quantities are increments. Milestone
  progress is an absolute value and cannot move backwards.
- Retry `craft_charm` with the original transaction key. The receipt belongs
  to that character and is saved with the debit and unlock. Other gameplay
  increments do not take a retry key.
- `combat_stats_for` returns `(level, StatBonus)`. Pass the level and the four
  additive fields to combat. The sheet uses 30 Lock and 25 Dodge as requested
  in ADR-0018. Combat currently starts from class-specific Lock and Dodge.
- SQLite stores request IDs, epochs and balances as signed 64-bit bit
  patterns. Decode them as unsigned in Rust before performing arithmetic.
- `metrics()` counts both read and write drains. Its last commit time covers
  the SQLite commit call alone.

## Verification on 2026-12-19

`cargo test -p auth -p server-db` passed 54 auth tests and 13 server-db tests.
`cargo clippy -p auth -p server-db --all-targets -- -D warnings` passed.
Cargo warns about the unused workspace dependency until a consumer links
the crate. `just pr-ready` passed with zero bare allows, production unwraps,
test sleeps and overlong recipes.

Run `cargo test --release -p server-db bench_db_reactor_throughput -- --nocapture`
for end-to-end latencies. Each run uses a fresh WAL file, one hero, 1,000
sequential sheet requests and a simultaneous burst of 1,000 harvest requests.
Percentiles use nearest ranks. The two consecutive measurements below are
local samples, including queue and async scheduling time.

| Run | Read p50 (ns) | Read p99 (ns) | Write p50 (ns) | Write p99 (ns) | Write batches | Writes/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 70,041 | 442,667 | 16,732,875 | 27,949,500 | 16 | 35,267 |
| 2 | 100,500 | 2,806,041 | 11,168,000 | 20,437,750 | 16 | 46,066 |

The wider workspace run exposed two old exact JSON assertions in
`server-zone/src/auth_http.rs` at lines 1504 and 1525. Both fixtures omit
the new character sheet fields. Server integration is outside this crate.
