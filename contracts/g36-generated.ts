// Generated from s223-g36 Rust types. Do not edit.
import type {ProjectDocument, Diagnostic, ControlValue} from './generated';
export type ModelFact = { 
/**
 * Original resource IRI.
 */
iri: string, 
/**
 * Model label.
 */
label: string, 
/**
 * Structural reason this resource matters.
 */
reason: string, };
export type RequiredPoint = { 
/**
 * Source sequence identifier.
 */
sequenceId: string, 
/**
 * Input or output at the sequence boundary.
 */
direction: string, 
/**
 * Original Buildings connector name.
 */
port: string, 
/**
 * Human-readable source connector label.
 */
label: string, 
/**
 * Unique source Property IRI, when available.
 */
propertyIri?: string | null, 
/**
 * Equipment, space or ConnectionPoint that locates the required observation.
 */
locationIri: string, 
/**
 * Whether this connector genuinely requires a Sensor observation, rather than a command, setpoint or derived request.
 */
canAddObservation: boolean, 
/**
 * Native catalogue template for repairing this actual observation requirement.
 */
sensorTemplate?: string, 
/**
 * Source connector quantity kind for an atomic observation repair.
 */
quantityKind?: string, 
/**
 * Source connector unit for an atomic observation repair.
 */
unit?: string, 
/**
 * Enumeration kind for a non-quantifiable observation repair.
 */
enumerationKind?: string, 
/**
 * Explicit missing or ambiguous prerequisite.
 */
missingReason?: string | null, };
export type DesignValue = { 
/**
 * Exact source parameter name.
 */
key: string, 
/**
 * Source parameter description.
 */
label: string, 
/**
 * Model-authored value, when present.
 */
value?: number | null, 
/**
 * Source unit symbol.
 */
unit: string, 
/**
 * Exact S223 Property supplying this value, when present.
 */
sourceIri?: string | null, };
export type StructuralOptions = { 
/**
 * Reheat or AHU heating coil exists.
 */
heatingCoil: boolean, 
/**
 * Return fan exists on the return path.
 */
returnFan: boolean, 
/**
 * Relief fan exists on the exhaust path.
 */
reliefFan: boolean, 
/**
 * Separate outdoor-air intake damper exists.
 */
separateMinimumOutdoorDamper: boolean, 
/**
 * Terminal contains a fan.
 */
fanPowered: boolean, };
export type ServedZone = { 
/**
 * Original directed air Connection IRIs from handler through terminal to zone.
 * A request overlay follows these exact native routes in the reverse direction.
 */
connectionIris: Array<string>, 
/**
 * Actual served DomainSpace IRI.
 */
zoneIri: string, 
/**
 * Actual terminal IRI.
 */
terminalIri: string, 
/**
 * Actual serving AHU or logical System IRI.
 */
handlerIri: string, 
/**
 * Actual generated request Property IRIs, when these sequences exist in the model.
 */
requestProperties: { [key in string]?: string }, };
export type G36Configuration = { 
/**
 * Actual owning Equipment or System IRI.
 */
id: string, 
/**
 * Label from RDF.
 */
label: string, 
/**
 * Stable configuration identifier.
 */
kind: string, 
/**
 * Structural evidence resources.
 */
facts: Array<ModelFact>, 
/**
 * Model-derived structural options.
 */
options: StructuralOptions, 
/**
 * Actual source input/output connector requirements.
 */
requiredPoints: Array<RequiredPoint>, 
/**
 * Required designer values, supplied once from model Properties where possible.
 */
designValues: Array<DesignValue>, 
/**
 * Source-imported sequence identifiers used by this configuration.
 */
sequenceIds: Array<string>, 
/**
 * Actual serving connections for request aggregation.
 */
servedZones: Array<ServedZone>, 
/**
 * Explicit reasons a requested configuration cannot be generated.
 */
reasons: Array<string>, };
export type G36Inspection = { 
/**
 * Original imported source composite graphs for compact read-only drilldown.
 */
sequenceDiagrams: Array<G36SourceComposite>, 
/**
 * Actual generated terminal alarm channels; AHU AFDD coverage is separately sourced.
 */
analyticsChannels: Array<G36AnalyticsChannel>, 
/**
 * Source pin, including edition boundaries and licence attribution.
 */
source: Record<string, unknown>, 
/**
 * Recognised candidate equipment, including incomplete candidates with reasons.
 */
configurations: Array<G36Configuration>, };
export type G36AnalyticsChannel = { 
/**
 * Actual generated model Property IRI.
 */
propertyIri: string, 
/**
 * Source-declared fault condition description.
 */
label: string, 
/**
 * Actual terminal owner resource IRI.
 */
ownerIri: string, 
/**
 * Exact source sequence identifier.
 */
sourceSequence: string, 
/**
 * Exact imported root connector name.
 */
sourcePort: string, 
/**
 * Explicit source scope, currently terminal.
 */
scope: string, };
export type G36SourceComposite = { 
/**
 * Stable source sequence identifier.
 */
sequenceId: string, 
/**
 * Exact imported class identity and drilldown key.
 */
classIri: string, 
/**
 * Original Buildings Modelica class.
 */
sourceClass: string, 
/**
 * Original class description.
 */
label: string, 
/**
 * Source instance hierarchy, rooted at root.
 */
sourcePath: string, 
/**
 * Whether this is the selected sequence root.
 */
root: boolean, 
/**
 * Actual source input connector names.
 */
inputs: Array<string>, 
/**
 * Actual source output connector names.
 */
outputs: Array<string>, 
/**
 * Actual directly contained source blocks.
 */
children: Array<G36SourceChild>, 
/**
 * Original direct source connections; child diagrams retain their own internal wiring.
 */
wires: Array<G36SourceWire>, };
export type G36SourceChild = { 
/**
 * Original instance name in the Modelica source.
 */
name: string, 
/**
 * Exact imported class identity.
 */
classIri: string, 
/**
 * Original Modelica class or CDL class description.
 */
label: string, 
/**
 * Explicit native child path; generated primitive ids retain this hierarchy.
 */
sourcePath: string, 
/**
 * Whether this class has an imported composite diagram to open.
 */
composite: boolean, };
export type G36SourceWire = { 
/**
 * Native source endpoint name, including indexed connectors.
 */
from: string, 
/**
 * Native destination endpoint name, including indexed connectors.
 */
to: string, };
export type G36SourceBinding = { 
/**
 * Exact JSON-encoded root-inclusive connector path.
 */
connectorId: string, 
/**
 * Actual S223 Property resource.
 */
propertyIri: string, 
/**
 * Model-authored display label, preserved as plain text.
 */
label: string, };
export type G36SourceCanvas = { 
/**
 * Canonical source CXF, with actual generated-instance assignments when attached.
 */
cxfJson: string | null, 
/**
 * Exact selected instance path segments, excluding the root.
 */
scopePath: Array<string>, 
/**
 * Model Property aliases keyed by exact inspector connector ID.
 */
bindings: Array<G36SourceBinding>, 
/**
 * Exact inspector instance ID to attached S223 Function identifier.
 */
functionIds: { [key in string]?: string }, 
/**
 * Native source validation failures.
 */
diagnostics: Array<Diagnostic>, 
/**
 * Source definition or attached generated instance.
 */
mode: string, 
/**
 * Validated source path for the selected instance, when available.
 */
instancePath: string | null, 
/**
 * Actual selected assignments; empty for generic class interfaces.
 */
parameters: { [key in string]?: ControlValue }, 
/**
 * Actual model-authored design settings for attached sequences.
 */
designerValues: Array<DesignValue>, };
export type G36GenerationResult = { 
/**
 * Replacement project, absent when required model facts are missing.
 */
document: ProjectDocument | null, 
/**
 * Exact prerequisite or generation failures.
 */
diagnostics: Array<Diagnostic>, 
/**
 * Current graph-derived configurations.
 */
inspection: G36Inspection | null, 
/**
 * Imported sequences installed by this operation.
 */
sequenceIds: Array<string>, };
