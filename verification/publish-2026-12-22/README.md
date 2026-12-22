# Published educational preview — December 22, 2026

Published source: `88d68fa0f70ed5ab0672b99446e4a20ae87d4111` (worker protocol 8).
Its complete source tree equals the reviewed `main` merge
`3ea25138bdae3995fa4a3d535e6f793a47240caf`. The protocol-9 dataset/RDF
continuation in PR #3 is separate and is not this published build.

The successful core run is 50986363829; Pages is 50986356949. All ten core
jobs and all nine Pages jobs pass, including generated conformance, independent
constraints, published control benchmarks and physical/reference execution.
The Pages job executes 606 native tests with nine explicitly ignored manual
checks. CI development acceptance passes 60 cases; production passes 59 with
one development-only receiver fixture skipped. Core browser acceptance passes
59 with that fixture skipped. [Workflow receipts](ci-workflows.json) retain the
actual job identities, steps, artifact identities and selected log excerpts.

[Hosted asset checks](hosted-assets.json) compare all 26 selected files against
the actual successful `github-pages` artifact: HTML, JavaScript, CSS, both WASM
modules and the selected validation JSON receipts. All are byte-identical.
The native browser module SHA-256 is
`377f3a82b66ac020d13836077b5da4d34cf43075b53415a65276818d8227c9fe`.
The uploaded Pages artifact is 17520391274; its archive/tar identities are
recorded separately, because these are different containers.

[Receiver health](receiver-health.json) passes a read-only check of the
configured published endpoint: receiver 1.2.0, bound-workbook storage. No result
submissions or participant records are requested. All browser submissions are
mocked; live quiz-result delivery is not established by these checks. The
current-sheet-only Apps Script manifest and implementation remain unchanged.

The retained failure history explains two corrections: explicit native inspector
readiness deadlines, and run/attempt-scoped benchmark outputs outside cached Rust
target directories. Exact provenance/delete/Undo assertions, no-overwrite guards,
physical criteria and control tolerances remain enabled. The targeted local
inspector cases and benchmark-output tests are retained in their own subfolders.

This is release/runtime evidence. Human learning sessions remain pending and the
Validation page preserves its original dated physical captures, detection limits
and binary identities. Passing CI jobs do not certify arbitrary building physics
or replace the explicit case scope in each underlying artifact. Actual input lock
hashes and tool versions are bound in [publication.json](publication.json).

Hosted Chromium acceptance passes **59 cases**, skips the one development-only
receiver fixture and reports zero failures or flaky cases. The complete JSON
report, generated captures and exact hash are retained. This is a fresh hosted
execution of the protocol-8 test tree, separate from protocol-9 local evidence.
