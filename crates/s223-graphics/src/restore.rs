//! Typed source-identity restoration; geometry never passes through JSON values.
use super::Scene;
pub(super) fn apply(scene: &mut Scene, projection: &pid_model::GraphProjection) {
    let mut values = Vec::new();
    for symbol in &mut scene.symbols {
        values.extend([&mut symbol.id, &mut symbol.kind, &mut symbol.label]);
        values.extend(symbol.instrument_tag.iter_mut());
        values.extend(symbol.measurement_code.iter_mut());
        for item in symbol.controller_loops.iter_mut().flatten() {
            values.extend([&mut item.function_iri, &mut item.tag]);
        }
    }
    for line in &mut scene.lines {
        values.extend([
            &mut line.id,
            &mut line.from,
            &mut line.to,
            &mut line.line_class,
        ]);
        values.extend(line.medium_iri.iter_mut());
        values.extend(line.from_connection_point_id.iter_mut());
        values.extend(line.to_connection_point_id.iter_mut());
    }
    for group in &mut scene.groups {
        values.extend([&mut group.id, &mut group.label, &mut group.class_iri]);
        values.extend(group.members.iter_mut());
        values.extend(group.assembly_symbol_id.iter_mut());
        for anchor in &mut group.boundary_anchors {
            values.extend([&mut anchor.connection_point_id, &mut anchor.owner_id]);
            values.extend(anchor.member_connection_point_ids.iter_mut());
        }
    }
    for binding in &mut scene.bindings {
        values.extend([
            &mut binding.property_id,
            &mut binding.symbol_id,
            &mut binding.label,
            &mut binding.unit_iri,
        ]);
        values.extend(binding.location_id.iter_mut());
        values.extend(binding.enumeration_kind.iter_mut());
        values.extend(binding.quantity_kind.iter_mut());
    }
    for diagnostic in &mut scene.diagnostics {
        values.extend([&mut diagnostic.code, &mut diagnostic.message]);
        values.extend(diagnostic.layer.iter_mut());
        values.extend(diagnostic.targets.iter_mut());
    }
    projection.restore_strings(values);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout_pipeline;
    #[test]
    fn typed_restoration_matches_full_json_restoration_for_real_nested_scenes() {
        for source in [
            include_str!("../../../examples/single-duct-vav.json"),
            include_str!("../../../examples/air-handling-system.json"),
            include_str!("../../../examples/guideline36-two-zone.json"),
        ] {
            let document = pid_model::parse(source).unwrap();
            let graph = pid_model::compile_layers(&document).unwrap();
            let mut projection = pid_model::project_graph(&graph, None).unwrap();
            let mut scene =
                layout_pipeline::generate(&projection.graph, &projection.document).unwrap();
            for (i, original) in projection.resources.values_mut().enumerate() {
                *original = if i == 0 {
                    "_:imported-scope".into()
                } else {
                    format!("https://example.test/imported/{i}")
                };
            }
            let mut expected = serde_json::to_value(&scene).unwrap();
            projection.restore_json(&mut expected);
            apply(&mut scene, &projection);
            assert_eq!(serde_json::to_value(scene).unwrap(), expected);
        }
    }
}
