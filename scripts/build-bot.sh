#!/usr/bin/env bash
# Construiește botul-exemplu WebAssembly și variantele de probă, apoi le copiază
# în testele interpretorului (crates/duel-core/tests/fixtures).
set -euo pipefail
cd "$(dirname "$0")/../examples/bot-wasm"
out=target/wasm32-unknown-unknown/release/bot_exemplu.wasm
fix=../../crates/duel-core/tests/fixtures
mkdir -p "$fix"
cargo build --release --target wasm32-unknown-unknown
cp "$out" bot-exemplu.wasm
cargo build --release --target wasm32-unknown-unknown --features hang
cp "$out" bot-blocat.wasm
cargo build --release --target wasm32-unknown-unknown --features selftest
cp "$out" bot-proba.wasm
cp bot-exemplu.wasm bot-blocat.wasm bot-proba.wasm "$fix"/
ls -l bot-exemplu.wasm bot-blocat.wasm bot-proba.wasm | awk '{print $9": "$5" octeți"}'
