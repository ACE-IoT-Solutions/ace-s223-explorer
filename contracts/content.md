# Learning content boundary

Workstream C owns authored exports in `web/src/data/content.ts`; B owns views.
The types declared there are the canonical frontend content boundary:

- `Lesson`: `id`, `title`, `summary`, `sections` (`heading`, `body: string[]`, optional `termIds`),
  and `sources` (`title`, `url`, optional `basis`).
- `GlossaryTerm`: `id`, `term`, `definition`, `lessonIds`.
- `Lab`: `id`, `title`, `summary`, `objective`, ordered `steps: string[]`, `lessonIds`.
- `QuizQuestion`: `id`, positive `revision`, `prompt`, `choices: string[]`,
  `correctIndex`, `explanation`, optional `sourceIds` and `lessonIds`.
- Exported arrays: `lessons`, `glossary`, `labs`, `questions`; `contentStatus` reports
  authored/reviewed status without implying review that has not happened.
- `questionBankVersion` identifies a bank release. Increment it when publishing
  changed/additional material, alongside individual question revisions for meaning
  or answer changes. Revision-aware quiz attempts and active rounds retain their
  existing validation behavior; a bank update must not reinterpret old answers.

Use stable ids, original prose and verified source links. No clause-level claims
without a licensed source. A question's meaningful changes increment its revision.
The quiz renders rounds of up to 15; the launch bank requires at least 60 reviewed
questions. Empty arrays are honest implementation placeholders, not delivered content.

The shared reference project is `examples/single-duct-vav.json`, available through
the built-in Load reference action. Guided labs name its equipment/port/property
IDs and actual visible controls, with expected observations reproduced against the
production worker. Generated reference results are distinguished from live field
telemetry, and the supported simulation profile from unsupported network cases.
