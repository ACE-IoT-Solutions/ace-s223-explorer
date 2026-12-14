# Performance follow-up evidence

This directory records the requested-layer and geometry-execution follow-up to
`../performance-review`. Previous review receipts and preview bundles are preserved.
The final candidate is built outside `web/dist`, into `/tmp/s223-performance-followup`.

`workspace-tests-final.log` covers incremental/full equality, reverse navigation,
multiple physical topologies, unsupported functions and exact dataset isolation.
`execution-tests.log` covers active/completed physics, Undo/Redo, Stop, reset,
semantic cancellation and changed request state with mechanical worker doubles.
`layer-demand-tests.log` verifies overlapping subset/full requests and readiness.
Real WASM/native and browser receipts complement those orchestration tests.

Timings are local observations. Host load is retained in browser probe receipts;
no production latency or compression claim follows from localhost measurements.
