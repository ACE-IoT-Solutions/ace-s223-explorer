# Dataset lifetime and Rust quality follow-up

This capture follows plans 07/08 and the separately publishing protocol-8 build.
The protocol-9 implementation introduces immutable worker/session snapshots and
bounded, explicit lifetime management for four graph operations. Other stateless
APIs keep their existing text contracts. Registration can retain a failed RDF
preparation outcome; a handle never establishes model conformance.

Executed native checks exercise complete value parity, source parse-cache
eviction, immutable copies, bounded capacity, explicit release, cross-session and
stale handles, malformed arguments, contention and ID exhaustion. Client tests
exercise source transport reuse, LRU release, serial dispatch, queued/late
cancellation and progress. Actual WASM also compares complete stateless results
and complete current native physical/observation payloads. These are runtime
checks rather than independent physical accuracy claims.

The native suite passes 611 tests with nine manual cases ignored; frontend checks
pass 80 tests. All 15 shipped examples retain complete native/WASM artifact
agreement. The focused six-case browser run passes; full matrices and measured
whole-build timings retain their own explicit execution status in `review.json`
and separate receipts.

The RDF crate passes strict ordinary/pedantic lint checks without suppressions.
The wider workspace still has 1,119 captured handwritten warning locations,
including tests, and four generated-catalog warnings. Complete A37 cleanup and
the few-seconds speed target remain open. The original dated physical captures
and their binary identities are preserved. Human novice/practitioner sessions,
hosted protocol-9 verification, and new independent physics execution are separate.

Publication orchestration fixes and failures for the preceding build are kept in
`verification/publish-2026-12-22/`: native inspector readiness uses the same
explicit deadline as neighboring operations, and benchmark outputs use fresh
run/attempt paths outside Rust target caches. Evidence overwrite guards and all
physical/control criteria remain enabled.


Complete matrices pass **60 development and 60 production-base-path cases**, with
one configured-receiver fixture skipped in each, no failures and no flaky cases.
No live workbook delivery is established. Six whole-build timing runs had no
browser errors. Medians remain effectively unchanged (HMI 6.14 → 6.11 s,
simulation 17.71 → 17.64 s, rename 8.71 → 8.59 s); the differences are small relative
to run-to-run variation and do not establish a material speed improvement.
The comparison changes both frontend and engine protocols, uses fresh Chromium
sessions and preserves both complete build snapshots on disk. Raw worker/DOM jobs,
host load, module identities, build-file hashes and end timestamps are retained.
