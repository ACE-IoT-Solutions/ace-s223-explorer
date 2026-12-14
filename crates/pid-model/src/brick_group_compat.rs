//! Alignment-backed compatibility for interoperable Brick presentation packages.
use crate::{brick_authoring::class_ancestors, editor::EditorKind, *};
const B: &str = "https://brickschema.org/schema/Brick#";
fn is_a(class: &str, local: &str) -> bool {
    let root = format!("{B}{local}");
    class == root || class_ancestors(class).is_some_and(|a| a.contains(&root))
}
/// A group class must describe its selected semantic contents or a supported package archetype.
pub(crate) fn compatible(
    doc: &ProjectDocument,
    class: &str,
    target: &editor::EditorTarget,
) -> bool {
    compatible_inner(doc, class, target, 0)
}
fn compatible_inner(
    doc: &ProjectDocument,
    class: &str,
    target: &editor::EditorTarget,
    depth: usize,
) -> bool {
    if depth > doc.brick_groups.iter().flatten().count() + 2 {
        return false;
    }
    if target.kind == EditorKind::Control {
        return doc
            .function_blocks
            .iter()
            .find(|f| f.id == target.id)
            .is_some_and(|f| {
                compatible_inner(
                    doc,
                    class,
                    &editor::EditorTarget {
                        kind: EditorKind::Equipment,
                        id: f.equipment.clone(),
                        owner: None,
                    },
                    depth + 1,
                )
            });
    }
    if target.kind == EditorKind::Port {
        return target.owner.as_ref().is_some_and(|id| {
            compatible_inner(
                doc,
                class,
                &editor::EditorTarget {
                    kind: EditorKind::Equipment,
                    id: id.clone(),
                    owner: None,
                },
                depth + 1,
            )
        });
    }
    if target.kind == EditorKind::Property {
        return doc
            .properties
            .iter()
            .find(|p| p.id == target.id)
            .is_some_and(|p| {
                compatible_inner(
                    doc,
                    class,
                    &editor::EditorTarget {
                        kind: EditorKind::Equipment,
                        id: p.owner.split(':').next().unwrap_or(&p.owner).into(),
                        owner: None,
                    },
                    depth + 1,
                )
            });
    }
    if target.kind == EditorKind::BrickGroup {
        return doc
            .brick_groups
            .iter()
            .flatten()
            .find(|g| g.id == target.id)
            .is_some_and(|g| {
                class == g.class_iri
                    || is_a(class, "System")
                    || !g.members.is_empty()
                        && g.members.iter().all(|source| {
                            crate::brick_groups::source_target(doc, source).is_some_and(|member| {
                                compatible_inner(doc, class, &member, depth + 1)
                            })
                        })
            });
    }
    if is_a(class, "System") {
        return matches!(target.kind, EditorKind::Equipment | EditorKind::System);
    }
    if class.starts_with("https://w3id.org/rec#") || is_a(class, "Location") {
        return matches!(target.kind, EditorKind::Space | EditorKind::SemanticZone)
            || target.kind == EditorKind::Equipment
                && doc
                    .equipment
                    .iter()
                    .any(|e| e.id == target.id && e.template == "domain-space");
    }
    if target.kind != EditorKind::Equipment {
        return false;
    }
    let Some(e) = doc.equipment.iter().find(|e| e.id == target.id) else {
        return false;
    };
    let Some(t) = s223_model::equipment_catalog()
        .into_iter()
        .find(|t| t.id == e.template)
    else {
        return false;
    };
    let s = t.s223_class.as_str();
    let source_is = |root: &str| s == root || s223_model::class_is_a(s, root);
    if is_a(class, "HVAC_Equipment") && source_is("Controller") {
        return false;
    }
    let mappings: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../ontology/brick/projection-classes.json"
    ))
    .unwrap();
    if mappings.iter().any(|m| {
        m["s223Class"].as_str().is_some_and(source_is)
            && m["classIri"].as_str().is_some_and(|mapped| {
                class == mapped
                    || class_ancestors(class).is_some_and(|a| a.iter().any(|v| v == mapped))
            })
    }) {
        return true;
    }
    let package = if is_a(class, "AHU") || is_a(class, "Fan_Coil_Unit") {
        &[
            "Fan",
            "Damper",
            "Coil",
            "Filter",
            "Valve",
            "Controller",
            "Sensor",
            "Junction",
        ][..]
    } else if is_a(class, "VAV") {
        &[
            "SingleDuctTerminal",
            "Damper",
            "HeatingCoil",
            "Valve",
            "Controller",
            "Sensor",
        ][..]
    } else if is_a(class, "Chiller") {
        &[
            "Chiller",
            "Compressor",
            "HeatExchanger",
            "Pump",
            "Valve",
            "Controller",
            "Sensor",
        ][..]
    } else if is_a(class, "Boiler") || is_a(class, "Cooling_Tower") {
        &[
            "Boiler",
            "CoolingTower",
            "HeatExchanger",
            "Pump",
            "Valve",
            "Controller",
            "Sensor",
        ][..]
    } else if class == format!("{B}Equipment") {
        &["Equipment"][..]
    } else {
        &[][..]
    };
    package.iter().any(|root| source_is(root))
}
