//! Native collapsed/expanded Brick presentation derived only from a `BrickArtifact`.
use crate::diagram_layout::{
    class_label, cyclic_containers, descendants, diagnostic, entity_map, is_composition, node_dims,
    placement_ranks,
};
use crate::{
    BrickArtifact, BrickDiagram, BrickDiagramFeed, BrickDiagramNode, BrickPointRow, DiagramPoint,
    EntityKind, Flow, SelectionProvenance,
};
use std::collections::{BTreeMap, BTreeSet};

/// Build a native diagram from a graph-derived Brick artifact and exact expanded IRIs.
pub fn diagram(artifact: &BrickArtifact, expanded_ids: &[String]) -> BrickDiagram {
    let mut diagnostics = artifact.diagnostics.clone();
    let entities = entity_map(artifact);
    let containers = artifact
        .containers
        .iter()
        .map(|c| (c.source_id.as_str(), c))
        .collect::<BTreeMap<_, _>>();
    let requested = expanded_ids.iter().cloned().collect::<BTreeSet<_>>();
    let mut selection_provenance = Vec::new();
    for id in &requested {
        let is_project_root = containers
            .get(id.as_str())
            .is_some_and(|container| container.project_root);
        let accepted = containers.contains_key(id.as_str())
            && !is_project_root
            && !containers[id.as_str()].members.is_empty();
        selection_provenance.push(SelectionProvenance {
            requested_id: id.clone(),
            accepted,
            reason: if accepted {
                "Exact container IRI resolved".into()
            } else if is_project_root {
                "Compiler project root is transparent in the Brick diagram".into()
            } else {
                "No expandable projected container has this exact IRI".into()
            },
        });
        if !accepted {
            diagnostics.push(diagnostic(
                if is_project_root {
                    "BrickProjectRootNotExpandable"
                } else {
                    "UnknownBrickExpansion"
                },
                if is_project_root {
                    "The graph-marked compiler project root is bookkeeping, not a Brick container"
                } else {
                    "Requested resource is not an expandable projected container"
                },
                id,
            ));
        }
    }
    let mut membership = BTreeMap::<String, BTreeSet<String>>::new();
    for relation in artifact
        .relationships
        .iter()
        .filter(|r| is_composition(&r.predicate_iri))
    {
        if containers.contains_key(relation.source_id.as_str())
            && !containers[relation.source_id.as_str()].project_root
            && entities.contains_key(relation.target_id.as_str())
        {
            membership
                .entry(relation.source_id.clone())
                .or_default()
                .insert(relation.target_id.clone());
        }
    }
    // Artifact container members are the authoritative direct membership fallback.
    for container in &artifact.containers {
        if container.project_root {
            continue;
        }
        for child in &container.members {
            if entities.contains_key(child.as_str()) {
                membership
                    .entry(container.source_id.clone())
                    .or_default()
                    .insert(child.clone());
            }
        }
    }
    let cyclic = cyclic_containers(&membership);
    for id in &cyclic {
        diagnostics.push(diagnostic(
            "BrickContainerCycle",
            "Container membership cycle prevents safe collapse",
            id,
        ));
    }
    let mut active_expanded = BTreeSet::new();
    for selection in &mut selection_provenance {
        let expandable = !cyclic.contains(&selection.requested_id)
            && descendants(&selection.requested_id, &membership)
                .iter()
                .any(|child| {
                    entities
                        .get(child.as_str())
                        .is_some_and(|e| e.kind != EntityKind::Point)
                });
        if expandable {
            active_expanded.insert(selection.requested_id.clone());
            selection.accepted = true;
            selection.reason = "Exact projected container expanded".into();
        } else if selection.accepted {
            selection.accepted = false;
            selection.reason = if cyclic.contains(&selection.requested_id) {
                "Container cycle prevents expansion".into()
            } else {
                "Container has no resolved drawable members".into()
            };
            diagnostics.push(diagnostic(
                "BrickExpansionUnavailable",
                selection.reason.clone(),
                &selection.requested_id,
            ));
        }
    }
    let mut parents = BTreeMap::<String, BTreeSet<String>>::new();
    for (parent, children) in &membership {
        if cyclic.contains(parent) {
            continue;
        }
        for child in children {
            if !cyclic.contains(child) {
                parents
                    .entry(child.clone())
                    .or_default()
                    .insert(parent.clone());
            }
        }
    }
    let ambiguous = parents
        .iter()
        .filter(|(_, p)| p.len() > 1)
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>();
    for id in &ambiguous {
        diagnostics.push(diagnostic(
            "AmbiguousBrickContainerOwner",
            "Resource belongs to multiple projected containers; it is shown independently",
            id,
        ));
    }
    fn representative(
        id: &str,
        parents: &BTreeMap<String, BTreeSet<String>>,
        expanded: &BTreeSet<String>,
        cyclic: &BTreeSet<String>,
        ambiguous: &BTreeSet<String>,
    ) -> Option<String> {
        if cyclic.contains(id) || ambiguous.contains(id) {
            return Some(id.into());
        }
        let mut current = id.to_owned();
        let mut collapsed_ancestor = None;
        let mut seen = BTreeSet::new();
        loop {
            if !seen.insert(current.clone()) {
                return Some(id.into());
            }
            let Some(parent) = parents.get(&current) else {
                return Some(collapsed_ancestor.unwrap_or_else(|| id.to_owned()));
            };
            if parent.len() != 1 {
                return Some(id.into());
            }
            let parent = parent.iter().next().unwrap();
            if cyclic.contains(parent) {
                return Some(id.into());
            }
            if expanded.contains(parent) && collapsed_ancestor.is_some() {
                return collapsed_ancestor;
            }
            if !expanded.contains(parent) {
                collapsed_ancestor = Some(parent.clone());
            }
            current = parent.clone();
        }
    }
    // A fed spatial endpoint remains visible when its enclosure is not a feed endpoint
    // (for example the HVACZone inside a REC PhysicalSpace). Equipment collapse is
    // governed only by actual container expansion and is not bypassed here.
    let expanded_scope = active_expanded
        .iter()
        .flat_map(|id| {
            descendants(id, &membership)
                .into_iter()
                .chain(std::iter::once(id.clone()))
        })
        .collect::<BTreeSet<_>>();
    let source_flows: Vec<&Flow> = if active_expanded.is_empty() {
        artifact.aggregate_flows.iter().collect()
    } else {
        artifact
            .aggregate_flows
            .iter()
            .filter(|f| {
                !expanded_scope.contains(&f.source_id) && !expanded_scope.contains(&f.target_id)
            })
            .chain(artifact.leaf_flows.iter().filter(|f| {
                expanded_scope.contains(&f.source_id) || expanded_scope.contains(&f.target_id)
            }))
            .collect()
    };
    let flow_endpoints = source_flows
        .iter()
        .flat_map(|flow| [flow.source_id.as_str(), flow.target_id.as_str()])
        .filter(|id| {
            entities
                .get(id)
                .is_some_and(|entity| entity.kind == EntityKind::Space)
        })
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    let all_ids = entities
        .values()
        .filter(|e| e.kind != EntityKind::Point)
        .filter(|e| {
            !containers
                .get(e.source_id.as_str())
                .is_some_and(|container| container.project_root)
        })
        .map(|e| e.source_id.clone())
        .collect::<BTreeSet<_>>();
    let mut reps = BTreeMap::new();
    for id in &all_ids {
        let rep = if flow_endpoints.contains(id) {
            Some(id.clone())
        } else {
            representative(id, &parents, &active_expanded, &cyclic, &ambiguous)
        };
        if let Some(rep) = rep {
            reps.insert(id.clone(), rep);
        }
    }
    let visible = reps.values().cloned().collect::<BTreeSet<_>>();
    let mut point_rows = BTreeMap::<String, Vec<BrickPointRow>>::new();
    let mut emitted_points = BTreeSet::<(String, String)>::new();
    for point in &artifact.points {
        for owner in &point.owner_ids {
            if let Some(display_owner) = reps.get(owner) {
                if !emitted_points.insert((display_owner.clone(), point.source_id.clone())) {
                    continue;
                }
                point_rows
                    .entry(display_owner.clone())
                    .or_default()
                    .push(BrickPointRow {
                        source_id: point.source_id.clone(),
                        original_iri: point.source_id.clone(),
                        class_iri: point.class_iri.clone(),
                        class_label: class_label(&point.class_iri),
                        label: point.label.clone(),
                        role: point.role.clone(),
                        quantity_kind: point.quantity_kind.clone(),
                        unit: point.unit.clone(),
                        owner_id: owner.clone(),
                        owner_ids: point.owner_ids.clone(),
                    });
            } else {
                diagnostics.push(diagnostic(
                    "BrickPointOwnerMissing",
                    "Projected Point owner has no drawable entity",
                    owner,
                ));
            }
        }
    }
    for rows in point_rows.values_mut() {
        rows.sort_by(|a, b| (&a.label, &a.source_id).cmp(&(&b.label, &b.source_id)));
    }
    let mut flow_records = BTreeMap::<(String, String, String), BTreeSet<String>>::new();
    for flow in source_flows {
        let (Some(from), Some(to)) = (reps.get(&flow.source_id), reps.get(&flow.target_id)) else {
            diagnostics.push(diagnostic(
                "BrickFlowEndpointMissing",
                "Projected flow endpoint has no visible source resource",
                &flow.source_id,
            ));
            continue;
        };
        if from == to {
            continue;
        }
        flow_records
            .entry((from.clone(), to.clone(), flow.medium_iri.clone()))
            .or_default()
            .extend(flow.source_ids.iter().cloned());
    }
    let edge_keys = flow_records
        .keys()
        .map(|(a, b, _)| (a.clone(), b.clone()))
        .collect::<BTreeSet<_>>();
    let (ranks, deferred_flow_layout_edges) =
        placement_ranks(&visible, &edge_keys.iter().cloned().collect::<Vec<_>>());
    if !deferred_flow_layout_edges.is_empty() {
        for (from, to) in &deferred_flow_layout_edges {
            diagnostics.push(diagnostic(
                "BrickFlowLayoutCycle",
                format!("Feed {from} → {to} is retained; its direction was omitted only from layout rank constraints"),
                from,
            ));
        }
    }
    let mut columns = BTreeMap::<usize, Vec<String>>::new();
    for id in &visible {
        columns
            .entry(*ranks.get(id).unwrap_or(&0))
            .or_default()
            .push(id.clone());
    }
    for col in columns.values_mut() {
        col.sort();
    }
    let mut positions = BTreeMap::<String, (f64, f64, f64, f64)>::new();
    let mut column_x = 72.0;
    for ids in columns.values() {
        let mut y = 64.0;
        let mut max_width = 190.0f64;
        for id in ids {
            let entity = entities[id.as_str()];
            let rows = point_rows.get(id).map(Vec::as_slice).unwrap_or_default();
            let class_name = class_label(&entity.class_iri);
            let (w, h) = node_dims(&entity.kind, &entity.label, &class_name, rows);
            max_width = max_width.max(w);
            positions.insert(id.clone(), (column_x, y, w, h));
            y += h + 48.0;
        }
        column_x += max_width + 104.0;
    }
    if !active_expanded.is_empty() {
        let expanded_members = active_expanded
            .iter()
            .flat_map(|id| descendants(id, &membership))
            .collect::<BTreeSet<_>>();
        let member_bottom = positions
            .iter()
            .filter(|(id, _)| expanded_members.contains(*id))
            .map(|(_, (_, y, _, height))| y + height)
            .fold(f64::NEG_INFINITY, f64::max);
        if member_bottom.is_finite() {
            let outsider_y = member_bottom + 88.0;
            for ids in columns.values() {
                let outsiders = ids
                    .iter()
                    .filter(|id| !expanded_members.contains(*id) && !active_expanded.contains(*id));
                let mut column_y = outsider_y;
                for id in outsiders {
                    let position = positions.get_mut(id).expect("visible layout node");
                    position.1 = column_y;
                    column_y += position.3 + 48.0;
                }
            }
        }
    }
    let mut nodes = Vec::new();
    for id in &visible {
        let entity = entities[id.as_str()];
        let (x, y, width, height) = positions[id];
        nodes.push(BrickDiagramNode {
            id: id.clone(),
            source_id: entity.source_id.clone(),
            original_iri: entity.source_id.clone(),
            class_iri: entity.class_iri.clone(),
            class_label: class_label(&entity.class_iri),
            kind: entity.kind.clone(),
            label: entity.label.clone(),
            x,
            y,
            width,
            height,
            expanded: active_expanded.contains(id),
            can_expand: containers.get(id.as_str()).is_some_and(|container| {
                !container.project_root
                    && !cyclic.contains(id)
                    && descendants(id, &membership).iter().any(|child| {
                        entities
                            .get(child.as_str())
                            .is_some_and(|e| e.kind != EntityKind::Point)
                    })
            }),
            point_rows: point_rows.remove(id).unwrap_or_default(),
        });
    }
    let frames = crate::diagram_frames::prepare(
        &containers,
        &active_expanded,
        &membership,
        &mut nodes,
        &mut positions,
    );
    let obstacles = positions
        .iter()
        .filter(|(id, _)| !active_expanded.contains(*id))
        .map(|(id, (x, y, w, h))| {
            (
                id.clone(),
                pid_model::editor::routing::Rect {
                    x: *x,
                    y: *y,
                    width: *w,
                    height: *h,
                },
            )
        })
        .collect::<Vec<_>>();
    let mut tracks = Vec::new();
    let mut feeds = Vec::new();
    for ((source_id, target_id, medium_iri), source_ids) in flow_records {
        let (sx, sy, sw, sh) = positions[&source_id];
        let (tx, ty, _, th) = positions[&target_id];
        let obstacles = obstacles
            .iter()
            .filter(|(id, _)| id != &source_id && id != &target_id)
            .map(|(_, r)| r.clone())
            .collect();
        let route_id = format!("{source_id}|{target_id}|{medium_iri}");
        let routed = pid_model::editor::routing::route(&pid_model::editor::routing::RouteRequest {
            source: route_id.clone(),
            start: pid_model::editor::routing::Terminal {
                point: pid_model::Point {
                    x: sx + sw,
                    y: sy + sh / 2.0,
                },
                normal: pid_model::Point { x: 1.0, y: 0.0 },
                body: pid_model::editor::routing::Rect {
                    x: sx,
                    y: sy,
                    width: sw,
                    height: sh,
                },
            },
            end: pid_model::editor::routing::Terminal {
                point: pid_model::Point {
                    x: tx,
                    y: ty + th / 2.0,
                },
                normal: pid_model::Point { x: -1.0, y: 0.0 },
                body: pid_model::editor::routing::Rect {
                    x: tx,
                    y: ty,
                    width: positions[&target_id].2,
                    height: th,
                },
            },
            waypoints: vec![],
            obstacles,
            tracks: tracks.clone(),
            scope: None,
        });
        if !routed.diagnostics.is_empty() {
            diagnostics.extend(routed.diagnostics);
            continue;
        }
        let points = routed
            .points
            .iter()
            .map(|p| DiagramPoint { x: p.x, y: p.y })
            .collect::<Vec<_>>();
        tracks.push(pid_model::editor::routing::Track {
            source: route_id,
            points: routed.points,
        });
        feeds.push(BrickDiagramFeed {
            source_id,
            target_id,
            medium_iri,
            source_ids: source_ids.into_iter().collect(),
            points,
        });
    }
    feeds.sort_by(|a, b| {
        (&a.source_id, &a.target_id, &a.medium_iri).cmp(&(
            &b.source_id,
            &b.target_id,
            &b.medium_iri,
        ))
    });
    let width = nodes
        .iter()
        .map(|n| n.x + n.width)
        .chain(frames.iter().map(|f| f.x + f.width))
        .fold(320.0, f64::max)
        + 48.0;
    let height = nodes
        .iter()
        .map(|n| n.y + n.height)
        .chain(frames.iter().map(|f| f.y + f.height))
        .fold(240.0, f64::max)
        + 48.0;
    BrickDiagram {
        nodes,
        frames,
        feeds,
        selection_provenance,
        diagnostics,
        width,
        height,
    }
}
