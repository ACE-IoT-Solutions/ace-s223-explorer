use super::*;
use std::collections::BTreeSet;

fn medium(key: &str) -> &'static str {
    match key {
        "air" => "Fluid-Air",
        "water" => "Fluid-Water",
        "chilled-water" => "Water-ChilledWater",
        "hot-water" => "Water-HotWater",
        "mix-fluid" => "Mix-Fluid",
        "electricity" => "Constituent-Electricity",
        _ => panic!("Add the new pinned medium to this fixture: {key}"),
    }
}
fn resource(template: &s223_model::EquipmentTemplate, id: &str) -> String {
    let mut ttl = format!(
        "<{id}> a s:{}; <http://www.w3.org/2000/01/rdf-schema#label> \"Item\" .\n",
        template.s223_class
    );
    if s223_model::class_is_a(&template.s223_class, "DomainSpace") {
        ttl += &format!("<{id}> s:hasDomain s:Domain-HVAC.\n");
    }
    for role in &template.equipment_roles {
        ttl += &format!("<{id}> s:hasRole s:{role}.\n");
    }
    for (index, p) in template.ports.iter().enumerate() {
        let direction = match p.role.as_str() {
            "inlet" => "InletConnectionPoint",
            "outlet" => "OutletConnectionPoint",
            _ => "BidirectionalConnectionPoint",
        };
        ttl+=&format!("<{id}> s:hasConnectionPoint <{id}:p{index}>. <{id}:p{index}> a s:{direction}; s:hasMedium s:{}.\n",medium(&p.medium));
    }
    ttl
}

#[test]
fn compatible_equipment_port_profiles_share_the_generic_routing_path() {
    // Exercise every ordered pair of declared compatible profiles, including
    // unavailable/partial authoring recipes. This is layout admission, not SHACL certification.
    let mut seen = BTreeSet::new();
    let templates: Vec<_> = s223_model::equipment_catalog()
        .into_iter()
        .filter(|t| {
            seen.insert((
                t.s223_class.clone(),
                serde_json::to_string(&t.ports).unwrap(),
            ))
        })
        .collect();
    let mut pairs = 0;
    for source in &templates {
        for target in &templates {
            let ports = source
                .ports
                .iter()
                .enumerate()
                .filter(|(_, p)| p.role != "inlet")
                .find_map(|(a, p)| {
                    target
                        .ports
                        .iter()
                        .enumerate()
                        .find(|(_, q)| {
                            q.role != "outlet" && s223_model::media_compatible(&p.medium, &q.medium)
                        })
                        .map(|(b, q)| (a, b, p, q))
                });
            let Some((a, b, p, q)) = ports else { continue };
            let m = if s223_model::class_is_a(medium(&p.medium), medium(&q.medium)) {
                medium(&p.medium)
            } else {
                medium(&q.medium)
            };
            let graph = Graph::new().unwrap();
            graph.load_turtle(&format!("@prefix s:<{}>. {} {} <urn:edge> a s:Connection; s:hasMedium s:{m}; s:connectsAt <urn:source:p{a}>,<urn:target:p{b}>.",s223_rdf::S223_NS,resource(source,"urn:source"),resource(target,"urn:target"))).unwrap();
            let scene = generate_graph(&graph, None)
                .unwrap_or_else(|d| panic!("{}→{}: {d:?}", source.s223_class, target.s223_class));
            assert_eq!(scene.symbols.len(), 2);
            assert_eq!(
                scene.lines.len(),
                1,
                "{}→{}",
                source.s223_class,
                target.s223_class
            );
            assert!(
                scene.lines[0].path.len() > 1,
                "{}→{}: {:?}",
                source.s223_class,
                target.s223_class,
                scene.diagnostics
            );
            assert!(
                !scene
                    .diagnostics
                    .iter()
                    .any(|d| d.severity == Severity::Error),
                "{}→{}: {:?}",
                source.s223_class,
                target.s223_class,
                scene.diagnostics
            );
            pairs += 1;
        }
    }
    assert!(pairs > 100);
    eprintln!(
        "CLASS_MATRIX: {} compatible ordered profile pairs from {} profiles",
        pairs,
        templates.len()
    );
}

#[test]
fn shared_circuit_between_two_assemblies_keeps_every_boundary_and_route() {
    let mut ttl = format!("@prefix s:<{}>. ", s223_rdf::S223_NS);
    for unit in 0..2 {
        ttl += &format!(
            r#"
            <urn:ahu{unit}> a s:AirHandlingUnit; s:contains <urn:coil{unit}>,<urn:fan{unit}>; s:hasConnectionPoint <urn:wi{unit}>,<urn:wo{unit}>.
            <urn:coil{unit}> a s:CoolingCoil; s:hasConnectionPoint <urn:ci{unit}>,<urn:co{unit}>,<urn:ai{unit}>,<urn:ao{unit}>.
            <urn:fan{unit}> a s:Fan; s:hasConnectionPoint <urn:fi{unit}>,<urn:fo{unit}>.
            <urn:wi{unit}> a s:InletConnectionPoint; s:hasMedium s:Water-ChilledWater.
            <urn:wo{unit}> a s:OutletConnectionPoint; s:hasMedium s:Water-ChilledWater.
            <urn:ci{unit}> a s:InletConnectionPoint; s:hasMedium s:Water-ChilledWater; s:mapsTo <urn:wi{unit}>.
            <urn:co{unit}> a s:OutletConnectionPoint; s:hasMedium s:Water-ChilledWater; s:mapsTo <urn:wo{unit}>.
            <urn:ai{unit}> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air.
            <urn:ao{unit}> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air.
            <urn:fi{unit}> a s:InletConnectionPoint; s:hasMedium s:Fluid-Air.
            <urn:fo{unit}> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Air.
            <urn:air{unit}> a s:Connection; s:hasMedium s:Fluid-Air; s:connectsAt <urn:ao{unit}>,<urn:fi{unit}>.
        "#
        );
    }
    ttl += r#"<urn:pump> a s:Pump; s:hasConnectionPoint <urn:pi>,<urn:po>.
        <urn:split> a s:Junction; s:hasConnectionPoint <urn:si>,<urn:s0>,<urn:s1>.
        <urn:merge> a s:Junction; s:hasConnectionPoint <urn:m0>,<urn:m1>,<urn:mo>."#;
    for id in ["pi", "si", "m0", "m1"] {
        ttl += &format!("<urn:{id}> a s:InletConnectionPoint; s:hasMedium s:Water-ChilledWater. ");
    }
    for id in ["po", "s0", "s1", "mo"] {
        ttl += &format!("<urn:{id}> a s:OutletConnectionPoint; s:hasMedium s:Water-ChilledWater. ");
    }
    for (index, (a, b)) in [
        ("po", "si"),
        ("s0", "wi0"),
        ("s1", "wi1"),
        ("wo0", "m0"),
        ("wo1", "m1"),
        ("mo", "pi"),
    ]
    .into_iter()
    .enumerate()
    {
        ttl+=&format!("<urn:water{index}> a s:Connection; s:hasMedium s:Water-ChilledWater; s:connectsAt <urn:{a}>,<urn:{b}>. ");
    }
    let graph = Graph::new().unwrap();
    graph.load_turtle(&ttl).unwrap();
    let scene = generate_graph(&graph, None).unwrap();
    assert_eq!(scene.lines.len(), 8);
    assert_eq!(scene.groups.len(), 2);
    assert!(
        scene.lines.iter().all(|l| l.path.len() > 1),
        "{:?}",
        scene.diagnostics
    );
    assert!(
        !scene
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error),
        "{:?}",
        scene.diagnostics
    );
    let (a, b) = (&scene.groups[0], &scene.groups[1]);
    assert!(
        a.x + a.width <= b.x
            || b.x + b.width <= a.x
            || a.y + a.height <= b.y
            || b.y + b.height <= a.y
    );
    assert!(scene
        .groups
        .iter()
        .all(|g| !g.members.contains(&"urn:pump".to_owned())));
}

#[test]
fn a_real_connection_between_two_ports_of_one_equipment_remains_visible() {
    let graph = Graph::new().unwrap();
    graph
        .load_turtle(&format!(
            r#"@prefix s:<{}>.
        <urn:p> a s:Pump; s:hasConnectionPoint <urn:in>,<urn:out>.
        <urn:in> a s:InletConnectionPoint; s:hasMedium s:Fluid-Water.
        <urn:out> a s:OutletConnectionPoint; s:hasMedium s:Fluid-Water.
        <urn:loop> a s:Connection; s:hasMedium s:Fluid-Water; s:connectsAt <urn:out>,<urn:in>.
    "#,
            s223_rdf::S223_NS
        ))
        .unwrap();
    let scene = generate_graph(&graph, None).unwrap();
    assert_eq!(scene.lines.len(), 1);
    assert!(scene.lines[0].path.len() > 2);
    assert!(scene.lines[0].directed);
    assert!(
        !scene
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error),
        "{:?}",
        scene.diagnostics
    );
}
