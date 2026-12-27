#!/usr/bin/env bash
set -euo pipefail
cargo build --release --locked --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir dist target/wasm32-unknown-unknown/release/manipulator_lab.wasm
cp index.html arm.svg dist/
