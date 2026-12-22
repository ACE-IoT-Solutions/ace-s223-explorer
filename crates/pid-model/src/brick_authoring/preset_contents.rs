//! Explicit optional package archetypes, not mandatory class equivalences.
use crate::{Connection, Endpoint, Equipment, Port, ProjectDocument};
fn child(
    doc: &ProjectDocument,
    parent: &Equipment,
    template: &str,
    suffix: &str,
    x: f64,
    y: f64,
) -> Equipment {
    let t = s223_model::equipment_catalog()
        .iter()
        .find(|t| t.id == template)
        .cloned()
        .expect("preset child template");
    Equipment {
        physical_location: None,
        id: crate::equipment_composites::allocate(doc, &format!("{}-{suffix}", parent.id)),
        template: t.id,
        name: t.s223_class,
        contained_in: Some(parent.id.clone()),
        domain: None,
        roles: (!t.equipment_roles.is_empty()).then_some(t.equipment_roles),
        actuates: None,
        layout: crate::Point {
            x: parent.layout.x + x,
            y: parent.layout.y + y,
        },
        brick_container: None,
        brick_class_iri: None,
        ports: t
            .ports
            .into_iter()
            .map(|p| Port {
                id: p.id,
                medium: p.medium,
                role: p.role,
                boundary_role: None,
                semantic_role: None,
                is_boundary: None,
                is_optional: None,
                paired_with: None,
                maps_to: None,
            })
            .collect(),
    }
}
fn map(node: &mut Equipment, port: &str, parent: &str, to: &str) {
    node.ports
        .iter_mut()
        .find(|p| p.id == port)
        .expect("preset port")
        .maps_to = Some(Endpoint {
        equipment: parent.into(),
        port: to.into(),
    });
}
fn link(doc: &mut ProjectDocument, from: &str, output: &str, to: &str, input: &str) {
    let id = crate::equipment_composites::allocate(doc, &format!("{from}-to-{to}"));
    doc.connections.push(Connection {
        branches: None,
        id,
        from: Endpoint {
            equipment: from.into(),
            port: output.into(),
        },
        to: Endpoint {
            equipment: to.into(),
            port: input.into(),
        },
        route: vec![],
    });
}
pub(super) fn complete(doc: &ProjectDocument, id: &str) -> Option<ProjectDocument> {
    let parent = doc.equipment.iter().find(|e| e.id == id)?;
    if !matches!(
        parent.template.as_str(),
        "air-handling-unit" | "boiler" | "chiller" | "cooling-tower"
    ) {
        return None;
    }
    let mut next = doc.clone();
    if parent.template == "air-handling-unit" {
        // Basic mixed-air ventilation unit. Heating/cooling are authored additions,
        // not invented from a generic AHU class or a default temperature target.
        next.equipment
            .iter_mut()
            .find(|e| e.id == id)
            .unwrap()
            .ports
            .retain(|p| p.medium == "air");
        let mut outdoor = child(&next, parent, "damper", "outdoor-damper", 0.0, 0.0);
        map(&mut outdoor, "air-in", id, "outdoor-air-in");
        let oa = outdoor.id.clone();
        next.equipment.push(outdoor);
        let mut returning = child(&next, parent, "damper", "return-damper", 0.0, 200.0);
        map(&mut returning, "air-in", id, "return-air-in");
        let ra = returning.id.clone();
        next.equipment.push(returning);
        let mixing = child(&next, parent, "junction", "mixing", 260.0, 100.0);
        let mix = mixing.id.clone();
        next.equipment.push(mixing);
        let filter = child(&next, parent, "air-filter", "filter", 520.0, 100.0);
        let fi = filter.id.clone();
        next.equipment.push(filter);
        let mut fan = child(&next, parent, "fan", "fan", 780.0, 100.0);
        map(&mut fan, "air-out", id, "supply-air-out");
        let fa = fan.id.clone();
        next.equipment.push(fan);
        link(&mut next, &oa, "air-out", &mix, "outside-in");
        link(&mut next, &ra, "air-out", &mix, "return-in");
        link(&mut next, &mix, "mixed-out", &fi, "air-in");
        link(&mut next, &fi, "air-out", &fa, "air-in");
    } else {
        // Integral water-circuit package. The parent retains the thermal-device
        // identity; these contents do not claim a complete thermodynamic model.
        let service = match parent.template.as_str() {
            "boiler" => "hot-water",
            "chiller" => "chilled-water",
            _ => "water",
        };
        for p in &mut next
            .equipment
            .iter_mut()
            .find(|e| e.id == id)
            .unwrap()
            .ports
        {
            p.medium = service.into();
        }
        let mut valve = child(&next, parent, "control-valve", "valve", 0.0, 0.0);
        for p in &mut valve.ports {
            p.medium = service.into();
        }
        map(&mut valve, "water-in", id, "water-in");
        let va = valve.id.clone();
        next.equipment.push(valve);
        let mut pump = child(&next, parent, "pump", "pump", 260.0, 0.0);
        for p in &mut pump.ports {
            p.medium = service.into();
        }
        map(&mut pump, "water-out", id, "water-out");
        let pu = pump.id.clone();
        next.equipment.push(pump);
        link(&mut next, &va, "water-out", &pu, "water-in");
        if parent.template == "cooling-tower" {
            let mut fan = child(&next, parent, "fan", "fan", 130.0, 200.0);
            for (p, role) in [("air-in", "inlet"), ("air-out", "outlet")] {
                next.equipment
                    .iter_mut()
                    .find(|e| e.id == id)
                    .unwrap()
                    .ports
                    .push(Port {
                        id: p.into(),
                        medium: "air".into(),
                        role: role.into(),
                        boundary_role: None,
                        semantic_role: None,
                        is_boundary: Some(true),
                        is_optional: None,
                        paired_with: None,
                        maps_to: None,
                    });
                map(&mut fan, p, id, p);
            }
            next.equipment.push(fan);
        }
    }
    Some(next)
}
