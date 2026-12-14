use super::*;
#[test]
fn explicit_condenser_role_agrees_between_editor_rdf_scene_and_svg_without_medium_invention() {
    let mut project =
        pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
    let edge = project
        .connections
        .iter()
        .find(|c| c.id == "c8")
        .unwrap()
        .clone();
    // Normalize the complete alias circuit, including mapped aggregate CPs.
    // Narrow chilled-water assertions would establish that service independently
    // of the condenser role this fixture is intended to test.
    for owner in &mut project.equipment {
        for port in &mut owner.ports {
            if s223_model::medium_family(&port.medium) == "water" {
                port.medium = "water".into();
            }
        }
    }
    let owner = project
        .equipment
        .iter_mut()
        .find(|e| e.id == edge.from.equipment)
        .unwrap();
    owner
        .ports
        .iter_mut()
        .find(|p| p.id == edge.from.port)
        .unwrap()
        .semantic_role = Some("Role-Condenser".into());
    let editor = pid_model::editor::state(&project, None);
    assert_eq!(
        editor
            .lines
            .iter()
            .find(|line| line.id == "c8")
            .unwrap()
            .line_class,
        "pipe-condenser-water"
    );
    let graph = pid_model::compile(&project).unwrap();
    let scene = generate_graph(&graph, None).unwrap();
    let line = scene
        .lines
        .iter()
        .find(|line| line.id.ends_with(":c8"))
        .unwrap();
    assert_eq!(line.line_class, "pipe-condenser-water");
    assert_eq!(
        line.medium_iri.as_deref(),
        Some("http://data.ashrae.org/standard223#Fluid-Water")
    );
    assert!(to_svg(&scene).contains("engineering-line pipe-condenser-water"));
    assert!(!graph.to_turtle().unwrap().contains("Water-CondenserWater"));
}
