# C8 authored curriculum checkpoint

Implementation/reviewer draft, 2026-12-03. This is source-grounded authored content,
not S223 practitioner acceptance or a claim that all M7/M8 features have shipped.

## Concrete review bundle

- [Ten-lesson standalone review](../docs/curriculum-review.html) contains original
  prose, source basis, actual Turtle, original SVG figures and worked reasoning.
- [Editable outline](../docs/curriculum-followup-outline.md) retains the ten lesson
  identities. The new prose follows that topic map, with 30 stable section IDs.
- [Content boundary](../contracts/content.md) records the additive snippet, figure,
  worked-example and quiz metadata contracts agreed with B16.
- [Excerpt manifest](c8-excerpt-manifest.json) records source hash and selectors;
  [ontology-name audit](c8-ontology-terms.json) resolves prefixed/unprefixed names to
  exact pinned-file lines. These do not substitute for a practitioner review.

Each lesson has an actual asserted-reference Turtle excerpt, an original accessible
SVG and a worked example. Five additional excerpts show independent inferred RDF,
the actual report, and hot-water-plant Zone/space nesting, differential sensor
locations, actuation and BACnet reference facts. Prefix shortening is checked by
RDF graph parsing; no educational triple is fabricated as emitted output.

The reference source is immutable A13 snapshot
`verification/corpus/a13-single-duct-vav-7866e8a8775f.ttl`, SHA-256
`7866e8a8775f544365593ab5089003173d7327a1657a05d4025345fbbd95f294`.
Its independent report/inference witnesses are in `a13-single-duct-vav-topbraid/`;
that result identifies the exact same data hash. The supplemental hot-water-plant
hash is recorded by `verification/a13-inputs.json` and its independent report is
in `a13-hot-water-plant-topbraid/`. Root/A owns final runtime/release proof and may
require snippet refresh when later control/projection contracts land. Learner
prose carries no frozen inferred-triple counts.

## Topic and witness map

| Lessons | New standards focus | Primary witness |
| --- | --- | --- |
| 1 | Standard purpose/status, RDF identity, conformance limits, Brick/REC/Haystack/BACnet roles | Accepted pinned publication/provenance; Open223 homepage public-review wording; W3C RDF; primary project/committee sources |
| 2 | Connectables, CP classes, media/mixtures, cnx/connectedTo/connectsThrough, assertion versus inference | Pinned definitions named in c8-ontology-terms.json; actual reference and independent inferred output |
| 3 | Physical contains/mapsTo, logical System/hasMember, roles/domains, Zone versus physical/service spaces | Pinned PhysicalSpace contains (line6605), encloses (6251), Zone (7987); actual reference and hot-plant graph |
| 4 | Evidence-first authoring, templates/BuildingMOTIF, SHACL scope/severity, graph/dataset exchange | W3C RDF/SHACL; BuildingMOTIF primary template documentation; actual independent reference report |
| 5 | Quantifiable/enumerable, aspects, setpoint/deadband, exact and differential observations, actuators, BACnet | Pinned property/sensor/reference terms; actual AHU outlet hasProperty + observation, hot-plant records |
| 6 | Brick1.4+ S223 alignment, Points/hasPoint and lifted feeds as concepts, partial projections | Pinned Brick deprecations; Brick primary connection/alignment documentation; actual projection completeness remains A17/B11 evidence |
| 7 | Exact measurement leader/resource, service topology versus routing, stale/missing/abnormal evidence | Actual sensor/interface/connection statements; RDF identity; conceptual quality behavior distinguished from implemented UI |
| 8 | Bound graph patterns, mode/units/threshold/persistence, healthy/fault/unknown/not-applicable meanings | DOE AFDD guidance; QUDT; actual reference input facts; final APAR library mapping remains A16 integration |
| 9 | Function inputs/outputs, Controller/executes, CDL elementary/composite concepts, CXF exchange | Pinned S223 Function/relations; accepted ace-cdl-explorer cdl-* + CXF core; new wired library waits upstream publication/A15 |
| 10 | Semantic/control/plant boundaries, feedback interpretation and proportional evidence | Actual reference Function/setpoint/output facts; model-basis physical assumptions; no regulation or building-calibration claim from an unverified trace |

## Current source gates

- `.venv/bin/python scripts/learning-evidence.py --check`: ten actual-reference
  excerpts, source hash/selectors, and 55 prefixed/unprefixed S223 names checked.
- `.venv/bin/python scripts/learning-supplements.py --check`: five actual
  inferred/report/plant excerpts checked, with the provenance stated in captions.
- `web/node_modules/.bin/tsx scripts/learning-review.ts --check`: deterministic
  ten-lesson review bundle is current.
- The content-unit contract checks one of each evidence field per lesson, all
  stable term/section IDs and existing artifact paths. B owns rendering/anchors and
  browser/accessibility evidence. No blanket build ran during backend compilation.

## Explicit remaining acceptance

- A named S223 practitioner must review the outline and each completed lesson.
  Reviewer identity, relevant experience, date, source revision and specific
  comments/disposition must be recorded. No such review has occurred.
- Finish A17/B11 projection/container-specific examples and emitted Brick excerpt;
  A16 rule-library-specific FDD examples; A15 published-library wiring example;
  A18 verified regulating trajectory and fault case. General concepts in the draft
  do not claim these features are available in the current portal.
- Refresh graph/dataset exchange lab against actual new controls and current
  generated graph. Existing graphical lab now names the exact SAT connection point.
- B16 embedded demos must use actual engine behavior where they assert results;
  the static worked examples here are reasoning exercises, not simulated outputs.
