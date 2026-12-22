use super::{
    d, iri, BTreeMap, BTreeSet, BoundaryAnchor, Diagnostic, FrameKind, Graph, Point, QueryResults,
    Symbol, SystemFrame,
};

pub(super) fn boundary_anchors(
    graph: &Graph,
    frame: &SystemFrame,
    symbols: &[Symbol],
    hidden: &BTreeSet<String>,
    _independent: bool,
) -> Result<Vec<BoundaryAnchor>, Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    // A drawing crossing is not the standard's dangling boundary qualifier.
    let selection = if frame.kind == FrameKind::PhysicalAssembly {
        format!("<{}> <{ns}hasConnectionPoint> ?cp.", frame.id)
    } else if let Some(assembly) = &frame.assembly_symbol_id {
        format!("<{assembly}> <{ns}hasConnectionPoint> ?cp.")
    } else {
        let id = &frame.id;
        format!(
            r"{{ <{id}> <{ns}hasMember>*/<{ns}hasBoundaryConnectionPoint> ?cp. }} UNION {{
          <{id}> (<{ns}hasMember>|<{ns}contains>)+ ?owner.
          ?owner <{ns}hasConnectionPoint> ?cp.
          ?cp <{ns}mapsTo>* ?external.
          ?connection <{ns}connectsAt> ?external, ?other.
          FILTER(?external != ?other)
          FILTER NOT EXISTS {{
            <{id}> (<{ns}hasMember>|<{ns}contains>)+ ?otherOwner.
            ?otherOwner <{ns}hasConnectionPoint> ?inner.
            ?inner <{ns}mapsTo>* ?other.
          }}
          FILTER NOT EXISTS {{
            ?cp <{ns}mapsTo>+ ?parentCp.
            <{id}> (<{ns}hasMember>|<{ns}contains>)+ ?parentOwner.
            ?parentOwner <{ns}hasConnectionPoint> ?parentCp.
          }}
        }}"
        )
    };
    let query = format!("SELECT DISTINCT ?cp ?owner ?direction WHERE {{ {{ {selection} }} ?owner <{ns}hasConnectionPoint> ?cp. ?cp a ?direction. VALUES ?direction {{ <{ns}InletConnectionPoint> <{ns}OutletConnectionPoint> <{ns}BidirectionalConnectionPoint> }} }}");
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
            let (member_connection_point_ids, member_paths) =
                member_paths(graph, &connection_point_id, x, y, symbols, hidden)?;
            anchors.push(BoundaryAnchor {
                connection_point_id,
                owner_id,
                x,
                y,
                member_paths,
                member_connection_point_ids,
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
    hidden: &BTreeSet<String>,
) -> Result<(Vec<String>, Vec<Vec<Point>>), Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let query = format!("SELECT DISTINCT ?owner ?direction ?inner WHERE {{ ?owner <{ns}hasConnectionPoint> ?inner. ?inner <{ns}mapsTo>* <{cp}>; a ?direction. VALUES ?direction {{ <{ns}InletConnectionPoint> <{ns}OutletConnectionPoint> <{ns}BidirectionalConnectionPoint> }} FILTER NOT EXISTS {{ ?deeper <{ns}mapsTo>+ ?inner }} }}");
    let QueryResults::Solutions(rows) = graph.query(&query).map_err(|error| {
        vec![d(
            "GraphicsSystemBoundary",
            error.to_string(),
            vec![cp.into()],
        )]
    })?
    else {
        return Ok((vec![], vec![]));
    };
    let mut paths = Vec::new();
    let mut ids = Vec::new();
    // Crossing connections may name an intermediate aggregate port. Keep the
    // complete alias chain, while the separate leaf query below draws only
    // continuations to visible physical ports.
    let aliases = format!("SELECT DISTINCT ?alias WHERE {{ ?alias <{ns}mapsTo>* <{cp}> }}");
    if let QueryResults::Solutions(aliases) = graph.query(&aliases).map_err(|error| {
        vec![d(
            "GraphicsSystemBoundary",
            error.to_string(),
            vec![cp.into()],
        )]
    })? {
        for alias in aliases {
            let alias = alias.map_err(|error| {
                vec![d(
                    "GraphicsSystemBoundary",
                    error.to_string(),
                    vec![cp.into()],
                )]
            })?;
            ids.push(iri(&alias[0].to_string()));
        }
    }
    for row in rows {
        let row = row.map_err(|error| {
            vec![d(
                "GraphicsSystemBoundary",
                error.to_string(),
                vec![cp.into()],
            )]
        })?;
        let owner = iri(&row[0].to_string());
        if hidden.contains(&owner) {
            continue;
        }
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
    ids.sort();
    ids.dedup();
    Ok((ids, paths))
}
