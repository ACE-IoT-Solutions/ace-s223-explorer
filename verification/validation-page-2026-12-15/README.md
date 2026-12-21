# Final portal validation page — December 15, 2026

The final main-navigation item is Validation (`#validation`), also linked from the footer. Its scope statements distinguish independently executed references, native/WASM parity, historical published checks, newer local evidence and blocked native building benchmarks. Selected evidence is copied through a deterministic explicit whitelist into `web/public/validation`, without changing the historical evidence archive.

`AGENTS.md` requires an actual scope/evidence review with every feature release, appropriate executed checks, preservation of historical receipts, review of pending/failed/blocked outcomes and a packaging check. CI checks the selected status/evidence package. Independent benchmark success is never promoted into native building validation.

Eight affected browser checks pass, including page navigation, receipt hashes and links, blocked/missing evidence, themes/accessibility and narrow layout. All 69 frontend tests, five packaging integrity tests, and the production typecheck/build pass. An actual production bundle was checked under `/ace-s223-explorer/` using static-byte delivery inside the test browser; the current preview server was not replaced, no comparison server was started and no hosted verification is claimed. See `result.json` for source hashes and the individual logs.

Current preview: http://127.0.0.1:4191/#validation. This feature has not been published.
