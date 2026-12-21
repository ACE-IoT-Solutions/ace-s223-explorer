#!/bin/sh
# Current room physics validation plus an honest published-building admission audit.
set -eu
cd "$(dirname "$0")/.."
building_output=${1:-target/building-validation}
building_python=${S223_ORACLE_PYTHON:-python3}
if [ -e "$building_output" ]; then
  echo "Choose a new directory to preserve existing building-validation evidence: $building_output" >&2
  exit 1
fi
mkdir -p "$building_output"
if command -v rustup >/dev/null 2>&1; then
  RUSTC="$(rustup which rustc)"
  RUSTDOC="$(rustup which rustdoc)"
  PATH="$(dirname "$RUSTC"):$PATH"
  export RUSTC RUSTDOC PATH
fi
cargo build --release --locked -p s223-cli
"$building_python" -m unittest discover -s scripts/tests -p 'test_building_room_physics.py'
if [ -n "${S223_BUILDING_OMC:-}" ]; then
  "$building_python" scripts/check-building-room-physics.py --output "$building_output/rooms" --omc "$S223_BUILDING_OMC"
  "$building_python" scripts/check-vdi-building-admission.py --output "$building_output/vdi" --omc "$S223_BUILDING_OMC"
else
  "$building_python" scripts/check-building-room-physics.py --output "$building_output/rooms"
  "$building_python" scripts/check-vdi-building-admission.py --output "$building_output/vdi"
fi
"$building_python" scripts/check-building-room-negative-controls.py --rooms "$building_output/rooms" --output "$building_output/negative-controls"
sh scripts/build-wasm.sh
node scripts/check-building-room-wasm.mjs "$building_output/rooms" "$building_output/wasm-parity.json"
echo 'Room sensible physics: passed. Published VDI native building simulation: BLOCKED; read the admission report.'
