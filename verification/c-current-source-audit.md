# Current curriculum source audit

This audit reconciles the numbered C requirements with current source and actual
agent browser evidence. It does not establish practitioner acceptance or
independent-person lab reproduction. Those package acceptance gates remain open.

The current portal has ten lessons, ten labs, 85 glossary terms and 93 questions
in bank 6. All 46 current web unit tests pass, including content cross-references,
quiz metadata/revisions, answer-length and absolute-word drift controls.

Current source checks pass:
- `learning-evidence.py --check`: ten exact reference excerpts; 69 S223 names.
- `learning-supplements.py --check`: seven exact supplemental excerpts.
- `learning-review.ts --check`: ten deterministic lesson reviews.
- `quiz-assemble.mjs --check` and `quiz-review.mjs --check`: all 93 current items.
- `quiz-quality.mjs --check`: 23/76 eligible longest keys (p=.1760),
  19/78 eligible shortest keys (p=.5951); absolute-word cue check passes.

C8 source coverage includes the expanded standards opening, detailed topic
sections, original figures and worked examples, actual emitted reference and
supplemental RDF, sourced APAR rules and actual published CDL core vocabulary.
The Brick teaching/composition workflow still needs reconciliation with the new
collapsed native Brick diagram after its actual WASM integration. Practitioner
review of the outline and each lesson remains unfulfilled.

C9's all-item and changed-item independent agent reviews are preserved in
`c9-independent-review.*` and `c12-independent-item-review.*`. Specific coordinator
resolutions are in their matching resolution ledgers. Current deterministic
checks confirm that the published modules and review artifacts agree; they do
not substitute for reading and resolving the factual review findings.

C11 source corrections are present: Conductor; ontology IRI and the exact term
namespace; DomainSpace definition; actual exchange labels; named System-only
example load; and qualified Brick 1.4 alignment/projection claims. The actual
System route load, members, lack of a fabricated AHU and conforming report are
browser-proven in `c11-system-example-browser.log`.

C12 source corrections include deeper enumeration/aspect/actuator/Controller and
template teaching, distinct actual Turtle supplements (Brick and APAR included),
revised plausible distractors and cue guards, removal of solver-only glossary
entries and promotion of all five lab drafts. The 38-item independent agent
review's three findings have explicit source resolutions. C10's actual browser
reproduction is documented in `c10-browser.md`; it remains agent QA. C10 implementation evidence is qualified by the subsequent current-module
browser results below. Package acceptance by an independent person remains
unfulfilled.

This audit also corrected two stale learner claims: Lesson 6 now distinguishes
physical REC hierarchy from Zone grouping, and the generated-views lab now uses
the real APAR library/prerequisites/evaluator instead of a hidden legacy rule
panel. The curriculum review bundle was regenerated after those source edits.

`c-current-source-audit-hashes.json` identifies the exact audited source and
supporting current logs. Historical records retain their original counts and
source-stage limitations rather than being relabeled as current acceptance.

Subsequent actual protocol-5 reproduction (WASM657040) passes five of the six
C10 flows but contradicts current C10.2 completion: normal drags from Constant.y
to both Add inputs create zero visible wires. The same unchanged control case
passed historically on252; historical proof is not current acceptance. C10.2 is
therefore reopened in the ledger (`c10-protocol5-browser.log`). The source lesson
remains authored; B is investigating the actual interaction/native operation.

The enhanced C10.1 case now passes on actual657040: native composition and
mapped-interface conformance, collapsed AHU with hidden fan, explicit expansion
showing that exact source fan, collapse, and both vocabulary exports
(`c10-protocol5-brick-browser-final.log`). Learner steps name the actual controls.
C10.1 implementation is verified; generic B11 grouping/long-label/duplicate-Point
issues and independent-person acceptance are not inferred complete from this
small lab. C10.2 remains reopened.

Control drag follow-up: the first failure included off-viewport drag coordinates.
The helper now scrolls the real SVG into view and asserts both normal pointer hit
targets before dragging, following B's passing 1280×900 control check. The full
C10 rerun still passes five of six but now returns a native “Choose an existing
control Function” diagnostic. This additional evidence is preserved in
`c10-protocol5-browser-final.log`; the two-wire expectation remains unchanged and
C10.2 stays open while B investigates current IDs/interaction state.

Frozen-source resolution: all six C10 flows now pass together on actual657040
(`c10-protocol5-frozen-browser.log`, 17.2s). B separately reproduced the control
case at1280×900 with normal pointer hit checks. The previous missing-Function
failure occurred during concurrent frontend hot-reload edits and is not reproduced
with the sources held stable; both failed-stage logs remain preserved. C10.2
implementation is verified again by the current coherent run. Independent-person
clean-profile acceptance remains unfulfilled.
