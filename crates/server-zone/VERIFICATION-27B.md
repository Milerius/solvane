# Wave 27B backend verification

The zone integration suite starts real server processes on ephemeral loopback ports. Each process receives a fresh SQLite database and a private copy of the three content tables. The launcher tests sign fixtures with test-only P-256 keys. The remote JWKS tests use a local HTTP server with key rotation, concurrent requests, expired entries and failed refreshes. No production Privy account or live game session is required.

## End-to-end checks

| Area | Behavior exercised | Source |
| --- | --- | --- |
| Startup and sessions | Missing and weak secrets, public development bind, invalid pinned keys, key rotation, bot denial, secure origin, live logout, pre-Join logout, guest upgrade and password replacement | [Backend](tests/backend.rs) |
| Credential checks | Algorithm and key pinning, token purpose, signed subject, time bounds, strict seed decoding, replay after credential changes and mixed writer batches | [Privy](../auth/src/privy/tests.rs), [Ed25519](../auth/src/production.rs), [key policy](src/auth_http/keys.rs) and [writer failures](../server-db/src/reactor/tests/faults.rs) |
| Account linking | Six signed provider subjects, verified wallet, foreign signatures, mismatched profiles and guest preservation | [Launcher](tests/backend/privy.rs) and [link collisions](src/auth_http/tests/social.rs) |
| Abuse controls | IP and owner quotas, Retry-After, isolated movement and action budgets, emote privacy, realm separation, posting eligibility and passive bot scores | [Limits](tests/backend/limits.rs), [signals](src/world_room/behavior.rs) and [chat](src/auth_http/chat/shield.rs) |
| Delivery | Latest snapshot wins, reliable FIFO, two-second stalls, invalid frames, overfull mailbox, heartbeat deadlines and bounded UTF-8 views | [Delivery](src/delivery.rs), [pressure](src/world_room/tests/pressure.rs) and [transport](src/tests/transport.rs) |
| Durable state | SIGINT, SIGTERM, in-flight SQLite lock, crash after acknowledgement, no resurrection after retreat, old paid formats, recovery of floor movement and failed checkpoint retries | [Drain](tests/backend/drain.rs), [restart](src/world_room/tests/resume.rs) and [persistence](src/world_room/tests/persistence.rs) |
| Economy | Savepoint rollback, correlated party seats, single-charge entry, original reward draws after restart, tampered commitments and duplicate settlement | [Recovery](../server-db/tests/recovery.rs), [dungeon guards](../server-db/tests/dungeon/guards.rs) and [draws](../server-db/src/drops.rs) |
| ECS | Parent and child entities, shared snapshots, stable actor IDs, deterministic clocks, placement, disconnect, withdrawal, corrupt saves and cascading despawn | [Encounters](../sim-core/src/world/combat/tests/entities.rs) and [suspension](../sim-core/src/world/combat/tests/entities/suspension.rs) |
| Content | Compiled spell parity, malformed TOML, unknown items, exact drop rates, mixed revisions, editor renames, transient failures, atomic publication, active pins and restart | [HTTP and watcher](tests/backend/content.rs), [validation](src/content_reload/tests.rs) and [debounce](src/content_reload/watcher.rs) |

## Model coverage

Two local Stateright suites extend the workspace models inside the permitted crate. The [epoch model](src/world_room/driver/tests/epoch.rs) exercises admission, revocation, queued operations and drain. The [journal model](src/world_room/tests/settlement.rs) covers publication, reload, crash, payment and reward retry. The tests deliberately remove each modeled guarantee in isolation, require a reachable counterexample and replay selected traces against the actor or SQLite writer.

The epoch model explored 61 states. The journal explored 40 states for ordinary placement and 40 for paid transfer. The concurrent-reader publication test performed 10,000 swaps and measured p99 at 0.000417 ms. Reproduce these measurements with `cargo test --workspace -- publication_p99 epoch_model_exhausts placement_and_paid_transfer_exhaust --nocapture`.

## Workspace gates

| Command | Observed outcome |
| --- | --- |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed in 1.46s. |
| `cargo test --workspace` | 722 passed, 0 failed, 0 ignored. The four owned crates account for 515 tests, including 68 in auth, 76 in server-db, 237 in server-zone and 134 in sim-core. |
| `cargo check -p client-web --target wasm32-unknown-unknown` | Passed in 0.49s. |
| `cargo test -p client-web` | 142 passed, 0 failed, 0 ignored. |
| `just statechart-all` | Passed 23 properties across four models. Combat turn explored 156 states, combat lifecycle 149,340, walkable dungeon rooms 220 and paperdoll crafting 7,518. Total 157,234. |
| `just replay-formal` | All four Rust replays and all four database replays passed. |
| `just wasm-build` | Passed with `GAME_WASM_OUT_DIR` directed to a temporary directory. The optimized file measured 775,950 bytes against a limit of 786,432. The served reference measured 775,983 bytes. |
| `just formal-sync` | Exit 1. Of 28 stale hashes, 27 refer to in-scope files and one to `crates/client-web/src/world_state/resources.rs`. The client file and `testing/formal-manifest.toml` were left untouched under the ownership restrictions. |
| `just pr-ready` | Passed in 1,555 ms. |
| `just check` | Passed. Nextest ran 722 tests with 722 passes and zero skips in 17.283s. |

The workspace checks reported a maximum Rust file size of 497/500 and a sim-core ECS field count of 11/14. No zone leaks or forbidden dashes were reported. Workspace laws, formatting and all 420 keys in five locales passed. An additional scan of the four owned crates counted 225 Rust files and 1,869 function bodies. The longest function occupied 85 physical lines. The final ratchet report recorded zero bare allow attributes, production unwraps, test sleeps and overlong recipes. The browser dependency tree has 81 distinct package names including the client. None of the new server dependencies entered that tree. The scalar simulation retains zero external dependencies and the kernel has no Bevy dependency.

## Reload timings

An independent run against the test-profile server applied 20 different valid spell name edits over HTTP. The generation advanced from 1 to 21. Every edit produced a different digest, identical across the spells, encyclopedia and catalog responses. An incomplete TOML edit returned 422 and all three previous response bodies remained byte-for-byte identical. The isolated process exited with status 0 on SIGTERM.

| Measurement in milliseconds | Minimum | Median | Maximum |
| --- | ---: | ---: | ---: |
| Atomic publication | 0.000958 | 0.001479 | 0.002208 |
| Preparation and archival | 6.933208 | 8.040875 | 13.443500 |
| Full local POST | 7.479042 | 8.656875 | 14.031750 |

ADR-0030 applies the five-millisecond target to the first row. The edit-to-response time includes work outside that interval. The legacy `/health` field `protocol` remains 1. The separate `/ws/world` endpoint negotiates `world.v8` and uses world protocol 13.

## Coverage

The requested 100% threshold remains unmet. All 722 tests passed with `cargo llvm-cov --workspace -j 2 --no-report --no-fail-fast` at test optimization level 0. LLVM merged 60 profiles from this invocation and exported LCOV for 23 native binaries, including the zone processes started by the integration tests. The table counts line records under the four crates’ `src` directories. It excludes separate test files and test directories. Inline test modules are included.

| Crate | Covered / executable lines | LCOV |
| --- | ---: | ---: |
| auth | 1,832 / 1,835 | 99.837% |
| server-db | 3,671 / 3,678 | 99.810% |
| server-zone | 6,786 / 6,811 | 99.633% |
| sim-core | 6,704 / 6,747 | 99.363% |
| TOTAL | 18,993 / 19,071 | 99.591% |

LLVM’s own summary also counts overlapping code instantiations and reports 19,716 / 19,906 lines (99.046%) and 2,375 / 2,381 functions (99.748%). Remaining uncovered lines include defensive checks for invalid game state, compiler-attributed closing braces and failure-only assertions. The six unexecuted functions or closures correspond to a generated Serde implementation, SQLite close failure, HTTPS client initialization failure, clock and signer creation errors and an unused refill callback.

## Additional formal checks

| Command | Observed outcome |
| --- | --- |
| `just kani` | All 22 harnesses verified, zero failures. |
| `lake --dir <copy>/testing/lean-spec build` | All 15 jobs succeeded in a clean, private copy. |
| `cargo anneal verify --request <copy>/testing/anneal-proofs/request.json --format json` | Exit 2. The matching `anneal-rustc-capture` executable and toolchain bundle were unavailable. |
| `just mutants-sim` | Exit 2. Of 333 mutants, 322 were caught, 2 were unviable and 9 survived. These match the documented comparison equivalences in the unchanged scalar crate. The affected lines in `crates/sim-math/src/lib.rs` are 38, 79, 99, 100, 118, 213 twice and 215 twice. |

All database and socket tests use isolated fixtures. The live game and its database were left alone. No production Privy tenant was exercised. The three [content files](../../data/content/) must be included explicitly in deployment because the root ignore rule excludes `/data`.

## Process-level tests

All 27 tests passed. Run this group with `cargo test -p server-zone --test backend`.

### [tests/backend.rs](tests/backend.rs)

- `malformed_pinned_keyset_fails_before_migrating_the_default_database`
- `production_world_collision_bytes_remain_compatible_with_the_compiled_map`
- `production_without_a_strong_key_fails_before_creating_a_database_or_binding`
- `malformed_secret_or_incomplete_key_rotation_fails_before_database_initialization`
- `default_development_key_cannot_be_exposed_on_a_public_bind`
- `pinned_public_key_overlap_survives_restart_and_can_be_removed_immediately`
- `production_handshake_requires_a_credential_and_the_exact_secure_origin`
- `production_logout_closes_joined_and_prejoin_sockets_and_fences_http`
- `upgrade_and_password_change_revoke_live_sessions_without_losing_the_character`
- `malformed_frames_never_take_a_sequence_and_three_close_just_the_offender`
- `websocket_movement_flood_is_rejected_by_sequence_before_the_room`
- `chat_echo_is_private_and_rate_limit_has_retry_after`
- `impossible_moves_raise_health_telemetry_and_never_kick`

### [tests/backend/content.rs](tests/backend/content.rs)

- `dev_reload_updates_all_public_projections_while_invalid_edits_keep_the_old_snapshot`
- `watcher_debounces_atomic_file_replacement_and_recovers_after_invalid_content`
- `production_disables_manual_and_background_reload_and_rejects_prediction_skew`
- `active_battle_pins_content_across_reload_and_restart_and_next_placement_advances`

### [tests/backend/drain.rs](tests/backend/drain.rs)

- `drain_exposes_health_and_rejects_admissions_while_sqlite_is_busy`
- `sigterm_saves_live_turn_and_sigint_drains_retreat_without_resurrection`
- `acknowledged_placement_survives_abrupt_exit_before_periodic_checkpoint`

### [tests/backend/limits.rs](tests/backend/limits.rs)

- `unauthenticated_login_burst_is_throttled_per_peer_before_password_work`
- `equip_and_craft_share_an_account_budget_without_throttling_a_peer_or_logout`
- `two_realms_share_a_listener_but_never_exchange_heroes_or_emotes`
- `production_posting_checks_the_live_realm_and_exact_certificate_while_reading_stays_open`
- `muted_http_sender_sees_own_world_emote_but_nearby_peer_never_receives_it`

### [tests/backend/privy.rs](tests/backend/privy.rs)

- `signed_launcher_profile_upgrades_live_guest_and_links_all_six_providers`
- `foreign_signatures_and_profile_mismatches_cannot_claim_a_wallet_or_revoke_a_guest`

## Selected unit and model tests

Each test below passed in the full workspace run. The names can be used as Cargo test filters.

- `signed_privy_access_requires_exact_claims_key_algorithm_and_purpose`
- `jwks_rejects_ambiguous_unusable_or_secret_keys`
- `separate_identity_proof_must_match_the_subject_and_cannot_replace_access`
- `key_encodings_round_trip_and_reject_signs_or_mixed_alphabets`
- `mixed_batch_orders_epoch_reads_and_publishes_nothing_on_commit_failure`
- `ed25519_sessions_are_unique_time_bound_and_cannot_downgrade`
- `remote_jwks_is_single_flight_rotates_and_expires_closed`
- `hierarchical_budgets_are_bounded_and_refill_with_retry_after`
- `high_cardinality_overflow_shares_a_bounded_bucket_and_keeps_existing_balances`
- `exact_repeats_fold_unicode_and_urls_and_cooldown_does_not_slide`
- `rapid_distinct_messages_and_fuzzy_templates_are_bounded_by_time`
- `independent_signals_accumulate_then_age_out_without_any_gameplay_decision`
- `irregular_bursts_pings_and_legitimate_ticks_do_not_score`
- `capacity_timeout_is_strict_and_real_drain_resets_the_clock`
- `reliable_overflow_closes_instead_of_skipping_a_receipt`
- `unresponsive_transport_times_out_during_a_reliable_write_and_releases_the_seat`
- `drain_propagates_missing_actor_lost_receipt_failed_commit_and_deadline`
- `socket_barrier_observes_late_registration_and_waits_for_the_last_close`
- `corrupt_checkpoint_never_installs_a_reservation_entity_or_actor`
- `relationship_cascades_and_the_schedule_rebuilds_an_incomplete_encounter`
- `pinned_cost_and_effect_amount_drive_resolution_while_the_compiled_kit_is_stable`
- `failed_sqlite_activation_never_swaps_and_corrupt_history_fails_closed`
- `publication_p99_under_five_ms_with_live_readers`
- `epoch_model_exhausts_admission_revocation_commit_and_drain_interleavings`
- `placement_and_paid_transfer_exhaust_reload_crash_abort_and_retry_boundaries`
