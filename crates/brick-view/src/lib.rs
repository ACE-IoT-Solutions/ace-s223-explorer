//! Derived Brick presentation projection over compiled S223 graphs.
#![deny(missing_docs)]
use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::{Graph, QueryResults};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// Pinned official Brick source identity.
pub const SOURCE_ONTOLOGY: &str = "https://brickschema.org/schema/Brick";
/// Pinned source release.
pub const SOURCE_VERSION: &str = "1.5.0";
/// Brick class namespace.
pub const BRICK_NS: &str = "https://brickschema.org/schema/Brick#";
/// RealEstateCore namespace recorded by the pinned Brick 1.5.0 replacement assertions.
pub const REC_NS: &str = "https://w3id.org/rec#";
const APP_NS: &str = "urn:ace:s223-portal:";
/// A graph-derived Brick class projection retaining its S223 subject IRI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Entity {
    /// Original S223 subject IRI.
    pub source_id: String,
    /// Mapped Brick or RealEstateCore class IRI.
    pub class_iri: String,
    /// Display label from the editor when available.
    pub label: String,
}

/// A graph-derived Brick relationship with RDF source provenance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Relationship {
    /// Source entity IRI.
    pub source_id: String,
    /// Verified Brick relationship IRI.
    pub predicate_iri: String,
    /// Target entity IRI.
    pub target_id: String,
    /// Source graph resources that establish this projection.
    pub source_ids: Vec<String>,
}
/// A mapped Brick entity that contains projected members.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Container {
    /// Source entity IRI.
    pub source_id: String,
    /// Mapped Brick or RealEstateCore container class IRI.
    pub class_iri: String,
    /// Display label.
    pub label: String,
    /// Mapped member entity IRIs.
    pub members: Vec<String>,
}
/// Projection and diagnostics artifact.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrickArtifact {
    /// Ontology provenance URL.
    pub source_ontology: String,
    /// Ontology release.
    pub source_version: String,
    /// Supported projected entities.
    pub entities: Vec<Entity>,
    /// Containers derived from official S223 containment relations.
    pub containers: Vec<Container>,
    /// Brick relationships derived from S223 contains, connectsAt and mapsTo.
    pub relationships: Vec<Relationship>,
    /// Unsupported equipment mappings.
    pub diagnostics: Vec<Diagnostic>,
}
/// Derive Brick classes from graph RDF types; project hints provide labels only.
pub fn generate(
    graph: &Graph,
    project: &ProjectDocument,
) -> Result<BrickArtifact, Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let mut labels = std::collections::HashMap::new();
    for e in &project.equipment {
        labels.insert(
            format!("urn:pid:{}:entity:{}", project.project.id, e.id),
            e.name.clone(),
        );
    }
    for zone in &project.zones {
        labels.insert(
            format!("urn:pid:{}:entity:{}", project.project.id, zone.id),
            zone.name.clone(),
        );
    }
    for system in project.systems.iter().flatten() {
        labels.insert(
            format!("urn:pid:{}:entity:{}", project.project.id, system.id),
            system.name.clone(),
        );
    }
    let query=format!("SELECT ?s ?type WHERE {{ ?s <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> ?type . FILTER(STRSTARTS(STR(?type), \"{}\")) }}",s223_rdf::S223_NS);
    let mut entities = Vec::new();
    let mut diagnostics = Vec::new();
    let QueryResults::Solutions(rows) = graph
        .query(&query)
        .map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![diag(
            "BrickQueryFailed",
            "Expected rows".into(),
            vec![],
        )]);
    };
    for row in rows {
        let row = row.map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?;
        let source = row[0]
            .to_string()
            .trim_matches('<')
            .trim_matches('>')
            .to_string();
        if !labels.contains_key(&source) {
            continue;
        }
        let ty = row[1].to_string();
        let local = ty
            .trim_matches('<')
            .trim_matches('>')
            .strip_prefix(s223_rdf::S223_NS)
            .unwrap_or("");
        let mapped = match local {
            "Fan" => Some("Fan".into()),
            "TemperatureSensor" => Some("Temperature_Sensor".into()),
            "SingleDuctTerminal" => {
                if literal_is(
                    graph,
                    &source,
                    &format!("{APP_NS}equipmentTemplate"),
                    "vav-terminal",
                )? {
                    Some(format!("{BRICK_NS}VAV"))
                } else {
                    Some(format!("{BRICK_NS}Terminal_Unit"))
                }
            }
            "Damper" => Some("Damper".into()),
            "TwoWayValve" => Some("Valve".into()),
            "Coil" => Some("Heat_Exchanger".into()),
            "Filter" => Some("Filter".into()),
            "AirHandlingUnit" => Some("AHU".into()),
            "System" => Some("System".into()),
            "Pump" => Some("Pump".into()),
            "PhysicalSpace" => Some(format!("{REC_NS}Space")),
            "DomainSpace" => {
                if has_iri(
                    graph,
                    &source,
                    &format!("{ns}hasDomain"),
                    &format!("{ns}Domain-HVAC"),
                )? {
                    Some(format!("{REC_NS}HVACZone"))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(class) = mapped {
            let label = labels
                .get(&source)
                .cloned()
                .unwrap_or_else(|| local.to_string());
            entities.push(Entity {
                source_id: source,
                class_iri: if class.starts_with("http") {
                    class
                } else {
                    format!("{BRICK_NS}{class}")
                },
                label,
            });
        } else {
            diagnostics.push(diag(
                "UnsupportedBrickMapping",
                format!("No verified Brick 1.5 mapping for S223 class {local}"),
                vec![source],
            ));
        }
    }
    // A source may have superclass assertions as well as its rendering class.
    // Never choose between incompatible verified mappings by query row order.
    entities.sort_by(|a, b| {
        a.source_id
            .cmp(&b.source_id)
            .then(a.class_iri.cmp(&b.class_iri))
    });
    entities.dedup_by(|a, b| a.source_id == b.source_id && a.class_iri == b.class_iri);
    let mut ambiguous = std::collections::BTreeSet::new();
    for pair in entities.windows(2) {
        if pair[0].source_id == pair[1].source_id {
            ambiguous.insert(pair[0].source_id.clone());
        }
    }
    for source in &ambiguous {
        diagnostics.push(diag(
            "AmbiguousBrickMapping",
            "Multiple graph-supported Brick classes require an explicit mapping decision".into(),
            vec![source.clone()],
        ));
    }
    entities.retain(|entity| !ambiguous.contains(&entity.source_id));
    let classes: std::collections::HashMap<_, _> = entities
        .iter()
        .map(|e| (e.source_id.clone(), e.class_iri.clone()))
        .collect();
    let mut relationships = Vec::new();
    let contains_query = format!(
        "SELECT ?parent ?predicate ?child WHERE {{ {{ ?parent <{ns}contains> ?child . BIND(<{ns}contains> AS ?predicate) }} UNION {{ ?parent <{ns}encloses> ?child . BIND(<{ns}encloses> AS ?predicate) }} UNION {{ ?parent <{ns}hasMember> ?child . BIND(<{ns}hasMember> AS ?predicate) }} }}",
        ns = s223_rdf::S223_NS
    );
    let QueryResults::Solutions(contained) = graph
        .query(&contains_query)
        .map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![diag(
            "BrickQueryFailed",
            "Expected containment rows".into(),
            vec![],
        )]);
    };
    for row in contained {
        let row = row.map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?;
        let parent = iri(&row[0].to_string());
        let predicate = iri(&row[1].to_string());
        let child = iri(&row[2].to_string());
        if classes.contains_key(&parent) && classes.contains_key(&child) {
            relationships.push(Relationship {
                source_id: parent.clone(),
                predicate_iri: if predicate.ends_with("encloses")
                    || predicate.ends_with("hasMember")
                {
                    format!("{REC_NS}includes")
                } else {
                    format!("{BRICK_NS}hasPart")
                },
                target_id: child.clone(),
                source_ids: vec![parent, child],
            });
        }
    }
    let flow_query = format!("SELECT ?connection ?a ?b ?ownerA ?ownerB ?mappedA ?mappedB ?roleA ?roleB WHERE {{ ?connection a <{ns}Connection> ; <{ns}connectsAt> ?a, ?b . FILTER(?a != ?b) ?ownerA <{ns}hasConnectionPoint> ?mappedA . ?mappedA <{ns}mapsTo>* ?a . FILTER NOT EXISTS {{ ?deeperA <{ns}mapsTo>+ ?mappedA . ?ownerDeeperA <{ns}hasConnectionPoint> ?deeperA . }} ?mappedA a ?roleA . VALUES ?roleA {{ <{ns}InletConnectionPoint> <{ns}OutletConnectionPoint> }} ?ownerB <{ns}hasConnectionPoint> ?mappedB . ?mappedB <{ns}mapsTo>* ?b . FILTER NOT EXISTS {{ ?deeperB <{ns}mapsTo>+ ?mappedB . ?ownerDeeperB <{ns}hasConnectionPoint> ?deeperB . }} ?mappedB a ?roleB . VALUES ?roleB {{ <{ns}InletConnectionPoint> <{ns}OutletConnectionPoint> }} FILTER(?ownerA != ?ownerB) }}",ns=s223_rdf::S223_NS);
    let QueryResults::Solutions(flows) = graph
        .query(&flow_query)
        .map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![diag(
            "BrickQueryFailed",
            "Expected connection rows".into(),
            vec![],
        )]);
    };
    for row in flows {
        let row = row.map_err(|e| vec![diag("BrickQueryFailed", e.to_string(), vec![])])?;
        let owner_a = iri(&row[3].to_string());
        let owner_b = iri(&row[4].to_string());
        let role_a = iri(&row[7].to_string());
        let role_b = iri(&row[8].to_string());
        let (source, target) = if role_a.ends_with("OutletConnectionPoint")
            && role_b.ends_with("InletConnectionPoint")
        {
            (owner_a, owner_b)
        } else if role_b.ends_with("OutletConnectionPoint")
            && role_a.ends_with("InletConnectionPoint")
        {
            (owner_b, owner_a)
        } else {
            continue;
        };
        if !classes.contains_key(&source) || !classes.contains_key(&target) {
            continue;
        }
        let mut source_ids = vec![
            iri(&row[0].to_string()),
            iri(&row[1].to_string()),
            iri(&row[2].to_string()),
            iri(&row[5].to_string()),
            iri(&row[6].to_string()),
        ];
        source_ids.sort();
        source_ids.dedup();
        relationships.push(Relationship {
            source_id: source,
            predicate_iri: format!("{BRICK_NS}feeds"),
            target_id: target,
            source_ids,
        });
    }
    relationships.sort_by(|a, b| {
        a.source_id
            .cmp(&b.source_id)
            .then(a.predicate_iri.cmp(&b.predicate_iri))
            .then(a.target_id.cmp(&b.target_id))
    });
    relationships.dedup_by(|a, b| {
        a.source_id == b.source_id
            && a.predicate_iri == b.predicate_iri
            && a.target_id == b.target_id
    });
    let mut containers = Vec::new();
    for entity in &entities {
        let members = relationships
            .iter()
            .filter(|r| {
                r.source_id == entity.source_id
                    && (r.predicate_iri == format!("{BRICK_NS}hasPart")
                        || r.predicate_iri == format!("{REC_NS}includes"))
            })
            .map(|r| r.target_id.clone())
            .collect::<Vec<_>>();
        if !members.is_empty() {
            containers.push(Container {
                source_id: entity.source_id.clone(),
                class_iri: entity.class_iri.clone(),
                label: entity.label.clone(),
                members,
            });
        }
    }
    Ok(BrickArtifact {
        source_ontology: SOURCE_ONTOLOGY.into(),
        source_version: SOURCE_VERSION.into(),
        entities,
        containers,
        relationships,
        diagnostics,
    })
}
fn iri(term: &str) -> String {
    term.trim_matches('<').trim_matches('>').to_string()
}
fn literal_is(
    graph: &Graph,
    subject: &str,
    predicate: &str,
    value: &str,
) -> Result<bool, Vec<Diagnostic>> {
    match graph
        .query(&format!("ASK {{ <{subject}> <{predicate}> \"{value}\" }}"))
        .map_err(|e| {
            vec![diag(
                "BrickQueryFailed",
                e.to_string(),
                vec![subject.into()],
            )]
        })? {
        QueryResults::Boolean(found) => Ok(found),
        _ => Err(vec![diag(
            "BrickQueryFailed",
            "Expected ASK result".into(),
            vec![subject.into()],
        )]),
    }
}
fn has_iri(
    graph: &Graph,
    subject: &str,
    predicate: &str,
    object: &str,
) -> Result<bool, Vec<Diagnostic>> {
    match graph
        .query(&format!("ASK {{ <{subject}> <{predicate}> <{object}> }}"))
        .map_err(|e| {
            vec![diag(
                "BrickQueryFailed",
                e.to_string(),
                vec![subject.into()],
            )]
        })? {
        QueryResults::Boolean(found) => Ok(found),
        _ => Err(vec![diag(
            "BrickQueryFailed",
            "Expected ASK result".into(),
            vec![subject.into()],
        )]),
    }
}
fn diag(code: &str, message: String, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        code: code.into(),
        severity: Severity::Warning,
        message,
        targets,
    }
}
#[cfg(test)]
mod tests;
