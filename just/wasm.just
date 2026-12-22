# Browser WASM build, wasm-opt shrinking, and bundle size ratchet.

[group('wasm')]
wasm-check:
    cargo clippy -p client-web --target wasm32-unknown-unknown -- -D warnings

[group('wasm')]
wasm-build:
    {{XTASK}} wasm-build

# Needs Naga 30.0.2 on PATH, or its path in NAGA.
[group('wasm')]
wgsl-check:
    python3 tools/wgsl/validate_wgsl.py
