# A17 alignment source review

This review cross-checks the checked-in projection and preset declarations against
the pinned Brick 1.5.0 graph, its REC content, the pinned S223 ontology, and the
Brick 1.5.0 S223 mapping file. The deterministic source witness is
`scripts/check-brick-sources.py`; run it with `.venv/bin/python`. It verifies all
five manifest SHA-256s, named class definitions, preset source/target kinds and
equipment templates, declared projection targets and S223 source classes,
ancestry entries, alignment targets, and every literal Point class returned in
`points.rs`.

## Alignment decisions and stale terms

- Coil → `brick:Coil` is supported by the pinned alignment and Brick class.
  `Coil` is a valid pinned S223 class. The projector uses specialized
  `Cooling_Coil`/`Heating_Coil` when those source types are present.
- `ActuatableProperty` → `brick:Command` is upstream guidance. Projection keeps
  the command role and specializes by the observed equipment where possible.
  Observable properties become Brick Sensors; this semantic choice is an
  interpretation of the S223 property role, not a claim that the alignment file
  supplies the whole point taxonomy.
- The old alignment terms `Medium-Air`, `VFD`, and `Setpoint` are stale against
  pinned S223. The current vocabulary uses `Fluid-Air`,
  `VariableFrequencyDrive`, and the `hasSetpoint` relation; there is no S223
  `Setpoint` class. `points.rs` follows these current terms.
- The alignment's `PhysicalSpace` / `Domain-HVAC` presentation guidance is not
  used as a Brick-class mapping. Projection uses REC `Space` for physical spaces
  and REC `HVACZone` for a Zone with HVAC domain. These current REC definitions
  are bundled in full Brick 1.5.0. The `hvac-zone` preset authors S223 `Zone`
  with an HVAC domain; it does not turn the entity into a deprecated Brick
  class.
- S223 `System` maps to Brick `System`, with membership represented by REC
  `includes`. It is not projected as a Brick phased collection. Brick AHU's
  canonical class is `AHU`; `AHU` and legacy `Air_Handler_Unit` are equivalent
  to `Air_Handling_Unit` in the pinned Brick graph. Legacy authoring accepts
  `Air_Handling_Unit`/`Air_Handler_Unit` as aliases and canonicalizes them to
  the catalog's `AHU` class.
- Point ownership is lifted through property/location/owner context and emits
  `brick:hasPoint`; sensor assets are not emitted as `hasPart` targets. This is
  consistent with the Brick shape's equipment-to-equipment intent but this
  source review does not independently execute that shape.

## Follow-up verification

`verification/a17-brick-native-final.log` records nine passing native tests after
this source review. Enumerated fan commands now stay generic `Command`; speed
commands require an appropriate continuous quantity. Compatible pinned water
service subclasses preserve feeds. Source types expand through pinned S223
ancestors, so imports need not redundantly assert every superclass. The source
checker also handles rustfmt brace-wrapped match arms and checks all 25 emitted
Point class declarations. This remains native/source evidence; independent Brick
shape validation is recorded separately when complete.

## Original coverage concerns

- At the initial review, a fan `ActuatableProperty` was emitted as `Fan_Speed_Command`
  regardless of quantity or enumeration. A start/stop or enable/disable enum
  could therefore be mislabeled as speed. The follow-up above resolves that
  issue using quantity/enumeration semantics.
- `points.rs` detects exclusive air or water context, but mixed/unknown media
  fall back to generic classes. Specificity also depends on the property owner
  and the currently limited role checks (for example supply is checked on raw
  owners). Mixed media and nested or conflicting ownership deserve explicit
  projection cases before claiming comprehensive point mapping.
- The source witness proves declarations and stated ancestry are supported by
  the pinned graphs. It does not prove all useful mappings are present, resolve
  every ambiguous subclass combination, validate emitted Turtle against Brick
  shapes, validate the equipment-to-equipment relationship constraints, or
  establish independent A17 acceptance. Live/shape and canonical-query
  acceptance remain outside this review.

## HVAC domain marker regression

The authored REC HVACZone preset now requires the actual S223 HVAC domain in
both project validation and RDF-only projection. An imported lighting Zone with
an HVACZone marker remains REC Zone and receives InvalidBrickPreset; source
identity is preserved. `verification/a17-domain-native.log` records all ten Brick
projection tests and all six authoring/migration tests passing. This closes the
marker-specific mismatch; it does not establish comprehensive mapping coverage.
