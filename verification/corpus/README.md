# Semantic reference corpus

`open223-g36-A-1.ttl` is the published cooling-only VAV example from
[Open223 models](https://github.com/open223/models.open223.info/blob/3a47c5eb980eb6d87728eb10cefb38ad6bc83f13/models/guideline36-2021-A-1.ttl),
retrieved 2026-12-02 at commit `3a47c5eb980eb6d87728eb10cefb38ad6bc83f13`.
SHA-256: `ac02b2e51c0c6213b64621720f7945860a819c2bb8304ba2154044437c4b626e`.
This is a third-party published model, not an ASHRAE certification or normative
standard excerpt. It imports the S223 ontology IRI resolved to our pinned snapshot.
Do not assume that it validates against a newer snapshot without checking.

The upstream README explains that published model builds can proceed despite
validation violations. Consequently the example's publication is not evidence of
conformance. Record the actual oracle result, including violations, before using
it in Rust/WASM comparisons.
