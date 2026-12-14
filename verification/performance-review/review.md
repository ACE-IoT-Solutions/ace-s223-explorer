# Performance review

Two bounded changes are implemented: immutable SPARQL declarations are reused within each validation report, and completed simulation workers retain their native caches. Active-run cancellation and timeout recovery still terminate the worker. The few-second HMI target remains open.

The performance candidate is at [localhost:4190](http://127.0.0.1:4190/#workspace). The previous review build remains at [localhost:4183](http://127.0.0.1:4183/#workspace). These are local builds, not a deployment.

## Findings and disposition

1. **Fixed: validation query-plan churn.** The reporter reparsed each `sh:sparql` declaration for every focus node. Anonymous query patterns received fresh identifiers, defeating the existing compiled-query cache. The frozen two-zone trace contained 3,985 distinct query records; the new trace contains 89. The cache key includes the owning shape and constraint node, retaining each shape's path and prefix environment. It is report-local and stores no data-dependent results. Regressions cover shared constraints with different property paths, changing focus/data across sessions, and anonymous patterns. The portable [vendor patch](shifty-declaration-reuse.patch) is local; no upstream release is claimed.

2. **Fixed: idle workers discarded before every run.** The client stopped an already completed worker before starting the next request, losing the native semantic/projection caches. Idle workers now remain available; active requests still cancel immediately. Timeouts terminate the affected worker and reject queued work so a hung call cannot block subsequent requests. Unit and actual-WASM probes verify cancellation, stale replies, progress deadlines and repeated numerical equality. Keeping an idle worker also retains its WASM memory high-water mark; that is a deliberate tradeoff against rebuilding caches. A future memory budget or idle-retirement policy should be measured rather than restoring unconditional restarts.

3. **Next: presentation edits trigger physical work.** Changing only the filter's Layout X by 24 triggered a new physical run in both browser traces. That edit took 35.42 s in the baseline and 26.08 s in the candidate under the recorded host load. Resolve invalidation from native execution dependencies so geometry-only edits can preserve a current run. Include every actual control parameter, observation/binding, physical relationship, request and unknown retained fact conservatively; do not infer semantic equivalence in JavaScript or reuse stale values after a real model change.

4. **Next: first HMI waits for all native consumers.** `generate_workspace_layers` still generates Brick, scene, analytics, CDL, all manifests and simulation admission before returning, although the frontend mounts only the active view. Introduce a native requested-layer path. Keep not-yet-evaluated manifests explicitly pending, preserve delete-impact lineage, and prove eventual results equal the full export. This should be the next first-view latency workstream.

5. **Next: allocation peak after layer generation.** The memory probe dropped from 564.1 MiB to 309.4 MiB after compilation, but reaches 501.2 MiB after generating layers. These are WASM linear-memory high-water marks, excluding the JavaScript heap; they are not process RSS or proof of a leak. Attribute the remaining transient allocations per layer before adding more caches.

6. **Check deployment transport.** Both local preview workers fetched the 37,109,406-byte candidate WASM without Content-Encoding. The measured gzip size is 6,571,720 bytes. Verify compression and cold-network behavior in the actual deployment; local headers do not establish production CDN behavior.

## Browser observations

Three fresh-browser runs per build were alternated on the same fixture. Other work heavily loaded this 14-CPU host: the recorded one-minute load ranged from 12.16 to 126.69. These medians describe the samples and are not a controlled speed guarantee. The first model is visible content, distinct from completed checks.

| Milestone | Baseline median | Candidate median |
| --- | ---: | ---: |
| First visible model | 0.77 s | 0.80 s |
| Model checks complete | 10.37 s | 5.59 s |
| First HMI | 17.62 s | 13.62 s |
| First sampled reading | 44.65 s | 36.50 s |

The [six individual traces](summary.json) retain all timestamps, operations, host load and actual worker binary identities. The baseline's previous isolated 12.595 s HMI measurement is a different run; it is not used as this comparison's denominator.

A dedicated 600-second probe isolated the idle-worker change using the earlier module: the second request observed 10.95 s before and 2.57 s after; worker creation dropped from two to one. The final candidate independently observed 8.77 s first / 3.18 s repeated. Those are individual local observations. Both probes return identical numerical results on repetition, with all 41 progress samples equal to the final trace at the same time. A further request-isolation probe changes the outdoor boundary and then restores the original request in the same worker: the boundary change alters the numerical result, and the restored request exactly reproduces the original result. No timestep, equation, control sequence, fault rule or physical result was simplified.

## Verification and reproduction

- 569 native tests passed; eight manual tests remain ignored in the normal gate. Formatting, dependency boundaries, contracts and wasm32 checks passed. [Full log](rust-tests.log).
- 60 frontend tests passed. [Log](frontend-tests.log).
- One clean 13-case workspace browser run and all five learning cases passed against the candidate. [Workspace](browser-tests.log), [learning](learning-browser-tests.log).
- The existing required WASM and branched checks pass against the preserved native baseline, including artifact/full-trace parity, conservation and the unchanged small-fixture two-second validation bound. [Reference](wasm/reference.json), [branched](wasm/branched.json).
- Before/after documents, diagnostics, conformance metadata, asserted/inferred/model/report graphs and every named dataset graph agree. Literal lexical forms and blank-node scope are preserved. [Semantic proof](compile-parity.json), [dataset proof](dataset-parity.json).
- [Linear-memory probe](linear-memory.json), [final actual worker probe](worker-final.json), [changed-request isolation](worker-input-isolation.json), [native sampling trace](native-compile-sample.txt), [machine-readable summary](summary.json).

Use `.venv/bin/python verification/performance-review/check-parity.py` to replay the frozen RDF comparison, and `node verification/performance-review/run-wasm-checks.mjs` for the existing required parity checks with isolated output paths. `startup-batch.mjs` runs the local preview comparison; `memory-probe.mjs` checks both preserved binaries with the same import ABI. Browser configuration is `web/playwright.performance.config.ts` and its learning companion. Profiling harnesses are explicit ignored tests in the native crates, with frozen inputs in this directory.

The compiled-output snapshots are compressed to preserve the original before/after inputs economically. Their semantic comparison is independent of report blank-node labels.

## Separate observation for the broader review

An isolated copy of the pre-performance engine reproduces a SPARQL fallback issue with blank-node foci. It is unchanged by the declaration cache and remains outside this performance acceptance claim. [Reproduction and scope](blank-focus-review.md). No human source approval or universal standards/physics coverage is inferred from the performance checks.
