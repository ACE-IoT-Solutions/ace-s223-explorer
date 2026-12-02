# Quiz bank progression and delivery

Implemented after C's authored bank and receiver handoff:

- Fifteen-question rounds draw from all 87 questions, preferring unseen material,
  then missed answers, then older correct answers. Six simulated completed rounds
  reach the entire bank without duplicate questions inside any round.
- Latest-answer progress respects question revisions; stale active rounds are
  discarded when their referenced revisions change. Scores are recomputed from
  answers. Checking an answer twice cannot inflate attempts or score.
- Completed-round history and active rounds survive reload. History summaries
  contain no email. Reset preserves participant consent; changing email clears
  the participant and current round.
- Optional Apps Script transport sends only completed rounds after matching
  endpoint/policy consent. A readable matching acknowledgement is required;
  failures retain a retry with the same session identity. Local-only results
  cannot inherit consent after enabling collection.
- Partial scores preserve two-decimal percentages. The real client 14/15 payload
  passes the mocked receiver and duplicate receipt creates one row.

`npm test` passes 13 checks, including the real client/receiver contract, timeout,
HTML/opaque/mismatched acknowledgements, revision changes and bank coverage.
The four learning Chromium flows pass, including local completion/reload/history
and a mocked remote acknowledgement failure followed by a successful idempotent
retry. No requests reached a live results service.

Browser testing exposed an actual Vue tracking bug: `Object.hasOwn` in a computed
answer state did not track the newly added answer key. It now reads that key
through the reactive proxy; both complete quiz flows pass.

The full seven-test browser suite now passes after A corrected the migration
contract: schema-valid models with broken references remain editable with
diagnostics, while compilation still emits no graph until repaired. Unknown
fields and future schema versions remain rejected. This observed regression was
fixed in the Rust boundary and the full suite was rerun against rebuilt WASM.

The latest source must be rebuilt for final deployment. No live Apps Script
deployment, configured production collection, or hosted portal has been verified.
