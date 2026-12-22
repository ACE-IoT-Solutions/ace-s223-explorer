//! Distinct diagram terminals from actual CPs and media, independent of equipment classes.
use super::{d, iri, Diagnostic, Graph, Point, QueryResults, Scene};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
struct Port {
    owner: String,
    id: String,
    aliases: BTreeSet<String>,
    medium: String,
    direction: String,
    point: Point,
}

fn primary<'a>(ports: impl Iterator<Item = &'a Port>) -> Option<String> {
    let mut counts = BTreeMap::new();
    for p in ports {
        *counts.entry(p.medium.clone()).or_insert(0usize) += 1;
    }
    counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|p| p.0)
}

pub(super) fn apply(graph: &Graph, scene: &mut Scene) -> Result<(), Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let query=format!("SELECT ?owner ?cp ?alias ?direction ?medium WHERE {{ ?owner <{ns}hasConnectionPoint> ?cp. ?cp <{ns}mapsTo>* ?alias; a ?direction. VALUES ?direction {{ <{ns}InletConnectionPoint> <{ns}OutletConnectionPoint> <{ns}BidirectionalConnectionPoint> }} OPTIONAL {{ ?cp <{ns}hasMedium> ?medium }} FILTER NOT EXISTS {{ ?deeper <{ns}mapsTo>+ ?cp }} }}");
    let QueryResults::Solutions(rows) = graph
        .query(&query)
        .map_err(|e| vec![d("GraphicsPortQuery", e.to_string(), vec![])])?
    else {
        return Ok(());
    };
    let mut ports: BTreeMap<(String, String), Port> = BTreeMap::new();
    for row in rows {
        let row = row.map_err(|e| vec![d("GraphicsPortQuery", e.to_string(), vec![])])?;
        let owner = iri(&row[0].to_string());
        if !scene.symbols.iter().any(|s| s.id == owner)
            || scene
                .groups
                .iter()
                .any(|g| g.assembly_symbol_id.as_deref() == Some(&owner))
        {
            continue;
        }
        let id = iri(&row[1].to_string());
        let alias = iri(&row[2].to_string());
        let medium = row
            .get("medium")
            .map(|v| iri(&v.to_string()))
            .unwrap_or_default();
        let p = ports.entry((owner.clone(), id.clone())).or_insert(Port {
            owner,
            id,
            aliases: BTreeSet::new(),
            medium: medium.clone(),
            direction: iri(&row[3].to_string()),
            point: Point { x: 0., y: 0. },
        });
        let local = |s: &str| s.strip_prefix(s223_rdf::S223_NS).unwrap_or(s).to_owned();
        if p.medium.is_empty()
            || s223_model::class_is_a(&local(&medium), &local(&p.medium))
            || !s223_model::class_is_a(&local(&p.medium), &local(&medium)) && medium < p.medium
        {
            p.medium = medium;
        }
        p.aliases.insert(alias);
    }
    for symbol in &scene.symbols {
        let medium = primary(ports.values().filter(|p| p.owner == symbol.id));
        let vertical = if super::glyphs::caption(symbol).y < symbol.y {
            2
        } else {
            3
        };
        let mut sides: BTreeMap<usize, Vec<(String, String)>> = BTreeMap::new();
        for (key, p) in ports.iter().filter(|(_, p)| p.owner == symbol.id) {
            let side = if Some(&p.medium) != medium.as_ref() {
                vertical
            } else if p.direction.ends_with("#InletConnectionPoint") {
                0
            } else if p.direction.ends_with("#OutletConnectionPoint") {
                1
            } else {
                vertical
            };
            sides.entry(side).or_default().push(key.clone());
        }
        for (side, mut keys) in sides {
            let desired = |key: &(String, String)| {
                let p = &ports[key];
                let peers: Vec<_> = scene
                    .lines
                    .iter()
                    .filter_map(|line| {
                        let other = if line.from == p.owner
                            && line
                                .from_connection_point_id
                                .as_ref()
                                .is_some_and(|cp| p.aliases.contains(cp))
                        {
                            &line.to
                        } else if line.to == p.owner
                            && line
                                .to_connection_point_id
                                .as_ref()
                                .is_some_and(|cp| p.aliases.contains(cp))
                        {
                            &line.from
                        } else {
                            return None;
                        };
                        scene.symbols.iter().find(|s| &s.id == other).map(|s| {
                            if side >= 2 {
                                s.x
                            } else {
                                s.y
                            }
                        })
                    })
                    .collect();
                if peers.is_empty() {
                    0.
                } else {
                    peers.iter().sum::<f64>() / peers.len() as f64
                }
            };
            keys.sort_by(|a, b| {
                desired(a)
                    .total_cmp(&desired(b))
                    .then_with(|| ports[a].direction.cmp(&ports[b].direction))
                    .then(a.cmp(b))
            });
            let count = keys.len();
            for (index, key) in keys.into_iter().enumerate() {
                let fraction = (index + 1) as f64 / (count + 1) as f64;
                ports.get_mut(&key).unwrap().point = match side {
                    0 => Point {
                        x: symbol.x,
                        y: symbol.y + 32. * fraction,
                    },
                    1 => Point {
                        x: symbol.x + 48.,
                        y: symbol.y + 32. * fraction,
                    },
                    2 => Point {
                        x: symbol.x + 48. * fraction,
                        y: symbol.y + 32.,
                    },
                    _ => Point {
                        x: symbol.x + 48. * fraction,
                        y: symbol.y,
                    },
                };
            }
        }
    }
    let mut frames = scene.groups.clone();
    for frame in &mut frames {
        let members: Vec<_> = ports
            .values()
            .filter(|p| super::routes::contains(scene, frame, &p.owner))
            .collect();
        let main = primary(members.iter().copied());
        let mut sides: BTreeMap<usize, Vec<(usize, f64)>> = BTreeMap::new();
        for (index, anchor) in frame.boundary_anchors.iter_mut().enumerate() {
            let mut matched: Vec<_> = members
                .iter()
                .filter(|p| p.aliases.contains(&anchor.connection_point_id))
                .copied()
                .collect();
            matched.sort_by(|a, b| a.id.cmp(&b.id));
            if matched.is_empty() {
                continue;
            }
            anchor.member_paths = matched
                .iter()
                .map(|p| {
                    vec![
                        p.point.clone(),
                        Point {
                            x: anchor.x,
                            y: anchor.y,
                        },
                    ]
                })
                .collect();
            let secondary = matched.iter().any(|p| Some(&p.medium) != main.as_ref());
            let inlet = matched
                .iter()
                .all(|p| p.direction.ends_with("#InletConnectionPoint"));
            let outlet = matched
                .iter()
                .all(|p| p.direction.ends_with("#OutletConnectionPoint"));
            let side = if secondary {
                2
            } else if inlet {
                0
            } else if outlet {
                1
            } else {
                2
            };
            let coordinate = matched
                .iter()
                .map(|p| if side == 2 { p.point.x } else { p.point.y })
                .sum::<f64>()
                / matched.len() as f64;
            sides.entry(side).or_default().push((index, coordinate));
        }
        for (side, mut anchors) in sides {
            anchors.sort_by(|a, b| {
                a.1.total_cmp(&b.1).then_with(|| {
                    frame.boundary_anchors[a.0]
                        .connection_point_id
                        .cmp(&frame.boundary_anchors[b.0].connection_point_id)
                })
            });
            let count = anchors.len();
            let (low, high) = if side == 2 {
                (frame.x + 32., frame.x + frame.width - 32.)
            } else {
                (frame.y + 48., frame.y + frame.height - 32.)
            };
            let spacing = 24f64.min((high - low) / (count.max(1)) as f64);
            let mut previous = low - spacing;
            for (order, (index, desired)) in anchors.into_iter().enumerate() {
                let max = high - (count - order - 1) as f64 * spacing;
                let coordinate = desired.clamp((previous + spacing).min(max), max);
                previous = coordinate;
                let anchor = &mut frame.boundary_anchors[index];
                if side == 2 {
                    anchor.x = coordinate;
                    anchor.y = frame.y + frame.height;
                } else {
                    anchor.x = if side == 0 {
                        frame.x
                    } else {
                        frame.x + frame.width
                    };
                    anchor.y = coordinate;
                }
                for path in &mut anchor.member_paths {
                    let first = path[0].clone();
                    *path = vec![
                        first.clone(),
                        Point {
                            x: anchor.x,
                            y: first.y,
                        },
                        Point {
                            x: anchor.x,
                            y: anchor.y,
                        },
                    ];
                }
            }
        }
    }
    scene.groups = frames;
    super::ports_compound::apply(scene);
    for line in &mut scene.lines {
        for (source, id, cp) in [
            (true, &line.from, &line.from_connection_point_id),
            (false, &line.to, &line.to_connection_point_id),
        ] {
            let Some(cp) = cp else {
                continue;
            };
            if let Some(p) = ports
                .values()
                .find(|p| &p.owner == id && p.aliases.contains(cp))
            {
                if source {
                    line.path[0] = p.point.clone();
                } else {
                    let n = line.path.len();
                    line.path[n - 1] = p.point.clone();
                }
            }
        }
        let (mut start, mut end) = (line.path[0].clone(), line.path.last().unwrap().clone());
        super::groups::snap_boundaries(
            &scene.groups,
            &line.from,
            &line.to,
            line.from_connection_point_id.as_deref().unwrap_or(""),
            line.to_connection_point_id.as_deref().unwrap_or(""),
            &mut start,
            &mut end,
        );
        line.path = vec![start, end];
    }
    Ok(())
}
