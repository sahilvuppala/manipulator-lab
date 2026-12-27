$ErrorActionPreference = 'Stop'
cargo build --release --locked --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { throw "Rust build failed" }
wasm-bindgen --target web --no-typescript --out-dir dist target/wasm32-unknown-unknown/release/manipulator_lab.wasm
if ($LASTEXITCODE -ne 0) { throw "WASM packaging failed" }
Copy-Item -Path index.html,arm.svg -Destination dist
