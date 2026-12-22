//! Explicit atomic composition recipes for equipment with required physical children.
use crate::{Diagnostic, Endpoint, Equipment, Point, Port, ProjectDocument, Severity};
use std::collections::BTreeSet;

pub(crate) fn supported(template: &str) -> bool {
    matches!(
        template,
        "vav-terminal" | "fan-powered-terminal" | "fan-coil-unit"
    )
}
fn error(code: &str, message: &str, id: &str) -> Vec<Diagnostic> {
    vec![crate::diag(
        code,
        Severity::Error,
        message.into(),
        vec![id.into()],
    )]
}
fn ids(value: &serde_json::Value, out: &mut BTreeSet<String>) {
    match value {
        serde_json::Value::Object(values) => {
            for (key, value) in values {
                if key == "id" {
                    if let Some(id) = value.as_str() {
                        out.insert(id.into());
                    }
                }
                ids(value, out);
            }
        }
        serde_json::Value::Array(values) => {
            for value in values {
                ids(value, out);
            }
        }
        _ => {}
    }
}
pub(crate) fn allocate(doc: &ProjectDocument, base: &str) -> String {
    let mut used = BTreeSet::new();
    ids(
        &serde_json::to_value(doc).expect("typed project"),
        &mut used,
    );
    if !used.contains(base) {
        return base.into();
    }
    (2..)
        .map(|n| format!("{base}-{n}"))
        .find(|id| !used.contains(id))
        .unwrap()
}
fn child(
    doc: &ProjectDocument,
    parent: &Equipment,
    template: &str,
    suffix: &str,
    x: f64,
) -> Equipment {
    let template = s223_model::equipment_catalog()
        .iter()
        .find(|t| t.id == template)
        .cloned()
        .expect("source-checked child template");
    let id = allocate(doc, &format!("{}-{suffix}", parent.id));
    let ports = template
        .ports
        .iter()
        .map(|p| Port {
            id: p.id.clone(),
            medium: p.medium.clone(),
            role: p.role.clone(),
            boundary_role: None,
            semantic_role: None,
            is_boundary: None,
            is_optional: None,
            paired_with: template.paired_ports.iter().find_map(|pair| {
                if pair[0] == p.id {
                    Some(pair[1].clone())
                } else if pair[1] == p.id {
                    Some(pair[0].clone())
                } else {
                    None
                }
            }),
            maps_to: None,
        })
        .collect();
    Equipment {
        physical_location: None,
        id,
        template: template.id,
        name: template.s223_class,
        contained_in: Some(parent.id.clone()),
        domain: None,
        roles: (!template.equipment_roles.is_empty()).then_some(template.equipment_roles),
        actuates: None,
        layout: Point {
            x: parent.layout.x + x,
            y: parent.layout.y,
        },
        brick_container: None,
        brick_class_iri: None,
        ports,
    }
}
fn map(node: &mut Equipment, port: &str, parent: &str, boundary: &str) {
    node.ports
        .iter_mut()
        .find(|p| p.id == port)
        .expect("source-checked port")
        .maps_to = Some(Endpoint {
        equipment: parent.into(),
        port: boundary.into(),
    });
}

/// Complete a newly allocated composite parent, preserving the input on every error.
/// Parent exposed boundaries are explicit fragment interfaces; internal children never are.
pub(crate) fn complete(
    doc: &ProjectDocument,
    id: &str,
    mode: Option<&str>,
) -> Result<ProjectDocument, Vec<Diagnostic>> {
    let Some(parent) = doc.equipment.iter().find(|e| e.id == id) else {
        return Err(error(
            "MissingCompositeParent",
            "Choose the newly created composite equipment",
            id,
        ));
    };
    if !supported(&parent.template) {
        return Ok(doc.clone());
    }
    if doc
        .equipment
        .iter()
        .any(|e| e.contained_in.as_deref() == Some(id))
    {
        return Err(error(
            "ExistingCompositeMembers",
            "Recipe must not replace an existing physical assembly",
            id,
        ));
    }
    let required: &[&str] = if parent.template == "fan-coil-unit" {
        &["air-in", "air-out", "water-in", "water-out"]
    } else {
        &["air-in", "air-out"]
    };
    if required
        .iter()
        .any(|id| !parent.ports.iter().any(|p| p.id == *id))
    {
        return Err(error(
            "MissingCompositeInterface",
            "Recipe parent lacks its required physical interfaces",
            id,
        ));
    }
    if parent.template != "fan-coil-unit" && mode.is_some() {
        return Err(error(
            "UnexpectedThermalMode",
            "This composition does not author heating or cooling equipment",
            id,
        ));
    }
    let heating = if parent.template == "fan-coil-unit" {
        match mode {
            Some("heating") => true,
            Some("cooling") => false,
            _ => {
                return Err(error(
                    "MissingThermalMode",
                    "Choose heating or cooling for the fan coil unit",
                    id,
                ))
            }
        }
    } else {
        false
    };
    let mut next = doc.clone();
    if parent.template == "vav-terminal" || parent.template == "fan-powered-terminal" {
        let (template, suffix) = if parent.template == "vav-terminal" {
            ("damper", "damper")
        } else {
            ("fan", "fan")
        };
        let mut device = child(&next, parent, template, suffix, 0.0);
        map(&mut device, "air-in", id, "air-in");
        map(&mut device, "air-out", id, "air-out");
        next.equipment.push(device);
    } else {
        let mut coil = child(
            &next,
            parent,
            if heating {
                "heating-coil"
            } else {
                "cooling-coil"
            },
            "coil",
            0.0,
        );
        map(&mut coil, "air-in", id, "air-in");
        map(&mut coil, "water-in", id, "water-in");
        map(&mut coil, "water-out", id, "water-out");
        let coil_id = coil.id.clone();
        next.equipment.push(coil);
        let mut fan = child(&next, parent, "fan", "fan", 230.0);
        map(&mut fan, "air-out", id, "air-out");
        let fan_id = fan.id.clone();
        next.equipment.push(fan);
        next.connections.push(crate::Connection {
            branches: None,
            id: allocate(&next, &format!("{id}-coil-fan")),
            from: Endpoint {
                equipment: coil_id,
                port: "air-out".into(),
            },
            to: Endpoint {
                equipment: fan_id,
                port: "air-in".into(),
            },
            route: vec![],
        });
        let p = next.equipment.iter_mut().find(|e| e.id == id).unwrap();
        p.roles = Some(vec![if heating {
            "Role-Heating"
        } else {
            "Role-Cooling"
        }
        .into()]);
        for port in p.ports.iter_mut().filter(|p| p.id.starts_with("water-")) {
            port.medium = if heating {
                "hot-water"
            } else {
                "chilled-water"
            }
            .into();
        }
    }
    let problems = crate::validate(&next);
    if problems.iter().any(|d| d.severity == Severity::Error) {
        return Err(problems);
    }
    Ok(next)
}
