use super::*;
use std::collections::BTreeMap;
#[test]
fn actual_imported_composites_round_trip_and_execute_with_published_registry() {
    for sequence in SEQUENCES {
        let doc = source_document(sequence, &BTreeMap::new()).unwrap();
        let json = cxf::to_json(&doc).unwrap();
        let read = cxf::from_json(&json, &core()).unwrap();
        let registry = cdl_blocks::Registry::new(read.library.clone());
        cdl_exec::Program::compile(&read, &registry).unwrap();
        let modelica = cdl_modelica::to_modelica(&read).unwrap();
        assert!(modelica.contains("Buildings.Controls.OBC.CDL"));
        assert!(read.instances().unwrap().len() > 40);
    }
}
#[test]
fn designer_temperature_limits_propagate_through_actual_source_parameter_expressions() {
    let default = source_document("supply-temperature", &BTreeMap::new()).unwrap();
    let changed = source_document(
        "supply-temperature",
        &BTreeMap::from([("TSupCoo_min".into(), 287.15)]),
    )
    .unwrap();
    assert_ne!(default, changed);
    let values: Vec<_> = changed
        .library
        .classes
        .values()
        .filter_map(|c| c.body.as_ref())
        .flat_map(|b| &b.instances)
        .flat_map(|i| &i.assignments)
        .filter_map(|a| match a.value {
            cdl_model::Value::Real(v) => Some(v),
            _ => None,
        })
        .collect();
    assert!(values.iter().any(|v| (*v - 287.15).abs() < 1e-9));
    assert!(source_document("supply-temperature", &BTreeMap::from([("typo".into(), 1.)])).is_err());
    assert!(source_document(
        "vav-reheat",
        &BTreeMap::from([("have_hotWatCoi".into(), 0.)])
    )
    .is_err());
}
