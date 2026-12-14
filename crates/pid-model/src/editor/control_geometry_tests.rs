use super::{control_geometry, frames, geometry, state_types::*, types::EditorKind};
use crate::ProjectDocument;

fn read(source: &str) -> ProjectDocument {
    crate::parse(source).unwrap()
}
fn physical(doc: &ProjectDocument) -> (Vec<EditorNode>, Vec<EditorFrame>, Vec<EditorLine>) {
    let nodes = geometry::nodes(doc);
    let frames = frames::frames(doc, &nodes).unwrap();
    let lines = super::lines::lines(doc, &nodes, &frames).0;
    (nodes, frames, lines)
}
fn bounds() -> super::routing::Rect {
    super::routing::Rect {
        x: 0.0,
        y: 0.0,
        width: 1600.0,
        height: 900.0,
    }
}

#[test]
fn default_control_blocks_pack_below_physical_fit_without_changing_it() {
    let mut doc = read(include_str!("../../../../examples/single-duct-vav.json"));
    let mut second = doc.function_blocks[0].clone();
    second.id = "second-cooling-loop".into();
    second.bindings.clear();
    second.layout = None;
    doc.function_blocks.push(second);
    let (nodes, frames, lines) = physical(&doc);
    let fit = bounds();
    let (diagram, returned) = control_geometry::diagram(&doc, &nodes, &frames, &lines, &fit);
    assert_eq!(diagram.nodes.len(), 2);
    assert!(diagram
        .nodes
        .iter()
        .all(|node| node.bounds.y >= fit.y + fit.height));
    let first = &diagram.nodes[0].bounds;
    let second = &diagram.nodes[1].bounds;
    assert!(
        first.x + first.width <= second.x
            || second.x + second.width <= first.x
            || first.y + first.height <= second.y
            || second.y + second.height <= first.y
    );
    assert_eq!(fit.width, 1600.0);
    assert!(returned.height >= fit.height);
}

#[test]
fn authored_layout_and_registry_defaults_are_preserved_without_materializing() {
    let mut doc = read(include_str!(
        "../../../../examples/sequence-supply-reset.json"
    ));
    let block = doc
        .function_blocks
        .iter_mut()
        .find(|item| item.id == "branch-1-pi")
        .unwrap();
    let authored_layout = block.layout.clone().unwrap();
    block.parameters = None;
    let before = block.parameters.clone();
    let (nodes, frames, lines) = physical(&doc);
    let (diagram, _) = control_geometry::diagram(&doc, &nodes, &frames, &lines, &bounds());
    let rendered = diagram
        .nodes
        .iter()
        .find(|node| node.target.id == "branch-1-pi")
        .unwrap();
    assert_eq!(rendered.bounds.x, authored_layout.x);
    assert_eq!(rendered.bounds.y, authored_layout.y);
    assert!(rendered
        .parameters
        .iter()
        .any(|parameter| parameter.name == "controllerType"
            && parameter.value.is_none()
            && parameter.declaration.default_value.is_some()
            && parameter.effective == parameter.declaration.default_value));
    assert_eq!(
        doc.function_blocks
            .iter()
            .find(|item| item.id == "branch-1-pi")
            .unwrap()
            .parameters,
        before
    );
}

#[test]
fn whole_array_bundle_and_authored_indexed_connectors_are_both_visible() {
    let doc = read(include_str!(
        "../../../../examples/sequence-supply-reset.json"
    ));
    let (diagram, _) = control_geometry::diagram(&doc, &[], &[], &[], &bounds());
    let block = diagram
        .nodes
        .iter()
        .find(|node| node.target.id == "maximum-zone-demand")
        .unwrap();
    let names: Vec<_> = block
        .ports
        .iter()
        .map(|port| port.endpoint.port.as_str())
        .collect();
    assert!(names.contains(&"u"));
    assert!(names.contains(&"u[1]"));
    assert!(names.contains(&"u[2]"));
    assert!(block
        .ports
        .iter()
        .any(|port| port.endpoint.port == "u" && port.type_label.contains("[2]")));
}

#[test]
fn exact_external_connection_point_binding_keeps_identity_and_orthogonal_route() {
    let doc = read(include_str!("../../../../examples/single-duct-vav.json"));
    let (nodes, frames, lines) = physical(&doc);
    let (diagram, _) = control_geometry::diagram(&doc, &nodes, &frames, &lines, &bounds());
    let binding = diagram
        .bindings
        .iter()
        .find(|item| item.property == "supply-temp")
        .unwrap();
    assert_eq!(binding.location_id, "ahu:supply-air-out");
    assert_eq!(binding.owner_target.kind, EditorKind::Port);
    assert_eq!(binding.owner_target.owner.as_deref(), Some("ahu"));
    let terminal =
        super::control_owner::resolve(&doc, "ahu:supply-air-out", &nodes, &frames, &lines)
            .unwrap()
            .terminal;
    assert_eq!(binding.points.first().unwrap(), &terminal.point);
    assert!(binding
        .points
        .windows(2)
        .all(|pair| pair[0].x == pair[1].x || pair[0].y == pair[1].y));
}

#[test]
fn connection_owned_property_anchors_at_actual_routed_connection_midpoint() {
    let mut doc = read(include_str!("../../../../examples/single-duct-vav.json"));
    doc.properties
        .iter_mut()
        .find(|property| property.id == "supply-temp")
        .unwrap()
        .owner = "c1".into();
    let (nodes, frames, lines) = physical(&doc);
    let physical_line = lines.iter().find(|line| line.id == "c1").unwrap();
    let (expected, _) = super::control_owner::polyline_midpoint(&physical_line.points).unwrap();
    let (diagram, _) = control_geometry::diagram(&doc, &nodes, &frames, &lines, &bounds());
    let binding = diagram
        .bindings
        .iter()
        .find(|item| item.property == "supply-temp")
        .unwrap();
    assert_eq!(binding.owner_target.kind, EditorKind::Connection);
    assert_eq!(binding.location_id, "c1");
    assert!(
        !binding.points.is_empty(),
        "connection owner route failed: {:?}",
        diagram.diagnostics
    );
    assert_eq!(binding.points.first().unwrap(), &expected);
}

#[test]
fn control_wires_keep_published_signal_identity_and_orthogonal_clear_routes() {
    let doc = read(include_str!(
        "../../../../examples/sequence-heating-cooling.json"
    ));
    let (diagram, _) = control_geometry::diagram(&doc, &[], &[], &[], &bounds());
    assert!(!diagram.wires.is_empty());
    for wire in &diagram.wires {
        assert!(
            !wire.points.is_empty(),
            "wire {} has no safe route: {:?}",
            wire.id,
            diagram.diagnostics
        );
        let source = doc
            .function_wires
            .as_ref()
            .unwrap()
            .iter()
            .find(|item| item.id == wire.id)
            .unwrap();
        assert_eq!(wire.source_id, crate::control_signal_iri(&doc, source));
        assert!(wire
            .points
            .windows(2)
            .all(|pair| pair[0].x == pair[1].x || pair[0].y == pair[1].y));
    }
}

#[test]
fn shipped_control_wires_use_their_own_canvas_obstacles() {
    for source in [
        include_str!("../../../../examples/sequence-economizer.json"),
        include_str!("../../../../examples/sequence-heating-cooling.json"),
        include_str!("../../../../examples/sequence-fan-pressure.json"),
        include_str!("../../../../examples/sequence-supply-reset.json"),
    ] {
        let doc = read(source);
        let (nodes, frames, lines) = physical(&doc);
        let (diagram, _) = control_geometry::diagram(&doc, &nodes, &frames, &lines, &bounds());
        assert_eq!(
            diagram.wires.len(),
            doc.function_wires.as_ref().unwrap().len()
        );
        assert!(
            diagram.wires.iter().all(|wire| wire.points.len() >= 2),
            "{:?}",
            diagram.diagnostics
        );
        assert!(diagram.nodes.iter().all(|node| !node.block_type.is_empty()));
    }
}
