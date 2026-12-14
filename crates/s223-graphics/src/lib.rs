//! Graph-derived P&ID scene artifact and safe SVG serialization.
#![deny(missing_docs)]
use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::{Graph, QueryResults, RdfTerm};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
mod binding_metadata;
mod bindings;
mod glyphs;
mod model;
pub use model::*;
mod groups;
mod layout;
mod layout_graph;
mod layout_pipeline;
mod layout_place;
mod layout_systems;
mod measurement;
mod measurement_equipment;
mod measurement_svg;
mod medium_cues;
mod operator;
mod operator_equipment;
mod operator_spatial;
mod operator_svg;
mod operator_text;
mod operator_types;
mod operator_values;
mod ports;
mod ports_compound;
mod quality;
mod route_requests;
mod routes;
mod routes_optimization;
mod svg;
pub use groups::{BoundaryAnchor, FrameKind, SystemFrame};
pub use operator::{render_operator, render_operator_with_faults};
pub use operator_types::*;
pub use svg::{escape_svg, to_svg};
/// Independently generate topology, layout and symbols from inferred S223.
/// The compatibility hints argument is ignored; editor coordinates are not diagram input.
pub fn generate_graph(
    graph: &Graph,
    _hints: Option<&ProjectDocument>,
) -> Result<Scene, Vec<Diagnostic>> {
    let projection = pid_model::project_graph(graph, None)?;
    let mut scene = layout_pipeline::generate(&projection.graph, &projection.document)?;
    scene.diagnostics.extend(projection.diagnostics.clone());
    let mut value = serde_json::to_value(scene)
        .map_err(|e| vec![d("GraphicsSerialization", e.to_string(), vec![])])?;
    projection.restore_json(&mut value);
    serde_json::from_value(value)
        .map_err(|e| vec![d("GraphicsSerialization", e.to_string(), vec![])])
}
/// Compatibility entry point; all scene semantics and placement still derive from RDF.
pub fn generate(graph: &Graph, _project: &ProjectDocument) -> Result<Scene, Vec<Diagnostic>> {
    generate_graph(graph, None)
}
fn generate_scene(
    graph: &Graph,
    project: &ProjectDocument,
    independent: bool,
) -> Result<Scene, Vec<Diagnostic>> {
    let application = graph
        .application_union()
        .map_err(|e| vec![d("ApplicationMetadata", e.to_string(), vec![])])?;
    let graph = &application;
    let mut symbols = Vec::new();
    let instrument_labels = pid_model::instrument_labels(project);
    let catalog = s223_model::equipment_catalog();
    let classes: std::collections::BTreeSet<_> =
        catalog.iter().map(|t| t.s223_class.as_str()).collect();
    let query = format!(
        "SELECT ?s ?type WHERE {{ ?s a ?type . FILTER(STRSTARTS(STR(?type), \"{}\")) }}",
        s223_rdf::S223_NS
    );
    let QueryResults::Solutions(rows) = graph
        .query(&query)
        .map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![d(
            "GraphicsQueryFailed",
            "Expected rows".into(),
            vec![],
        )]);
    };
    for row in rows {
        let r = row.map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?;
        let id = iri(&r[0].to_string());
        let kind = iri(&r[1].to_string())
            .strip_prefix(s223_rdf::S223_NS)
            .unwrap_or("Unknown")
            .to_string();
        if !classes.contains(kind.as_str()) {
            continue;
        }
        if let Some(e) = project
            .equipment
            .iter()
            .find(|e| id == format!("urn:pid:{}:entity:{}", project.project.id, e.id))
        {
            let expected = catalog
                .iter()
                .find(|t| t.id == e.template)
                .expect("known template")
                .s223_class
                .clone();
            if expected != kind {
                if !s223_model::class_is_a(&expected, &kind)
                    && !s223_model::class_is_a(&kind, &expected)
                {
                    return Err(vec![d(
                        "GraphicsSymbolClass",
                        "Resource has multiple unrelated supported symbol classes".into(),
                        vec![e.id.clone()],
                    )]);
                }
                continue;
            }
            symbols.push(Symbol {
                controller_loops: instrument_labels.controllers.get(&e.id).cloned(),
                instrument_tag: instrument_labels.sensors.get(&e.id).map(|i| i.1.clone()),
                measurement_code: instrument_labels.sensors.get(&e.id).map(|i| i.0.clone()),
                id,
                kind,
                label: e.name.clone(),
                x: e.layout.x,
                y: e.layout.y,
            });
        }
    }
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    for equipment in &project.equipment {
        let id = format!("urn:pid:{}:entity:{}", project.project.id, equipment.id);
        let count = symbols.iter().filter(|symbol| symbol.id == id).count();
        if count != 1 {
            return Err(vec![d(
                "GraphicsSymbolClass",
                format!(
                    "{} has {count} supported symbol classes; exactly one is required",
                    equipment.id
                ),
                vec![id],
            )]);
        }
    }
    let groups = groups::frames(graph, &symbols, independent)?;
    let mut lines = Vec::new();
    let edge_query = format!("SELECT ?c ?a ?b ?ownerA ?ownerB ?mappedA ?mappedB ?medium (EXISTS {{ ?rolePointA <{ns}mapsTo>* ?a . {{ ?rolePointA <{ns}hasRole> <{ns}Role-Condenser> }} UNION {{ ?roleOwnerA <{ns}hasConnectionPoint> ?rolePointA ; <{ns}hasRole> <{ns}Role-Condenser> }} }} AS ?condenserA) (EXISTS {{ ?rolePointB <{ns}mapsTo>* ?b . {{ ?rolePointB <{ns}hasRole> <{ns}Role-Condenser> }} UNION {{ ?roleOwnerB <{ns}hasConnectionPoint> ?rolePointB ; <{ns}hasRole> <{ns}Role-Condenser> }} }} AS ?condenserB) (EXISTS {{ ?a a <{ns}OutletConnectionPoint> }} AS ?outA) (EXISTS {{ ?b a <{ns}OutletConnectionPoint> }} AS ?outB) WHERE {{ ?c a <{ns}Connection> ; <{ns}connectsAt> ?a, ?b . OPTIONAL {{ ?c <{ns}hasMedium> ?medium }} FILTER(?a != ?b) ?ownerA <{ns}hasConnectionPoint> ?mappedA . ?mappedA <{ns}mapsTo>* ?a . FILTER NOT EXISTS {{ ?deeperA <{ns}mapsTo>+ ?mappedA . ?deeperOwnerA <{ns}hasConnectionPoint> ?deeperA . }} ?ownerB <{ns}hasConnectionPoint> ?mappedB . ?mappedB <{ns}mapsTo>* ?b . FILTER NOT EXISTS {{ ?deeperB <{ns}mapsTo>+ ?mappedB . ?deeperOwnerB <{ns}hasConnectionPoint> ?deeperB . }} FILTER(?mappedA != ?mappedB) }} ORDER BY STR(?c) STR(?mappedA) STR(?mappedB) STR(?a) STR(?b)", ns=s223_rdf::S223_NS);
    let QueryResults::Solutions(edges) = graph
        .query(&edge_query)
        .map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![d(
            "GraphicsQueryFailed",
            "Expected edge rows".into(),
            vec![],
        )]);
    };
    let mut seen = std::collections::BTreeSet::new();
    for edge in edges {
        let row = edge.map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?;
        let id = iri(&row[0].to_string());
        let first = iri(&row[3].to_string());
        let second = iri(&row[4].to_string());
        let out_a =
            matches!(row.get("outA"), Some(RdfTerm::Literal(value)) if value.value() == "true");
        let out_b =
            matches!(row.get("outB"), Some(RdfTerm::Literal(value)) if value.value() == "true");
        let forward = out_a && !out_b
            || out_a == out_b
                && (&first, iri(&row[1].to_string())) <= (&second, iri(&row[2].to_string()));
        let (from, to) = if forward {
            (first, second)
        } else {
            (second, first)
        };
        let physical_a = iri(&row.get("mappedA").unwrap().to_string());
        let physical_b = iri(&row.get("mappedB").unwrap().to_string());
        let physical = if forward {
            (physical_a, physical_b)
        } else {
            (physical_b, physical_a)
        };
        if !seen.insert((id.clone(), physical.0, physical.1)) {
            continue;
        }
        let (Some(a), Some(b)) = (
            symbols.iter().find(|x| x.id == from),
            symbols.iter().find(|x| x.id == to),
        ) else {
            continue;
        };
        let hint = project
            .connections
            .iter()
            .find(|c| id == format!("urn:pid:{}:entity:{}", project.project.id, c.id));
        let mut start = Point {
            x: a.x + 24.0,
            y: a.y + 16.0,
        };
        let mut end = Point {
            x: b.x + 24.0,
            y: b.y + 16.0,
        };
        let (from_cp, to_cp) = if forward {
            (&row[1], &row[2])
        } else {
            (&row[2], &row[1])
        };
        groups::snap_boundaries(
            &groups,
            &from,
            &to,
            &iri(&from_cp.to_string()),
            &iri(&to_cp.to_string()),
            &mut start,
            &mut end,
        );
        let mut path = vec![start.clone()];
        if let Some(route) = hint.filter(|connection| !connection.route.is_empty()) {
            path.extend(route.route.iter().map(|point| Point {
                x: point.x,
                y: point.y,
            }));
        } else {
            let middle = (start.x + end.x) / 2.0;
            path.extend([
                Point {
                    x: middle,
                    y: start.y,
                },
                Point {
                    x: middle,
                    y: end.y,
                },
            ]);
        }
        path.push(end);
        let condenser = ["condenserA", "condenserB"].iter().any(
            |key| matches!(row.get(*key), Some(RdfTerm::Literal(value)) if value.value() == "true"),
        );
        let roles = if condenser {
            vec!["Role-Condenser"]
        } else {
            vec![]
        };
        lines.push(Line {
            directed: out_a != out_b,
            line_class: pid_model::editor::line_conventions::line_class_with_roles(
                row.get("medium").map(|t| iri(&t.to_string())).as_deref(),
                &roles,
            )
            .into(),
            medium_iri: row.get("medium").map(|t| iri(&t.to_string())),
            id,
            from,
            to,
            path,
            from_connection_point_id: Some(iri(&from_cp.to_string())),
            to_connection_point_id: Some(iri(&to_cp.to_string())),
        });
    }
    lines.sort_by(|a, b| {
        a.id.cmp(&b.id)
            .then(a.from.cmp(&b.from))
            .then(a.to.cmp(&b.to))
    });
    let bindings = bindings::generate(graph, project, &symbols, &groups)?;
    // SVG labels use 14px sans-serif; reserve a conservative full em per character.
    let width = symbols
        .iter()
        .filter(|symbol| {
            !groups
                .iter()
                .any(|group| group.assembly_symbol_id.as_deref() == Some(symbol.id.as_str()))
        })
        .map(|s| s.x + 14.0 * s.label.chars().count() as f64 + 24.0)
        .chain(
            lines
                .iter()
                .flat_map(|line| line.path.iter().map(|point| point.x + 24.0)),
        )
        .fold(880.0, f64::max);
    let height = symbols
        .iter()
        .filter(|symbol| {
            !groups
                .iter()
                .any(|group| group.assembly_symbol_id.as_deref() == Some(symbol.id.as_str()))
        })
        .map(|s| {
            s.y + 100.0 + 18.0 * bindings.iter().filter(|b| b.symbol_id == s.id).count() as f64
        })
        .chain(
            lines
                .iter()
                .flat_map(|line| line.path.iter().map(|point| point.y + 24.0)),
        )
        .fold(680.0, f64::max);
    let (mut left, mut top) = origin(&symbols, &lines, &groups);
    let (mut width, mut height) = (width, height);
    for group in &groups {
        left = left.min(group.x - 24.0);
        top = top.min(group.y - 24.0);
        width = width.max(group.x + group.width + 24.0);
        height = height.max(group.y + group.height + 24.0);
    }
    Ok(Scene {
        groups,
        width: width - left,
        height: height - top,
        symbols,
        lines,
        bindings,
        diagnostics: vec![],
    })
}
fn origin(symbols: &[Symbol], lines: &[Line], groups: &[SystemFrame]) -> (f64, f64) {
    let left = symbols
        .iter()
        .filter(|symbol| {
            !groups
                .iter()
                .any(|group| group.assembly_symbol_id.as_deref() == Some(symbol.id.as_str()))
        })
        .map(|symbol| symbol.x)
        .chain(
            lines
                .iter()
                .flat_map(|line| line.path.iter().map(|point| point.x)),
        )
        .fold(0.0, f64::min);
    let top = symbols
        .iter()
        .filter(|symbol| {
            !groups
                .iter()
                .any(|group| group.assembly_symbol_id.as_deref() == Some(symbol.id.as_str()))
        })
        .map(|symbol| symbol.y)
        .chain(
            lines
                .iter()
                .flat_map(|line| line.path.iter().map(|point| point.y)),
        )
        .fold(0.0, f64::min);
    (
        if left < 0.0 { left - 24.0 } else { 0.0 },
        if top < 0.0 { top - 24.0 } else { 0.0 },
    )
}
fn iri(s: &str) -> String {
    s.trim_matches('<').trim_matches('>').to_string()
}
fn d(code: &str, message: String, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: Some("hmi".into()),
        code: code.into(),
        severity: Severity::Error,
        message,
        targets,
    }
}
#[cfg(test)]
mod group_tests;
#[cfg(test)]
mod independent_tests;
#[cfg(test)]
mod layout_combinations_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod physical_tests;
#[cfg(test)]
mod quality_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod service_tests;
