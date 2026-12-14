//! Versioned editor project format and deterministic S223 graph compilation.
#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use ts_rs::TS;
pub mod brick_authoring;
mod brick_group_compat;
pub mod brick_groups;
mod compiler;
mod generated_controls;
pub use generated_controls::{generated_function_read_only, GeneratedControlSource};
mod design_values;
pub use design_values::{model_design_value, DesignValueBinding, NumericDesignValue};
mod layer_compile;
pub use layer_compile::{compile_layers, control_context_error};
pub mod editor;
mod hierarchy;
mod physical_location;
mod resources;
mod role;
pub use resources::{
    observation_resource_exists, resource_exists, resource_iri, vocabulary_iri, vocabulary_is,
};
pub use role::endpoint_connected;
mod import;
mod migration;
mod observation;
mod observation_aliases;
mod observation_cardinality;
mod projection;
mod properties;
mod retained_rdf;
pub use import::{import_turtle, project_from_turtle, ImportResult};
pub use projection::{project_graph, GraphProjection};
mod semantic;
mod systems;
mod zone_recipe;
pub use semantic::{APP_GRAPH, APP_NS};
mod validation;
pub use compiler::{compile, connection_medium};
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
    /// Native producing layer; absent only for shared model validation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub layer: Option<String>,
    /// Stable machine code.
    pub code: String,
    /// Severity.
    pub severity: Severity,
    /// Display message.
    pub message: String,
    /// Editor ids to focus.
    pub targets: Vec<String>,
}

mod control_graph;
mod control_schema;
mod port_semantics;
mod schema;
mod standard_controls;
pub use control_graph::control_signal_iri;
pub use control_schema::{ControlEndpoint, FunctionWire};
pub use schema::*;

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
    if let Some(groups) = &mut d.brick_groups {
        groups.sort_by(|a, b| a.id.cmp(&b.id));
        for g in groups {
            g.members.sort();
        }
    }
    if let Some(zones) = &mut d.semantic_zones {
        zones.sort_by(|a, b| a.id.cmp(&b.id));
        for zone in zones {
            zone.domain_spaces.sort();
        }
    }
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
        layer: None,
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
            roles: None,
            id: format!("{}.port.{}", existing.id, existing.ports[0].id),
            template: "fan".into(),
            name: "Distinct equipment".into(),
            contained_in: None,
            brick_class_iri: None,
            physical_location: None,
            domain: None,
            actuates: None,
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
            "?port a s223:ConnectionPoint; s223:hasMedium s223:Water-ChilledWater",
            "?connection a s223:Duct; s223:hasMedium s223:Fluid-Air; s223:connectsAt ?port",
            "?connection a s223:Pipe; s223:hasMedium s223:Water-ChilledWater; s223:connectsAt ?port",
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

#[cfg(test)]
mod correction_tests;

#[cfg(test)]
mod breadth_tests;

#[cfg(test)]
mod projection_tests;

#[cfg(test)]
mod second_review_tests;

mod instrument_labels;
pub use instrument_labels::{instrument_labels, ControllerLoop, InstrumentLabels};

mod equipment_composites;

#[cfg(test)]
mod rdf_edit_tests;

#[cfg(test)]
mod third_review_tests;

mod service_media;

#[cfg(test)]
mod fourth_pass_tests;

#[cfg(test)]
mod emission_profile_tests;
