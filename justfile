# Gaming workspace task runner (thin dispatcher, <= 10 body lines per recipe).

XTASK := '''sh -ec 'd="$1"; shift; b="$d/target/debug/game-xtask"; need=0; if [ ! -x "$b" ]; then need=1; elif [ -n "$(find "$d/src" "$d/Cargo.toml" -newer "$b" -print -quit)" ]; then need=1; fi; if [ "$need" -eq 1 ]; then cargo build --manifest-path "$d/Cargo.toml" --target-dir "$d/target" --quiet; fi; exec "$b" "$@"' _ "''' + justfile_directory() + '/tooling/xtask"'

import 'just/quality.just'
import 'just/verify.just'
import 'just/wasm.just'

default: pr-ready

# Fast zero-compile/light pre-PR gate (< 5s).
[group('gates')]
pr-ready:
    {{XTASK}} pr-ready

# Full local verification: static gates + workspace tests.
[group('gates')]
check: pr-ready lint test

# Build WASM client and run the local authoritative server on 127.0.0.1:4200.
[group('dev')]
run: wasm-build
    cargo run -p server-zone
