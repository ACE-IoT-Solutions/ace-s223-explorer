//! Conservative execution equivalence: exclude only typed editor geometry.
use crate::{Point, ProjectDocument};

/// Whether two documents differ only in known drawing coordinates/waypoints.
/// Unknown retained RDF, labels, values, bindings and every semantic field remain
/// part of the comparison. No hashes, recursive key stripping or graph guesses.
pub fn same_execution_model(before: &ProjectDocument, after: &ProjectDocument) -> bool {
    fn without_geometry(mut document: ProjectDocument) -> ProjectDocument {
        for equipment in &mut document.equipment {
            equipment.layout = Point { x: 0.0, y: 0.0 };
        }
        for connection in &mut document.connections {
            connection.route.clear();
        }
        for function in &mut document.function_blocks {
            function.layout = None;
        }
        for system in document.systems.iter_mut().flatten() {
            system.layout = None;
        }
        for zone in document.semantic_zones.iter_mut().flatten() {
            zone.layout = None;
        }
        document
    }
    // Typed serialization also preserves real-value distinctions such as -0.0
    // versus 0.0, which ordinary floating-point PartialEq would collapse.
    match (
        serde_json::to_vec(&without_geometry(before.clone())),
        serde_json::to_vec(&without_geometry(after.clone())),
    ) {
        (Ok(before), Ok(after)) => before == after,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn model() -> ProjectDocument {
        crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
    }
    #[test]
    fn coordinates_and_routes_do_not_change_execution_but_model_fields_do() {
        let before = model();
        let mut after = before.clone();
        after.equipment[0].layout.x += 24.0;
        after.connections[0].route.push(Point { x: 50., y: 80. });
        after.function_blocks[0].layout = Some(Point { x: 60., y: 90. });
        assert!(same_execution_model(&before, &after));
        for mutate in [
            |d: &mut ProjectDocument| d.properties[0].value = Some("2".into()),
            |d: &mut ProjectDocument| d.equipment[0].name.push_str(" renamed"),
            |d: &mut ProjectDocument| d.sensors[0].observes.push_str("-different"),
            |d: &mut ProjectDocument| d.connections[0].to.port.push_str("-different"),
            |d: &mut ProjectDocument| d.function_blocks[0].class_iri.push_str("-different"),
        ] {
            let mut changed = after.clone();
            mutate(&mut changed);
            assert!(!same_execution_model(&before, &changed));
        }
    }
    #[test]
    fn translating_a_model_preserves_absent_optional_collections() {
        let before = model();
        assert!(before.systems.is_none());
        let change = crate::editor::commands::apply_operation(&crate::editor::EditorRequest {
            document: before.clone(),
            operation: crate::editor::EditorOperation::Translate {
                ids: vec!["fan".into()],
                delta: Point { x: 24., y: 12. },
                snap: false,
            },
        });
        assert!(change.applied);
        assert!(change.document.systems.is_none());
        assert!(same_execution_model(&before, &change.document));
    }
    #[test]
    fn real_parameter_sign_bits_are_not_geometry() {
        let mut before = model();
        before.function_blocks[0].parameters = Some(std::collections::BTreeMap::from([(
            "k".into(),
            s223_model::ControlValue::Real(-0.0),
        )]));
        let mut after = before.clone();
        after.function_blocks[0]
            .parameters
            .as_mut()
            .unwrap()
            .insert("k".into(), s223_model::ControlValue::Real(0.0));
        assert!(!same_execution_model(&before, &after));
    }
    #[test]
    fn arbitrary_layout_words_in_values_or_retained_rdf_are_never_stripped() {
        let mut before = model();
        before.properties[0].value = Some(r#"{"layout":{"x":1}}"#.into());
        let mut after = before.clone();
        after.properties[0].value = Some(r#"{"layout":{"x":2}}"#.into());
        assert!(!same_execution_model(&before, &after));
        before.rdf_source = Some(crate::RdfSource {
            dataset: r#"<urn:a> <urn:layout> "01" ."#.into(),
            baseline: "retained snapshot".into(),
            resources: Default::default(),
        });
        after = before.clone();
        after.rdf_source.as_mut().unwrap().dataset = r#"<urn:a> <urn:layout> "1" ."#.into();
        assert!(!same_execution_model(&before, &after));
    }
}
