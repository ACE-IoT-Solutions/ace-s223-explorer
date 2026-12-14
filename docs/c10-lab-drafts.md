# C10 lab implementation and review handoff

The former implementation drafts are now five learner-facing lab cards in
`web/src/data/labs-followups.ts`, appended to the five original labs. The portal
therefore has10 guided labs. Resource links open the actual packaged evidence or
supported authored/published model route; learners do not need repository paths.
`verification/c10-browser.md` records technical reproduction and acceptance limits.
The original lab IDs remain stable and no quiz revision/bank change is introduced.

| New lab | Real current flow and evidence | Human acceptance |
| --- | --- | --- |
| lab-brick-recipe | New project → Brick Air handling unit recipe → Fan → Contained in → two Maps to parent port choices → S223 and Brick exports | Not yet recorded |
| lab-two-block-control | Hosted Constant k3.5 → Add u1/u2 shared-property wires → generated composite/CXF and S223 Functions | Not yet recorded |
| lab-apar-evidence | Instrumented AHU → real bindings/rule27 → synthetic healthy/fault/missing JSON with explicit tutorial timing | Not yet recorded |
| lab-published-generation | Pinned Open223 A-2 readonly source → preserved dataset and independent generated graphic with original identity | Not yet recorded |
| lab-plant-examples | Hot-water, chilled-water and dual-path economizer routes → real import and semantic checks, with lesson links | Not yet recorded |

## Exact sources and scope

The published input is `guideline36-2021-A-2.ttl` (not the older draft's A-1),
Open223 models commit `3a47c5eb980eb6d87728eb10cefb38ad6bc83f13`, SHA256
`30feccb4453f5b18f7f9b3a4ac106420bd139198523d5fc2be241d6559633f85`.
The browser-exported TriG default graph is isomorphic to all194 source triples.
No source replacement, silent repair or fabricated editable project is used.

The APAR exercise uses the actual instrumented example's graph-discovered source
properties. `scripts/generate-lab-evidence.py --check` verifies synthetic inputs,
units/timestamps and binding-source provenance in `c10-apar-fixtures.json`.
Rule27 is sourced to NIST TN1924 Table2. Teaching parameters deliberately shorten
startup/mode delay to0 and violation persistence to120s at60s cadence; the text
explicitly distinguishes those overrides from research/commissioned settings.
The fault series changes mixed air25→35°C while outdoor/return remain30/24°C.
This is synthetic rule evidence, not physical fault injection or field telemetry.

Brick composition creates real S223 Equipment with contains/mapsTo facts and a
versioned Brick class choice. It does not add a parallel display-only AHU. The
small fan assembly is not an operational AHU/plant simulation model. All finding
severities remain visible; missing mappings produce Info findings rather than an
invented installed-system certificate.

The two-block lab teaches information identity, parameters, host and wiring.
Its exports are not a controller deployment or a claim that an Add block is a
complete building sequence. Native four-sequence physics/OMC evidence remains a
separate producer proof. Plant examples distinguish authoring/semantic support
from the physical solver's supported component laws.

## Practitioner and independent-person acceptance

Agent-run clean-context browser checks are technical evidence only. For each lab,
a person who did not write it still needs to record:

- Name/role and whether they authored any step; browser/date/module/release.
- The exact start/reset actions, observed outputs and downloaded evidence.
- Any ambiguous label, missing prerequisite, unexpected result or failed step.
- Accept/revise/reject disposition with concrete corrections.

An S223 practitioner must separately review curriculum/ontology interpretation.
No person, reviewer role or acceptance signature is fabricated by an agent.
Concrete material for that review is the live local portal's10 lab cards,
`docs/curriculum-review.html`, the source policy, versioned fixtures and browser
records. Hosting/publishing and any human review request belong to root/user;
C has sent no external message or receiver result.

## Authoring terms retained outside the standards glossary

A **binding** maps a named control connector to an actual S223 Property. An
**input property** or **output property** in the editor describes that mapping;
the RDF relationships are `s223:hasInput` and `s223:hasOutput` on a Function.
An **applicable model** means that the selected validation profile targets
resources in the supplied graph. Check that scope alongside evaluation completion
and conformance. These application phrases are conveniences, not additional S223
classes or predicates.
