# Vendored SHACL engine sources

The 15 vendored crates retain their upstream licenses and source. `provenance.json` records each crates.io archive SHA-256, upstream commit, license, and compatibility-overlay tree hash from the reviewed Rust 1.85 spike.

`compatibility.patch` is the reviewed MSRV 1.85 source overlay. Production-only changes are kept separately: `production-crypto-pins.patch` pins Spareval's broad digest ranges to the verified 0.10 releases, and `production-inference-limits.patch` adds fail-closed fixed-point bounds (100,000 inferred triples and 128 passes). The SHACL adapter treats an inference bound diagnostic as an error under strict policy, so a partial graph cannot be reported conformant.

`production-report-values.patch` preserves explicit SPARQL `?value` results and
node-shape value nodes, while omitting invented focus values from property-shape
SELECT reports. This follows SHACL section 5.3.2 and is checked against independent
Jena and scoped pySHACL findings on the published reheat/dual-duct examples.
