# Isolated `oxrdf` bulk ingestion prototype

This experiment adds `Dataset::from_quads_bulk` and `Graph::from_triples_bulk`. Each quad is interned once, in input order, then all six existing `BTreeSet` indexes are built from the encoded rows. It retains the full graph and every index.

## Reproduce from a clean copied crate

Run from the repository root:

```sh
mkdir -p target/cold-bulk
git archive 642510c vendor/oxrdf | tar -x --strip-components=1 -C target/cold-bulk
cd target/cold-bulk/oxrdf
patch -p1 < ../../../verification/spikes/cold-bulk/bulk-ingestion.patch
printf '\n[workspace]\n' >> Cargo.toml
cd ../../../
RUSTC="$(rustup run 1.85.0 rustc --print sysroot)/bin/rustc" \
RUSTDOC="$(rustup run 1.85.0 rustc --print sysroot)/bin/rustdoc" \
PATH="$(rustup run 1.85.0 rustc --print sysroot)/bin:$PATH" \
cargo test --manifest-path target/cold-bulk/oxrdf/Cargo.toml --locked
```

The workspace marker is needed because the temporary copy lives under the repository's Cargo workspace. It is appended only to the ignored copy, not to the patch.

## Reproduce the source-graph build benchmark

From the repository root, with the same explicit Rust 1.85 `RUSTC`, `RUSTDOC`, and `PATH` environment above:

```sh
cargo run --manifest-path verification/spikes/cold-bulk/Cargo.toml --release --locked
```

The benchmark parses `223p.ttl` and all four pinned imports before starting either timer. It then builds and checks complete graphs from the same parsed triples, comparing repeated `Graph::insert` with `Graph::from_iter`. The source contains 141,968 parsed triples and 141,904 unique triples. Every round asserts equality of the full triple sets.

## Results and parity

Three Rust 1.85 release runs reported these graph-build medians:

| Run | Incremental insert | Bulk construction | Reduction |
| --- | ---: | ---: | ---: |
| 1 | 153.34 ms | 102.14 ms | 33.4% |
| 2 | 184.47 ms | 108.32 ms | 41.3% |
| 3, alternating constructor order | 221.51 ms | 108.81 ms | 50.9% |

The timings varied materially between runs, so treat them as a phase-level prototype result rather than a stable cold-start estimate. The copied-crate test suite passed on Rust 1.85: 11 unit tests and 31 doc tests, including a new test for all six indexed lookup paths through subject/predicate/object/graph filters, duplicate collapse, empty input, blank nodes, named/default graphs, and typed numeric literals with different lexical forms (`01` and `1`).

The current vendor tree includes the separate
[additive production patch](../../../vendor/production-source-bulk.patch).
The historical constructor-replacing prototype above starts from commit
`642510c`, before production bulk loading was added.
