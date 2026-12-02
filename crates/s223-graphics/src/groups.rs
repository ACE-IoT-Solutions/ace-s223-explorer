use super::*;
use std::collections::{BTreeMap, BTreeSet};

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
}

/// Logical S223 System rendered as an assembly frame around member symbols.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SystemFrame {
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
) -> Result<Vec<SystemFrame>, Vec<Diagnostic>> {
    let query = format!(
        "SELECT ?system ?member ?assembly ?label WHERE {{ ?system a <{ns}System>; <{ns}hasMember> ?member. FILTER NOT EXISTS {{ ?system <{app}sourceProject> ?source }} OPTIONAL {{ ?system <{app}assemblyEquipment> ?assembly }} OPTIONAL {{ ?system <http://www.w3.org/2000/01/rdf-schema#label> ?label }} }}",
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
            || assembly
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
            - 24.0;
        let y = children
            .iter()
            .map(|symbol| symbol.y)
            .fold(f64::INFINITY, f64::min)
            - 48.0;
        let label = labels.get(id).cloned().unwrap_or_else(|| id.clone());
        let right = (children
            .iter()
            .map(|symbol| symbol.x + (14.0 * symbol.label.chars().count() as f64).max(48.0))
            .fold(f64::NEG_INFINITY, f64::max)
            + 24.0)
            .max(x + 24.0 + 16.0 * label.chars().count() as f64);
        let bottom = children
            .iter()
            .map(|symbol| symbol.y + 64.0)
            .fold(f64::NEG_INFINITY, f64::max)
            + 24.0;
        result.push(SystemFrame {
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
    expand_nested(&mut result)?;
    for frame in &mut result {
        frame.boundary_anchors = boundary_anchors(graph, frame, symbols)?;
    }
    Ok(result)
}

fn expand_nested(frames: &mut [SystemFrame]) -> Result<(), Vec<Diagnostic>> {
    fn expand(
        index: usize,
        frames: &mut [SystemFrame],
        visiting: &mut BTreeSet<usize>,
        done: &mut BTreeSet<usize>,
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
            expand(child, frames, visiting, done)?;
            let left = frames[index].x.min(frames[child].x - 24.0);
            let top = frames[index].y.min(frames[child].y - 48.0);
            let right = (frames[index].x + frames[index].width)
                .max(frames[child].x + frames[child].width + 24.0);
            let bottom = (frames[index].y + frames[index].height)
                .max(frames[child].y + frames[child].height + 24.0);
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
        expand(index, frames, &mut BTreeSet::new(), &mut done)?;
    }
    Ok(())
}

fn boundary_anchors(
    graph: &Graph,
    frame: &SystemFrame,
    symbols: &[Symbol],
) -> Result<Vec<BoundaryAnchor>, Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let query = format!("SELECT DISTINCT ?cp ?owner ?direction WHERE {{ <{}> <{ns}hasBoundaryConnectionPoint> ?cp. ?owner <{ns}hasConnectionPoint> ?cp. ?cp a ?direction. VALUES ?direction {{ <{ns}InletConnectionPoint> <{ns}OutletConnectionPoint> <{ns}BidirectionalConnectionPoint> }} }}", frame.id);
    let QueryResults::Solutions(rows) = graph.query(&query).map_err(|error| {
        vec![d(
            "GraphicsSystemBoundary",
            error.to_string(),
            vec![frame.id.clone()],
        )]
    })?
    else {
        return Ok(vec![]);
    };
    let mut sides: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for row in rows {
        let row = row.map_err(|error| {
            vec![d(
                "GraphicsSystemBoundary",
                error.to_string(),
                vec![frame.id.clone()],
            )]
        })?;
        sides
            .entry(iri(&row[2].to_string()))
            .or_default()
            .insert(iri(&row[0].to_string()), iri(&row[1].to_string()));
    }
    let mut anchors = Vec::new();
    for (direction, points) in sides {
        let count = points.len() as f64;
        for (index, (connection_point_id, owner_id)) in points.into_iter().enumerate() {
            let fraction = (index as f64 + 1.0) / (count + 1.0);
            let (x, y) = if direction.ends_with("#InletConnectionPoint") {
                (frame.x, frame.y + fraction * frame.height)
            } else if direction.ends_with("#OutletConnectionPoint") {
                (frame.x + frame.width, frame.y + fraction * frame.height)
            } else {
                (frame.x + fraction * frame.width, frame.y + frame.height)
            };
            anchors.push(BoundaryAnchor {
                member_paths: member_paths(graph, &connection_point_id, x, y, symbols)?,
                connection_point_id,
                owner_id,
                x,
                y,
            });
        }
    }
    anchors.sort_by(|a, b| a.connection_point_id.cmp(&b.connection_point_id));
    Ok(anchors)
}

fn member_paths(
    graph: &Graph,
    cp: &str,
    x: f64,
    y: f64,
    symbols: &[Symbol],
) -> Result<Vec<Vec<Point>>, Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let query = format!("SELECT DISTINCT ?owner ?direction WHERE {{ ?owner <{ns}hasConnectionPoint> ?inner. ?inner <{ns}mapsTo>* <{cp}>; a ?direction. VALUES ?direction {{ <{ns}InletConnectionPoint> <{ns}OutletConnectionPoint> <{ns}BidirectionalConnectionPoint> }} FILTER NOT EXISTS {{ ?deeper <{ns}mapsTo>+ ?inner }} }}");
    let QueryResults::Solutions(rows) = graph.query(&query).map_err(|error| {
        vec![d(
            "GraphicsSystemBoundary",
            error.to_string(),
            vec![cp.into()],
        )]
    })?
    else {
        return Ok(vec![]);
    };
    let mut paths = Vec::new();
    for row in rows {
        let row = row.map_err(|error| {
            vec![d(
                "GraphicsSystemBoundary",
                error.to_string(),
                vec![cp.into()],
            )]
        })?;
        let owner = iri(&row[0].to_string());
        let Some(symbol) = symbols.iter().find(|symbol| symbol.id == owner) else {
            continue;
        };
        let direction = iri(&row[1].to_string());
        let start = Point {
            x: symbol.x
                + if direction.ends_with("#InletConnectionPoint") {
                    0.0
                } else if direction.ends_with("#OutletConnectionPoint") {
                    48.0
                } else {
                    24.0
                },
            y: symbol.y + 16.0,
        };
        let middle = (start.x + x) / 2.0;
        paths.push(vec![
            start.clone(),
            Point {
                x: middle,
                y: start.y,
            },
            Point { x: middle, y },
            Point { x, y },
        ]);
    }
    paths.sort_by(|a, b| a[0].x.total_cmp(&b[0].x).then(a[0].y.total_cmp(&b[0].y)));
    Ok(paths)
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
            if anchor.connection_point_id == from_cp {
                *start = Point {
                    x: anchor.x,
                    y: anchor.y,
                };
            }
            if anchor.connection_point_id == to_cp {
                *end = Point {
                    x: anchor.x,
                    y: anchor.y,
                };
            }
        }
    }
}

pub(super) fn frame_svg(frame: &SystemFrame) -> String {
    let mut svg = format!("<g id=\"{}\" class=\"System\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"#eef5fa\" fill-opacity=\"0.5\" stroke=\"#42647b\" stroke-dasharray=\"8 4\"/><text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\">{}</text>", escape_svg(&frame.id), frame.x, frame.y, frame.width, frame.height, frame.x+12.0, frame.y+24.0, escape_svg(&frame.label));
    for anchor in &frame.boundary_anchors {
        for path in &anchor.member_paths {
            let points = path
                .iter()
                .map(|point| format!("{},{}", point.x, point.y))
                .collect::<Vec<_>>()
                .join(" ");
            svg.push_str(&format!("<polyline class=\"boundary-continuation\" points=\"{points}\" fill=\"none\" stroke=\"#42647b\" stroke-dasharray=\"3 3\"><title>Boundary projection: {}</title></polyline>", escape_svg(&anchor.connection_point_id)));
        }
        svg.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"4\" fill=\"white\" stroke=\"#42647b\"><title>{}</title></circle>", anchor.x, anchor.y, escape_svg(&anchor.connection_point_id)));
    }
    svg.push_str("</g>");
    svg
}
