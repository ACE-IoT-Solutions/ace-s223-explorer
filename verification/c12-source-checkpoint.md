# C11/C12 authored source checkpoint

This is source QA, not an S223 practitioner review, independent-person lab
reproduction or final feature acceptance. C8/C9/C10 remain active at those gates.

- Lesson1 names ASHRAE and the official title, distinguishes proposal/public-review
  status from the pin and ontology IRI, and explains graph conformance scope.
- Lesson2 uses Conductor. DomainSpace remains a portion of PhysicalSpace served
  by a domain. System no longer advertises an unavailable example-load action.
- Lessons3/5/9 deepen role/enumeration/aspect/property/actuator/Controller concepts;
  actual emitted hasRole and executes statements are included. Lesson4 develops
  template workflow and BuildingMOTIF instead of treating templates as a label.
- Lesson6 teaches aggregate feeds versus retained leafFlows, precise medium and
  source evidence, Equipment/REC composition, Point ownership and qualified
  omissions. The added Brick excerpt is explicitly versioned from the branched
  generated-current-checkpoint; it is not a fresh current Point-command proof.
- Lesson8 includes actual APAR27 expression and a worked threshold/window example,
  plus absolute-temperature versus temperature-difference conversion.
- Excerpts3/6/8 no longer repeat the same contains block. Every reference excerpt
  matches the immutable7866 source; seven supplements match their respective
  actual artifacts. Learner captions explain concepts; source paths remain QA
  provenance, with collapsed rendering owned by B.
- Existing exchange and Brick lab labels/claims are corrected against B's visible
  UI contract. New Brick creation/two-block/APAR/published-import flows remain
  drafts because actual browser gates are not yet available.
- Removed solver-internal conductance-ratio/energy-balance glossary entries;
  retained general simulation/boundary concepts. Actual glossary length85 and
  public count agree. Curriculum10/labs5/questions93/bank6 remain unchanged.

## Reproducible source gates

`learning-evidence.py --check`:10 reference excerpts,69 ontology names.
`learning-supplements.py --check`:7 source-exact supplements.
`quiz-assemble.mjs --check`, `quiz-review.mjs --check`, and
`tsx scripts/learning-review.ts --check`: deterministic review/source agreement.
Focused content/quiz-quality tests:10/10. New exact conditional absolute-word
cue gate catches the pre-edit distractor bias and synthetic positive/negative
controls. Length gate:21/75 longest-eligible,p=.3143;20/79 shortest-eligible,p=.5172.
All source changes remain uncommitted. No compiler, server, browser job or receiver
operation was run by C at this checkpoint.

## Review handoff

`c9-revisions.json` records38 changed/new items after the prior all93 review.
`c12-pre-edit-bank6.json` preserves that review stage; replacement identities are
in `c12-replaced-question-ids.json`. Independent changed-item QA must read actual
key text, taught section, primary source and each plausible distractor contrast.
The prior independent review must not be relabeled as accepting these edits.
Human practitioner and independent-person reproduction are still unavailable
acceptance evidence; neither is substituted with agent review.

Shared `vue-tsc --noEmit` is currently blocked by in-flight B/native generated
contracts: missing EditorSensorRecipe/EditorControlParameter exports and a
NativeControlParameter number-to-bigint mismatch. B was notified. These are not
recorded as a passing shared typecheck; focused C tests above remain green.
Scoped `git diff --check` passes.

## Independent38-item review resolution

The bounded independent agent reviewed all38 changed/new items against actual
key text, taught sections and source basis (`c12-independent-item-review.*`).
Its initial findings remain preserved. The three coordinator resolutions are
recorded in `c12-review-resolutions.json`: cdl-control-action revision3 narrows
the scenario; simulation-command-headroom revision2 tests command-space limits
and qualifies physical response; semantic-ecosystem-bacnet revision3 uses closer
semantic distractors. Matching lesson10 prose now carries the same qualification.
Canonical modules, revision manifest and review HTML/CSV are regenerated.

Final length gate:23/76 eligible longest (p=.1760),19/78 eligible shortest
(p=.5951), both under35% without p<.01 enrichment. Absolute-word gate passes.
Focused tests10/10, reference/supplement source checks and review drift pass.
This agent review/resolution is not actual practitioner acceptance or independent-
person lab reproduction. C10 coherent UI/browser flows and those human gates
remain open. No compiler/server/browser/receiver operation was performed.
