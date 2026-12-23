# Formal gates. Keep expensive mutation and provisioned MIR checks opt-in.
[group('verify')]
statechart MODEL="combat_turn" OUT="/tmp/gaming-statechart" DEST="":
    cargo run --locked -p protocol-models --bin statechart -- {{quote(MODEL)}} --out {{if OUT == "--out" { quote(DEST) } else { quote(OUT) }}}

[group('verify')]
statechart-all:
    #!/bin/sh
    set -eu
    dir=$(mktemp -d)
    trap 'rm -rf "$dir"' EXIT
    for model in combat_turn combat_lifecycle_v2 dungeon_walkable_rooms paperdoll_craft_economy auth_revocation_and_hotreload; do
        just statechart "$model" --out "$dir/$model"
    done

[group('verify')]
replay-formal:
    cargo test --locked -p protocol-models --test replay
    python3 testing/protocol-models/replay/db.py
    python3 testing/protocol-models/replay/zone.py

[group('verify')]
kani:
    cargo kani -p sim-math

[group('verify')]
lean-check:
    PATH="$HOME/.elan/bin:$PATH" lake --dir testing/lean-spec build

[group('verify')]
mutants-sim:
    #!/bin/sh
    set -eu
    dir=$(mktemp -d)
    trap 'rm -rf "$dir"' EXIT
    CARGO_MUTANTS_OUTPUT="$dir" cargo mutants -p sim-math --timeout 60 --exclude 'crates/sim-math/src/*_proofs.rs'

# Requires the matching Anneal capture, sysroot and Lean bundle.
[group('verify')]
anneal:
    cargo anneal verify --request testing/anneal-proofs/request.json --format json

[group('verify')]
formal-sync:
    python3 testing/protocol-models/check_sync.py

[group('verify')]
verify-formal: statechart-all replay-formal kani lean-check formal-sync
