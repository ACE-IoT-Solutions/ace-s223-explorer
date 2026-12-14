# Generated artifact contracts

Authoritative graph entry points derive their semantic records from the inferred
RDF dataset, without deserializing embedded `sourceProject` JSON. Labels, ownership,
topology and bindings come from RDF. The generated P&ID also derives its layout
independently: editor coordinates and authored waypoints are ignored by both
`generate_graph` and the two-argument graphics compatibility entry point.
Standalone graph generation retains semantic findings while producing the artifacts
whose prerequisites exist; simulation requires a complete applicable report without
violation findings. Diagnostics use `pid_model::Diagnostic` (`code`, lowercase
`severity`, `message`, `targets`, optional producing `layer`). JSON structs derive serde and TS-RS; generated arrays are stable.

## Brick projection (`brick-view`)

`generate_graph(graph) -> Result<BrickArtifact, Vec<Diagnostic>>` reads RDF only.
The compatibility `generate(graph, project)` ignores the project argument.
The artifact contains actual source-IRI `entities`, `containers`, `points`,
`relationships` with supporting source IRIs, separate `leafFlows` and
`aggregateFlows`, `turtle`, and diagnostics. Each flow carries source and target
resource IDs, an actual S223 `mediumIri` and path evidence.
Properties become Sensor/Setpoint/Command/Parameter Points according to their
S223 types, quantities, media, roles and incoming `hasSetpoint` relations. Exact
observation CPs, units, source identity and physical owners are retained. Physical
Sensor resources do not become `hasPart` targets; their properties become Points.
System collections cannot own `hasPoint`. Junction-port observations lift to
their containing equipment. An Actuator's `actuatedByProperty` follows its
`actuates` target when that target is mapped physical equipment.

Mapped Equipment-to-Equipment containment uses `brick:hasPart`; logical System
membership uses `rec:includes`. Physical spatial enclosure uses `rec:hasPart`
with `rec:isPartOf`; an explicit S223 Zone groups its domain spaces with
`rec:includes`, preserving each space's single physical parent. An HVAC
DomainSpace retains its source resource as REC HVACZone, following the pinned
Brick S223 interpretation and replacement class. A logical S223 Zone retains
its separate source resource as generic REC Zone; it does not become another
HVACZone for the same service area. Current REC definitions are bundled with the full pinned
Brick 1.5.0 release. These are declared projection choices, not class equivalences.
A generic SingleDuctTerminal stays `brick:Terminal_Unit`; a contained Damper
or explicit authored VAV recipe provides the VAV refinement. The application
template marker is unnecessary. Authored HVACZone markers require HVAC domain.
Specific Point classes require matching source semantics: chilled-water inlet or
outlet observation points distinguish entering/leaving temperatures, a mixed-air
measurement requires an outlet of a Junction with multiple air inlets, and a
dimensionless valve actuation maps to Valve_Position_Command. Explicit asserted
Brick Point types, such as Enable_Command, are preserved only when declared by
the pinned class graph and compatible with the S223 property role. An ambiguous
Boolean alone does not establish an enable command.

Directed two-endpoint medium paths lift through complete mapsTo alias groups and
Junctions, including Junction ports mapped to assembly boundaries. `leafFlows`
retains internal equipment adjacency; `aggregateFlows` lifts Equipment through
physical containment. The default `relationships` and Turtle assert aggregate
`brick:feeds`, avoiding a mixture of both scales in one graph. Equipment receives
`brick:hasSubstance` from its declared connection-point media; the flow metadata
retains the specific medium on each path. These flows are adjacency, not a
transitive closure. Return-air paths follow their actual outlet/inlet direction,
including space-to-return-equipment paths. Incompatible/ambiguous media or
directions produce diagnostics. Opposite aggregate aliases in circulation loops
are omitted with a warning because Brick feeds is asymmetric; the full leaf
topology remains in `leafFlows`.

Flexible presentation groups accept pinned Brick/REC container classes independently
of nine optional semantic recipes. Their metadata records exact arbitrary S223
source members with app:hasPresentationMember, without fabricating physical
hasPart/contains or logical hasMember relationships. Their container records carry
presentationOnly=true. Actual class-specific presets remain explicit semantic
commands and now populate basic AHU, boiler/chiller water-circuit, cooling-tower,
VAV/FCU and zone contents rather than creating invalid empty shells.

Nine pinned authoring recipes create actual S223 Equipment/System/Zone entities,
not parallel assets. Legacy broad presentation groups adopt a unique existing
matching asset and archive their original membership without changing physical
containment. Unsupported, ambiguous and cyclic assignments fail atomically.
Unknown class IRIs differ from known pinned classes without an authoring recipe.
The deterministic class/ancestry index is checked against the pinned Brick/REC
graphs. Equipment preset creation uses catalog roles and paired ports and
explicitly marks exposed top-level ports as fragment boundaries; physical
containment clears that boundary status. Composition drafts may still require
components before SHACL conformance; recipe existence alone is not a complete
instance-conformance claim.
Independent Brick/REC validation and canonical AHU-to-VAV-to-zone query evidence
is under `verification/followups/brick-projects/`; the deliberately invalid
Equipment-to-Point control is retained separately. Final release evidence must
be refreshed after the source freeze.

## Graphics (`s223-graphics`)

`generate_graph(graph, compatibility_hints)` independently derives semantic
records, hierarchical physical-assembly packing, flow order, engineering marks,
exact connection-point anchors and orthogonal routes from RDF. The compatibility
hints are ignored; moving an editor node or editing its route vertices does not
rearrange the generated P&ID. Shared geometry-only routing is reused without
sharing editor card geometry or positions. Logical-System edge cases remain
under the expanded acceptance tests; no complete imported-System rendering claim
is made by the current checkpoint.

`Scene` contains `width`, `height`, graph-derived `groups`, `symbols` (`id`, S223
`kind`, `label`, `x`, `y`), `lines` (`id`, `from`, `to`, exact optional source/target
ConnectionPoint IDs, `mediumIri`, and path vertices), `bindings` (`propertyId`,
`symbolId`, exact `locationId`, `label`, `unitIri`) and diagnostics. Separate
physical assemblies must not overlap; nested frames retain actual containment.
Air interfaces align with mapped leaf ports; hydronic interfaces use the bottom
of an assembly. Coil air and water terminals are distinct.

Property ownership and Sensor `observes` bindings are separate. Generated SVG
measurement leaders resolve the actual observation CP or connection route and
retain its original resource identifier. Missing/ambiguous locations diagnose
instead of becoming guessed equipment points. `to_svg` emits independent
engineering marks and escaped XML, rather than editor cards. Native and actual
WASM reference-layout evidence is under `verification/followups/`.

## Fault detection (`s223-fdd`)

`generate_graph(graph)` returns graph-matched APAR instances with explicit missing
or ambiguous channel diagnostics. It does not automatically generate the old8°C
threshold. That teaching rule requires an explicit Rust
`generate_instructional_graph` call and a CoolingCoil; the generic threshold
evaluator remains available for explicitly supplied rules.

`RuleSet.aparInstances`, `apar_catalog()` and `evaluate_apar(...)` expose all28
cited APAR expressions, mode/fan/occupied gates, EWMA, true elapsed persistence,
commissioned parameters and separate applicability/data states. Matching follows
actual water-valve/coil paths and Function dataflow, without requiring a canned
controller implementation. More-specific physical or nested logical handlers
prevent duplicate instances from a broad enclosing System. Exact supply CPs and
property identities are retained.

Physical traces include actual Temperature observations independently of whether
a controller consumes them, plus explicitly authored Boolean operating proofs.
Known Boolean families share one pinned mapping; normalized0/1 series do not
assert fake quantitative RDF properties. The shipped instrumented AHU has all ten graph-bound channels and official
zero-findings semantics. All 28 rules have real physical healthy/fault witnesses,
including declared damper/fan mechanisms and unstable versus commissioned
feedback for rule 28. Actual WASM657040 reproduces all 56 complete native traces
and rule outcomes (`verification/followups/protocol5-apar-physical-wasm/`).
These are bounded modeled scenarios, not commissioning or building-fault proof.
Later DTO/rendering changes require a matching native/WASM replay; final release
and human acceptance gates remain separate.
See [APAR contract](apar.md) and ontology/fdd/sources.json for exact source pins.

## Standalone RDF API

`generate_from_graph(turtle_or_trig, layout_hints_json)` generates supported artifacts
from third-party S223. Graphics always uses independent automatic layout; the
second compatibility argument cannot supply editor positions or route hints.
`simulate_from_graph(turtle_or_trig, request_json)` uses the same graph facts and
explicit physical inputs. `s223-cli generate-graph` and `simulate-graph` expose them
natively. Internal adapter identifiers are bijective and artifact RDF identifiers
are restored to the original source IRIs or scoped blank nodes. Unknown function
implementations and missing observations produce prerequisite diagnostics.

Brick container presentation retains the actual named-graph `app:projectRoot`
marker as `projectRoot`. The generated bookkeeping System stays transparent in
the collapsed diagram; physical AHU/VAV containers retain their own identities.

## Requirement and context evidence

Requested-layer workspace generation marks unevaluated consumers with `pending: true`.
Their empty records are not coverage or absence-of-use findings. Native dependencies
are evaluated with the requested consumer, and later requests accumulate actual
results for the same exact dataset. Full generation and baseline stages finish all
consumers. Deletion impact requires the full consumer set.

Each layer manifest reports distinct model `coverage.required` resources and
`coverage.missing` reasons keyed to existing source resources. Coverage counts
requirements, independently of the number of emitted implementation blocks or
diagnostic messages. Control's external point reads remain in `consumed`;
internal Function resources are exposed separately in `implementation`.
`guideline36` is an independent source-generation manifest; its AHU fault
analysis remains part of `analytics`.

A physical run's `SimulationEnvelope.manifest` describes its actual submitted
request and native initial admission, including the resolved network and fluid
property constants. It does not guarantee later numerical success; runtime
failures are added to the same report. Default generated manifests describe the
declared default context before a caller supplies a run request. Optional
model-keyed mixing defaults use actual executed outdoor Damper command bindings,
with a zero curve intercept; an explicit flow/duct/mixing request wins. A
commanded mixing adapter does not consume the fixed-flow outdoor fraction.

On-demand generation stages contain actual artifact snapshots in `artifacts`,
as well as coverage and source-resource deltas. Each context stage advances its
own layer; later presentation/RDF stages reconcile their real changes. The last
stage's coverage matches the current manifests, and Brick does not receive
credit for unrelated control parameters.

A missing retained measurement may include `observationRecipe`, using the native
editor's typed atomic `ObservationRecipe`. It identifies the existing Property
and its real observation location by source IRI, with quantity/unit/enumeration
and a pinned compatible Sensor class. It is absent when those facts do not
establish a repair or the Property is already observed. Applying `Observe`
preserves the original Property and `hasSetpoint`; its Sensor-owned reading alias
is a separate Property with `hasInternalReference` to the retained measurement.

Full-source APAR minimums use `AparInstance.parameterBindings` and
`usesRuntimeParameters`, backed by named `APP.runtimeParameterFor` and
`APP.runtimeParameterOwner` associations emitted from source output roles.
Aligned source position and flow series replace fixed commissioning minimums;
minimum outdoor fraction is required outdoor flow / actual positive supply
flow. Missing declared runtime inputs never fall back to static copies.
`evaluate_apar_from_graph` treats supplied instances as exact handler/location
selections, rebuilding all actual bindings/model values from current RDF.
