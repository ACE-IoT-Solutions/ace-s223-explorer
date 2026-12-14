# Editor semantics and official vocabulary

The pinned ASHRAE ontology defines `s223:Function`. It does not define the names `s223:FunctionBlock`, `s223:hasFunctionBlock` or `s223:hasImplementation`. “Function block” is an editor term. Compilation types these editor records as `s223:Function` and emits `s223:hasInput` / `s223:hasOutput` to the bound S223 properties, according to the implementation interface in `s223-model`.

The legacy application implementation `urn:ace:s223-cdl:SupplyAirTemperatureControl` has input ports `u_s` (temperature setpoint), `u_m` (measured temperature) and output `y` (cooling valve command). It is an educational implementation; it carries no G36 sequence conformance claim. The CDL generator owns its executable lowering and its published-CDL dependency provenance.

Standard core implementations additionally type the Function with its actual S231
class. Structured S231 Parameter and connector records remain in the default
graph. The documented RDF binding profile in control-graph-a15.md connects those
connectors to actual S223 Properties. Removing the entire app graph preserves
execution and exact exported Document identity for all four authored sequences.
Lossless editor metadata remains under `urn:ace:s223-portal:`:

| Term | Meaning |
| --- | --- |
| `implementationClass` | Function to the application implementation IRI |
| `hostedBy` | Function to its equipment or logical System host |
| `hasBinding` | Function to a connector-binding resource |
| `boundProperty` | Binding resource to the S223 property |
| `portName` | Binding connector name literal |
| `direction` | Binding input/output literal |

Binding resources use a disjoint `urn:pid:{projectId}:binding:{blockId}:{portName}` domain. None of these application terms are asserted as official S223 vocabulary. Hosting is application metadata; `s223:executes` relates a Controller to a Function.

Quantitative properties preserve `qudt:hasQuantityKind`, `qudt:hasUnit` and optional finite typed `xsd:double` `s223:hasValue`. Observed and output properties receive `QuantifiableObservableProperty` / `QuantifiableActuatableProperty` types; other numeric properties use `QuantifiableProperty`. This improves graph fidelity but does not itself prove full SHACL conformance.

The editor document retains its authored positions and undo state. Generated
mechanical diagrams independently derive their topology and placement from RDF,
ignoring editor coordinates/routes and sourceProject JSON. Brick is projected
from semantic graph identity/relations. Explicit simulation assumptions are a
separate request input; presentation data never supplies physical semantics.

Logical hierarchy uses `s223:System` and `s223:hasMember` for Equipment, Junctions,
and nested Systems. `hasBoundaryConnectionPoint` references actual member ports,
including ports reached through nested membership. A System does not own fabricated
connection points. Its control Functions may use an application host association,
and its properties retain the System as their actual owner.

The default AHU is physical `s223:AirHandlingUnit` Equipment with `contains`
components and child-to-parent connection-point `mapsTo`. Physical frames derive
from those containment facts; no logical System is synthesized for display.
The optional `app:assemblyEquipment` association remains application metadata for
legacy logical group documents. Internal Junctions remain Connectables.
PhysicalSpace `encloses` its declared HVAC DomainSpace.
For Brick 1.5 graph projection, keep the logical S223 `Zone` distinct from its
service-area `DomainSpace`: map an HVAC DomainSpace to `rec:HVACZone` and a
logical S223 Zone to generic `rec:Zone`. This follows the pinned definitions:
S223 calls a DomainSpace a domain-affected portion of a PhysicalSpace that may
be only part of it or overlap another domain ([`223p.ttl`](../ontology/223p.ttl#L6380-L6395));
S223 defines Zone as a logical grouping of DomainSpaces ([`223p.ttl`](../ontology/223p.ttl#L7990-L8021)).
The Brick 1.5 interpretation rule maps HVAC DomainSpace to deprecated
`brick:HVAC_Zone` ([`brick_extension_interpret_223-1.5.0.shapes.ttl`](../ontology/brick/brick_extension_interpret_223-1.5.0.shapes.ttl#L67-L87)),
whose pinned replacement is `rec:HVACZone` ([`Brick-1.5.0.ttl`](../ontology/brick/Brick-1.5.0.ttl#L9762-L9785));
the S223 Zone remains the generic REC Zone because it is the logical grouping.

Physical `contains` and `encloses` project to REC `hasPart` plus the exact
inverse `isPartOf`; logical Zone membership projects to `rec:includes`, never a
second spatial parent. REC Space constrains `isPartOf` to one parent
([`Brick-1.5.0.ttl`](../ontology/brick/Brick-1.5.0.ttl#L2182-L2196)). Both
`rec:Zone` and `rec:HVACZone` are subclasses of `rec:Architecture`, which the
pinned Brick Equipment `feeds` and Point `isPointOf` shapes accept as a spatial
target ([`Brick-1.5.0.ttl`](../ontology/brick/Brick-1.5.0.ttl#L1194-L1197),
[`Brick-1.5.0.ttl`](../ontology/brick/Brick-1.5.0.ttl#L52644-L52649),
[`Brick-1.5.0.ttl`](../ontology/brick/Brick-1.5.0.ttl#L6099-L6101)). Generic
`rec:Space` alone does not satisfy those target alternatives; the prior pinned
validation recorded `feeds` and `isPointOf` violations for that mapping
([TopBraid report](../verification/followups/brick-spatial-fixed/chilled-water-plant/topbraid/report.ttl),
[Jena report](../verification/followups/brick-spatial-fixed/chilled-water-plant/jena/report.ttl)).
Projection keeps the original source IRIs on entities and relationships and
does not assert equivalence between a Zone and its DomainSpace.

Actual CP hasRole records outdoor/return/supply/exhaust classifications independently
of inlet/outlet direction. Only air roles feed the thermal air-boundary adapter.

The observation descriptor is `app:ObservationBinding` with `sensorEquipment`, `observedProperty`
and `outputProperty`; the physical sensor carries `s223:observes` and `hasObservationLocation`.
The reference supply temperature belongs to the actual AHU supply-air-out CP,
which is also the Sensor hasObservationLocation. Containment is independent. Output actuation requires a
catalog actuation purpose and actual matching equipment owner before emitting
`s223:actuatedByProperty`. `app:equipmentTemplate` is explicit declaration evidence for optional
presentation refinements. `app:sourceProject` is a lossless recovery fast path only when the entire
imported dataset is reproduced. Without it, supported S223 records are projected
into an editable document with `rdfSource`: original TriG, reversible source IRIs
and a compiler baseline. Compilation applies only represented-statement changes
to that retained dataset; unfamiliar assertions and named graphs survive. A graph
with no represented S223 content, or ambiguous scalar model facts, remains read-only
with an explicit diagnostic. Imported conformance findings are not erased by editing.


## Third-pass semantic corrections

A connection resolves its service from both compatible endpoints, retaining the
more specific subclass such as Water-HotWater through a generic Fluid-Water valve.
Measured setpoint links emit Aspect-Setpoint on their target properties. ofSubstance
is explicit authored constituent/particulate metadata; it is not guessed from a
concentration label. Generated internal control signals have a source host owner
but are not Brick telemetry Points. External S231 connector bindings use separate
RDF Statement resources reifying the actual Function/Property assertion; connectors
are never typed rdf:Statement. The RDF binding profile survives plain Turtle.

Brick projection chooses one supported physical Point owner and reports ambiguity
instead of creating multiple hasPoint owners. Fan/occupancy statuses and setpoint
aspects participate in classification. Physical location produces hasLocation where
its mapped space exists. Brick export requires complete applicable S223 evaluation
without Violations; Warning/Info findings and all-severity conforms remain unchanged.

Flexible Brick view groups are application metadata with exact source memberships.
Choosing RTU or another pinned presentation class does not create S223 Equipment,
contains, hasMember or measurement facts. Optional package presets are separate,
explicit semantic-authoring actions, with concrete children and mapped interfaces.
