use super::*;

fn fixture() -> ProjectDocument {
    pid_model::parse(include_str!(
        "../../../examples/system-only-air-handler.json"
    ))
    .unwrap()
}

fn virtual_for<'a>(doc: &'a ProjectDocument, label: &str) -> &'a Equipment {
    doc.equipment
        .iter()
        .find(|e| e.template == "__layout_only__" && e.name == label)
        .unwrap()
}

#[test]
fn system_members_get_private_layout_parent_without_sweeping_in_neighbors() {
    let doc = fixture();
    let graph = pid_model::compile(&doc).unwrap();
    let scoped = scopes(&graph, &doc);
    let system = virtual_for(&scoped, "Air handling system");
    assert_eq!(
        scoped
            .equipment
            .iter()
            .find(|e| e.id == "mixing-box")
            .unwrap()
            .contained_in
            .as_deref(),
        Some(system.id.as_str())
    );
    assert_eq!(
        scoped
            .equipment
            .iter()
            .find(|e| e.id == "filter")
            .unwrap()
            .contained_in
            .as_deref(),
        Some(system.id.as_str())
    );
    assert_eq!(
        scoped
            .equipment
            .iter()
            .find(|e| e.id == "valve")
            .unwrap()
            .contained_in,
        None
    );
    assert_eq!(
        scoped
            .equipment
            .iter()
            .find(|e| e.id == "chw-pump")
            .unwrap()
            .contained_in,
        None
    );
    assert_eq!(
        scoped
            .equipment
            .iter()
            .find(|e| e.id == "vav-damper")
            .unwrap()
            .contained_in
            .as_deref(),
        Some("vav")
    );
    assert!(doc
        .equipment
        .iter()
        .all(|e| e.template != "__layout_only__"));
}

#[test]
fn equal_expanded_sets_follow_explicit_nested_system_membership() {
    let mut doc = fixture();
    doc.systems.as_mut().unwrap().push(pid_model::System {
        brick_class_iri: None,
        layout: None,
        id: "outer-system".into(),
        name: "Outer system".into(),
        members: vec!["ahu".into()],
        boundary_connection_points: vec![],
        assembly_equipment_id: None,
    });
    let graph = pid_model::compile(&doc).unwrap();
    let scoped = scopes(&graph, &doc);
    let inner = virtual_for(&scoped, "Air handling system");
    let outer = virtual_for(&scoped, "Outer system");
    assert_eq!(inner.contained_in.as_deref(), Some(outer.id.as_str()));
    assert!(scoped
        .equipment
        .iter()
        .filter(|e| ["mixing-box", "filter"].contains(&e.id.as_str()))
        .all(|e| e.contained_in.as_deref() == Some(inner.id.as_str())));
}
