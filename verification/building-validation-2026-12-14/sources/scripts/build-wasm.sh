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
# Optimize the browser module as a whole without changing native test profiles.
# Modern browsers support bulk memory; LLVM can emit memory.copy/memory.fill
# for model and ontology buffers instead of scalar byte-copy loops.
CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
  CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="${CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS:-} -C target-feature=+bulk-memory" \
  wasm-pack build crates/s223-wasm --target web --out-dir ../../web/pkg -- --locked

node scripts/record-wasm-build.mjs
