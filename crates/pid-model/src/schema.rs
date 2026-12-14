use super::*;

/// Editor project document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ProjectDocument {
    /// Source-generated control provenance and detach state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub generated_controls: Option<Vec<GeneratedControlSource>>,
    /// Uses of shared values stored once as actual S223 Properties.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub design_values: Option<Vec<DesignValueBinding>>,
    /// Version tag.
    pub schema: String,
    /// Project metadata.
    pub project: ProjectMeta,
    /// Imported RDF dataset, reversible identifiers and represented baseline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub rdf_source: Option<RdfSource>,
    /// Equipment instances, ordered by id on export.
    pub equipment: Vec<Equipment>,
    /// Directed physical connections.
    pub connections: Vec<Connection>,
    /// Served zones.
    pub zones: Vec<Zone>,
    /// Semantic properties.
    pub properties: Vec<Property>,
    /// Sensor observation bindings.
    pub sensors: Vec<Sensor>,
    /// Function blocks and property bindings.
    #[serde(rename = "functionBlocks")]
    pub function_blocks: Vec<FunctionBlock>,
    /// Typed block-to-block signal edges; separate from physical Connections.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub function_wires: Option<Vec<FunctionWire>>,
    /// Flexible presentation-only Brick groups; never S223 containment or membership.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub brick_groups: Option<Vec<BrickGroup>>,
    /// Legacy Brick presentation containers.
    pub brick_containers: Vec<BrickContainer>,
    /// Archived pre-semantic Brick grouping provenance; never an active container.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub legacy_brick_groups: Option<Vec<BrickContainer>>,
    /// Semantic Zones grouping DomainSpaces; distinct from physical space records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub semantic_zones: Option<Vec<SemanticZone>>,
    /// Optional logical S223 systems; omitted to preserve legacy graph behavior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub systems: Option<Vec<System>>,
}

/// Project metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ProjectMeta {
    /// URI-safe project id.
    pub id: String,
    /// Human readable title.
    pub name: String,
}
/// Equipment instance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Equipment {
    /// Authored PhysicalSpace location, independent of physical equipment containment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub physical_location: Option<String>,
    /// Authored pinned EnumerationKind-Role local names or IRIs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub roles: Option<Vec<String>>,
    /// Authored Brick preset marker; S223 remains the semantic source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub brick_class_iri: Option<String>,
    /// URI-safe instance id.
    pub id: String,
    /// Catalog template id.
    pub template: String,
    /// Display name.
    pub name: String,
    /// Optional containing equipment for semantic hierarchy.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub contained_in: Option<String>,
    /// Domain local name for a DomainSpace, defaulting to Domain-HVAC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub domain: Option<String>,
    /// Equipment id controlled by this Actuator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub actuates: Option<String>,
    /// Editor location.
    pub layout: Point,
    /// Brick presentation container id.
    pub brick_container: Option<String>,
    /// Declared ports.
    pub ports: Vec<Port>,
}
/// Equipment port.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Port {
    /// Explicitly optional physical interface; never inferred from missing connections.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub is_optional: Option<bool>,
    /// Paired same-owner ConnectionPoint id, independent of external connections.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub paired_with: Option<String>,
    /// URI-safe local port id.
    pub id: String,
    /// Medium key.
    pub medium: String,
    /// inlet, outlet, or bidirectional.
    pub role: String,
    /// Explicit physical boundary meaning: outdoor-air, return-air, or supply-air.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub boundary_role: Option<String>,
    /// Official S223 role local name, independent of inlet/outlet direction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub semantic_role: Option<String>,
    /// Explicit dangling interface of the model fragment System.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub is_boundary: Option<bool>,
    /// Corresponding external port of containing equipment.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub maps_to: Option<Endpoint>,
}
/// Connection endpoint.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Endpoint {
    /// Equipment id.
    pub equipment: String,
    /// Port id.
    pub port: String,
}
/// Directed connection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Connection {
    /// URI-safe local id.
    pub id: String,
    /// Upstream endpoint.
    pub from: Endpoint,
    /// Downstream endpoint.
    pub to: Endpoint,
    /// Additional terminals of the same RDF Connection; no branches are discarded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub branches: Option<Vec<Endpoint>>,
    /// Ordered drawing waypoints.
    pub route: Vec<Point>,
}
/// Served zone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Zone {
    /// Containing PhysicalSpace id for a nested physical space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub contained_in: Option<String>,
    /// Associated HVAC DomainSpace node, enclosed by this PhysicalSpace.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub air_space: Option<String>,
    /// URI-safe local id.
    pub id: String,
    /// Display name.
    pub name: String,
}
/// Canvas point.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Point {
    /// Horizontal position.
    pub x: f64,
    /// Vertical position.
    pub y: f64,
}
/// Semantic property attached to an owner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Property {
    /// URI-safe id.
    pub id: String,
    /// Equipment, System, or zone id.
    pub owner: String,
    /// Label.
    pub name: String,
    /// QUDT quantity-kind IRI; absent for enumerated properties.
    #[serde(default)]
    pub quantity_kind: String,
    /// QUDT unit IRI; absent for enumerated properties.
    #[serde(default)]
    pub unit: String,
    /// EnumerationKind local name or IRI for an enumerated property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub enumeration_kind: Option<String>,
    /// Enumerated value local name or IRI, not a numeric literal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub enumeration_value: Option<String>,
    /// Pinned S223 Aspect local names or absolute IRIs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub aspects: Option<Vec<String>>,
    /// Explicit observable or actuatable semantic behavior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub behavior: Option<String>,
    /// Medium key of the measured substance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub of_medium: Option<String>,
    /// Declared constituent or particulate being characterized in the medium.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub of_substance: Option<String>,
    /// External telemetry references bound to this property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub external_references: Option<Vec<ExternalReference>>,
    /// Optional lexical value.
    pub value: Option<String>,
    /// Property id defining the desired value of this measured quantity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub setpoint: Option<String>,
    /// Property id defining the permitted range around this setpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub deadband: Option<String>,
}
/// Editor observation binding for one physical sensor equipment resource.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Sensor {
    /// Explicit observation resource key: equipment, connection, or equipment:port.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub observation_location: Option<String>,
    /// Baseline resource key for a differential measurement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub reference_location: Option<String>,
    /// URI-safe id.
    pub id: String,
    /// Physical sensor equipment; the descriptor is not another physical sensor.
    pub equipment: String,
    /// Property observed by sensor.
    pub observes: String,
    /// Sensor output property.
    pub property: String,
}
/// Function block binding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FunctionBlock {
    /// URI-safe id.
    pub id: String,
    /// Equipment or System hosting the block.
    pub equipment: String,
    /// Implementation class IRI.
    pub class_iri: String,
    /// Named block ports connected to semantic properties.
    pub bindings: Vec<Binding>,
    /// Application-only control canvas placement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub layout: Option<Point>,
    /// Typed instance parameter overrides against the registry declaration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub parameters: Option<std::collections::BTreeMap<String, s223_model::ControlValue>>,
}
/// Function-block port binding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Binding {
    /// Function-block port key.
    pub port: String,
    /// Property id.
    pub property: String,
}
/// Brick grouping used for presentation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BrickContainer {
    /// URI-safe id.
    pub id: String,
    /// Brick class IRI.
    pub brick_class_iri: String,
    /// Label.
    pub name: String,
    /// Member equipment ids.
    pub members: Vec<String>,
}

/// Logical S223 System declaration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct System {
    /// Authored Brick preset marker for this actual logical System.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub brick_class_iri: Option<String>,
    /// Layout hint used when no members determine a visible frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub layout: Option<Point>,
    /// URI-safe instance id.
    pub id: String,
    /// Human readable label.
    pub name: String,
    /// Direct equipment or nested System ids.
    pub members: Vec<String>,
    /// Equipment ports reachable through membership that define this System boundary.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boundary_connection_points: Vec<Endpoint>,
    /// Optional physical equipment that owns the rendered assembly frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub assembly_equipment_id: Option<String>,
}

/// Semantic Zone grouping same-domain DomainSpaces, rather than a room volume.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SemanticZone {
    /// Authored Brick/REC preset marker for this actual S223 Zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub brick_class_iri: Option<String>,
    /// Layout hint for an authored Zone frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub layout: Option<Point>,
    /// URI-safe resource id.
    pub id: String,
    /// Human-readable label.
    pub name: String,
    /// S223 Domain local name.
    pub domain: String,
    /// Member DomainSpace equipment ids.
    pub domain_spaces: Vec<String>,
}

/// BACnet telemetry reference with the parameter vocabulary pinned by S223.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ExternalReference {
    /// BACnet device identifier such as device,1001.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub device_identifier: Option<String>,
    /// BACnet object identifier such as analog-input,1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub object_identifier: Option<String>,
    /// BACnet property identifier, defaulting to present-value when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub property_identifier: Option<String>,
    /// Optional device name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub device_name: Option<String>,
    /// Optional object name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub object_name: Option<String>,
    /// Optional array element index.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub property_array_index: Option<u32>,
    /// Optional BACnet command priority, 1 through 16.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub priority_for_writing: Option<u8>,
}

/// Lossless RDF editing provenance. Unknown statements and named graphs remain intact.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RdfSource {
    /// Original complete TriG dataset before editor changes.
    pub dataset: String,
    /// Native compiler representation when this editable projection was imported.
    pub baseline: String,
    /// Internal compiler identifiers mapped to their original RDF terms.
    pub resources: std::collections::BTreeMap<String, String>,
}

/// Presentation-only group over arbitrary existing S223 source identities.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BrickGroup {
    /// Unique local editor identity.
    pub id: String,
    /// Display label.
    pub name: String,
    /// Exact pinned Brick/REC class chosen for the view.
    pub class_iri: String,
    /// Original source IRIs, with no implied physical contains/hasMember relationship.
    pub members: Vec<String>,
}
