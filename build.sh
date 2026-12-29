#!/usr/bin/env bash
# Builds the whole site into dist/.
set -euo pipefail
cd "$(dirname "$0")"

want=$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' Cargo.toml)
if [ "$(wasm-bindgen --version 2>/dev/null)" != "wasm-bindgen $want" ]; then
  cargo install wasm-bindgen-cli --version "$want" --locked
fi

cargo build --release --locked --target wasm32-unknown-unknown
rm -rf dist
cp -R site dist
wasm-bindgen --target web --no-typescript --out-dir dist/wasm \
  target/wasm32-unknown-unknown/release/site.wasm
