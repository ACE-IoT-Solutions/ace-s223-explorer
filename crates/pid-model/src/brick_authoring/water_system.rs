//! Optional complete three-equipment water circuit, not a thermodynamic plant claim.
use crate::*;
pub(super) fn complete(doc: &ProjectDocument, id: &str) -> Option<ProjectDocument> {
    let system = doc.systems.iter().flatten().find(|s| s.id == id)?;
    let hot = system.brick_class_iri.as_deref()
        == Some("https://brickschema.org/schema/Brick#Hot_Water_System");
    if !hot
        && system.brick_class_iri.as_deref()
            != Some("https://brickschema.org/schema/Brick#Chilled_Water_System")
    {
        return None;
    }
    let mut next = doc.clone();
    let origin = system.layout.clone().unwrap_or(Point { x: 80., y: 80. });
    let mut ids = Vec::new();
    for (index, (suffix, template)) in [
        ("pump", "pump"),
        ("valve", "control-valve"),
        ("thermal", if hot { "boiler" } else { "chiller" }),
    ]
    .iter()
    .enumerate()
    {
        let instance = crate::equipment_composites::allocate(&next, &format!("{id}-{suffix}"));
        let t = s223_model::equipment_catalog()
            .iter()
            .find(|t| t.id == *template)
            .cloned()?;
        next.equipment.push(Equipment {
            physical_location: None,
            id: instance.clone(),
            template: t.id,
            name: format!("{} {}", system.name, suffix),
            contained_in: None,
            domain: None,
            roles: Some(t.equipment_roles),
            actuates: None,
            layout: Point {
                x: origin.x + index as f64 * 280.,
                y: origin.y + 80.,
            },
            brick_container: None,
            brick_class_iri: None,
            ports: t
                .ports
                .into_iter()
                .map(|p| Port {
                    id: p.id,
                    medium: if hot { "hot-water" } else { "chilled-water" }.into(),
                    role: p.role,
                    boundary_role: None,
                    semantic_role: None,
                    is_boundary: None,
                    is_optional: None,
                    paired_with: None,
                    maps_to: None,
                })
                .collect(),
        });
        super::preset_points::add(&mut next, &instance);
        ids.push(instance);
    }
    for index in 0..ids.len() {
        let from = ids[index].clone();
        let to = ids[(index + 1) % ids.len()].clone();
        let key = crate::equipment_composites::allocate(&next, &format!("{from}-to-{to}"));
        next.connections.push(Connection {
            id: key,
            from: Endpoint {
                equipment: from,
                port: "water-out".into(),
            },
            to: Endpoint {
                equipment: to,
                port: "water-in".into(),
            },
            route: vec![],
            branches: None,
        });
    }
    next.systems
        .as_mut()
        .unwrap()
        .iter_mut()
        .find(|s| s.id == id)
        .unwrap()
        .members = ids;
    Some(next)
}
