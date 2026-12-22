use super::{
    d, escape_svg, iri, Deserialize, Diagnostic, Graph, Line, Point, QueryResults, RdfTerm,
    Serialize, Symbol, TS,
};
mod boundaries;
use std::collections::{BTreeMap, BTreeSet};

/// Semantic basis of a rendered container, independent of its visual shape.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FrameKind {
    /// A physical Equipment assembly proven by s223:contains.
    PhysicalAssembly,
    /// A separately declared logical s223:System proven by hasMember.
    LogicalSystem,
}

/// A graph-proven System boundary connection point placed on its frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryAnchor {
    /// Original physical connection-point IRI.
    pub connection_point_id: String,
    /// Equipment resource that owns this connection point.
    pub owner_id: String,
    /// Horizontal coordinate on the frame boundary.
    pub x: f64,
    /// Vertical coordinate on the frame boundary.
    pub y: f64,
    /// Presentation-only paths from physical member ports to this exposed boundary.
    pub member_paths: Vec<Vec<Point>>,
    /// Actual CP IRIs in the boundary's mapsTo alias chain, including intermediate assemblies.
    pub member_connection_point_ids: Vec<String>,
}

/// Physical Equipment assembly or logical S223 System frame around its components.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SystemFrame {
    /// Physical assembly or logical System semantic basis.
    pub kind: FrameKind,
    /// Actual S223 class of the owning resource.
    pub class_iri: String,
    /// System resource IRI.
    pub id: String,
    /// System label.
    pub label: String,
    /// Direct graph-proven member resource IRIs, including nested systems.
    pub members: Vec<String>,
    /// Optional physical assembly whose standalone glyph is replaced by this frame.
    pub assembly_symbol_id: Option<String>,
    /// Original equipment connection points shown at the System boundary.
    pub boundary_anchors: Vec<BoundaryAnchor>,
    /// Left frame coordinate.
    pub x: f64,
    /// Top frame coordinate.
    pub y: f64,
    /// Frame width.
    pub width: f64,
    /// Frame height.
    pub height: f64,
}

pub(super) fn frames(
    graph: &Graph,
    symbols: &[Symbol],
    independent: bool,
) -> Result<Vec<SystemFrame>, Vec<Diagnostic>> {
    let query = format!(
        "SELECT ?system ?member ?assembly ?label WHERE {{ ?system a <{ns}System>; <{ns}hasMember> ?member. FILTER NOT EXISTS {{ ?system <{app}projectRoot> true }} OPTIONAL {{ ?system <{app}assemblyEquipment> ?assembly }} OPTIONAL {{ ?system <http://www.w3.org/2000/01/rdf-schema#label> ?label }} }}",
        ns = s223_rdf::S223_NS, app = pid_model::APP_NS
    );
    let QueryResults::Solutions(rows) = graph
        .query(&query)
        .map_err(|error| vec![d("GraphicsSystemQuery", error.to_string(), vec![])])?
    else {
        return Err(vec![d(
            "GraphicsSystemQuery",
            "Expected rows".into(),
            vec![],
        )]);
    };
    let mut members: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut assemblies = BTreeMap::new();
    let mut labels = BTreeMap::new();
    let mut physical = BTreeMap::new();
    for row in rows {
        let row = row.map_err(|error| vec![d("GraphicsSystemQuery", error.to_string(), vec![])])?;
        let system = iri(&row[0].to_string());
        members
            .entry(system.clone())
            .or_default()
            .insert(iri(&row[1].to_string()));
        if let Some(assembly) = row.get("assembly") {
            assemblies.insert(system.clone(), iri(&assembly.to_string()));
        }
        if let Some(RdfTerm::Literal(label)) = row.get("label") {
            labels.insert(system, label.value().to_owned());
        }
    }
    let QueryResults::Solutions(rows) = graph
        .query(&format!(
            "SELECT ?owner ?member WHERE {{ ?owner <{}contains> ?member }}",
            s223_rdf::S223_NS
        ))
        .map_err(|error| vec![d("GraphicsContainmentQuery", error.to_string(), vec![])])?
    else {
        return Err(vec![]);
    };
    for row in rows {
        let row =
            row.map_err(|error| vec![d("GraphicsContainmentQuery", error.to_string(), vec![])])?;
        let owner = iri(&row[0].to_string());
        let Some(symbol) = symbols.iter().find(|symbol| {
            symbol.id == owner && !matches!(symbol.kind.as_str(), "Junction" | "DomainSpace")
        }) else {
            continue;
        };
        members
            .entry(owner.clone())
            .or_default()
            .insert(iri(&row[1].to_string()));
        assemblies.insert(owner.clone(), owner.clone());
        labels.insert(owner.clone(), symbol.label.clone());
        physical.insert(owner, format!("{}{}", s223_rdf::S223_NS, symbol.kind));
    }
    let padding = if independent { 64.0 } else { 24.0 };
    let mut result = Vec::new();
    let hidden: BTreeSet<_> = assemblies.values().cloned().collect();
    for (id, direct) in &members {
        let assembly = assemblies.get(id).cloned();
        let mut descendants = BTreeSet::new();
        let mut pending: Vec<_> = direct.iter().cloned().collect();
        while let Some(member) = pending.pop() {
            if descendants.insert(member.clone()) {
                pending.extend(members.get(&member).into_iter().flatten().cloned());
            }
        }
        let children: Vec<_> = symbols
            .iter()
            .filter(|symbol| descendants.contains(&symbol.id) && !hidden.contains(&symbol.id))
            .collect();
        if children.is_empty()
            || !physical.contains_key(id)
                && assembly
                    .as_ref()
                    .is_some_and(|assembly| !direct.contains(assembly))
        {
            return Err(vec![d(
                "GraphicsSystemMembers",
                "An assembly frame needs its assembly and visible component members".into(),
                vec![id.clone()],
            )]);
        }
        let x = children
            .iter()
            .map(|symbol| symbol.x)
            .fold(f64::INFINITY, f64::min)
            - padding;
        let y = children
            .iter()
            .map(|symbol| symbol.y)
            .fold(f64::INFINITY, f64::min)
            - if independent { 64.0 } else { 48.0 };
        let label = labels.get(id).cloned().unwrap_or_else(|| id.clone());
        let right = (children
            .iter()
            .map(|symbol| {
                symbol.x
                    + ((if independent { 8.0 } else { 14.0 }) * symbol.label.chars().count() as f64)
                        .max(48.0)
            })
            .fold(f64::NEG_INFINITY, f64::max)
            + padding)
            .max(x + padding + 16.0 * label.chars().count() as f64);
        let bottom = children
            .iter()
            .map(|symbol| symbol.y + 64.0)
            .fold(f64::NEG_INFINITY, f64::max)
            + padding;
        result.push(SystemFrame {
            kind: if physical.contains_key(id) {
                FrameKind::PhysicalAssembly
            } else {
                FrameKind::LogicalSystem
            },
            class_iri: physical
                .get(id)
                .cloned()
                .unwrap_or_else(|| format!("{}System", s223_rdf::S223_NS)),
            label,
            id: id.clone(),
            members: direct.iter().cloned().collect(),
            assembly_symbol_id: assembly,
            boundary_anchors: vec![],
            x,
            y,
            width: right - x,
            height: bottom - y,
        });
    }
    expand_nested(&mut result, padding)?;
    for frame in &mut result {
        frame.boundary_anchors =
            boundaries::boundary_anchors(graph, frame, symbols, &hidden, independent)?;
    }
    Ok(result)
}

fn expand_nested(frames: &mut [SystemFrame], padding: f64) -> Result<(), Vec<Diagnostic>> {
    fn expand(
        index: usize,
        frames: &mut [SystemFrame],
        visiting: &mut BTreeSet<usize>,
        done: &mut BTreeSet<usize>,
        padding: f64,
    ) -> Result<(), Vec<Diagnostic>> {
        if done.contains(&index) {
            return Ok(());
        }
        if !visiting.insert(index) {
            return Err(vec![d(
                "GraphicsSystemCycle",
                "System frame membership is cyclic".into(),
                vec![frames[index].id.clone()],
            )]);
        }
        let children: Vec<_> = frames
            .iter()
            .enumerate()
            .filter(|(_, child)| frames[index].members.contains(&child.id))
            .map(|(child, _)| child)
            .collect();
        for child in children {
            expand(child, frames, visiting, done, padding)?;
            let left = frames[index].x.min(frames[child].x - padding);
            let top = frames[index].y.min(frames[child].y - 48.0);
            let right = (frames[index].x + frames[index].width)
                .max(frames[child].x + frames[child].width + padding);
            let bottom = (frames[index].y + frames[index].height)
                .max(frames[child].y + frames[child].height + padding);
            frames[index].x = left;
            frames[index].y = top;
            frames[index].width = right - left;
            frames[index].height = bottom - top;
        }
        visiting.remove(&index);
        done.insert(index);
        Ok(())
    }
    let mut done = BTreeSet::new();
    for index in 0..frames.len() {
        expand(index, frames, &mut BTreeSet::new(), &mut done, padding)?;
    }
    Ok(())
}

pub(super) fn snap_boundaries(
    groups: &[SystemFrame],
    from: &str,
    to: &str,
    from_cp: &str,
    to_cp: &str,
    start: &mut Point,
    end: &mut Point,
) {
    fn contains(groups: &[SystemFrame], group: &SystemFrame, owner: &str) -> bool {
        if group.assembly_symbol_id.as_deref() == Some(owner) {
            return true;
        }
        let mut pending = group.members.clone();
        let mut seen = BTreeSet::new();
        while let Some(member) = pending.pop() {
            if member == owner {
                return true;
            }
            if seen.insert(member.clone()) {
                if let Some(nested) = groups.iter().find(|group| group.id == member) {
                    pending.extend(nested.members.iter().cloned());
                }
            }
        }
        false
    }
    let mut crossed: Vec<_> = groups
        .iter()
        .filter(|group| contains(groups, group, from) != contains(groups, group, to))
        .collect();
    // Nested enclosing frames are strictly larger; the outermost crossing wins.
    crossed.sort_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)));
    for group in crossed {
        for anchor in &group.boundary_anchors {
            if anchor.connection_point_id == from_cp
                || anchor
                    .member_connection_point_ids
                    .iter()
                    .any(|cp| cp == from_cp)
            {
                *start = Point {
                    x: anchor.x,
                    y: anchor.y,
                };
            }
            if anchor.connection_point_id == to_cp
                || anchor
                    .member_connection_point_ids
                    .iter()
                    .any(|cp| cp == to_cp)
            {
                *end = Point {
                    x: anchor.x,
                    y: anchor.y,
                };
            }
        }
    }
}

pub(super) fn frame_svg(frame: &SystemFrame, lines: &[Line]) -> String {
    let frame_class = if frame.kind == FrameKind::PhysicalAssembly {
        "PhysicalAssembly"
    } else {
        "System"
    };
    let mut svg = format!("<g id=\"{}\" class=\"{frame_class}\" data-class-iri=\"{}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"var(--ace-bg-panel,#F1F5FA)\" fill-opacity=\"0.5\" stroke=\"var(--ace-border-strong,#8993A4)\" stroke-dasharray=\"8 4\"/><text x=\"{}\" y=\"{}\" font-family=\"var(--ace-font-heading,Source Sans 3,sans-serif)\" font-size=\"16\" fill=\"var(--ace-text,#2A2E3C)\">{}</text>", escape_svg(&frame.id), escape_svg(&frame.class_iri), frame.x, frame.y, frame.width, frame.height, frame.x+12.0, frame.y+24.0, escape_svg(&frame.label));
    for anchor in &frame.boundary_anchors {
        // A mapsTo projection continues the actual connected process medium;
        // it must not look like an instrument's measurement association.
        let matches = |cp: &Option<String>| {
            cp.as_ref().is_some_and(|cp| {
                cp == &anchor.connection_point_id || anchor.member_connection_point_ids.contains(cp)
            })
        };
        let service = lines.iter().find(|line| {
            matches(&line.from_connection_point_id) || matches(&line.to_connection_point_id)
        });
        let class = escape_svg(service.map_or("unclassified", |line| line.line_class.as_str()));
        let medium = escape_svg(
            service
                .and_then(|line| line.medium_iri.as_deref())
                .unwrap_or(""),
        );
        let unknown = if service.is_none() {
            " stroke-dasharray=\"3 3\""
        } else {
            ""
        };
        for path in &anchor.member_paths {
            let points = path
                .iter()
                .map(|point| format!("{},{}", point.x, point.y))
                .collect::<Vec<_>>()
                .join(" ");
            svg.push_str(&format!("<polyline class=\"boundary-continuation {class}\" data-medium-iri=\"{medium}\" points=\"{points}\"{unknown}><title>mapsTo boundary projection: {}</title></polyline>", escape_svg(&anchor.connection_point_id)));
        }
        svg.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"4\" fill=\"var(--ace-bg-elevated,#FFFFFF)\" stroke=\"var(--ace-border-strong,#8993A4)\"><title>{}</title></circle>", anchor.x, anchor.y, escape_svg(&anchor.connection_point_id)));
    }
    svg.push_str("</g>");
    svg
}
