//! Versioned editor project format and deterministic S223 graph compilation.
#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use ts_rs::TS;
mod compiler;
mod hierarchy;
mod import;
mod migration;
mod observation;
pub use import::{import_turtle, project_from_turtle, ImportResult};
mod semantic;
mod systems;
pub use semantic::APP_NS;
mod validation;
pub use compiler::compile;
pub use validation::validate;

/// Current document version.
pub const SCHEMA: &str = "pid-project-v1";

/// Severity for an editor diagnostic.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Prevents compilation.
    Error,
    /// Indicates an incomplete or questionable model.
    Warning,
    /// Informational message.
    Info,
}

/// Stable, focusable validation result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Diagnostic {
    /// Stable machine code.
    pub code: String,
    /// Severity.
    pub severity: Severity,
    /// Display message.
    pub message: String,
    /// Editor ids to focus.
    pub targets: Vec<String>,
}

/// Editor project document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ProjectDocument {
    /// Version tag.
    pub schema: String,
    /// Project metadata.
    pub project: ProjectMeta,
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
    /// Brick presentation containers.
    pub brick_containers: Vec<BrickContainer>,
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
    /// Ordered drawing waypoints.
    pub route: Vec<Point>,
}
/// Served zone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Zone {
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
    /// QUDT quantity-kind IRI.
    pub quantity_kind: String,
    /// QUDT unit IRI.
    pub unit: String,
    /// Optional lexical value.
    pub value: Option<String>,
}
/// Editor observation binding for one physical sensor equipment resource.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Sensor {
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

/// Return a structured parse error as a diagnostic-bearing error string.
pub fn parse(json: &str) -> Result<ProjectDocument, String> {
    let doc: ProjectDocument =
        serde_json::from_str(json).map_err(|e| format!("InvalidJson: {e}"))?;
    if doc.schema != SCHEMA {
        return Err(format!("UnsupportedSchema: {}", doc.schema));
    }
    Ok(doc)
}

/// Serialize deterministically, sorting all entity and port arrays by id.
pub fn stable_json(doc: &ProjectDocument) -> Result<String, serde_json::Error> {
    let mut d = doc.clone();
    d.equipment.sort_by(|a, b| a.id.cmp(&b.id));
    d.connections.sort_by(|a, b| a.id.cmp(&b.id));
    d.zones.sort_by(|a, b| a.id.cmp(&b.id));
    d.properties.sort_by(|a, b| a.id.cmp(&b.id));
    d.sensors.sort_by(|a, b| a.id.cmp(&b.id));
    d.function_blocks.sort_by(|a, b| a.id.cmp(&b.id));
    d.brick_containers.sort_by(|a, b| a.id.cmp(&b.id));
    if let Some(systems) = &mut d.systems {
        systems.sort_by(|a, b| a.id.cmp(&b.id));
        for system in systems {
            system.members.sort();
            system
                .boundary_connection_points
                .sort_by(|a, b| (&a.equipment, &a.port).cmp(&(&b.equipment, &b.port)));
        }
    }
    for block in &mut d.function_blocks {
        block.bindings.sort_by(|a, b| a.port.cmp(&b.port));
    }
    for container in &mut d.brick_containers {
        container.members.sort();
    }
    for e in &mut d.equipment {
        e.ports.sort_by(|a, b| a.id.cmp(&b.id));
    }
    serde_json::to_string_pretty(&d)
}

fn valid_id(s: &str) -> bool {
    let mut c = s.chars();
    matches!(c.next(), Some('A'..='Z' | 'a'..='z'))
        && c.all(|x| x.is_ascii_alphanumeric() || "._~-".contains(x))
}
fn diag(code: &str, severity: Severity, message: String, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        code: code.into(),
        severity,
        message,
        targets,
    }
}

/// Upgrade a frozen legacy v0 document or normalize the current v1 document.
pub fn migrate(json: &str) -> Result<String, String> {
    crate::migration::migrate(json)
}

/// Browser migration response envelope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MigrationResult {
    /// Upgraded document, absent on failure.
    pub document: Option<serde_json::Value>,
    /// Structured migration diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}

/// Migrate to v1 and return a JSON-compatible response envelope.
pub fn migrate_project(json: &str) -> MigrationResult {
    match migrate(json) {
        Ok(text) => MigrationResult {
            diagnostics: parse(&text).map(|doc| validate(&doc)).unwrap_or_default(),
            document: serde_json::from_str(&text).ok(),
        },
        Err(err) => {
            let (code, msg) = err.split_once(':').unwrap_or(("MigrationFailed", &err));
            MigrationResult {
                document: None,
                diagnostics: vec![diag(code, Severity::Error, msg.trim().to_string(), vec![])],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> ProjectDocument {
        parse(include_str!("../../../examples/single-duct-vav.json")).unwrap()
    }
    #[test]
    fn reference_project_validates_compiles_and_exports_stably() {
        let p = fixture();
        assert!(validate(&p).is_empty(), "{:?}", validate(&p));
        let one = stable_json(&p).unwrap();
        let two = stable_json(&parse(&one).unwrap()).unwrap();
        assert_eq!(one, two);
        let graph = compile(&p).unwrap();
        let turtle = graph.to_turtle().unwrap();
        assert!(turtle.contains("ConnectionPoint"));
    }
    #[test]
    fn reports_bad_connection_and_unsafe_id() {
        let mut p = fixture();
        p.equipment[0].id = "../bad".into();
        p.connections[0].to.port = "missing".into();
        let ds = validate(&p);
        assert!(ds.iter().any(|d| d.code == "InvalidOrDuplicateId"));
        assert!(ds.iter().any(|d| d.code == "MissingEndpoint"));
    }
    #[test]
    fn entity_ids_cannot_alias_generated_ports() {
        let mut project = fixture();
        let existing = &project.equipment[0];
        project.equipment.push(Equipment {
            id: format!("{}.port.{}", existing.id, existing.ports[0].id),
            template: "fan".into(),
            name: "Distinct equipment".into(),
            contained_in: None,
            layout: Point { x: 0.0, y: 0.0 },
            brick_container: None,
            ports: vec![],
        });
        let graph = compile(&project).unwrap();
        let result = graph
            .query(
                "PREFIX s223: <http://data.ashrae.org/standard223#> \
             ASK { ?resource a s223:Fan ; a s223:ConnectionPoint }",
            )
            .unwrap();
        assert!(
            matches!(result, s223_rdf::QueryResults::Boolean(false)),
            "An equipment identifier must never merge with a generated port resource"
        );
    }
    #[test]
    fn physical_media_survive_compilation_and_unknown_media_are_rejected() {
        let mut project = fixture();
        let graph = compile(&project).unwrap();
        for condition in [
            "?port a s223:ConnectionPoint; s223:hasMedium s223:Fluid-Air",
            "?port a s223:ConnectionPoint; s223:hasMedium s223:Fluid-Water",
            "?connection a s223:Duct; s223:hasMedium s223:Fluid-Air; s223:connectsAt ?port",
            "?connection a s223:Pipe; s223:hasMedium s223:Fluid-Water; s223:connectsAt ?port",
        ] {
            let result = graph
                .query(&format!(
                    "PREFIX s223: <http://data.ashrae.org/standard223#> ASK {{ {condition} }}"
                ))
                .unwrap();
            assert!(
                matches!(result, s223_rdf::QueryResults::Boolean(true)),
                "{condition}"
            );
        }
        project.equipment[0].ports[0].medium = "unmapped-fluid".into();
        let diagnostics = compile(&project)
            .err()
            .expect("Unknown media must not compile");
        assert!(diagnostics
            .iter()
            .any(|d| d.code == "UnknownMedium" && d.targets.contains(&project.equipment[0].id)));
    }
    #[test]
    fn reports_medium_mismatch_and_missing_equipment() {
        let mut p = fixture();
        p.equipment[0].ports[1].medium = "water".into();
        p.connections[0].from.equipment = "ghost".into();
        let ds = validate(&p);
        assert!(ds.iter().any(|d| d.code == "MissingEndpoint"));
        p.connections[0].from.equipment = "ahu".into();
        assert!(validate(&p).iter().any(|d| d.code == "MediumMismatch"));
    }
    #[test]
    fn rejects_unknown_fields_and_future_versions_and_migration_wraps_error() {
        assert!(parse(r#"{"schema":"pid-project-v1","unknown":1}"#).is_err());
        assert!(parse(r#"{"schema":"pid-project-v99"}"#).is_err());
        let result = migrate_project(r#"{"schema":"pid-project-v99"}"#);
        assert!(result.document.is_none());
        assert_eq!(result.diagnostics[0].code, "UnsupportedSchema");
    }
}

#[cfg(test)]
mod semantic_tests;
