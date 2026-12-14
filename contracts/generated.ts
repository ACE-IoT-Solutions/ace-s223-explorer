// Generated from Rust by cargo run -p pid-model --bin export-types.
// Do not edit; run with -- --check to detect contract drift.

export type Severity = "error" | "warning" | "info";

export type ImportResult = {
/**
 * Exact editable source document when its graph can be recovered without dropping semantics.
 */
project: ProjectDocument | null,
/**
 * Normalized imported RDF, including all input graph triples; absent on parse failure.
 */
turtle: string | null,
/**
 * Complete TriG dataset, retaining named application metadata.
 */
dataset?: string | null,
/**
 * Information about preservation, unsupported editing, or parse failures.
 */
diagnostics: Array<Diagnostic>, };

export type Diagnostic = {
/**
 * Native producing layer; absent only for shared model validation.
 */
layer?: string,
/**
 * Stable machine code.
 */
code: string,
/**
 * Severity.
 */
severity: Severity,
/**
 * Display message.
 */
message: string,
/**
 * Editor ids to focus.
 */
targets: Array<string>, };

export type ProjectDocument = {
/**
 * Source-generated control provenance and detach state.
 */
generatedControls?: Array<GeneratedControlSource> | null,
/**
 * Uses of shared values stored once as actual S223 Properties.
 */
designValues?: Array<DesignValueBinding> | null,
/**
 * Version tag.
 */
schema: string,
/**
 * Project metadata.
 */
project: ProjectMeta,
/**
 * Imported RDF dataset, reversible identifiers and represented baseline.
 */
rdfSource?: RdfSource | null,
/**
 * Equipment instances, ordered by id on export.
 */
equipment: Array<Equipment>,
/**
 * Directed physical connections.
 */
connections: Array<Connection>,
/**
 * Served zones.
 */
zones: Array<Zone>,
/**
 * Semantic properties.
 */
properties: Array<Property>,
/**
 * Sensor observation bindings.
 */
sensors: Array<Sensor>,
/**
 * Function blocks and property bindings.
 */
functionBlocks: Array<FunctionBlock>,
/**
 * Typed block-to-block signal edges; separate from physical Connections.
 */
functionWires?: Array<FunctionWire> | null,
/**
 * Flexible presentation-only Brick groups; never S223 containment or membership.
 */
brickGroups?: Array<BrickGroup> | null,
/**
 * Legacy Brick presentation containers.
 */
brickContainers: Array<BrickContainer>,
/**
 * Archived pre-semantic Brick grouping provenance; never an active container.
 */
legacyBrickGroups?: Array<BrickContainer> | null,
/**
 * Semantic Zones grouping DomainSpaces; distinct from physical space records.
 */
semanticZones?: Array<SemanticZone> | null,
/**
 * Optional logical S223 systems; omitted to preserve legacy graph behavior.
 */
systems?: Array<System>, };

export type DesignValueBinding = {
/**
 * Existing S223 Property identifier, carrying the value, quantity kind and unit.
 */
property: string,
/**
 * Exact context keys or sequence-class-IRI#parameter names; these carry no numeric copies.
 */
keys: Array<string>, };

export type GeneratedControlSource = {
/**
 * Actual Equipment/System resource IRI selecting this control.
 */
owner: string,
/**
 * Exact source sequence identifiers.
 */
sequenceIds: Array<string>,
/**
 * SHA256 of the pinned source release/import provenance.
 */
sourceHash: string,
/**
 * Exact source-root input Property IRIs, including topology-aggregated requests.
 */
inputProperties: { [key in string]?: string },
/**
 * Exact generated source output Property IRIs, keyed by sequenceId.port.
 */
outputProperties: { [key in string]?: string },
/**
 * Generated elementary Function identifiers in this editor project.
 */
functionIds: Array<string>,
/**
 * Generated signal Property identifiers, excluding existing model observations/commands.
 */
propertyIds: Array<string>,
/**
 * Generated wires owned by the expansion.
 */
wireIds: Array<string>,
/**
 * Fingerprint of source model/configuration/design facts used for generation.
 */
modelFingerprint: string,
/**
 * Detached source remains ordinary authored control and is not regenerated.
 */
detached: boolean,
/**
 * Generation intent remains active while required model facts are missing.
 */
suspended?: boolean,
/**
 * Persistent named prerequisites; stale generated Functions never execute while suspended.
 */
suspensionDiagnostics?: Array<Diagnostic>, };

export type NumericDesignValue = {
/**
 * Actual model Property IRI.
 */
iri: string,
/**
 * Property label.
 */
label: string,
/**
 * Numeric lexical value; unit is kept explicit.
 */
value: number,
/**
 * QUDT unit IRI.
 */
unit: string, };

export type ProjectMeta = {
/**
 * URI-safe project id.
 */
id: string,
/**
 * Human readable title.
 */
name: string, };

export type RdfSource = {
/**
 * Original complete TriG dataset before editor changes.
 */
dataset: string,
/**
 * Native compiler representation when this editable projection was imported.
 */
baseline: string,
/**
 * Internal compiler identifiers mapped to their original RDF terms.
 */
resources: { [key in string]?: string }, };

export type BrickGroup = {
/**
 * Unique local editor identity.
 */
id: string,
/**
 * Display label.
 */
name: string,
/**
 * Exact pinned Brick/REC class chosen for the view.
 */
classIri: string,
/**
 * Original source IRIs, with no implied physical contains/hasMember relationship.
 */
members: Array<string>, };

export type Equipment = {
/**
 * Authored PhysicalSpace location, independent of physical equipment containment.
 */
physicalLocation?: string | null,
/**
 * Authored pinned EnumerationKind-Role local names or IRIs.
 */
roles?: Array<string> | null,
/**
 * Authored Brick preset marker; S223 remains the semantic source.
 */
brickClassIri?: string | null,
/**
 * URI-safe instance id.
 */
id: string,
/**
 * Catalog template id.
 */
template: string,
/**
 * Display name.
 */
name: string,
/**
 * Optional containing equipment for semantic hierarchy.
 */
containedIn?: string | null,
/**
 * Domain local name for a DomainSpace, defaulting to Domain-HVAC.
 */
domain?: string | null,
/**
 * Equipment id controlled by this Actuator.
 */
actuates?: string | null,
/**
 * Editor location.
 */
layout: Point,
/**
 * Brick presentation container id.
 */
brickContainer: string | null,
/**
 * Declared ports.
 */
ports: Array<Port>, };

export type Port = {
/**
 * Explicitly optional physical interface; never inferred from missing connections.
 */
isOptional?: boolean | null,
/**
 * Paired same-owner ConnectionPoint id, independent of external connections.
 */
pairedWith?: string | null,
/**
 * URI-safe local port id.
 */
id: string,
/**
 * Medium key.
 */
medium: string,
/**
 * inlet, outlet, or bidirectional.
 */
role: string,
/**
 * Explicit physical boundary meaning: outdoor-air, return-air, or supply-air.
 */
boundaryRole?: string | null,
/**
 * Official S223 role local name, independent of inlet/outlet direction.
 */
semanticRole?: string | null,
/**
 * Explicit dangling interface of the model fragment System.
 */
isBoundary?: boolean | null,
/**
 * Corresponding external port of containing equipment.
 */
mapsTo?: Endpoint | null, };

export type Endpoint = {
/**
 * Equipment id.
 */
equipment: string,
/**
 * Port id.
 */
port: string, };

export type Connection = {
/**
 * URI-safe local id.
 */
id: string,
/**
 * Upstream endpoint.
 */
from: Endpoint,
/**
 * Downstream endpoint.
 */
to: Endpoint,
/**
 * Additional terminals of the same RDF Connection; no branches are discarded.
 */
branches?: Array<Endpoint> | null,
/**
 * Ordered drawing waypoints.
 */
route: Array<Point>, };

export type Zone = {
/**
 * Containing PhysicalSpace id for a nested physical space.
 */
containedIn?: string | null,
/**
 * Associated HVAC DomainSpace node, enclosed by this PhysicalSpace.
 */
airSpace?: string | null,
/**
 * URI-safe local id.
 */
id: string,
/**
 * Display name.
 */
name: string, };

export type Point = {
/**
 * Horizontal position.
 */
x: number,
/**
 * Vertical position.
 */
y: number, };

export type Property = {
/**
 * URI-safe id.
 */
id: string,
/**
 * Equipment, System, or zone id.
 */
owner: string,
/**
 * Label.
 */
name: string,
/**
 * QUDT quantity-kind IRI; absent for enumerated properties.
 */
quantityKind: string,
/**
 * QUDT unit IRI; absent for enumerated properties.
 */
unit: string,
/**
 * EnumerationKind local name or IRI for an enumerated property.
 */
enumerationKind?: string | null,
/**
 * Enumerated value local name or IRI, not a numeric literal.
 */
enumerationValue?: string | null,
/**
 * Pinned S223 Aspect local names or absolute IRIs.
 */
aspects?: Array<string> | null,
/**
 * Explicit observable or actuatable semantic behavior.
 */
behavior?: string | null,
/**
 * Medium key of the measured substance.
 */
ofMedium?: string | null,
/**
 * Declared constituent or particulate being characterized in the medium.
 */
ofSubstance?: string | null,
/**
 * External telemetry references bound to this property.
 */
externalReferences?: Array<ExternalReference> | null,
/**
 * Optional lexical value.
 */
value: string | null,
/**
 * Property id defining the desired value of this measured quantity.
 */
setpoint?: string | null,
/**
 * Property id defining the permitted range around this setpoint.
 */
deadband?: string | null, };

export type Sensor = {
/**
 * Explicit observation resource key: equipment, connection, or equipment:port.
 */
observationLocation?: string | null,
/**
 * Baseline resource key for a differential measurement.
 */
referenceLocation?: string | null,
/**
 * URI-safe id.
 */
id: string,
/**
 * Physical sensor equipment; the descriptor is not another physical sensor.
 */
equipment: string,
/**
 * Property observed by sensor.
 */
observes: string,
/**
 * Sensor output property.
 */
property: string, };

export type FunctionBlock = {
/**
 * URI-safe id.
 */
id: string,
/**
 * Equipment or System hosting the block.
 */
equipment: string,
/**
 * Implementation class IRI.
 */
classIri: string,
/**
 * Named block ports connected to semantic properties.
 */
bindings: Array<Binding>,
/**
 * Application-only control canvas placement.
 */
layout?: Point | null,
/**
 * Typed instance parameter overrides against the registry declaration.
 */
parameters?: { [key in string]?: ControlValue } | null, };

export type Binding = {
/**
 * Function-block port key.
 */
port: string,
/**
 * Property id.
 */
property: string, };

export type ControlEndpoint = {
/**
 * Authored Function id.
 */
functionId: string,
/**
 * Registry connector name.
 */
port: string, };

export type FunctionWire = {
/**
 * Stable editor edge id.
 */
id: string,
/**
 * Source output connector.
 */
from: ControlEndpoint,
/**
 * Destination input connector.
 */
to: ControlEndpoint,
/**
 * Optional explicit Property; otherwise source-output Property identity is generated.
 */
property?: string | null, };

export type ControlValue = { "type": "real", "value": number } | { "type": "integer", "value": number } | { "type": "boolean", "value": boolean } | { "type": "string", "value": string } | { "type": "enumeration", "value": string } | { "type": "array", "value": Array<ControlValue> } | { "type": "expression", "value": string };

export type ControlParameter = {
/**
 * Parameter name.
 */
name: string,
/**
 * Real, integer, boolean, string or enumeration.
 */
dataType: string,
/**
 * Declared enumeration type IRI, when applicable.
 */
enumerationType: string | null,
/**
 * Allowed members from that exact declared enumeration.
 */
enumerationMembers: Array<string>,
/**
 * Authoritative default, including an explicitly preserved expression.
 */
defaultValue: ControlValue | null,
/**
 * Declared dimensions, preserving unresolved expressions.
 */
dimensions: Array<string>,
/**
 * Declared QUDT unit.
 */
unit: string | null,
/**
 * Declared quantity kind.
 */
quantityKind: string | null, };

export type BrickContainer = {
/**
 * URI-safe id.
 */
id: string,
/**
 * Brick class IRI.
 */
brickClassIri: string,
/**
 * Label.
 */
name: string,
/**
 * Member equipment ids.
 */
members: Array<string>, };

export type System = {
/**
 * Authored Brick preset marker for this actual logical System.
 */
brickClassIri?: string | null,
/**
 * Layout hint used when no members determine a visible frame.
 */
layout?: Point | null,
/**
 * URI-safe instance id.
 */
id: string,
/**
 * Human readable label.
 */
name: string,
/**
 * Direct equipment or nested System ids.
 */
members: Array<string>,
/**
 * Equipment ports reachable through membership that define this System boundary.
 */
boundaryConnectionPoints: Array<Endpoint>,
/**
 * Optional physical equipment that owns the rendered assembly frame.
 */
assemblyEquipmentId?: string | null, };

export type SemanticZone = {
/**
 * Authored Brick/REC preset marker for this actual S223 Zone.
 */
brickClassIri?: string | null,
/**
 * Layout hint for an authored Zone frame.
 */
layout?: Point | null,
/**
 * URI-safe resource id.
 */
id: string,
/**
 * Human-readable label.
 */
name: string,
/**
 * S223 Domain local name.
 */
domain: string,
/**
 * Member DomainSpace equipment ids.
 */
domainSpaces: Array<string>, };

export type ExternalReference = {
/**
 * BACnet device identifier such as device,1001.
 */
deviceIdentifier?: string | null,
/**
 * BACnet object identifier such as analog-input,1.
 */
objectIdentifier?: string | null,
/**
 * BACnet property identifier, defaulting to present-value when omitted.
 */
propertyIdentifier?: string | null,
/**
 * Optional device name.
 */
deviceName?: string | null,
/**
 * Optional object name.
 */
objectName?: string | null,
/**
 * Optional array element index.
 */
propertyArrayIndex?: number | null,
/**
 * Optional BACnet command priority, 1 through 16.
 */
priorityForWriting?: number | null, };

export type BrickPreset = {
/**
 * Stable palette key.
 */
id: string,
/**
 * Brick or current REC presentation class.
 */
classIri: string,
/**
 * Human-readable palette label.
 */
label: string,
/**
 * Actual emitted S223 type.
 */
semanticClassIri: string,
/**
 * equipment, system or zone.
 */
kind: string,
/**
 * Equipment catalog template when the recipe creates Equipment.
 */
template: string | null,
/**
 * physicalComponent, systemMember or domainSpace.
 */
memberKind: string, };

export type EquipmentTemplate = {
/**
 * Stable editor catalog key.
 */
id: string,
/**
 * S223 class local name, verified against the pinned ontology before emission.
 */
s223_class: string,
/**
 * Whether this recipe creates a standalone instance conforming to the pinned S223 shapes.
 */
authoringAvailable: boolean,
/**
 * Why the palette must keep this recipe disabled, when unavailable.
 */
availabilityReason?: string | null,
/**
 * Required equipment-level S223 roles emitted by this recipe.
 */
equipmentRoles: Array<string>,
/**
 * Connection-point id pairs linked by `pairedConnectionPoint`.
 */
pairedPorts: Array<[string, string]>,
/**
 * Whether the pinned class is a Sensor subclass.
 */
sensor: boolean,
/**
 * Whether this authored sensor template requires a differential reference.
 */
requiresReferenceLocation: boolean,
/**
 * Quantity-kind IRIs constrained by the sensor class's pinned SHACL shape.
 */
quantityKinds: Array<string>,
/**
 * Port templates supported by this equipment.
 */
ports: Array<PortTemplate>, };

export type PortTemplate = {
/**
 * Optional physical air-boundary meaning supplied by this template.
 */
boundaryRole?: string | null,
/**
 * Stable port key.
 */
id: string,
/**
 * S223 medium identifier, e.g. air or water.
 */
medium: string,
/**
 * `inlet`, `outlet`, or `bidirectional`.
 */
role: string, };

export type ControlDirection = "input" | "output";

export type ControlPortSpec = {
/**
 * Stable connector name.
 */
name: string,
/**
 * Input or output direction.
 */
direction: ControlDirection,
/**
 * Exact supported QUDT quantity-kind IRI.
 */
quantityKind: string,
/**
 * Exact supported QUDT unit IRI; no conversion is implicit.
 */
unit: string,
/**
 * Required physical actuator template for outputs with an explicit actuation purpose.
 */
actuationTargetTemplate: string | null,
/**
 * Whether the connector must have a property binding.
 */
required: boolean,
/**
 * Registry scalar type.
 */
dataType: string,
/**
 * Exact connector dimensions, including unresolved expressions.
 */
dimensions: Array<string>,
/**
 * Declared enumeration class, when applicable.
 */
enumerationType: string | null,
/**
 * Members of that exact declared enumeration.
 */
enumerationMembers: Array<string>, };

export type ControlImplementation = {
/**
 * Application implementation IRI stored in the editor document.
 */
classIri: string,
/**
 * Human-facing catalog title.
 */
label: string,
/**
 * Published CDL registry class used by the generator.
 */
cdlClassIri: string,
/**
 * Modelica class with the corresponding non-reset PI interface.
 */
modelicaClass: string,
/**
 * Authoritative semantic connector specifications.
 */
ports: Array<ControlPortSpec>,
/**
 * Authoritative parameter declarations.
 */
parameters: Array<ControlParameter>,
/**
 * Registered elementary implementation can execute in the pinned runtime.
 */
executable: boolean, };

