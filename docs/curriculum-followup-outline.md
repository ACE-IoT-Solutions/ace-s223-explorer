# Standards-centred curriculum outline for C8

Draft for implementation and practitioner review. This document does not record
practitioner acceptance. Keep the existing ten lesson IDs so saved progress and
question links can migrate deliberately; revise individual question meanings and
teaching-section links during C9 rather than silently retaining obsolete keys.

The accepted S223 authority is the open223.info publication pinned in
`ontology/PROVENANCE.md`. Describe the model's declared revision and public-review
status, not an invented publication year or licensed-text edition. Open223 calls
223P an emerging/proposed standard and identifies the advisory-review snapshots:
[Open223](https://open223.info/). ASHRAE describes the purpose, scope and supporting
RDF model: [Standard 223 resources](https://data.ashrae.org/standard223/).
The precise snapshot/edition wording must be checked against the pin when the
lesson is written. No licensed standard text or clause citation is required.

## Lesson outline and evidence to embed

| Stable lesson | Standards-centred learning outcome | Worked example and figure | Turtle excerpt from emitted reference |
| --- | --- | --- | --- |
| lesson-1 | Explain what 223 models, RDF identity and statements, revision/status and conformance; distinguish the roles of Brick, REC, Haystack and BACnet. | Follow one supply-temperature reading from a label to its actual modeled measurement point. Figure: equipment, point and protocol-reference context. | The actual AHU class/label and the observed property's relationship to its connection point. |
| lesson-2 | Model Equipment, ConnectionPoint direction classes, Connection, hasMedium and paths; distinguish asserted facts from cnx, connectedTo and connectsThrough inference. | Trace coil → fan → AHU supply outlet → terminal; reverse a port direction and explain the report. Figure: orthogonal flow path with explicitly identified interfaces. | Actual hasConnectionPoint, connectsAt and hasMedium assertions plus separately labelled inferred path relations. |
| lesson-3 | Use contains for physical assemblies, hasMember for logical Systems, role assignments for functional meaning, and Zone/DomainSpace/PhysicalSpace for served spaces. | Compare physical AHU internals with the separate logical System example; place a served DomainSpace in a Zone and nested PhysicalSpaces. Figure: physical containment, logical grouping and served-space relationships. | AHU contains components; authored standard roles and served-space relations, with new plant examples clearly identified when the reference does not contain a relation. |
| lesson-4 | Author, validate and exchange a model; use templates and BuildingMOTIF; read all report severities, rule inference and unsupported/incomplete outcomes. | Follow a missing-medium finding to its actual port and repair it. Figure: source facts → inferred facts → report, without claiming checks establish installed-building truth. | A real assertion, a real inferred relation and their SHACL report resource; label application TriG metadata separately from standards-only Turtle. |
| lesson-5 | Distinguish observable/actuatable and quantifiable/enumerated properties, quantities/units, roles/aspects, setpoint/deadband links, sensors and actuators; locate observations and BACnet external references. | Specify supply temperature at the AHU supply outlet; compare the differential sensor's observation/reference points; attach a BACnet reference to the property. Figure: sensor leader to the precise connection point, with value and setpoint. | The actual hasObservationLocation connection-point IRI, property owner/medium and hasSetpoint; differential/external-reference records come from the appropriate new example. |
| lesson-6 | Explain Brick's 1.4+ alignment with 223, the pinned alignment extension, Points/hasPoint, lifted feeds and Brick-class container authoring. | Start with a Brick AHU container, compose S223 internals and compare expanded S223 with collapsed AHU → VAV → zone Brick topology. Figure: the same source resources in both representations. | A real S223 source excerpt with its separately labelled emitted Brick projection; include Points only after A17/B11 are verified. |
| lesson-7 | Read a generated operator graphic, resolve every visible value/leader to an actual resource, distinguish stale/missing/abnormal states, and understand routing as presentation. | Move the fan and inspect unchanged semantic connectivity, then inject an abnormal reading and identify the affected asset. Figure: distinct P&ID symbols, service lines and exact measurement leader. | The real graph relationships supporting the displayed values and connection identity; a drawn route is not an asserted process relationship. |
| lesson-8 | Bind APAR rules through topology, required measurements and modes; apply cited adjustable thresholds, unit conversion and persistence; distinguish healthy, fault, unknown and not-applicable. | Compare one healthy, one injected fault and one missing-prerequisite case and trace each explanation to the matched graph pattern. Figure: the matched AHU pattern beside a time window. | The actual property/location/topology facts used by the implemented rule; show the SPARQL pattern separately from asserted Turtle. |
| lesson-9 | Explain CDL/Standard 231, CXF, elementary/composite blocks and S223 Function inputs/outputs; follow a user-wired sequence across equipment. | Wire two interacting loops, bind them to actual properties, export CXF and compare the generated composite. Figure: distinct S223-editor control blocks with orthogonal signal routing. | The real Function hasInput/hasOutput and implementation-reference records from A15; identify application vocabulary/named graphs honestly. |
| lesson-10 | Use the model, control sequence and declared plant boundaries together; interpret regulation and balance results without treating them as building validation. | Perturb the achievable supply-air target, observe valve response, then reach an APAR fault case. Figure: controller/plant feedback and measured/setpoint traces. | The actual measured-property/setpoint/control binding relationships used in the run. Move solver equations and detailed numerical assumptions to model-basis.html. |

## Authoring and presentation contract

- Every lesson needs at least one real emitted-reference Turtle snippet, one
  accessible figure and one worked example. Supplemental plant/System examples
  may illustrate concepts missing from the reference, but do not replace its
  required excerpt or invent triples it does not emit.
- Extract snippets from immutable compiled graph snapshots with stable source
  resource IDs. Record the fixture/source revision, extraction query and basis.
  Prefix shortening must preserve RDF identity and asserted/inferred provenance.
- Use escaped code blocks, captions/source links, and responsive SVG figures with
  meaningful alt text. Embedded demos must use the actual Rust engine where they
  assert model behavior; a decorative mockup is not an interactive model result.
- Inline terminology links resolve stable glossary IDs, while related-lesson
  links display titles. Each question records the specific teaching section, topic,
  difficulty and reviewed source, not only a broad lesson ID.
- Describe media, constituents and mixtures in lesson-2/5; include multiple domains
  and PhysicalSpace nesting in lesson-3; teach Actuator/actuates and Controller/
  executes in lesson-5/9. Check every prefixed S223 term against the pinned file.
- Preserve one brief statement that the controls and fault rules are not
  Guideline 36 sequences. Do not turn the deferred topic into a dependency.
- Learner prose explains building modeling and applications. Source-version,
  implementation-verification and solver-internal details belong in sources,
  model basis or evidence records, not in the conceptual narrative.

## Current implementation and remaining review

The ten completed lessons, examples and interactions are reconciled with the
A12–A18 contracts and B10–B16 implementation. The
[review bundle](curriculum-review.html) includes all ten lessons, emitted-reference
excerpts, figures, worked examples and sources. Record the outline disposition
separately from each lesson's disposition, with reviewer name, relevant S223
experience, reviewed source revision and specific corrections.

C9's complete93-question review, teaching-section mappings and answer-length
checks are recorded in the [coordinator review](../verification/c9-coordinator-review.md).
C10's [automated nonauthor fresh-profile reproduction](../verification/followups/c10-independent-profile/matrix.md)
covers all ten labs and the revised affected workflows, preserving original
failures and subsequent fixes. The
[final implementation audit](../verification/followups/final-evidence-audit.md)
links actual semantic, browser, control and independent physical evidence and
states each proof's scope.

A named S223 practitioner must still review this outline and each completed
lesson for C8 acceptance. The workplan also explicitly retains C10's
independent-person lab reproduction as a human requirement. Automated ontology,
source, browser and nonauthor checks are additional evidence; they do not record
those human acceptances. No practitioner or independent-person acceptance has
been supplied.
