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
 * Information about preservation, unsupported editing, or parse failures.
 */
diagnostics: Array<Diagnostic>, };

export type Diagnostic = {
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
 * Version tag.
 */
schema: string,
/**
 * Project metadata.
 */
project: ProjectMeta,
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
 * Brick presentation containers.
 */
brickContainers: Array<BrickContainer>,
/**
 * Optional logical S223 systems; omitted to preserve legacy graph behavior.
 */
systems?: Array<System>, };

export type ProjectMeta = {
/**
 * URI-safe project id.
 */
id: string,
/**
 * Human readable title.
 */
name: string, };

export type Equipment = {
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
 * Ordered drawing waypoints.
 */
route: Array<Point>, };

export type Zone = {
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
 * QUDT quantity-kind IRI.
 */
quantityKind: string,
/**
 * QUDT unit IRI.
 */
unit: string,
/**
 * Optional lexical value.
 */
value: string | null, };

export type Sensor = {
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
bindings: Array<Binding>, };

export type Binding = {
/**
 * Function-block port key.
 */
port: string,
/**
 * Property id.
 */
property: string, };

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
required: boolean, };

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
ports: Array<ControlPortSpec>, };

