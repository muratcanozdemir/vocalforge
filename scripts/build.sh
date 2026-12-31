#!/bin/sh
# Builds the book, then puts the wasm module beside the scripts that load it.
set -eu
cd "$(dirname "$0")/.."
mdbook build
cargo build --release --locked --target wasm32-unknown-unknown -p web
cp target/wasm32-unknown-unknown/release/web.wasm book/demo/vocalforge.wasm
node scripts/version_assets.mjs
