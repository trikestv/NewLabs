#!/bin/sh
# Compile le moteur en WebAssembly (SIMD) dans packages/audio-engine/src/dsp.wasm
set -e
cd "$(dirname "$0")"
RUSTFLAGS="-C target-feature=+simd128,+bulk-memory" cargo build --release --target wasm32-unknown-unknown --lib
OUT=../src/dsp.wasm
if command -v wasm-opt >/dev/null; then wasm-opt -O3 --all-features -o "$OUT" target/wasm32-unknown-unknown/release/newlabs_dsp.wasm || cp target/wasm32-unknown-unknown/release/newlabs_dsp.wasm "$OUT"
else cp target/wasm32-unknown-unknown/release/newlabs_dsp.wasm "$OUT"; fi
ls -l "$OUT"
