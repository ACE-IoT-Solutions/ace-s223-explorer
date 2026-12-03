//! Graph-derived P&ID scene artifact and safe SVG serialization.
#![deny(missing_docs)]
use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::{Graph, QueryResults, RdfTerm};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
mod groups;
pub use groups::{BoundaryAnchor, FrameKind, SystemFrame};
/// Scene coordinate used by symbols and route vertices.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Point {
    #[doc = "Horizontal position."]
    pub x: f64,
    #[doc = "Vertical position."]
    pub y: f64,
}
/// Equipment symbol supported by this renderer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Symbol {
    #[doc = "RDF resource id."]
    pub id: String,
    #[doc = "Local S223 class name."]
    pub kind: String,
    #[doc = "Human readable label."]
    pub label: String,
    #[doc = "Horizontal coordinate."]
    pub x: f64,
    #[doc = "Vertical coordinate."]
    pub y: f64,
}
/// Routed graph connection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    #[doc = "S223 connection id."]
    pub id: String,
    #[doc = "Source symbol."]
    pub from: String,
    #[doc = "Destination symbol."]
    pub to: String,
    #[doc = "Route geometry."]
    pub path: Vec<Point>,
}
/// Semantic property shown on a symbol.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PointBinding {
    #[doc = "Property resource."]
    pub property_id: String,
    #[doc = "Bound equipment or logical System resource."]
    pub symbol_id: String,
    #[doc = "Display label."]
    pub label: String,
    #[doc = "QUDT unit IRI."]
    pub unit_iri: String,
}
/// Complete renderer-neutral scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    /// Graph-derived logical System assembly frames.
    pub groups: Vec<SystemFrame>,
    #[doc = "Scene width."]
    pub width: f64,
    #[doc = "Scene height."]
    pub height: f64,
    #[doc = "Renderable symbols."]
    pub symbols: Vec<Symbol>,
    #[doc = "Connections."]
    pub lines: Vec<Line>,
    #[doc = "Property bindings."]
    pub bindings: Vec<PointBinding>,
    #[doc = "Focusable diagnostics."]
    pub diagnostics: Vec<Diagnostic>,
}
/// Generate scene from RDF resources, using project layout/route hints.
pub fn generate(graph: &Graph, project: &ProjectDocument) -> Result<Scene, Vec<Diagnostic>> {
    let mut symbols = Vec::new();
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
        if !matches!(
            kind.as_str(),
            "AirHandlingUnit"
                | "Fan"
                | "Damper"
                | "Coil"
                | "TwoWayValve"
                | "Filter"
                | "Pump"
                | "SingleDuctTerminal"
                | "Junction"
                | "DomainSpace"
                | "TemperatureSensor"
        ) {
            continue;
        }
        if let Some(e) = project
            .equipment
            .iter()
            .find(|e| id == format!("urn:pid:{}:entity:{}", project.project.id, e.id))
        {
            symbols.push(Symbol {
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
    let groups = groups::frames(graph, &symbols)?;
    let mut lines = Vec::new();
    let edge_query = format!("SELECT ?c ?a ?b ?ownerA ?ownerB (EXISTS {{ ?a a <{ns}OutletConnectionPoint> }} AS ?outA) (EXISTS {{ ?b a <{ns}OutletConnectionPoint> }} AS ?outB) WHERE {{ ?c a <{ns}Connection> ; <{ns}connectsAt> ?a, ?b . FILTER(?a != ?b) ?ownerA <{ns}hasConnectionPoint> ?mappedA . ?mappedA <{ns}mapsTo>* ?a . FILTER NOT EXISTS {{ ?deeperA <{ns}mapsTo>+ ?mappedA . ?deeperOwnerA <{ns}hasConnectionPoint> ?deeperA . }} ?ownerB <{ns}hasConnectionPoint> ?mappedB . ?mappedB <{ns}mapsTo>* ?b . FILTER NOT EXISTS {{ ?deeperB <{ns}mapsTo>+ ?mappedB . ?deeperOwnerB <{ns}hasConnectionPoint> ?deeperB . }} FILTER(?ownerA != ?ownerB) }}", ns=s223_rdf::S223_NS);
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
        let forward = out_a && !out_b || out_a == out_b && first <= second;
        let (from, to) = if forward {
            (first, second)
        } else {
            (second, first)
        };
        if !seen.insert((id.clone(), from.clone(), to.clone())) {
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
        lines.push(Line { id, from, to, path });
    }
    lines.sort_by(|a, b| {
        a.id.cmp(&b.id)
            .then(a.from.cmp(&b.from))
            .then(a.to.cmp(&b.to))
    });
    let binding_query = format!(
        "SELECT ?owner ?p ?unit WHERE {{ ?owner <{ns}hasProperty> ?p . OPTIONAL {{ ?p <http://qudt.org/schema/qudt/hasUnit> ?unit . }} }}",
        ns = s223_rdf::S223_NS
    );
    let QueryResults::Solutions(properties) = graph
        .query(&binding_query)
        .map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![d(
            "GraphicsQueryFailed",
            "Expected property rows".into(),
            vec![],
        )]);
    };
    let mut bindings = Vec::new();
    for property in properties {
        let row = property.map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?;
        let owner = iri(&row[0].to_string());
        let property_id = iri(&row[1].to_string());
        if !symbols.iter().any(|symbol| symbol.id == owner)
            && !groups.iter().any(|group| group.id == owner)
        {
            continue;
        }
        let hint = project
            .properties
            .iter()
            .find(|p| property_id == format!("urn:pid:{}:entity:{}", project.project.id, p.id));
        let label = hint
            .map(|p| p.name.clone())
            .unwrap_or_else(|| property_id.clone());
        let unit_iri = row
            .get(2)
            .map(|term| iri(&term.to_string()))
            .unwrap_or_default();
        bindings.push(PointBinding {
            property_id,
            symbol_id: owner,
            label,
            unit_iri,
        });
    }
    let observation_query = format!("SELECT ?sensor ?property ?unit WHERE {{ ?sensor a <{ns}TemperatureSensor> ; <{ns}observes> ?property . ?property <http://qudt.org/schema/qudt/hasUnit> ?unit . }}",ns=s223_rdf::S223_NS);
    let QueryResults::Solutions(observations) = graph
        .query(&observation_query)
        .map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![d(
            "GraphicsQueryFailed",
            "Expected observation rows".into(),
            vec![],
        )]);
    };
    for observation in observations {
        let row = observation.map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?;
        let sensor_id = iri(&row[0].to_string());
        let property_id = iri(&row[1].to_string());
        let Some(symbol) = symbols.iter().find(|symbol| symbol.id == sensor_id) else {
            continue;
        };
        let label = project
            .properties
            .iter()
            .find(|p| property_id == format!("urn:pid:{}:entity:{}", project.project.id, p.id))
            .map(|p| p.name.clone())
            .unwrap_or_else(|| property_id.clone());
        bindings.push(PointBinding {
            property_id,
            symbol_id: symbol.id.clone(),
            label,
            unit_iri: iri(&row[2].to_string()),
        });
    }
    bindings.sort_by(|a, b| {
        a.property_id
            .cmp(&b.property_id)
            .then(a.symbol_id.cmp(&b.symbol_id))
    });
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
/// Escape text for a safe SVG text node.
pub fn escape_svg(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
/// Render a scene to a minimal SVG document with escaped content.
pub fn to_svg(scene: &Scene) -> String {
    let (mut left, mut top) = origin(&scene.symbols, &scene.lines, &scene.groups);
    for group in &scene.groups {
        left = left.min(group.x - 24.0);
        top = top.min(group.y - 24.0);
    }
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{left} {top} {} {}\">",
        scene.width, scene.height
    );
    for group in &scene.groups {
        out.push_str(&groups::frame_svg(group));
    }
    for l in &scene.lines {
        let points = l
            .path
            .iter()
            .map(|p| format!("{},{}", p.x, p.y))
            .collect::<Vec<_>>()
            .join(" ");
        out.push_str(&format!(
            "<polyline id=\"{}\" points=\"{}\" fill=\"none\" stroke=\"#555\"/>",
            escape_svg(&l.id),
            points
        ));
    }
    for s in &scene.symbols {
        if scene
            .groups
            .iter()
            .any(|group| group.assembly_symbol_id.as_deref() == Some(s.id.as_str()))
        {
            continue;
        }
        let glyph = match s.kind.as_str() {
            "Fan" => format!("<circle cx=\"{}\" cy=\"{}\" r=\"18\"/><path d=\"M {},{} l 12,-8 M {},{} l -4,14 M {},{} l -8,-10\"/>",s.x+24.0,s.y+18.0,s.x+24.0,s.y+18.0,s.x+24.0,s.y+18.0,s.x+24.0,s.y+18.0),
            "Damper" => format!("<rect x=\"{}\" y=\"{}\" width=\"48\" height=\"32\"/><path d=\"M {},{} l 38,-24\"/>",s.x,s.y,s.x+5.0,s.y+28.0),
            "Coil" => format!("<rect x=\"{}\" y=\"{}\" width=\"48\" height=\"32\"/><path d=\"M {},{} l 8,-18 8,18 8,-18 8,18 8,-18\"/>",s.x,s.y,s.x+4.0,s.y+25.0),
            "TwoWayValve" => format!("<path d=\"M {},{} l 24,16 -24,16 z M {},{} l 24,16\"/>",s.x,s.y,s.x+24.0,s.y),
            "Filter" => format!("<rect x=\"{}\" y=\"{}\" width=\"48\" height=\"32\"/><path d=\"M {},{} l 32,24 M {},{} l 32,-24\"/>",s.x,s.y,s.x+8.0,s.y+4.0,s.x+8.0,s.y+28.0),
            "Pump" => format!("<circle cx=\"{}\" cy=\"{}\" r=\"16\"/><path d=\"M {},{} l 18,0 -8,-8 M {},{} l 8,8 -8,8\"/>",s.x+24.0,s.y+16.0,s.x+8.0,s.y+16.0,s.x+26.0,s.y+16.0),
            "SingleDuctTerminal" => format!("<rect x=\"{}\" y=\"{}\" width=\"48\" height=\"32\"/><path d=\"M {},{} l 24,24 M {},{} l 24,-24\"/>",s.x,s.y,s.x+12.0,s.y+4.0,s.x+12.0,s.y+28.0),
            "Junction" => format!("<circle cx=\"{}\" cy=\"{}\" r=\"20\"/><path d=\"M {},{} h 28 M {},{} v 28 M {},{} l 16,16\"/>",s.x+24.0,s.y+24.0,s.x+24.0,s.y+24.0,s.x+24.0,s.y+24.0,s.x+24.0,s.y+24.0),
            "DomainSpace" => format!("<path d=\"M {},{} h 48 v 36 h -48 z\" stroke-dasharray=\"4 3\"/><path d=\"M {},{} h 48\"/>",s.x,s.y,s.x,s.y+18.0),
            "TemperatureSensor" => format!("<circle cx=\"{}\" cy=\"{}\" r=\"10\"/><path d=\"M {},{} v -18\"/>",s.x+24.0,s.y+20.0,s.x+24.0,s.y+20.0),
            _ => format!("<rect x=\"{}\" y=\"{}\" width=\"48\" height=\"32\"/>",s.x,s.y),
        };
        out.push_str(&format!("<g id=\"{}\" class=\"{}\" fill=\"none\" stroke=\"#222\">{}<text x=\"{}\" y=\"{}\" fill=\"#111\" stroke=\"none\" font-family=\"sans-serif\" font-size=\"14\">{}</text></g>",escape_svg(&s.id),escape_svg(&s.kind),glyph,s.x,s.y+50.0,escape_svg(&s.label)));
    }
    out.push_str("</svg>");
    out
}
fn iri(s: &str) -> String {
    s.trim_matches('<').trim_matches('>').to_string()
}
fn d(code: &str, message: String, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        code: code.into(),
        severity: Severity::Error,
        message,
        targets,
    }
}
#[cfg(test)]
mod group_tests;
#[cfg(test)]
mod physical_tests;
#[cfg(test)]
mod tests;
