#!/bin/bash
# Write the HTML pages, then the GPUI app, to dist/.
set -eu
cd "$(dirname "$0")/.."
cargo run --locked
cargo build --locked --release --jobs 3 --manifest-path web/Cargo.toml --target wasm32-unknown-unknown --target-dir target-web
wasm-bindgen target-web/wasm32-unknown-unknown/release/portfolio_web.wasm --target web --no-typescript --remove-name-section --out-dir dist/assets/gpui
