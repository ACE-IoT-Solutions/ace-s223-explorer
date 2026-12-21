#!/bin/sh
# Build fresh source imports, execute independent models and compare published vectors.
set -eu
cd "$(dirname "$0")/.."
benchmark_output=${1:-target/obc-benchmarks}
benchmark_python=${S223_ORACLE_PYTHON:-python3}
if [ -e "$benchmark_output" ]; then
  echo "Choose a new output directory so previous benchmark evidence is preserved: $benchmark_output" >&2
  exit 1
fi
mkdir -p "$benchmark_output"
if command -v rustup >/dev/null 2>&1; then
  RUSTC="$(rustup which rustc)"
  RUSTDOC="$(rustup which rustdoc)"
  PATH="$(dirname "$RUSTC"):$PATH"
  export RUSTC RUSTDOC PATH
fi
cargo build --release --locked -p s223-g36 --bin g36-tools
"$benchmark_python" -m unittest discover -s scripts/tests -p 'test_obc_published_benchmarks.py'
"$benchmark_python" scripts/build-g36-import.py --output "$benchmark_output/sources" --scratch "$benchmark_output/imports" --validation-output "$benchmark_output/validation"
for benchmark_case in trim-respond supply-temperature supply-fan vav-reheat; do
  "$benchmark_python" scripts/check-g36-buildings-reference.py "$benchmark_case" --output "$benchmark_output/modelica/$benchmark_case" --scratch "$benchmark_output/modelica-scratch/$benchmark_case"
done
"$benchmark_python" scripts/check-obc-published-benchmarks.py --output "$benchmark_output/published" --validation "$benchmark_output/validation" --modelica-references "$benchmark_output/modelica"
