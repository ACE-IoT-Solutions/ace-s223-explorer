# Workstream C — authored content and local learning verification

Verified 2026-12-02. This is a first-batch handoff, not completion of all joint
milestones or production launch.

## Delivered source

- `web/src/data/lessons.ts`: ten original lessons covering RDF, equipment/ports,
  topology/media, SHACL, properties/sensors, Brick, graphics, FDD, CDL and simulation.
- `web/src/data/glossary.ts`: 50 stable terms linked to lessons.
- `web/src/data/labs.ts`: four guided exercises tied to the actual VAV fixture.
- `web/src/data/sources.ts` and `docs/content-source-policy.md`: reviewed source
  catalog, source-basis distinctions and the exact pinned ontology link.
- `web/src/data/questions.json`: 87 revisioned four-choice questions, each with
  rationale, source IDs and lesson IDs. Correct positions are 24/21/21/21; every
  lesson has at least six linked questions. Overall bank release is
  `questionBankVersion = 1` in the shared content module.
- `scripts/quiz-review.mjs`: deterministic HTML/CSV review output and `--check`.
  Web scripts `quiz:review` and `quiz:review:check` call it.
- `integrations/google-apps-script/`: dedicated Sheet receiver, current-workbook
  scope, consent-bearing envelope validation, locked session deduplication and
  readable acknowledgement. It stores source URL and requires ordered ISO
  timestamps. There are no external calls or embedded production credentials.

The coordinator delegated lessons/glossary/labs/sources and quiz/review/receiver
to two parallel `gpt-6-luna` workers. Coordinator integration added cross-reference
checks, browser flows, source links, lesson deep links and independent review.

## Review corrections

The first bank had almost all correct answers in position A and no substantive
graphics/FDD coverage. It was expanded and rebalanced before acceptance. The
coordinator inspected all prompts, correct answers and explanations; added primary
DOE AFDD and LBNL model documentation; corrected an inaccurate claim that the
compiler emitted no connection/port individuals; and clarified Turtle export
versus JSON import/export. Source policy distinguishes the editor's FunctionBlock
concept from verified `s223:Function`.

Two Brick questions explicitly say v1.5 because primary Brick relationship docs
identify `hosts` and `controls` as new in that version. Their revisions were
incremented and review artifacts regenerated. The eventual pinned Brick runtime
must remain consistent with those qualified teaching claims.

The coordinator also found and fixed related-lesson links that previously opened
Learn without selecting the requested lesson. Quiz answer review now renders
actual source links and basis labels instead of displaying bare source IDs.

## Checks

- `npm run build --prefix web`: passes Vue type checking and Vite production build.
  Current learning-enabled bundle is about 212 kB JavaScript / 70 kB gzip; the
  current structural Rust WASM asset is about 611 kB / 221 kB gzip.
- `npm test --prefix web`: all eight tests pass. Content tests check IDs, all
  lesson/term/source references, complete bank fields, meaningful lesson coverage
  and answer-key balance. Receiver tests use mocked Sheets/locks/ContentService,
  verify one write plus retry deduplication, source URL retention, invalid records,
  consent ordering, strict timestamps and current-workbook scope.
- `npm run quiz:review:check --prefix web`: passes for all 87 items.
- `npx playwright test` in `web/`: all six Chromium flows pass, including all ten
  lessons, lesson deep links, persisted completion, glossary search/related links,
  consent gate, sourced answer review, resumed scoring and a complete local
  fifteen-question round. The existing editor/mobile flows also pass with content.
  No quiz POST occurs in the current local-only round.
- `verification/c-learning-portal.png`: current populated learning route; visually
  inspected. A focused rerun refreshed this screenshot from scroll position zero.
- All authored C source, receiver and workplan files are under 500 lines.

An initial Playwright setup failed because Node required JSON import attributes
when importing the content aggregator. The test now reads the bank with Node's
file API and imports authored lesson modules directly; the complete suite passed
after the correction. Production Vite imports were unaffected.

## Open acceptance

- C4: generated graphics, FDD, CDL and closed-loop lab steps remain gated on real
  A/B implementations. The present labs state those limits; they do not substitute
  for required final runtime exercises. Update and rerun them once APIs arrive.
- C5/B8: the quiz currently uses the first 15 questions. Broad bank selection,
  mastery/history and the browser receiver adapter remain required B work.
- The Apps Script receiver has not been deployed and no production Sheet or
  endpoint has been configured or tested. Mock checks do not prove remote storage.
  The client must only report confirmed storage after a matching readable reply.
- C6/M5: final source/runtime alignment, full portal accessibility, deployed
  learning flows and joint launch evidence remain open. No workstream or goal
  completion is claimed by this handoff.
