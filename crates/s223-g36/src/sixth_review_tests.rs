//! Reproductions of the source-generation review findings.
use crate::*;
use std::collections::BTreeMap;
fn example() -> pid_model::ProjectDocument {
    pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap()
}
#[test]
fn complete_ahu_source_owns_coils_economizer_ventilation_and_fan() {
    let document = example();
    let records = document.generated_controls.as_ref().unwrap();
    let ahu = records.iter().find(|r| r.owner.ends_with(":ahu")).unwrap();
    assert_eq!(ahu.sequence_ids, vec!["ahu-controller"]);
    for (role, label) in [
        (
            "minimumOutdoorDamperPosition",
            "Minimum outdoor damper position",
        ),
        ("minimumOutdoorAirflow", "Minimum outdoor airflow target"),
        ("supplyAirflow", "Total supply airflow"),
    ] {
        let iri = &ahu.output_properties[&format!("ahu-controller.{role}")];
        assert!(document
            .properties
            .iter()
            .any(|p| pid_model::resource_iri(&document, &p.id) == *iri && p.name == label));
    }
    for port in [
        "yCooCoi",
        "yHeaCoi",
        "yOutDam",
        "yRetDam",
        "ySupFan",
        "TAirSupSet",
    ] {
        assert!(
            ahu.output_properties
                .contains_key(&format!("ahu-controller.{port}")),
            "{port}"
        );
    }
    for function in &document.function_blocks {
        assert!(
            !function.bindings.is_empty()
                || document
                    .function_wires
                    .iter()
                    .flatten()
                    .any(|wire| wire.from.function_id == function.id
                        || wire.to.function_id == function.id),
            "Every source Function needs an actual semantic signal: {}",
            function.id
        );
    }
    let authored = document
        .function_blocks
        .iter()
        .filter(|f| !records.iter().any(|r| r.function_ids.contains(&f.id)))
        .collect::<Vec<_>>();
    assert_eq!(authored.len(), 1);
    assert_eq!(authored[0].id, "system-occupancy-schedule");
    for index in [1, 2] {
        for name in [
            "u1Win",
            "u1Occ",
            "ppmCO2",
            "ppmCO2Set",
            "oveFloSet",
            "oveDamPos",
            "uHeaOff",
            "u1HotPla",
            "uOpeMod",
        ] {
            assert!(
                !document
                    .properties
                    .iter()
                    .any(|p| p.id == format!("vav-{index}-{name}")),
                "fake {name}"
            );
        }
    }
    let inspection = inspect_project(&document).unwrap();
    assert!(inspection
        .configurations
        .iter()
        .all(|c| c.required_points.iter().all(|p| p.missing_reason.is_none())));
    assert!(
        !inspection
            .configurations
            .iter()
            .find(|c| c.id.ends_with(":ahu"))
            .unwrap()
            .options
            .separate_minimum_outdoor_damper
    );
}
#[test]
fn no_sensor_disables_conditional_sensor_branch_without_inventing_a_property() {
    let document = example();
    let graph = crate::generation::physical(&document).unwrap();
    let inspection = inspect_project(&document).unwrap();
    let terminal = inspection
        .configurations
        .iter()
        .find(|c| c.id.ends_with(":vav-1"))
        .unwrap();
    let source =
        crate::configurations::document(&graph, terminal, "vav-reheat", &BTreeMap::new()).unwrap();
    let root = &source.library.classes[&source.root.class];
    for port in [
        "u1Win",
        "u1Occ",
        "ppmCO2",
        "ppmCO2Set",
        "oveFloSet",
        "oveDamPos",
        "uHeaOff",
    ] {
        assert!(!root.inputs.iter().any(|p| p.name == port), "{port}");
    }
    assert!(root.inputs.iter().any(|p| p.name == "TZon"));
    let zone = &terminal.served_zones[0].zone_iri;
    graph.load_turtle(&format!("@prefix s223:<http://data.ashrae.org/standard223#>. <urn:test:occupancy> a s223:OccupancySensor; s223:hasObservationLocation <{zone}>; s223:observes <urn:test:occupied>. <urn:test:occupied> a s223:EnumeratedObservableProperty; s223:hasEnumerationKind s223:Occupancy-Occupied.")).unwrap();
    let changed =
        crate::configurations::document(&graph, terminal, "vav-reheat", &BTreeMap::new()).unwrap();
    assert!(changed.library.classes[&changed.root.class]
        .inputs
        .iter()
        .any(|p| p.name == "u1Occ"));
    let key = sequence_parameter_key("vav-reheat", "u1Win").unwrap();
    graph.load_turtle(&format!("@prefix s223:<http://data.ashrae.org/standard223#>. <urn:test:window> a s223:Sensor; s223:hasObservationLocation <{zone}>; s223:observes <urn:test:window-status>. <urn:test:window-status> a s223:EnumeratedObservableProperty; <urn:ace:s223-portal:parameterFor> {key:?}.")).unwrap();
    let mut requirements = terminal.clone();
    crate::requirements::populate(&graph, &mut requirements).unwrap();
    let window = requirements
        .required_points
        .iter()
        .find(|p| p.port == "u1Win")
        .unwrap();
    assert_eq!(
        window.property_iri.as_deref(),
        Some("urn:test:window-status")
    );
    assert!(window.missing_reason.is_none());
}
#[test]
fn full_source_hierarchy_parameters_and_enumerations_survive_cxf_before_leaf_scheduling() {
    let source = source_document("ahu-controller", &BTreeMap::new()).unwrap();
    let root = &source.library.classes[&source.root.class];
    assert!(root.parameters.iter().any(|p| p.name == "pNumIgnReq"));
    assert!(root
        .parameters
        .iter()
        .any(|p| matches!(p.data_type, cdl_model::DataType::Enumeration(_))));
    let text = cxf::to_json(&source).unwrap();
    let read = cxf::from_json(&text, &core()).unwrap();
    let execution = execution_document(&read).unwrap();
    let program = cdl_exec::Program::compile(
        &execution,
        &cdl_blocks::Registry::new(execution.library.clone()),
    )
    .unwrap();
    let alias = execution_trace(&execution, "sequence.conSupFan.firOrdHol.y");
    assert!(program.trace(&alias).is_ok());
    assert_eq!(
        source.library.classes[&source.root.class]
            .body
            .as_ref()
            .unwrap()
            .instances
            .len(),
        read.library.classes[&read.root.class]
            .body
            .as_ref()
            .unwrap()
            .instances
            .len()
    );
}
#[test]
fn source_parameter_evaluation_cannot_hide_unsupported_expression_with_compiler_literal() {
    let metadata = serde_json::json!({"root.x":{"type":"Real","value":{"binding":{"$kind":"unsupported"},"value":123.}}});
    let mut values = crate::parameters::Parameters::new(&metadata, "", &BTreeMap::new()).unwrap();
    assert!(values
        .value("root.x")
        .unwrap_err()
        .contains("Unsupported source parameter AST"));
}
#[test]
fn one_missing_terminal_sensor_preserves_sibling_and_available_ahu_sequences() {
    let mut document = example();
    document
        .sensors
        .retain(|s| s.observes != "zone-1-temperature");
    let result = refresh_generated_controls(&document);
    assert!(result
        .diagnostics
        .iter()
        .any(|d| d.code == "Guideline36MissingPoint"));
    let next = result.document.unwrap();
    for (owner, suspended) in [("vav-1", true), ("vav-2", false), ("ahu", false)] {
        let record = next
            .generated_controls
            .iter()
            .flatten()
            .find(|r| r.owner.ends_with(&format!(":{owner}")))
            .unwrap();
        assert_eq!(
            record.suspended == Some(true),
            suspended,
            "{owner}: {:?}",
            record.suspension_diagnostics
        );
        if !suspended {
            assert!(!record.function_ids.is_empty());
        }
    }
    let missing = inspect_project(&next)
        .unwrap()
        .configurations
        .into_iter()
        .find(|c| c.id.ends_with(":vav-1"))
        .unwrap()
        .required_points
        .into_iter()
        .find(|p| p.port == "TZon")
        .unwrap();
    assert!(missing.missing_reason.is_some());
    assert!(missing
        .property_iri
        .unwrap()
        .ends_with(":zone-1-temperature"));
}
#[test]
fn runtime_evaluates_design_dependent_hysteresis_and_exposes_reset_knobs() {
    let document = example();
    let graph = crate::generation::physical(&document).unwrap();
    let inspection = inspect_project(&document).unwrap();
    let terminal = inspection
        .configurations
        .iter()
        .find(|c| c.id.ends_with(":vav-1"))
        .unwrap();
    let source = crate::configurations::document(
        &graph,
        terminal,
        "vav-reheat",
        &BTreeMap::from([("VMin_flow".into(), 0.17)]),
    )
    .unwrap();
    let values = source
        .library
        .classes
        .values()
        .filter_map(|c| c.body.as_ref())
        .flat_map(|b| &b.instances)
        .flat_map(|i| &i.assignments)
        .filter_map(|a| {
            if let cdl_model::Value::Real(v) = a.value {
                Some(v)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert!(values.iter().any(|v| (*v - 0.0017).abs() < 1e-12));
    let ahu = inspection
        .configurations
        .iter()
        .find(|c| c.id.ends_with(":ahu"))
        .unwrap();
    for name in [
        "pNumIgnReq",
        "pTriAmo",
        "pResAmo",
        "ignReqSupTem",
        "triAmoSupTem",
        "resAmoSupTem",
    ] {
        assert!(
            ahu.design_values
                .iter()
                .any(|d| d.key.ends_with(&format!("#{name}"))),
            "{name}"
        );
    }
}

#[test]
fn single_zone_has_an_explicit_source_scope_answer_instead_of_a_multizone_badge() {
    let model = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let inspection = inspect_project(&model).unwrap();
    let ahu = inspection
        .configurations
        .iter()
        .find(|c| c.id.ends_with(":ahu"))
        .unwrap();
    assert_eq!(ahu.kind, "single-zone-vav-ahu");
    assert!(ahu.sequence_ids.is_empty());
    assert!(ahu.reasons.iter().any(|r| r.contains("SingleZone.VAV")));
    assert!(!ahu.options.separate_minimum_outdoor_damper);
}

#[test]
fn persisted_expansion_policy_v1_refreshes_even_with_the_same_source_pin() {
    let mut project = example();
    let owner = project
        .generated_controls
        .iter()
        .flatten()
        .find(|r| r.owner.ends_with(":ahu"))
        .unwrap()
        .owner
        .clone();
    let orphan = project
        .function_blocks
        .iter()
        .find(|f| f.id.ends_with(".ecoCon.ecoHigLim.difEntFixDryBul"))
        .unwrap()
        .id
        .clone();
    let former = project
        .function_blocks
        .iter()
        .find(|f| f.id == orphan)
        .unwrap()
        .bindings
        .iter()
        .map(|b| b.property.clone())
        .collect::<Vec<_>>();
    project.properties.retain(|p| !former.contains(&p.id));
    project
        .function_blocks
        .iter_mut()
        .find(|f| f.id == orphan)
        .unwrap()
        .bindings
        .clear();
    for source in project.generated_controls.iter_mut().flatten() {
        let hash = source
            .model_fingerprint
            .rsplit(':')
            .next()
            .unwrap()
            .to_string();
        source.model_fingerprint = format!("g36-expansion-v2:{hash}");
        source.output_properties.retain(|key, _| {
            ![
                ".minimumOutdoorDamperPosition",
                ".minimumOutdoorAirflow",
                ".supplyAirflow",
            ]
            .iter()
            .any(|role| key.ends_with(role))
        });
        source.property_ids.retain(|id| !former.contains(id));
    }
    let old_pin = project.generated_controls.as_ref().unwrap()[0]
        .source_hash
        .clone();
    let result = refresh_generated_controls(&project);
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let next = result.document.unwrap();
    let record = next
        .generated_controls
        .iter()
        .flatten()
        .find(|r| r.owner == owner)
        .unwrap();
    assert_eq!(record.source_hash, old_pin);
    assert!(record.model_fingerprint.starts_with("g36-expansion-v3:"));
    for role in [
        "minimumOutdoorDamperPosition",
        "minimumOutdoorAirflow",
        "supplyAirflow",
    ] {
        assert!(
            record
                .output_properties
                .contains_key(&format!("ahu-controller.{role}")),
            "Old cached expansion must regain {role}"
        );
    }
    let function = next
        .function_blocks
        .iter()
        .find(|f| f.id == orphan)
        .unwrap();
    assert!(function.bindings.iter().any(|b| next
        .properties
        .iter()
        .any(|p| p.id == b.property && p.value.is_none())));
}
