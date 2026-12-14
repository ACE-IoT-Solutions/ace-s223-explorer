//! Generate fresh standard Brick witnesses for both independent SHACL engines.
use pid_model::{brick_authoring, Point};
fn main() {
    let root = std::env::args().nth(1).expect("output directory");
    let mut base =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    base.equipment.clear();
    base.connections.clear();
    base.properties.clear();
    base.function_blocks.clear();
    base.sensors.clear();
    base.function_wires = None;
    base.brick_containers.clear();
    base.systems = None;
    base.zones.clear();
    base.semantic_zones = None;
    base.brick_groups = None;
    for preset in brick_authoring::catalog() {
        let mode = if preset.class_iri.ends_with("Fan_Coil_Unit") {
            Some("cooling")
        } else {
            None
        };
        let doc = brick_authoring::instantiate_with_mode(
            &base,
            &preset.class_iri,
            "preset",
            &preset.label,
            Point { x: 80., y: 80. },
            mode,
        )
        .unwrap();
        assert!(
            !doc.properties.is_empty(),
            "no preset points: {}",
            preset.id
        );
        if preset.kind == "system" {
            assert!(doc.systems.as_ref().unwrap()[0].members.len() >= 3);
        }
        let graph = pid_model::compile(&doc).unwrap_or_else(|e| panic!("{} {e:?}", preset.id));
        let artifact = brick_view::generate_graph(&graph).unwrap();
        std::fs::write(format!("{root}/{}.ttl", preset.id), artifact.turtle).unwrap();
    }
    let original =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let wrapped = pid_model::editor::apply_operation(&pid_model::editor::EditorRequest {
        document: original,
        operation: pid_model::editor::EditorOperation::WrapBrick {
            class: "https://brickschema.org/schema/Brick#RTU".into(),
            members: vec![pid_model::editor::EditorTarget {
                kind: pid_model::editor::EditorKind::Equipment,
                id: "fan".into(),
                owner: None,
            }],
            name: None,
        },
    });
    assert!(wrapped.applied, "{:?}", wrapped.diagnostics);
    let graph = pid_model::compile(&wrapped.document).unwrap();
    std::fs::write(
        format!("{root}/wrapped-source.ttl"),
        graph.to_turtle().unwrap(),
    )
    .unwrap();
    let artifact = brick_view::generate_graph(&graph).unwrap();
    std::fs::write(format!("{root}/wrapped.ttl"), artifact.turtle).unwrap();
    let published = s223_rdf::Graph::new().unwrap();
    published
        .load_turtle(include_str!(
            "../../../web/public/models/published-open223-vav.ttl"
        ))
        .unwrap();
    let artifact = brick_view::generate_graph(&published).unwrap();
    assert!(
        !artifact.leaf_flows.is_empty(),
        "published VAV has no flows"
    );
    std::fs::write(format!("{root}/published-vav.ttl"), artifact.turtle).unwrap();
}
