#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if command -v rustup >/dev/null 2>&1; then
  RUSTC="$(rustup which rustc)"
  RUSTDOC="$(rustup which rustdoc)"
  PATH="$(dirname "$RUSTC"):$PATH"
  if [ "$(uname -s)" = Darwin ]; then
    DYLD_LIBRARY_PATH="$(dirname "$(dirname "$RUSTC")")/lib${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
    export DYLD_LIBRARY_PATH
  fi
  export RUSTC RUSTDOC PATH
fi
wasm-pack build crates/s223-wasm --target web --out-dir ../../web/pkg -- --locked
