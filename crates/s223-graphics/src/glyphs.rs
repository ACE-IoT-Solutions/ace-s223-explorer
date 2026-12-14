//! Independent diagram layout consumes the neutral equipment mark vocabulary.
use super::Symbol;
pub(super) fn caption(symbol: &Symbol) -> pid_model::editor::routing::Rect {
    let above = s223_model::class_is_a(&symbol.kind, "Coil");
    pid_model::editor::routing::Rect {
        x: symbol.x,
        y: symbol.y + if above { -28. } else { 34. },
        width: symbol.label.chars().count() as f64 * 8.,
        height: 22.,
    }
}
pub(super) fn glyph(symbol: &Symbol) -> String {
    let mark = if let Some(tags) = &symbol.controller_loops {
        s223_model::glyphs::controller_bubble(
            &tags.iter().map(|p| p.tag.clone()).collect::<Vec<_>>(),
            &tags
                .iter()
                .map(|p| p.function_iri.clone())
                .collect::<Vec<_>>(),
        )
    } else {
        match (&symbol.measurement_code, &symbol.instrument_tag) {
            (Some(code), Some(tag)) => s223_model::glyphs::instrument_bubble(code, tag),
            _ => {
                s223_model::glyphs::equipment_mark(&symbol.kind, symbol.measurement_code.as_deref())
            }
        }
    };
    format!(
        "<g class='pid-equipment-mark' transform='translate({} {})'>{mark}</g>",
        symbol.x, symbol.y
    )
}

#[cfg(test)]
mod tests {
    use super::super::*;
    #[test]
    fn measured_property_codes_and_loops_survive_rdf_only_generation() {
        let doc = pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let graph = pid_model::compile(&doc).unwrap();
        let pure = Graph::new().unwrap();
        pure.load_turtle(&graph.to_turtle().unwrap()).unwrap();
        let scene = generate_graph(&pure, None).unwrap();
        let sensor = scene
            .symbols
            .iter()
            .find(|s| s223_model::class_is_a(&s.kind, "Sensor"))
            .unwrap();
        assert_eq!(sensor.measurement_code.as_deref(), Some("T"));
        let tag = sensor.instrument_tag.as_deref().unwrap();
        assert!(tag.starts_with("TT"));
        assert!(to_svg(&scene).contains(">TT</text>"));
        let projected = pid_model::project_graph(&pure, None).unwrap();
        let labels = pid_model::instrument_labels(&projected.document);
        assert!(labels
            .functions
            .values()
            .any(|(_, pid)| pid.trim_start_matches("TIC") == tag.trim_start_matches("TT")));
    }
    #[test]
    fn only_actual_controller_hosts_receive_pid_bubbles_and_multiple_loops_are_explicit() {
        let mut doc =
            pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let labels = pid_model::instrument_labels(&doc);
        assert!(
            labels.controllers.contains_key("ahu-controller"),
            "reference explicitly hosts its loop on physical Controller equipment"
        );
        assert!(
            !labels.controllers.contains_key("ahu"),
            "AHU equipment is not a Controller"
        );
        let reference = generate_graph(&pid_model::compile(&doc).unwrap(), None).unwrap();
        assert!(reference
            .symbols
            .iter()
            .find(|symbol| symbol.id.ends_with(":ahu"))
            .unwrap()
            .controller_loops
            .is_none());
        doc.equipment.push(serde_json::from_value(serde_json::json!({"id":"pid-controller","name":"SAT controller","template":"controller","layout":{"x":0,"y":0},"ports":[]})).unwrap());
        doc.function_blocks[0].equipment = "pid-controller".into();
        let render = |doc: &pid_model::ProjectDocument, name: &str| {
            let graph = pid_model::compile(doc).unwrap();
            assert!(matches!(graph.query("PREFIX s:<http://data.ashrae.org/standard223#> ASK {?host a s:Controller; s:executes ?function}").unwrap(),s223_rdf::QueryResults::Boolean(true)));
            let pure = Graph::new().unwrap();
            pure.load_turtle(&graph.to_turtle().unwrap()).unwrap();
            let scene = generate_graph(&pure, None).unwrap();
            let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/b18-controller-glyphs");
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(
                path.join(format!("{name}-project.json")),
                serde_json::to_vec_pretty(doc).unwrap(),
            )
            .unwrap();
            std::fs::write(
                path.join(format!("{name}-scene.json")),
                serde_json::to_vec_pretty(&scene).unwrap(),
            )
            .unwrap();
            std::fs::write(path.join(format!("{name}.svg")), to_svg(&scene)).unwrap();
            scene
        };
        let single = render(&doc, "single");
        let controller = single
            .symbols
            .iter()
            .find(|s| s.id.ends_with(":pid-controller"))
            .unwrap();
        let loops = controller.controller_loops.as_ref().unwrap();
        assert_eq!(loops.len(), 1);
        assert!(loops[0].tag.starts_with("TIC"));
        assert!(loops[0].function_iri.ends_with(":cooling-loop"));
        assert!(to_svg(&single).contains(">TIC</text>"));
        for (id, value) in [("pressure-measured", "550"), ("pressure-target", "500")] {
            doc.properties.push(serde_json::from_value(serde_json::json!({"id":id,"owner":"pid-controller","name":id,"quantityKind":"http://qudt.org/vocab/quantitykind/Pressure","unit":"http://qudt.org/vocab/unit/PA","value":value})).unwrap());
        }
        let mut second = doc.function_blocks[0].clone();
        second.id = "pressure-loop".into();
        second.bindings = vec![
            pid_model::Binding {
                port: "u_m".into(),
                property: "pressure-measured".into(),
            },
            pid_model::Binding {
                port: "u_s".into(),
                property: "pressure-target".into(),
            },
        ];
        doc.function_blocks.push(second);
        let multiple = render(&doc, "multiple");
        let controller = multiple
            .symbols
            .iter()
            .find(|s| s.id.ends_with(":pid-controller"))
            .unwrap();
        let loops = controller.controller_loops.as_ref().unwrap();
        assert_eq!(loops.len(), 2);
        assert!(loops.iter().any(|l| l.tag.starts_with("PIC")));
        assert!(loops.iter().any(|l| l.tag.starts_with("TIC")));
        assert!(
            controller.instrument_tag.is_none(),
            "aggregate must not choose a first loop"
        );
        let svg = to_svg(&multiple);
        assert!(svg.contains(">×2</text>"));
        for l in loops {
            assert!(svg.contains(&l.tag));
            assert!(svg.contains(&l.function_iri));
        }
    }
}
