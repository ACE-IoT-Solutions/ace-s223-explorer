# A12 semantic schema and graph boundary

Schema and emission contract; consumers must use the generated TypeScript types.
Current implementation evidence and remaining acceptance gates are tracked in
`verification/followups/requirements.json`.

`pid-project-v1` retains `Port.role` as inlet/outlet/bidirectional direction for
legacy compatibility. `Port.semanticRole?: string` is an S223 `Role-*` local name
(current air roles: `Role-OutdoorAirIntake`, `Role-Supply`, `Role-Return`,
`Role-Exhaust`, `Role-Relief`). Legacy `boundaryRole` loads and migrates to this
field, but is no longer emitted as an application literal. `Port.isBoundary?: bool`
declares an unconnected interface of the model-fragment System; a connected or
interior port is not a boundary merely because it has a semantic role. Explicit
System boundary endpoint arrays follow the same unconnected-member rule.

`Property.setpoint?: string` and `Property.deadband?: string` reference other
property ids. These compile to `hasSetpoint` and `hasDeadband`, respectively,
and require commensurate pinned quantity kinds and convertible units, rather
than identical quantity-kind identifiers. Setpoint values and deadbands remain
properties rather than numbers embedded in the relation.

Default Turtle contains the S223 model, QUDT metadata and structured S231
implementation, connector and parameter facts. Application
metadata, including source JSON, layout/template/binding hints, lives in the
`urn:ace:s223-portal:application` named graph and is preserved by TriG dataset
export/import. Default graph validation excludes that graph. Graph-only
generators must not recover their semantics by deserializing `sourceProject`.

Water medium keys are `water`, `chilled-water` and `hot-water`; emitted medium
IRIs distinguish `Fluid-Water`, `Water-ChilledWater`, `Water-HotWater`. Templates
`cooling-coil` and `heating-coil` specialize legacy `water-coil`. Physics reports
unsupported equipment/services explicitly and never infers support from catalog
availability.

A16 adds optional `Property.aspects: string[] | null`, validated against the
pinned `EnumerationKind` hierarchy and emitted as standard `hasAspect`, as the
pinned Property shape permits. It is not restricted to `EnumerationKind-Aspect`.
Graph projection retains exact aspect IRIs. `Aspect-OperatingStatus` enables an
authorable fan-running proof; the enum's actual hierarchy is used, rather than
an invented `Aspect` superclass. See [APAR contract](apar.md) for signal binding,
mode prerequisites and the separate applicability/data-state result fields.

## A20 explicit interfaces and roles

`Equipment.roles?:string[]` carries actual pinned EnumerationKind-Role values.
`Port.pairedWith?:string` names one compatible same-owner CP;
`Port.isOptional?:boolean` explicitly authors hasOptionalConnectionPoint.
All three survive graph projection. Native recipe creation explicitly authors required equipment roles and actual
heat-exchanger CP pairs. The compiler emits authored data only; clearing a field
cannot silently restore a catalog default. Author overrides cannot create two
partners for one CP. No optional qualifier is inferred from missing connections.

Port direction and semantic roles remain separate. Any pinned role is permitted
on a compatible modeled CP; the thermal air-role adapter ignores non-air ports.
Pure media accept pinned ancestor/descendant relationships (generic Water with
ChilledWater), while sibling HotWater/ChilledWater remains incompatible. Mixture
composition equivalence is not guessed by this helper. Setpoint and deadband links require commensurate pinned quantity-kind dimension
vectors and QUDT units. This does not introduce implicit control-port conversion.
Property aspects accept any EnumerationKind as required by the pinned Property
shape, including Binary-Position.

The native top-level Equipment fragment recipe explicitly declares its exposed
ports as model-System boundaries. Connecting, containing or mapping those ports
clears incompatible boundary qualifiers. This is recipe behavior, not a universal
inference for imported models. DomainSpace is not an Equipment/System member and
receives no fabricated boundary or optional flags. Availability must be established
by the actual native recipe's independent one-equipment oracle proof.

Unknown rdf:type names inside the S223 namespace fail an explicit vocabulary
preflight using pinned Class/AbstractClass declarations. This unsupported-input
diagnostic is separate from official SHACL findings. Extension classes in other
namespaces remain available to RDF consumers.
