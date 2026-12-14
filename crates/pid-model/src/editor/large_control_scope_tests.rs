use super::*;
fn document() -> crate::ProjectDocument {
    crate::parse(include_str!(
        "../../../../examples/guideline36-two-zone.json"
    ))
    .unwrap()
}
#[test]
fn large_program_requires_explicit_primitive_selection_and_keeps_all_actual_entities() {
    let doc = document();
    let summary = state(&doc, None);
    assert!(summary.controls.nodes.is_empty());
    assert_eq!(
        summary.controls.scope.as_ref().unwrap().mode,
        "choose-function"
    );
    let id = doc
        .function_blocks
        .iter()
        .find(|f| f.id.starts_with("g36."))
        .unwrap()
        .id
        .clone();
    let selected = EditorTarget {
        kind: EditorKind::Control,
        id: id.clone(),
        owner: None,
    };
    let detail = state(&doc, Some(&selected));
    assert_eq!(detail.controls.nodes.len(), 1);
    let scope = detail.controls.scope.as_ref().unwrap();
    assert_eq!(scope.mode, "primitive-detail");
    assert_eq!(scope.total_functions, doc.function_blocks.len());
    assert_eq!(scope.selected_function_id.as_deref(), Some(id.as_str()));
    assert_eq!(
        scope.connection_ids.len(),
        doc.function_wires
            .iter()
            .flatten()
            .filter(|w| w.from.function_id == id || w.to.function_id == id)
            .count()
    );
    assert_eq!(detail.entities.len(), summary.entities.len());
    assert!(detail
        .entities
        .iter()
        .any(|e| e.target.kind == EditorKind::Control && e.target.id != id));
    assert!(detail.controls.wires.is_empty());
    assert!(detail.controls.bindings.is_empty());
}
#[test]
fn detached_primitive_edits_apply_to_complete_model_and_return_scoped_geometry() {
    let mut doc = document();
    let function = doc
        .function_blocks
        .iter()
        .find(|f| f.id.starts_with("g36.") && f.class_iri.ends_with(".AddParameter"))
        .unwrap()
        .clone();
    for source in doc.generated_controls.iter_mut().flatten() {
        if source.function_ids.contains(&function.id) {
            source.detached = true;
        }
    }
    let target = EditorTarget {
        kind: EditorKind::Control,
        id: function.id.clone(),
        owner: None,
    };
    let response = operation(
        &EditorRequest {
            document: doc.clone(),
            operation: EditorOperation::Parameter {
                function_id: function.id.clone(),
                name: "p".into(),
                value: Some(s223_model::ControlValue::Real(273.2)),
            },
        },
        Some(&target),
    );
    assert!(response.applied, "{:?}", response.diagnostics);
    assert_eq!(
        response.document.function_blocks.len(),
        doc.function_blocks.len()
    );
    assert_eq!(response.state.controls.nodes.len(), 1);
    assert_eq!(
        response
            .document
            .function_blocks
            .iter()
            .find(|f| f.id == function.id)
            .unwrap()
            .parameters
            .as_ref()
            .unwrap()["p"],
        s223_model::ControlValue::Real(273.2)
    );
}
