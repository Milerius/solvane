# Seeded patrol replay

From the repository root, run

```sh
cargo test --manifest-path testing/sim-vopr/Cargo.toml
cargo clippy --manifest-path testing/sim-vopr/Cargo.toml --all-targets -- -D warnings
```

Append `-- --nocapture seeded_patrols` to the test command for per-seed progress and totals.
Cargo captures the last seed before a failure. The first build compiles a separate dependency
graph, including Bevy ECS. Time warm runs separately.

Each seed from 1 through 100 gets a fresh ECS world, two heroes, one patrol and an independent
SplitMix64 stream for network scheduling. Loss probability is `(seed - 1) % 16` percent per
original. Surviving originals wait zero to three ticks. A third get another copy with up to
three more ticks of delay. A quarter get a separate malformed copy. Ties use insertion order.
The test rejects truncation, surplus bytes, an invalid version and oversized input. It makes
no claim about arbitrary bit flips that still encode valid messages.

The peers steer concurrently before a scripted challenge and join. A queued Ready straddles
that join. A second scripted frame outlives its socket. These two witnesses bypass random loss.
The active hero disconnects after placement. Every fifth seed checks the exact 20 s turn
deadline and 30 s withdrawal. Other seeds resume after 1 to 19,999 simulated milliseconds.
Both peers submit commands during combat. The test drives each patrol to victory, drains
late traffic and checks lease release. Seeds 1, 16 and 100 each run twice more to compare
serialized battle replies, counters and final balances.

The codec, movement, encounter, action validation and damage events come from the path
dependencies. Socket watermarks and stamped deployment checks mirror the server actor in
`world_room/actions.rs` and `world_room/lobby.rs`. Each tick uses `sim_math::transfer_kamas`
on two wallets and checks their total with a funded reward treasury. An in-memory receipt
set limits repeated settlement to one grant per participant. Event replay compares HP and
shield changes after every active transition. The world also checks unit bounds every tick.
Run `just replay-formal` for the actual server actor, durable SQLite writes and loopback tests.
