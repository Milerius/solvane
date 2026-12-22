# Formatting, lints, ratchets, workspace laws, and unit tests.

[group('quality')]
fmt:
    cargo fmt --all --check

[group('quality')]
fmt-fix:
    cargo fmt --all

[group('quality')]
lint:
    cargo clippy --workspace --all-targets -- -D warnings

[group('quality')]
test:
    cargo nextest run --workspace

[group('quality')]
check-ratchets:
    {{XTASK}} check-ratchets

[group('quality')]
workspace-laws:
    {{XTASK}} workspace-laws

[group('quality')]
i18n-check:
    {{XTASK}} i18n-check

[group('quality')]
bench:
    cargo run --release -p server-zone --example perf_bench

[group('quality')]
check-assets:
    python3 -B -m unittest discover -s tooling -p test_check_coplanar.py
    python3 tooling/check_coplanar.py assets/runtime
    python3 -B tools/blender/check_dungeon_spines.py
