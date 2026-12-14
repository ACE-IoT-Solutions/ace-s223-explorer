//! Native hard-clear routes for control wires and semantic Property bindings.
use super::{
    control_edit, control_owner,
    control_types::{EditorControlBinding, EditorControlNode, EditorControlWire},
    routing::{self, Rect, RouteRequest, Terminal, Track},
    state_types::{EditorFrame, EditorLine, EditorNode},
};
use crate::{ControlEndpoint, Diagnostic, ProjectDocument, Severity};
use s223_model::ControlDirection;

fn warning(code: &str, message: impl Into<String>, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: Some("control".into()),
        code: code.into(),
        severity: Severity::Warning,
        message: message.into(),
        targets,
    }
}

fn port_terminal(node: &EditorControlNode, endpoint: &ControlEndpoint) -> Option<Terminal> {
    let port = node.ports.iter().find(|port| port.endpoint == *endpoint)?;
    Some(Terminal {
        point: port.point.clone(),
        normal: port.normal.clone(),
        body: node.bounds.clone(),
    })
}

fn obstacles(
    source_block: &str,
    target_block: Option<&str>,
    owner_canvas: Option<&str>,
    controls: &[EditorControlNode],
    physical: &[EditorNode],
    frames: &[EditorFrame],
    physical_lines: &[EditorLine],
) -> Vec<Rect> {
    let connection = physical_lines
        .iter()
        .find(|line| Some(line.id.as_str()) == owner_canvas);
    let owner_frame = |frame: &EditorFrame| {
        connection.is_some_and(|line| {
            let contains = |id: &str| {
                frame.target.id == id
                    || frame.assembly.as_deref() == Some(id)
                    || frame.descendants.iter().any(|member| member == id)
            };
            contains(&line.from.equipment) && contains(&line.to.equipment)
        })
    };
    physical
        .iter()
        .filter(|node| {
            !node.hidden
                && Some(node.target.id.as_str()) != owner_canvas
                && node.target.id != source_block
                && Some(node.target.id.as_str()) != target_block
        })
        .map(|node| node.bounds.clone())
        .chain(
            frames
                .iter()
                .filter(|frame| {
                    frame.kind == "physicalAssembly"
                        && Some(frame.target.id.as_str()) != owner_canvas
                        && !owner_frame(frame)
                        && !frame
                            .descendants
                            .iter()
                            .any(|id| Some(id.as_str()) == owner_canvas)
                })
                .map(|frame| frame.bounds.clone()),
        )
        .chain(
            controls
                .iter()
                .filter(|node| {
                    node.target.id != source_block && Some(node.target.id.as_str()) != target_block
                })
                .map(|node| node.bounds.clone()),
        )
        .collect()
}

fn apply_route_diagnostics(
    result: &routing::RouteResult,
    id: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for diagnostic in &result.diagnostics {
        let mut diagnostic = diagnostic.clone();
        diagnostic.targets = vec![id.into()];
        diagnostics.push(diagnostic);
    }
}

pub(super) fn routes(
    doc: &ProjectDocument,
    controls: &[EditorControlNode],
    physical: &[EditorNode],
    frames: &[EditorFrame],
    physical_lines: &[EditorLine],
) -> (
    Vec<EditorControlWire>,
    Vec<EditorControlBinding>,
    Vec<Diagnostic>,
) {
    let mut wires = Vec::new();
    let mut bindings = Vec::new();
    let mut diagnostics = Vec::new();
    let mut tracks = Vec::<Track>::new();
    let mut source_wires = doc.function_wires.iter().flatten().collect::<Vec<_>>();
    source_wires.sort_by(|a, b| a.id.cmp(&b.id));
    for wire in source_wires {
        let (Some(from_node), Some(to_node)) = (
            controls
                .iter()
                .find(|node| node.target.id == wire.from.function_id),
            controls
                .iter()
                .find(|node| node.target.id == wire.to.function_id),
        ) else {
            diagnostics.push(warning(
                "ControlWireUnresolved",
                "Wire endpoint has no native control block.",
                vec![wire.id.clone()],
            ));
            continue;
        };
        let (Some(start), Some(end)) = (
            port_terminal(from_node, &wire.from),
            port_terminal(to_node, &wire.to),
        ) else {
            diagnostics.push(warning(
                "ControlWireUnresolved",
                "Wire endpoint has no resolved native connector.",
                vec![wire.id.clone()],
            ));
            continue;
        };
        let source_id = crate::control_signal_iri(doc, wire);
        let result = routing::route(&RouteRequest {
            source: source_id.clone(),
            start,
            end,
            waypoints: vec![],
            // Control blocks live on their own canvas. Equipment coordinates
            // are a different drawing and must not obstruct these signal wires.
            obstacles: controls
                .iter()
                .filter(|node| {
                    node.target.id != wire.from.function_id && node.target.id != wire.to.function_id
                })
                .map(|node| node.bounds.clone())
                .collect(),
            tracks: tracks.clone(),
            scope: None,
        });
        apply_route_diagnostics(&result, &wire.id, &mut diagnostics);
        tracks.push(Track {
            source: source_id.clone(),
            points: result.points.clone(),
        });
        wires.push(EditorControlWire {
            id: wire.id.clone(),
            source_id,
            from: wire.from.clone(),
            to: wire.to.clone(),
            points: result.points,
            path: result.path,
            marks: result.marks,
        });
    }

    let mut authored = Vec::new();
    for function in &doc.function_blocks {
        for binding in &function.bindings {
            authored.push((
                function.id.clone(),
                binding.port.clone(),
                binding.property.clone(),
            ));
        }
    }
    authored.sort();
    for (function_id, port_name, property_id) in authored {
        let endpoint = ControlEndpoint {
            function_id: function_id.clone(),
            port: port_name.clone(),
        };
        let Some(block) = controls.iter().find(|node| node.target.id == function_id) else {
            continue;
        };
        let Some(port) = port_terminal(block, &endpoint) else {
            diagnostics.push(warning(
                "ControlBindingUnresolved",
                "Property binding has no resolved native connector.",
                vec![function_id, port_name],
            ));
            continue;
        };
        let spec = match control_edit::port_spec(doc, &endpoint) {
            Ok(spec) => spec,
            Err(diagnostic) => {
                diagnostics.push(diagnostic);
                continue;
            }
        };
        let Some(property) = doc
            .properties
            .iter()
            .find(|property| property.id == property_id)
        else {
            diagnostics.push(warning(
                "ControlBindingPropertyMissing",
                "Bound Property does not exist in the project.",
                vec![function_id, property_id],
            ));
            continue;
        };
        let Some(owner) =
            control_owner::resolve(doc, &property.owner, physical, frames, physical_lines)
        else {
            diagnostics.push(warning(
                "ControlBindingOwnerUnresolved",
                "Bound Property owner has no exact native canvas owner or connection point.",
                vec![
                    function_id.clone(),
                    property_id.clone(),
                    property.owner.clone(),
                ],
            ));
            continue;
        };
        let id = format!("binding:{function_id}:{port_name}");
        let source_id = crate::resource_iri(doc, &property_id);
        let (start, end) = if spec.direction == ControlDirection::Input {
            (owner.terminal, port)
        } else {
            (port, owner.terminal)
        };
        let result = routing::route(&RouteRequest {
            source: source_id.clone(),
            start,
            end,
            waypoints: vec![],
            obstacles: obstacles(
                &function_id,
                None,
                owner.canvas_id.as_deref(),
                controls,
                physical,
                frames,
                physical_lines,
            ),
            tracks: tracks.clone(),
            scope: None,
        });
        for diagnostic in &result.diagnostics {
            let mut diagnostic = diagnostic.clone();
            diagnostic.code = "ControlContextRouteUnavailable".into();
            diagnostic.severity = Severity::Warning;
            diagnostic.message="The optional equipment-context leader is obstructed at these authored positions; the Property binding and independent control wire remain intact.".into();
            diagnostic.targets = vec![id.clone()];
            diagnostics.push(diagnostic);
        }
        tracks.push(Track {
            source: source_id.clone(),
            points: result.points.clone(),
        });
        bindings.push(EditorControlBinding {
            id,
            source_id,
            property: property_id,
            endpoint,
            direction: spec.direction,
            location_id: property.owner.clone(),
            owner_target: owner.target,
            owner_canvas_id: owner.canvas_id,
            points: result.points,
            path: result.path,
        });
    }
    (wires, bindings, diagnostics)
}
