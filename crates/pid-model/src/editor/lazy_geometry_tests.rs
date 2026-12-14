use super::*;
#[test]
fn physical_snapshot_keeps_control_entities_and_inspector_without_routing_control_paths() {
    let document: crate::ProjectDocument =
        serde_json::from_str(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
    let physical = state_without_controls(&document, None);
    let full = state(&document, None);
    assert!(physical.controls.nodes.is_empty());
    assert!(physical.controls.wires.is_empty());
    assert!(physical.controls.bindings.is_empty());
    assert_eq!(
        serde_json::to_value(&physical.nodes).unwrap(),
        serde_json::to_value(&full.nodes).unwrap()
    );
    assert_eq!(
        serde_json::to_value(&physical.entities).unwrap(),
        serde_json::to_value(&full.entities).unwrap()
    );
    for function in &document.function_blocks {
        assert!(physical.entities.iter().any(|e| e.target.id == function.id));
    }
}
