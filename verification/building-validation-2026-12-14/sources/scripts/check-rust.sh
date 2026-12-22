#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if command -v rustup >/dev/null 2>&1; then
  RUSTC="$(rustup which rustc)"
  RUSTDOC="$(rustup which rustdoc)"
  PATH="$(dirname "$RUSTC"):$PATH"
  export RUSTC RUSTDOC PATH
fi
python3 scripts/check-core-dependencies.py
cargo fmt --all --check
cargo test --workspace --release --locked
cargo run --release --locked -p pid-model --bin export-types -- --check
cargo run --release --locked -p pid-model --bin export-editor-types -- --check
cargo run --release --locked -p s223-wasm --bin export-artifact-types -- --check
cargo run --release --locked -p s223-g36 --bin export-g36-types -- --check
cargo check --workspace --target wasm32-unknown-unknown --locked
