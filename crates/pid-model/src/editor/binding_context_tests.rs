//! Reproduces fourth-pass binding failure using real authored measurement metadata.
use super::*;
fn document() -> crate::ProjectDocument {
    crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
}
fn endpoint(port: &str) -> crate::ControlEndpoint {
    crate::ControlEndpoint {
        function_id: "cooling-loop".into(),
        port: port.into(),
    }
}
#[test]
fn measurement_context_limits_setpoint_choices_and_new_property_inherits_quantity() {
    let mut doc = document();
    let mut wrong = doc
        .properties
        .iter()
        .find(|p| p.id == "supply-temp")
        .unwrap()
        .clone();
    wrong.id = "pressure".into();
    wrong.quantity_kind = "http://qudt.org/vocab/quantitykind/Pressure".into();
    wrong.unit = "http://qudt.org/vocab/unit/PA".into();
    doc.properties.push(wrong);
    let choices = control_edit::binding_candidates(&doc, &endpoint("u_s"));
    assert!(choices.iter().any(|c| c.id == "supply-temp-setpoint"));
    assert!(!choices.iter().any(|c| c.id == "pressure"));
    let rejected = apply_operation(&EditorRequest {
        document: doc.clone(),
        operation: EditorOperation::Bind {
            endpoint: endpoint("u_s"),
            property: Some("pressure".into()),
        },
    });
    assert!(!rejected.applied);
    let created = apply_operation(&EditorRequest {
        document: doc,
        operation: EditorOperation::CreateBoundProperty {
            endpoint: endpoint("u_s"),
            name: None,
        },
    });
    assert!(created.applied, "{:?}", created.diagnostics);
    let measured = created
        .document
        .properties
        .iter()
        .find(|p| p.id == "supply-temp")
        .unwrap();
    let setpoint = created
        .document
        .properties
        .iter()
        .find(|p| Some(&p.id) == measured.setpoint.as_ref())
        .unwrap();
    assert_eq!(setpoint.unit, "http://qudt.org/vocab/unit/DEG_C");
    assert_eq!(setpoint.quantity_kind, measured.quantity_kind);
    assert_eq!(setpoint.behavior.as_deref(), Some("value"));
}
#[test]
fn pid_output_picker_includes_the_actual_valve_command() {
    let doc = document();
    let choices = control_edit::binding_candidates(&doc, &endpoint("y"));
    assert!(choices.iter().any(|c| c.id == "cooling-valve-command"));
    assert!(!choices.iter().any(|c| c.id == "supply-temp"));
}

#[test]
fn unbound_setpoint_creation_inherits_measurement_and_conforms() {
    let mut doc = document();
    doc.function_blocks[0]
        .bindings
        .retain(|binding| binding.port != "u_s");
    let created = apply_operation(&EditorRequest {
        document: doc,
        operation: EditorOperation::CreateBoundProperty {
            endpoint: endpoint("u_s"),
            name: None,
        },
    });
    assert!(created.applied, "{:?}", created.diagnostics);
    let graph = crate::compile(&created.document).unwrap();
    let report = s223_shacl::Engine::official()
        .unwrap()
        .validate_infer(&graph)
        .unwrap();
    assert!(report.conforms, "{:?}", report.issues);
}
