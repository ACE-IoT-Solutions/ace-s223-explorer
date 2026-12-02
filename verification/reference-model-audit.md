# Reference RDF semantic audit

This is a source-and-graph audit, not a full SHACL conformance result. It checked the pinned
`ontology/223p.ttl` definitions and the compiled reference graph. The ontology pin records the source
commit, official Turtle URL, checksum, and the live-byte comparison limitation in
`ontology/PROVENANCE.md`.

## Checked semantics

The following triples and graph views are exercised by `crates/pid-model/src/semantic_tests.rs`
and the compiler tests:

- The project emits an `AirHandlingUnit` with air inlets and an air outlet, two contained dampers
  with same-direction `mapsTo` points, air `Junction`, and the actual AHU/duct/coil/fan/VAV/space
  connections. `s223:AirHandlingUnit` requires at least one `Fluid-Air` inlet and outlet. `Junction`
  is a `Connectable`, not `Equipment`; the app-only `hostedBy` annotation does not claim official
  S223 containment. The graph typed view reads 10 Equipment, one Junction, one DomainSpace, and 11
  connections.
- Connection point RDF types follow the declared inlet/outlet roles, `hasMedium` uses
  `Fluid-Air`/`Fluid-Water`, and each connection is a `Duct` or `Pipe` (both subclasses of
  `s223:Connection`) with two `connectsAt`/`cnx` endpoints. The source graph carries `mapsTo` from
  child points to same-medium, same-direction parent points. These are graph assertions, not a
  claim that the project validator implements all official shapes.
- The DomainSpace has one `hasDomain` value, is linked through its project PhysicalSpace by
  `encloses`, and exposes its graph connection points. `DomainSpace` is not an S223 `Zone`.
- The physical temperature sensor equipment is typed `TemperatureSensor`, observes the
  `QuantifiableObservableProperty`, and has the AHU as its observation location. This matches the
  pinned definitions: `TemperatureSensor` observes a temperature property;
  `hasObservationLocation` points to a `Connectable`, `Connection`, or `ConnectionPoint`. The
  `ObservationBinding` record is in the application namespace; no S223 `Sensor hasProperty` triple
  is fabricated.
- The supply-temperature property carries QUDT `Temperature` and `DEG_C`; the setpoint has a typed
  `xsd:double` value. The FDD generator verifies these graph assertions before binding its
  instructional rule.

Relevant pinned definitions include `AirHandlingUnit` (around line 423), `TemperatureSensor` (2660),
`DomainSpace` (6380), `PhysicalSpace` (6605), `Junction` (7046), `hasObservationLocation` (7459),
`connectsAt` (7752), `mapsTo` (8205), `contains` (8740), `observes` (9009), `ConnectionPoint` (9072),
`OutletConnectionPoint` (9718), `InletConnectionPoint` (9984), and `hasMedium` (10049).

## Remaining S223 gaps or interpretation limits

- `s223:SingleDuctTerminal` requires at least one contained `s223:Damper` (pinned shape near line
  2550). The first reference fixture missed this requirement. The coordinator added
  `vav-damper`, modeled it as an actual contained `Damper`, and maps its same-direction inlet/outlet
  points to the VAV ports. `semantic_tests::single_duct_terminal_has_actual_internal_damper_and_valid_port_mapping`
  verifies these graph assertions. This closes that known gap at the triple level; the complete
  official SHACL report remains required.
- `Fluid-Air` and `Fluid-Water` are both subclasses of `Mix-Fluid` in the pinned ontology. The
  reference coil's four points (one air/water inlet and outlet each) appear to fit the coil's pattern
  1 shape through those superclass declarations. No coil mismatch is concluded here, but the full
  SHACL result still needs to verify the relevant entailment/shape behavior.
- The editor `Zone` record compiles as an S223 `PhysicalSpace` that `encloses` a `DomainSpace`; no
  S223 `Zone` node or `hasDomainSpace` relation is emitted. That is a deliberate room-plus-service
  domain representation, but consumers must not mistake the editor's `Zone` name for an official
  S223 `Zone` instance.
- The mixer Junction uses an application-only `hostedBy` link because S223 `contains` applies to
  Equipment and Junction is not Equipment. The reference System does not `hasMember` the Junction;
  S223 allows Junction membership, so this is an optional grouping omission rather than a false
  S223 containment triple.
- `brick-view` classifies and queries graph resources but does not run the pinned S223 SHACL shapes.
  The checks above show selected assertions and shape prerequisites only. Full conformance remains
  unproven until the workspace's official-shapes validation is run and its report recorded.

## Brick mapping audit

`brick-view` maps graph classes and application assertions. Its test loads the pinned official Brick
1.5.0 `Brick-only.ttl` and verifies Brick class/property declarations plus the exact REC replacement
IRIs referenced by Brick deprecation metadata. This proves the pinned source's terms and
recommendations, not class equivalence, SHACL model validity, or an approved crosswalk.

- `AirHandlingUnit`→`brick:AHU` is backed by Brick's alias of `brick:Air_Handling_Unit`; Fan,
  Damper, Filter, Pump, Temperature_Sensor, Valve, and Heat_Exchanger are plausible broad category
  projections. `TwoWayValve`→`Valve` and `Coil`→`Heat_Exchanger` are intentionally broader target
  categories.
- `SingleDuctTerminal` maps to Brick `Terminal_Unit` unless the compiled graph has the explicit
  application literal `equipmentTemplate "vav-terminal"`; only then does the view refine it to
  `brick:VAV`. This uses editor template provenance, not an inference from S223 class semantics.
  A graph mutation test removes that literal and verifies the result becomes `Terminal_Unit`.
- `PhysicalSpace` maps to generic `rec:Space`, following Brick 1.5.0's exact `brick:isReplacedBy`
  recommendation for deprecated `brick:Space`. A `DomainSpace` maps to `rec:HVACZone` only when its
  graph `hasDomain` is `s223:Domain-HVAC`, following Brick 1.5.0's exact replacement for deprecated
  `brick:HVAC_Zone`; other domains are unsupported. These mappings follow Brick's recommendation
  links in the pinned source and do not establish a normative S223/REC alignment.
- S223 `contains`→Brick `hasPart` is a broad part presentation. PhysicalSpace `encloses` DomainSpace
  projects to REC `includes`, following the predicate used by the pinned Brick source for spatial
  containment. This remains a presentation approximation; no formal predicate equivalence is
  asserted. `mapsTo` resolves child-port owners before deriving Brick `feeds`, with source
  connection/port IRIs retained as evidence.
- Feed relationships are emitted only when both resolved endpoint owners map to Brick classes.
  Junction is currently unsupported, so the Brick artifact omits the two streams entering/leaving
  the mixer and does not infer damper→filter feeds through it. It reports an
  `UnsupportedBrickMapping` diagnostic for the Junction. The Brick view is therefore a useful
  derived subset, not a complete topology projection.

## Verification evidence

`cargo test -p pid-model -p s223-model -p brick-view -p s223-graphics -p s223-fdd` passed after the VAV damper update: 28 unit
tests across these crates. The relevant tests assert emitted IRIs and graph query results; they do not
invoke the official SHACL validator. WASM compile evidence for A5–A7 is recorded in
`verification/presentation-fdd.md`.
