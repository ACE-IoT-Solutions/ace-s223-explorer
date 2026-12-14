//! Cheap editor presentation snapshots; semantic inference remains a separate pipeline.
use super::{geometry, records::target, routing::Rect, state_types::*, types::*};
use crate::{Point, ProjectDocument};

/// Derive shared geometry and selected inspector records without compiling RDF or SHACL.
pub fn state(document: &ProjectDocument, selection: Option<&EditorTarget>) -> EditorState {
    state_geometry(document, selection, true)
}
/// Physical presentation and complete inspector/entity records, without routing the independent control canvas.
pub fn state_without_controls(
    document: &ProjectDocument,
    selection: Option<&EditorTarget>,
) -> EditorState {
    state_geometry(document, selection, false)
}
fn state_geometry(
    document: &ProjectDocument,
    selection: Option<&EditorTarget>,
    include_controls: bool,
) -> EditorState {
    let nodes = geometry::nodes(document);
    let mut diagnostics = crate::validate(document);
    let mut frames = match super::frames::frames(document, &nodes) {
        Ok(frames) => frames,
        Err(diagnostic) => {
            diagnostics.push(diagnostic);
            vec![]
        }
    };
    diagnostics.extend(super::continuations::route(&nodes, &mut frames));
    let (lines, mut route_diagnostics) = super::lines::lines(document, &nodes, &frames);
    diagnostics.append(&mut route_diagnostics);
    let (leaders, mut leader_diagnostics) =
        super::leaders::leaders(document, &nodes, &frames, &lines);
    diagnostics.append(&mut leader_diagnostics);
    let mut extents: Vec<_> = nodes
        .iter()
        .filter(|node| !node.hidden)
        .map(|node| node.bounds.clone())
        .chain(frames.iter().map(|frame| frame.bounds.clone()))
        .collect();
    for point in lines
        .iter()
        .flat_map(|line| &line.points)
        .chain(leaders.iter().flat_map(|leader| &leader.points))
    {
        extents.push(Rect {
            x: point.x,
            y: point.y,
            width: 0.0,
            height: 0.0,
        });
    }
    let bounds = geometry::bounds(
        extents.into_iter(),
        40.0,
        40.0,
        &Point { x: 0.0, y: 0.0 },
        "",
    );
    let (controls, control_bounds) = if include_controls {
        super::control_scope::diagram(document, &nodes, &frames, &lines, &bounds, selection)
    } else {
        (super::EditorControlDiagram::default(), bounds.clone())
    };
    diagnostics.extend(controls.diagnostics.iter().cloned());
    let value = serde_json::to_value(document).expect("typed document serializes");
    let mut entities = Vec::new();
    entities.push(entity(
        document,
        target(EditorKind::Project, &document.project.id),
        document.project.name.clone(),
        "Project".into(),
        None,
    ));
    for node in &nodes {
        entities.push(entity(
            document,
            node.target.clone(),
            node.label.clone(),
            node.type_label.clone(),
            Some(node.target.id.clone()),
        ));
        for port in &node.ports {
            let mut target = target(EditorKind::Port, &port.endpoint.port);
            target.owner = Some(port.endpoint.equipment.clone());
            entities.push(entity(
                document,
                target,
                port.label.clone(),
                "Connection point".into(),
                Some(node.target.id.clone()),
            ));
        }
    }
    for (section, kind, label) in [
        ("connections", EditorKind::Connection, "Connection"),
        ("properties", EditorKind::Property, "Property"),
        ("sensors", EditorKind::Sensor, "Sensor observation"),
        ("functionBlocks", EditorKind::Control, "Control function"),
        (
            "functionWires",
            EditorKind::ControlWire,
            "Control signal wire",
        ),
        ("zones", EditorKind::Space, "PhysicalSpace"),
        ("systems", EditorKind::System, "System"),
        ("semanticZones", EditorKind::SemanticZone, "Zone"),
        (
            "brickGroups",
            EditorKind::BrickGroup,
            "Brick presentation group",
        ),
    ] {
        for record in super::records::rows(&value, section) {
            let id = super::records::id(record);
            let name = record["name"].as_str().unwrap_or(id).to_owned();
            let owner = record["owner"]
                .as_str()
                .or(record["equipment"].as_str())
                .or(record["airSpace"].as_str())
                .unwrap_or(id);
            let mut item = entity(
                document,
                target(kind.clone(), id),
                name,
                label.into(),
                Some(
                    if kind == EditorKind::Control {
                        id
                    } else {
                        owner.split(':').next().unwrap_or(owner)
                    }
                    .into(),
                ),
            );
            if kind == EditorKind::ControlWire {
                if let Some(wire) = document
                    .function_wires
                    .iter()
                    .flatten()
                    .find(|w| w.id == id)
                {
                    item.source_id = crate::control_signal_iri(document, wire);
                }
            }
            entities.push(item);
        }
    }
    for entity in &mut entities {
        if entity.target.kind == EditorKind::Connection {
            let blocked = lines
                .iter()
                .any(|line| line.id == entity.target.id && line.points.len() < 2);
            for action in &mut entity.actions {
                if action.id == "repairRoute" {
                    action.enabled = blocked;
                }
            }
        }
    }
    let mut candidates = Vec::new();
    if let Some(selection) = selection {
        if let Some(entity) = entities
            .iter_mut()
            .find(|entity| same(&entity.target, selection))
        {
            match super::inspector::fields(document, selection) {
                Ok(fields) => {
                    let choices = fields
                        .iter()
                        .filter(|field| !field.choices.is_empty())
                        .map(|field| {
                            (
                                serde_json::to_value(&field.field)
                                    .expect("field serializes")
                                    .as_str()
                                    .unwrap()
                                    .to_owned(),
                                field.choices.clone(),
                            )
                        })
                        .collect();
                    candidates.push(EditorCandidates {
                        target: selection.clone(),
                        fields: choices,
                    });
                    entity.fields = fields;
                    entity
                        .fields
                        .extend(super::session::fields(document, selection));
                }
                Err(diagnostic) => diagnostics.push(diagnostic),
            }
        }
    }
    EditorState {
        control_hosts: super::control_hosts::choices(document),
        controls,
        control_bounds,
        nodes,
        frames,
        lines,
        leaders,
        entities,
        candidates,
        bounds,
        diagnostics,
    }
}
fn same(a: &EditorTarget, b: &EditorTarget) -> bool {
    a.kind == b.kind && a.id == b.id && a.owner == b.owner
}
fn entity(
    document: &ProjectDocument,
    target: EditorTarget,
    label: String,
    type_label: String,
    focus: Option<String>,
) -> EditorEntity {
    let key = if target.kind == EditorKind::Port {
        format!("{}:{}", target.owner.as_deref().unwrap_or(""), target.id)
    } else {
        target.id.clone()
    };
    let actions = super::actions::actions(document, &target);
    let authoring_host = authoring_host(document, &target);
    EditorEntity {
        authoring_host,
        source_id: crate::resource_iri(document, &key),
        target,
        label,
        type_label,
        focus,
        fields: vec![],
        actions,
    }
}

fn authoring_host(document: &ProjectDocument, target: &EditorTarget) -> Option<String> {
    let owner = match target.kind {
        EditorKind::Equipment | EditorKind::System => Some(target.id.as_str()),
        EditorKind::Port => target.owner.as_deref(),
        EditorKind::Control => document
            .function_blocks
            .iter()
            .find(|f| f.id == target.id)
            .map(|f| f.equipment.as_str()),
        EditorKind::Property => document
            .properties
            .iter()
            .find(|p| p.id == target.id)
            .map(|p| p.owner.split(':').next().unwrap_or(&p.owner)),
        EditorKind::Sensor => document
            .sensors
            .iter()
            .find(|s| s.id == target.id)
            .map(|s| s.equipment.as_str()),
        _ => None,
    }?;
    (document.equipment.iter().any(|e| e.id == owner)
        || document.systems.iter().flatten().any(|s| s.id == owner))
    .then(|| owner.to_owned())
}

/// Execute a command and return its exact native presentation snapshot.
pub fn operation(request: &EditorRequest, selection: Option<&EditorTarget>) -> EditorResponse {
    operation_geometry(request, selection, true)
}
/// Apply one native command with physical geometry only; generated control may be requested separately.
pub fn operation_without_controls(
    request: &EditorRequest,
    selection: Option<&EditorTarget>,
) -> EditorResponse {
    operation_geometry(request, selection, false)
}
fn operation_geometry(
    request: &EditorRequest,
    selection: Option<&EditorTarget>,
    include_controls: bool,
) -> EditorResponse {
    let change = super::commands::apply_operation(request);
    let state = state_geometry(
        &change.document,
        change.created.as_ref().or(selection),
        include_controls,
    );
    EditorResponse {
        presentation_only: change.applied
            && !change
                .diagnostics
                .iter()
                .any(|d| d.severity == crate::Severity::Error)
            && super::same_execution_model(&request.document, &change.document),
        document: change.document,
        diagnostics: change.diagnostics,
        state,
        applied: change.applied,
        created: change.created,
        created_targets: change.created_targets,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reference() -> ProjectDocument {
        serde_json::from_str(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
    }
    #[test]
    fn reference_routes_are_orthogonal_clear_and_keep_exact_sensor_location() {
        let doc = reference();
        let snapshot = state(&doc, None);
        let routing_errors: Vec<_> = snapshot
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code.starts_with("Route"))
            .collect();
        assert!(routing_errors.is_empty(), "{routing_errors:#?}");
        assert_eq!(snapshot.lines.len(), doc.connections.len());
        for line in &snapshot.lines {
            assert!(line.points.len() >= 2, "{}", line.id);
            for points in line.points.windows(2) {
                assert!(
                    points[0].x == points[1].x || points[0].y == points[1].y,
                    "{}",
                    line.id
                );
            }
        }
        let frame = snapshot
            .frames
            .iter()
            .find(|frame| frame.target.id == "ahu")
            .unwrap();
        let anchor = frame
            .boundaries
            .iter()
            .find(|anchor| anchor.endpoint.port == "supply-air-out")
            .unwrap();
        let leader = snapshot
            .leaders
            .iter()
            .find(|leader| leader.location == "ahu:supply-air-out")
            .unwrap();
        assert_eq!(leader.points.last(), Some(&anchor.point));
        assert_eq!(
            leader.source_id,
            crate::resource_iri(&doc, "ahu:supply-air-out")
        );
        assert!(snapshot
            .entities
            .iter()
            .all(|entity| entity.fields.is_empty()));
    }
    #[test]
    fn logical_system_does_not_invent_connected_aggregate_interfaces() {
        let mut doc: ProjectDocument = serde_json::from_str(include_str!(
            "../../../../examples/system-only-air-handler.json"
        ))
        .unwrap();
        doc.systems
            .as_mut()
            .unwrap()
            .iter_mut()
            .find(|system| system.id == "ahu")
            .unwrap()
            .boundary_connection_points
            .clear();
        let snapshot = state(&doc, None);
        let frame = snapshot
            .frames
            .iter()
            .find(|frame| frame.target.id == "ahu")
            .unwrap();
        assert!(frame.boundaries.is_empty());
        let fan = snapshot
            .nodes
            .iter()
            .find(|node| node.target.id == "fan")
            .unwrap();
        let port = fan
            .ports
            .iter()
            .find(|port| port.endpoint.port == "air-out")
            .unwrap();
        let line = snapshot.lines.iter().find(|line| line.id == "c5").unwrap();
        assert_eq!(line.points.first(), Some(&port.point));
        assert_eq!(frame.kind, "logicalSystem");
        assert!(doc
            .systems
            .as_ref()
            .unwrap()
            .iter()
            .find(|system| system.id == "ahu")
            .unwrap()
            .boundary_connection_points
            .is_empty());
    }
}

#[cfg(test)]
mod saved_session_tests {
    use super::*;
    #[test]
    fn saved_legacy_frame_padding_and_fractional_valve_poses_keep_every_route() {
        let input = include_str!("../../../../verification/fixtures/reference-before-routing.json");
        let mut document: ProjectDocument = serde_json::from_str(input).unwrap();
        super::super::normalize_legacy_demo_routes(&mut document);
        document
            .equipment
            .iter_mut()
            .find(|node| node.id == "zone-air-space")
            .unwrap()
            .layout
            .x = 1630.0;
        for (x, y) in [
            (512.375, 413.25),
            (570.625, 399.125),
            (650.25, 470.75),
            (840.125, 580.875),
        ] {
            document
                .equipment
                .iter_mut()
                .find(|node| node.id == "valve")
                .unwrap()
                .layout = Point { x, y };
            let snapshot = state(&document, None);
            let blocked: Vec<_> = snapshot
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code.starts_with("Route"))
                .collect();
            assert!(blocked.is_empty(), "pose {x},{y}: {blocked:#?}");
            assert_eq!(snapshot.lines.len(), document.connections.len());
            assert!(snapshot.lines.iter().all(|line| line.points.len() >= 2));
            for frame in &snapshot.frames {
                for anchor in &frame.boundaries {
                    assert!(
                        anchor.point.x == frame.bounds.x
                            || anchor.point.x == frame.bounds.x + frame.bounds.width
                            || anchor.point.y == frame.bounds.y + frame.bounds.height,
                        "{}",
                        anchor.source_id
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod host_tests {
    use super::*;
    #[test]
    fn related_records_expose_native_control_host_without_reusing_focus() {
        let doc = crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
        let state = state(&doc, None);
        for (kind, id) in [
            (EditorKind::Equipment, "ahu"),
            (EditorKind::Control, "cooling-loop"),
            (EditorKind::Property, "supply-temp"),
            (EditorKind::Sensor, "sat-sensor"),
        ] {
            let entity = state
                .entities
                .iter()
                .find(|e| e.target.kind == kind && e.target.id == id)
                .unwrap();
            assert_eq!(
                entity.authoring_host.as_deref(),
                Some(if kind == EditorKind::Sensor {
                    "sensor"
                } else if kind == EditorKind::Control {
                    "ahu-controller"
                } else {
                    "ahu"
                })
            );
        }
        assert!(state
            .entities
            .iter()
            .find(|e| e.target.kind == EditorKind::Project)
            .unwrap()
            .authoring_host
            .is_none());
        let selected = state
            .entities
            .iter()
            .find(|e| e.target.kind == EditorKind::Control)
            .unwrap();
        assert_eq!(selected.focus.as_deref(), Some("cooling-loop"));
    }
}

#[cfg(test)]
#[path = "state_logical_tests.rs"]
mod logical_route_tests;
