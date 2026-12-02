//! Graph-derived P&ID scene artifact and safe SVG serialization.
#![deny(missing_docs)]
use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::{Graph, QueryResults};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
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
    #[doc = "Bound equipment resource."]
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
    let mut lines = Vec::new();
    let edge_query = format!("SELECT ?c ?a ?b ?ownerA ?ownerB WHERE {{ ?c a <{ns}Connection> ; <{ns}connectsAt> ?a, ?b . FILTER(?a != ?b) ?ownerA <{ns}hasConnectionPoint> ?mappedA . ?mappedA <{ns}mapsTo>* ?a . FILTER NOT EXISTS {{ ?deeperA <{ns}mapsTo>+ ?mappedA . ?deeperOwnerA <{ns}hasConnectionPoint> ?deeperA . }} ?ownerB <{ns}hasConnectionPoint> ?mappedB . ?mappedB <{ns}mapsTo>* ?b . FILTER NOT EXISTS {{ ?deeperB <{ns}mapsTo>+ ?mappedB . ?deeperOwnerB <{ns}hasConnectionPoint> ?deeperB . }} FILTER(?ownerA != ?ownerB) }}", ns=s223_rdf::S223_NS);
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
        let (from, to) = if first <= second {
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
        let path = hint
            .filter(|c| !c.route.is_empty())
            .map(|c| c.route.iter().map(|p| Point { x: p.x, y: p.y }).collect())
            .unwrap_or_else(|| vec![Point { x: a.x, y: a.y }, Point { x: b.x, y: b.y }]);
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
        let Some(symbol) = symbols.iter().find(|s| s.id == owner) else {
            continue;
        };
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
            symbol_id: symbol.id.clone(),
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
    let width = symbols.iter().map(|s| s.x).fold(800.0, f64::max) + 80.0;
    let height = symbols.iter().map(|s| s.y).fold(600.0, f64::max) + 80.0;
    Ok(Scene {
        width,
        height,
        symbols,
        lines,
        bindings,
        diagnostics: vec![],
    })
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
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\">",
        scene.width, scene.height
    );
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
        out.push_str(&format!("<g id=\"{}\" class=\"{}\" fill=\"none\" stroke=\"#222\">{}<text x=\"{}\" y=\"{}\" fill=\"#111\">{}</text></g>",escape_svg(&s.id),escape_svg(&s.kind),glyph,s.x,s.y+50.0,escape_svg(&s.label)));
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
mod tests {
    use super::*;
    #[test]
    fn topology_changes_scene_and_svg_escapes() {
        let p = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let g = pid_model::compile(&p).unwrap();
        let s = generate(&g, &p).unwrap();
        assert!(!s.symbols.is_empty());
        assert_eq!(s.lines.len(), p.connections.len());
        assert!(s.symbols.iter().any(|symbol| symbol.kind == "Junction"));
        assert!(s.symbols.iter().any(|symbol| symbol.kind == "DomainSpace"));
        let sensor_id = "urn:pid:reference-vav:entity:sensor";
        let observed_id = "urn:pid:reference-vav:entity:supply-temp";
        assert!(s
            .bindings
            .iter()
            .any(|binding| binding.symbol_id == sensor_id && binding.property_id == observed_id));
        assert!(
            matches!(
                g.query(&format!(
                    "ASK {{ <{sensor_id}> <{}hasProperty> <{observed_id}> }}",
                    s223_rdf::S223_NS
                )),
                Ok(QueryResults::Boolean(false))
            ),
            "sensor observation is an observes binding, not hasProperty"
        );
        let line_c5 = s
            .lines
            .iter()
            .find(|line| line.id.ends_with(":c5"))
            .unwrap();
        assert!(line_c5.from.ends_with(":fan") || line_c5.to.ends_with(":fan"));
        assert!(line_c5.from.ends_with(":vav-damper") || line_c5.to.ends_with(":vav-damper"));
        let line_c11 = s
            .lines
            .iter()
            .find(|line| line.id.ends_with(":c11"))
            .unwrap();
        assert!(
            line_c11.from.ends_with(":return-air-damper")
                || line_c11.to.ends_with(":return-air-damper")
        );
        assert!(to_svg(&s).contains("class=\"Junction\""));
        assert!(to_svg(&s).contains("class=\"DomainSpace\""));
        assert!(to_svg(&s).contains("polyline"));
        assert_eq!(escape_svg("<&\"'"), "&lt;&amp;&quot;&#39;");
    }
    #[test]
    fn graph_mutations_change_edges_and_binding_units_without_project_edits() {
        use oxigraph::model::{GraphName, NamedNode, Quad, Subject, Term};
        let p = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let mut graph = pid_model::compile(&p).unwrap();
        let before = generate(&graph, &p).unwrap();
        let connection = format!("urn:pid:{}:entity:{}", p.project.id, p.connections[0].id);
        graph
            .store_mut()
            .remove(&Quad::new(
                Subject::NamedNode(NamedNode::new(&connection).unwrap()),
                NamedNode::new("http://www.w3.org/1999/02/22-rdf-syntax-ns#type").unwrap(),
                Term::NamedNode(
                    NamedNode::new(format!("{}Connection", s223_rdf::S223_NS)).unwrap(),
                ),
                GraphName::DefaultGraph,
            ))
            .unwrap();
        let property = "urn:pid:reference-vav:entity:supply-temp";
        graph
            .store_mut()
            .remove(&Quad::new(
                Subject::NamedNode(NamedNode::new(property).unwrap()),
                NamedNode::new("http://qudt.org/schema/qudt/hasUnit").unwrap(),
                Term::NamedNode(NamedNode::new("http://qudt.org/vocab/unit/DEG_C").unwrap()),
                GraphName::DefaultGraph,
            ))
            .unwrap();
        graph
            .add_iri(
                property,
                "http://qudt.org/schema/qudt/hasUnit",
                "http://qudt.org/vocab/unit/DEG_F",
            )
            .unwrap();
        let after = generate(&graph, &p).unwrap();
        assert!(after.lines.len() < before.lines.len());
        assert_eq!(
            after
                .bindings
                .iter()
                .find(|b| b.property_id == property)
                .unwrap()
                .unit_iri,
            "http://qudt.org/vocab/unit/DEG_F"
        );
    }
}
