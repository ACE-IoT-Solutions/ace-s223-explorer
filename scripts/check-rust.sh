#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if command -v rustup >/dev/null 2>&1; then
  RUSTC="$(rustup which rustc)"
  RUSTDOC="$(rustup which rustdoc)"
  export RUSTC RUSTDOC
fi
python3 scripts/check-core-dependencies.py
cargo fmt --all --check
cargo test --workspace --locked
cargo run -p pid-model --bin export-types -- --check
cargo run -p s223-wasm --bin export-artifact-types -- --check
cargo check --workspace --target wasm32-unknown-unknown --locked
