//! Exercise cascade deletion on the actual committee G36 A-2 source model.
use pid_model::editor::{
    apply_operation, EditorKind, EditorOperation, EditorRequest, EditorTarget,
};
use s223_rdf::{Graph, QueryResults};

fn ask(graph: &Graph, query: &str) -> bool {
    matches!(graph.query(query), Ok(QueryResults::Boolean(true)))
}

#[test]
fn imported_a2_damper_cascade_removes_its_actual_actuator_and_preserves_other_equipment() {
    let imported = pid_model::import_turtle(include_str!(
        "../../../verification/corpus/open223-g36-A-2.ttl"
    ));
    let document = imported
        .project
        .unwrap_or_else(|| panic!("{:?}", imported.diagnostics));
    let engine = s223_shacl::Engine::official().unwrap();
    let before_graph = pid_model::compile(&document).unwrap();
    let before = engine.validate_infer(&before_graph).unwrap();
    assert!(!before
        .issues
        .iter()
        .any(|issue| issue.severity.ends_with("Violation")));
    let base = "http://data.ashrae.org/standard223/1.0/data/guideline36-2021-A-2#";
    let damper_iri = format!("{base}VAVWithReheat-damper");
    let actuator_iri = format!("{base}VAVWithReheat-damper-actuator");
    let damper = document
        .equipment
        .iter()
        .find(|equipment| pid_model::resource_iri(&document, &equipment.id) == damper_iri)
        .unwrap();
    let actuator = document
        .equipment
        .iter()
        .find(|equipment| pid_model::resource_iri(&document, &equipment.id) == actuator_iri)
        .unwrap();
    assert_eq!(actuator.actuates.as_deref(), Some(damper.id.as_str()));
    let target = EditorTarget {
        kind: EditorKind::Equipment,
        id: damper.id.clone(),
        owner: None,
    };
    let rejected = apply_operation(&EditorRequest {
        document: document.clone(),
        operation: EditorOperation::Delete {
            target: target.clone(),
            cascade: false,
        },
    });
    assert!(!rejected.applied);
    assert_eq!(rejected.document, document);
    let changed = apply_operation(&EditorRequest {
        document: document.clone(),
        operation: EditorOperation::Delete {
            target,
            cascade: true,
        },
    });
    assert!(changed.applied, "{:?}", changed.diagnostics);
    assert!(!changed
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "InvalidActuatorTarget"));
    assert!(!changed
        .document
        .equipment
        .iter()
        .any(|equipment| equipment.id == damper.id || equipment.id == actuator.id));
    let graph = pid_model::compile(&changed.document)
        .unwrap_or_else(|diagnostics| panic!("Successful deletion must compile: {diagnostics:?}"));
    for iri in [&damper_iri, &actuator_iri] {
        assert!(
            !ask(
                &graph,
                &format!("ASK {{ {{ <{iri}> ?p ?o }} UNION {{ ?s ?p <{iri}> }} }}")
            ),
            "Dangling source resource {iri}"
        );
    }
    assert!(ask(&graph,&format!("ASK {{ <{base}VAVWithReheat-reheat-coil> a <http://data.ashrae.org/standard223#HeatingCoil> }}")));
    let report = engine.validate_infer(&graph).unwrap();
    assert!(report.complete && report.applicable);
    // Removing the last required component intentionally makes this terminal
    // incomplete. Report that exact model requirement, rather than keeping an
    // orphan Actuator or silently changing the parent class.
    let violations = report
        .issues
        .iter()
        .filter(|issue| issue.severity.ends_with("Violation"))
        .collect::<Vec<_>>();
    assert_eq!(violations.len(), 1, "{:?}", report.issues);
    assert_eq!(violations[0].focus, format!("<{base}VAVWithReheat>"));
    assert!(violations[0]
        .component
        .ends_with("QualifiedMinCountConstraintComponent"));
    assert!(
        violations[0].message.contains("SingleDuctTerminal")
            && violations[0].message.contains("Damper")
    );
    if let Ok(path) = std::env::var("S223_FIFTH_CASCADE_OUTPUT") {
        let path = std::path::Path::new(&path);
        std::fs::create_dir_all(path).unwrap();
        std::fs::write(
            path.join("a2-before.ttl"),
            before_graph.to_turtle().unwrap(),
        )
        .unwrap();
        std::fs::write(
            path.join("a2-native-before-report.json"),
            serde_json::to_string_pretty(&before).unwrap(),
        )
        .unwrap();
        std::fs::write(path.join("a2-cascade.ttl"), graph.to_turtle().unwrap()).unwrap();
        std::fs::write(
            path.join("a2-cascade-document.json"),
            serde_json::to_string_pretty(&changed.document).unwrap(),
        )
        .unwrap();
        std::fs::write(
            path.join("a2-native-report.json"),
            serde_json::to_string_pretty(&report).unwrap(),
        )
        .unwrap();
    }
}
