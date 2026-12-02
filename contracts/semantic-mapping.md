# Editor semantics and official vocabulary

The pinned ASHRAE ontology defines `s223:Function`. It does not define the names `s223:FunctionBlock`, `s223:hasFunctionBlock` or `s223:hasImplementation`. “Function block” is an editor term. Compilation types these editor records as `s223:Function` and emits `s223:hasInput` / `s223:hasOutput` to the bound S223 properties, according to the implementation interface in `s223-model`.

The current application implementation `urn:ace:s223-cdl:SupplyAirTemperatureControl` has input ports `u_s` (temperature setpoint), `u_m` (measured temperature) and output `y` (cooling valve command). It is an educational implementation; it carries no G36 sequence conformance claim. The CDL generator owns its executable lowering and its published-CDL dependency provenance.

Implementation and connector labels are application metadata under `urn:ace:s223-portal:`:

| Term | Meaning |
| --- | --- |
| `implementationClass` | Function to the application implementation IRI |
| `hostedBy` | Function to equipment used for editor placement |
| `hasBinding` | Function to a connector-binding resource |
| `boundProperty` | Binding resource to the S223 property |
| `portName` | Binding connector name literal |
| `direction` | Binding input/output literal |

Binding resources use a disjoint `urn:pid:{projectId}:binding:{blockId}:{portName}` domain. None of these application terms are asserted as official S223 vocabulary. Equipment hosting is not falsely represented as `s223:executes`, which is a relation from a Controller rather than arbitrary AHU equipment.

Quantitative properties preserve `qudt:hasQuantityKind`, `qudt:hasUnit` and optional finite typed `xsd:double` `s223:hasValue`. Observed and output properties receive `QuantifiableObservableProperty` / `QuantifiableActuatableProperty` types; other numeric properties use `QuantifiableProperty`. This improves graph fidelity but does not itself prove full SHACL conformance.

The editor document remains authoritative for presentation layout and Brick grouping. Generation must query the compiled RDF graph for domain identity/topology/bindings and may use the project only for presentation hints, source ID correlation and explicit simulation assumptions.

Hierarchy uses official `contains` and child-to-parent CP `mapsTo`; internal Junctions remain
Connectables, never mislabeled Equipment, while being contained for assembly-boundary validation.
AHU water ports expose the contained coil to the external water loop. Only actual equipment is
listed as System equipment membership. PhysicalSpace `encloses` its declared HVAC DomainSpace.
The application `airBoundaryRole` records outdoor/return/supply/exhaust boundary assumptions.

The observation descriptor is `app:ObservationBinding` with `sensorEquipment`, `observedProperty`
and `outputProperty`; the physical sensor carries `s223:observes` and `hasObservationLocation`.
No sensor ownership is fabricated for an AHU-owned temperature. Output actuation requires a
catalog actuation purpose and actual matching equipment owner before emitting
`s223:actuatedByProperty`. `app:equipmentTemplate` is explicit declaration evidence for optional
presentation refinements. `app:sourceProject` enables lossless editor recovery only when the entire
imported RDF graph can be reproduced; arbitrary or modified RDF is preserved read-only.
