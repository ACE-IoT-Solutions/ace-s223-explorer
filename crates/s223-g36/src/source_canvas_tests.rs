use super::*;
use std::collections::BTreeMap;
#[test]
fn every_imported_composite_exports_exact_cxf_and_a_validated_scope_for_shared_layout() {
    for sequence in SEQUENCES {
        let document = source_document(sequence, &BTreeMap::new()).unwrap();
        for class in document
            .library
            .classes
            .values()
            .filter(|c| c.body.is_some())
        {
            let canvas = source_canvas(sequence, &class.id.0);
            assert!(
                canvas.diagnostics.is_empty(),
                "{} {:?}",
                class.id.0,
                canvas.diagnostics
            );
            assert_eq!(
                canvas.cxf_json.as_deref(),
                Some(cxf::to_json(&document).unwrap().as_str())
            );
            let full_path = cdl_model::InstancePath(
                std::iter::once(document.root.name.clone())
                    .chain(canvas.scope_path)
                    .collect(),
            );
            assert!(document
                .instances()
                .unwrap()
                .iter()
                .any(|item| item.path == full_path && item.class.id == class.id));
            assert!(
                canvas.function_ids.is_empty(),
                "definitions must not invent runtime links"
            );
        }
    }
}
#[test]
fn source_diagram_rejects_unknown_class_and_exports_elementary_interfaces() {
    let missing = source_canvas("vav-reheat", "urn:not-a-source-class");
    assert!(!missing.diagnostics.is_empty());
    assert!(missing.cxf_json.is_none());
    let class = "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.Add";
    let canvas = source_canvas("vav-reheat", class);
    assert!(canvas.diagnostics.is_empty(), "{:?}", canvas.diagnostics);
    let exported = cxf::from_json(canvas.cxf_json.as_ref().unwrap(), &core()).unwrap();
    assert_eq!(exported.root.class.0, class);
    assert!(exported.library.classes[&exported.root.class]
        .inputs
        .iter()
        .any(|p| p.name == "u1"));
}

#[test]
fn generated_source_boundary_uses_actual_model_labels_and_designer_properties() {
    let mut project =
        pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
    project
        .properties
        .iter_mut()
        .find(|p| p.id == "zone-2-temperature")
        .unwrap()
        .name = "Actual room temperature <east> & sensor".into();
    let sequence = "vav-reheat";
    let source = source_document(sequence, &BTreeMap::new()).unwrap();
    let canvas = source_instance_canvas(
        &project,
        "urn:pid:guideline36-two-zone:entity:vav-2",
        sequence,
        &source.root.class.0,
    );
    assert!(canvas.diagnostics.is_empty(), "{:?}", canvas.diagnostics);
    assert_eq!(canvas.mode, "generated instance");
    assert!(canvas
        .bindings
        .iter()
        .any(|b| b.label == "Actual room temperature <east> & sensor"
            && b.property_iri == "urn:pid:guideline36-two-zone:entity:zone-2-temperature"));
    assert!(canvas
        .designer_values
        .iter()
        .any(|v| v.key.ends_with("#TiDam") && v.value == Some(30.) && v.source_iri.is_some()));
}

#[test]
fn source_property_labels_are_preserved_as_data_without_affecting_shared_geometry() {
    let mut project =
        pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
    let source = source_document("vav-reheat", &BTreeMap::new()).unwrap();
    let before = source_instance_canvas(
        &project,
        "urn:pid:guideline36-two-zone:entity:vav-1",
        "vav-reheat",
        &source.root.class.0,
    );
    let label = "Actual long measurement property label ".repeat(6);
    project
        .properties
        .iter_mut()
        .find(|p| p.id == "zone-1-temperature")
        .unwrap()
        .name = label.clone();
    let after = source_instance_canvas(
        &project,
        "urn:pid:guideline36-two-zone:entity:vav-1",
        "vav-reheat",
        &source.root.class.0,
    );
    assert_eq!(
        before.cxf_json, after.cxf_json,
        "S223 labels belong in provenance, not CXF topology"
    );
    assert!(after.bindings.iter().any(|binding| binding.label == label));
}

#[test]
fn elementary_source_nodes_link_only_to_actual_attached_runtime_function_ids() {
    let project =
        pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
    let source = source_document("vav-reheat", &BTreeMap::new()).unwrap();
    let class=source.library.classes.values().find(|class|matches!(class.meta.annotations.get("urn:ace:g36:sourcePath"),Some(cdl_model::Annotation::String(path)) if path=="root.conLoo")).unwrap();
    let canvas = source_instance_canvas(
        &project,
        "urn:pid:guideline36-two-zone:entity:vav-1",
        "vav-reheat",
        &class.id.0,
    );
    assert!(canvas
        .function_ids
        .values()
        .any(|id| id == "g36.vav-1.vav-reheat.conLoo.conCoo"));
    let detached = detach_owner_project(&project, "vav-1").document.unwrap();
    let definition = source_instance_canvas(
        &detached,
        "urn:pid:guideline36-two-zone:entity:vav-1",
        "vav-reheat",
        &class.id.0,
    );
    assert_eq!(definition.mode, "source definition");
    assert!(definition.function_ids.is_empty());
}

#[test]
fn reused_elementary_class_is_disambiguated_by_validated_native_source_path() {
    let project =
        pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
    let owner = "urn:pid:guideline36-two-zone:entity:vav-1";
    let f = project
        .function_blocks
        .iter()
        .find(|f| f.id == "g36.vav-1.vav-reheat.conLoo.conCoo")
        .unwrap();
    let cool = source_instance_canvas_at_path(
        &project,
        owner,
        "vav-reheat",
        &f.class_iri,
        Some("root.conLoo.conCoo"),
    );
    let heat = source_instance_canvas_at_path(
        &project,
        owner,
        "vav-reheat",
        &f.class_iri,
        Some("root.conLoo.conHea"),
    );
    assert!(cool.diagnostics.is_empty() && heat.diagnostics.is_empty());
    assert_eq!(cool.instance_path.as_deref(), Some("root.conLoo.conCoo"));
    assert_ne!(
        cool.parameters["reverseActing"],
        heat.parameters["reverseActing"]
    );
    let source = source_document("vav-reheat", &BTreeMap::new()).unwrap();
    let key = serde_json::to_string(&[source.root.name.as_str(), "conLoo", "conCoo"]).unwrap();
    assert_eq!(
        cool.function_ids[&key],
        "g36.vav-1.vav-reheat.conLoo.conCoo"
    );
    assert!(cool
        .bindings
        .iter()
        .any(|b| b.property_iri == "urn:pid:guideline36-two-zone:entity:zone-1-cooling-setpoint"));
    assert!(heat
        .bindings
        .iter()
        .any(|b| b.property_iri == "urn:pid:guideline36-two-zone:entity:zone-1-heating-setpoint"));
    let invalid = source_instance_canvas_at_path(
        &project,
        owner,
        "vav-reheat",
        &f.class_iri,
        Some("root.nonexistent"),
    );
    assert!(!invalid.diagnostics.is_empty());
}
