# Learning content boundary

Workstream C owns authored exports in `web/src/data/content.ts`; B owns views.
The types declared there are the canonical frontend content boundary:

- `Lesson`: `id`, `title`, `summary`, `sections` (globally unique stable `id`, `heading`, `body: string[]`, optional `termIds`),
  and `sources` (`title`, `url`, optional `basis`).
- `GlossaryTerm`: `id`, `term`, `definition`, `lessonIds`.
- `Lab`: `id`, `title`, `summary`, `objective`, ordered `steps: string[]`, `lessonIds`,
  optional `resources: { label, href, download? }[]`. Resources use supported editor
  hash routes or packaged base-relative assets; model links retain the active app base.
- `QuizQuestion`: `id`, positive `revision`, `prompt`, `choices: string[]`,
  `correctIndex`, `explanation`, optional `sourceIds` and `lessonIds`, plus
  `sectionIds`, stable `topic` and `difficulty` (`foundation`, `applied`, `analysis`).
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

C8 additive section evidence fields agreed with B16:

- `turtleExample?: { caption, code, sourcePath }` holds escaped Turtle text from
  the exact repository-relative emitted artifact, not hand-invented triples.
- `figure?: { caption, alt, src }` uses a base-relative public SVG path such as
  `figures/model-identity.svg`, with meaningful alt text and visible caption.
- `workedExample?: { prompt, reasoning: string[], answer }` teaches a concrete
  application of the section's concepts without pretending to execute a model.
- Each lesson has at least one of each evidence field. Section IDs are globally
  unique; deep links use `#learn/<lessonId>/<sectionId>`. Question section IDs
  resolve to the exact section that teaches the checked concept.

B owns safe rendering/anchors; C owns authored data, SVGs, extraction provenance,
source/ontology audits and question mappings. Draft source verification and actual
practitioner acceptance are recorded independently in `verification/c-followups.md`.

B16 validation demo contract agreed with C:
`demo?: { kind: 'validate-rdf', title, src, sourcePath }` loads one base-relative
packaged full immutable RDF asset on Run and calls actual Rust validation lazily.
`sourcePath` records the emitted source witness. C owns fixture/teaching data;
B owns worker/UI/runtime proof. No expected findings, trace or fake engine output
is authored. The first fixture is a versioned A13 AHU graph, not the live editor
state; final source refresh waits for the new reference freeze.


Product copy distinguishes reused model resources, supplied context records and
missing inputs. A context-record count can include defaults, model-backed values
and implementation details; it is not a manual-entry count. Describe model-derived
views as needing no new inputs for their layout. Explain separately that live
values require simulation or telemetry samples. Use source-aware wording in the
workspace, overview, tour, lessons, labs and generated curriculum review; maintain
stable lesson/section identifiers when revising this copy.
