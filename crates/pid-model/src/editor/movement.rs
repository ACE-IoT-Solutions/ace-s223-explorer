//! Atomic world-space subtree movement, independent of pointer/camera transforms.
use super::{records::*, types::EditorKind};
use crate::{Diagnostic, Point};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const TRANSLATION_KINDS: [EditorKind; 6] = [
    EditorKind::Equipment,
    EditorKind::Space,
    EditorKind::System,
    EditorKind::SemanticZone,
    EditorKind::Control,
    EditorKind::BrickGroup,
];
pub(super) fn supported_kinds() -> &'static [EditorKind] {
    &TRANSLATION_KINDS
}

/// Expand physical containment and logical membership without moving shared children twice.
pub(super) fn closure(document: &Value, roots: &[String]) -> BTreeSet<String> {
    let mut result: BTreeSet<_> = roots.iter().cloned().collect();
    let typed = serde_json::from_value::<crate::ProjectDocument>(document.clone()).ok();
    loop {
        let previous = result.len();
        for node in rows(document, "equipment") {
            if node["containedIn"]
                .as_str()
                .is_some_and(|parent| result.contains(parent))
            {
                result.insert(id(node).into());
            }
        }
        for system in rows(document, "systems") {
            if result.contains(id(system)) {
                result.extend(
                    system["members"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_owned),
                );
            }
        }
        if let Some(doc) = &typed {
            for group in doc.brick_groups.iter().flatten() {
                if result.contains(&group.id) {
                    result.extend(crate::brick_groups::drawable_members(doc, &group.members));
                }
            }
        }
        for zone in rows(document, "semanticZones") {
            if result.contains(id(zone)) {
                result.extend(
                    zone["domainSpaces"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_owned),
                );
            }
        }
        for space in rows(document, "zones") {
            if result.contains(id(space)) {
                if let Some(domain) = space["airSpace"].as_str() {
                    result.insert(domain.into());
                }
            }
            let contained = space["containedIn"]
                .as_str()
                .is_some_and(|parent| result.contains(parent));
            let associated_domain_space = space["airSpace"]
                .as_str()
                .is_some_and(|domain_space| result.contains(domain_space));
            if contained || associated_domain_space {
                result.insert(id(space).into());
            }
        }
        if result.len() == previous {
            return result;
        }
    }
}

pub(super) fn translate(
    document: &mut Value,
    roots: &[String],
    delta: &Point,
    snap: bool,
) -> Result<(), Diagnostic> {
    if !delta.x.is_finite() || !delta.y.is_finite() {
        return Err(error(
            "EditorInvalidPosition",
            "Choose finite world coordinates.",
            roots.to_vec(),
        ));
    }
    for root in roots {
        if !supported_kinds()
            .iter()
            .any(|kind| find(document, kind, root).is_some())
        {
            return Err(error(
                "EditorMissingTarget",
                "A movement target no longer exists.",
                vec![root.clone()],
            ));
        }
    }
    let delta = if snap {
        Point {
            x: (delta.x / 10.0).round() * 10.0,
            y: (delta.y / 10.0).round() * 10.0,
        }
    } else {
        delta.clone()
    };
    let members = closure(document, roots);
    let selected_controls = members
        .iter()
        .filter(|root| {
            rows(document, "functionBlocks")
                .iter()
                .any(|block| id(block) == root.as_str())
        })
        .cloned()
        .collect::<BTreeSet<_>>();
    let default_control_positions = if selected_controls.iter().any(|selected| {
        rows(document, "functionBlocks")
            .iter()
            .any(|block| id(block) == selected && block["layout"].as_object().is_none())
    }) {
        let typed: crate::ProjectDocument =
            serde_json::from_value(document.clone()).map_err(|_| {
                error(
                    "EditorInvalidDocument",
                    "The native control layout could not be derived from this document.",
                    roots.to_vec(),
                )
            })?;
        super::state::state(&typed, None)
            .controls
            .nodes
            .into_iter()
            .map(|node| {
                (
                    node.target.id,
                    Point {
                        x: node.bounds.x,
                        y: node.bounds.y,
                    },
                )
            })
            .collect::<BTreeMap<_, _>>()
    } else {
        BTreeMap::new()
    };
    let mut control_origins = BTreeMap::new();
    for selected in &selected_controls {
        let block = rows(document, "functionBlocks")
            .into_iter()
            .find(|block| id(block) == selected)
            .expect("validated control target");
        let origin = block["layout"]
            .as_object()
            .and_then(|_| {
                Some(Point {
                    x: block["layout"]["x"].as_f64()?,
                    y: block["layout"]["y"].as_f64()?,
                })
            })
            .or_else(|| default_control_positions.get(selected).cloned())
            .ok_or_else(|| {
                error(
                    "EditorControlLayoutUnavailable",
                    "No authored or registry-derived native position exists for this control.",
                    vec![selected.clone()],
                )
            })?;
        control_origins.insert(
            selected.clone(),
            Point {
                x: origin.x + delta.x,
                y: origin.y + delta.y,
            },
        );
    }
    // PhysicalSpace geometry belongs to its associated DomainSpace; Zone has no
    // authored layout field. Its semantic record must survive translation intact.
    for key in ["equipment", "systems", "semanticZones"] {
        // Translation visits existing geometry; it must not materialize absent
        // optional semantic collections as an unrelated document change.
        if !document[key].is_array() {
            continue;
        }
        for node in rows_mut(document, key) {
            if !members.contains(id(node)) {
                continue;
            }
            let point = &node["layout"];
            let x = point["x"].as_f64().unwrap_or(0.0) + delta.x;
            let y = point["y"].as_f64().unwrap_or(0.0) + delta.y;
            node["layout"] = json!({"x":x,"y":y});
        }
    }
    for function in rows_mut(document, "functionBlocks") {
        if let Some(position) = control_origins.get(id(function)) {
            function["layout"] = json!({"x":position.x,"y":position.y});
        }
    }
    for connection in rows_mut(document, "connections") {
        let internal = ["from", "to"].iter().all(|end| {
            connection[*end]["equipment"]
                .as_str()
                .is_some_and(|owner| members.contains(owner))
        });
        if internal {
            for point in connection["route"].as_array_mut().into_iter().flatten() {
                let (Some(x), Some(y)) = (point["x"].as_f64(), point["y"].as_f64()) else {
                    continue;
                };
                *point = json!({"x":x+delta.x,"y":y+delta.y});
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_shared_members_and_internal_hints_move_once() {
        let mut doc = json!({"equipment":[{"id":"outer","layout":{"x":0,"y":0}},{"id":"inner","containedIn":"outer","layout":{"x":10,"y":10}},{"id":"leaf","containedIn":"inner","layout":{"x":20,"y":20}},{"id":"outside","layout":{"x":300,"y":20}}],"systems":[{"id":"group","members":["outer","leaf"],"layout":{"x":0,"y":0}}],"connections":[{"id":"inside","from":{"equipment":"inner"},"to":{"equipment":"leaf"},"route":[{"x":15,"y":15}]},{"id":"crossing","from":{"equipment":"leaf"},"to":{"equipment":"outside"},"route":[{"x":100,"y":10}]}]});
        translate(
            &mut doc,
            &["group".into(), "inner".into()],
            &Point { x: 7.5, y: -3.0 },
            false,
        )
        .unwrap();
        assert_eq!(doc["equipment"][2]["layout"], json!({"x":27.5,"y":17.0}));
        assert_eq!(
            doc["connections"][0]["route"][0],
            json!({"x":22.5,"y":12.0})
        );
        assert_eq!(doc["connections"][1]["route"][0], json!({"x":100,"y":10}));
        assert_eq!(doc["equipment"][3]["layout"], json!({"x":300,"y":20}));
    }
    #[test]
    fn invalid_movement_is_atomic() {
        let mut doc = json!({"equipment":[{"id":"node","layout":{"x":0,"y":0}}]});
        let before = doc.clone();
        assert!(translate(
            &mut doc,
            &["node".into(), "missing".into()],
            &Point { x: 10.0, y: 0.0 },
            false
        )
        .is_err());
        assert_eq!(doc, before);
    }

    #[test]
    fn controls_materialize_registry_layout_and_mixed_roots_move_once() {
        let kinds = super::super::catalog::catalog()
            .unwrap()
            .translation_kinds
            .unwrap();
        assert!(kinds.contains(&EditorKind::Control));
        assert!(!kinds.contains(&EditorKind::Port));
        let mut project = crate::parse(include_str!(
            "../../../../examples/sequence-heating-cooling.json"
        ))
        .unwrap();
        for block in &mut project.function_blocks {
            block.layout = None;
        }
        let before_wires = project.function_wires.clone();
        let before_bindings = project.function_blocks[0].bindings.clone();
        let before_parameters = project.function_blocks[0].parameters.clone();
        let native = super::super::state::state(&project, None);
        let default_positions = native
            .controls
            .nodes
            .iter()
            .filter(|node| matches!(node.target.id.as_str(), "heating-pi" | "cooling-pi"))
            .map(|node| (node.target.id.clone(), node.bounds.clone()))
            .collect::<BTreeMap<_, _>>();
        let mut value = serde_json::to_value(&project).unwrap();
        let delta = Point { x: 37.0, y: -19.5 };
        translate(
            &mut value,
            &["ahu".into(), "heating-pi".into(), "cooling-pi".into()],
            &delta,
            false,
        )
        .unwrap();
        let moved: crate::ProjectDocument = serde_json::from_value(value).unwrap();
        let moved_ahu = moved
            .equipment
            .iter()
            .find(|item| item.id == "ahu")
            .unwrap();
        let original_ahu = project
            .equipment
            .iter()
            .find(|item| item.id == "ahu")
            .unwrap();
        assert_eq!(moved_ahu.layout.x, original_ahu.layout.x + delta.x);
        assert_eq!(moved_ahu.layout.y, original_ahu.layout.y + delta.y);
        let moved_control = moved
            .function_blocks
            .iter()
            .find(|item| item.id == "heating-pi")
            .unwrap();
        let layout = moved_control.layout.as_ref().unwrap();
        assert_eq!(layout.x, default_positions["heating-pi"].x + delta.x);
        assert_eq!(layout.y, default_positions["heating-pi"].y + delta.y);
        for id in ["heating-pi", "cooling-pi"] {
            let block = moved
                .function_blocks
                .iter()
                .find(|item| item.id == id)
                .unwrap();
            let layout = block.layout.as_ref().unwrap();
            assert_eq!(layout.x, default_positions[id].x + delta.x);
            assert_eq!(layout.y, default_positions[id].y + delta.y);
        }
        assert_eq!(moved_control.bindings, before_bindings);
        assert_eq!(moved_control.parameters, before_parameters);
        assert_eq!(moved.function_wires, before_wires);
    }

    #[test]
    fn semantic_zone_moves_domain_space_and_nested_physical_spaces_once() {
        let mut document = json!({
            "equipment":[
                {"id":"domain","layout":{"x":20,"y":30}},
                {"id":"inside","containedIn":"domain","layout":{"x":50,"y":60}},
                {"id":"outside","layout":{"x":400,"y":500}}
            ],
            "semanticZones":[{"id":"semantic-zone","name":"Group","domainSpaces":["domain"],"layout":{"x":5,"y":7}}],
            "zones":[
                {"id":"physical","name":"Room","airSpace":"domain"},
                {"id":"nested","name":"Closet","containedIn":"physical"}
            ],
            "connections":[{"id":"internal","from":{"equipment":"domain"},"to":{"equipment":"inside"},"route":[{"x":35,"y":45}]}]
        });
        let spaces_before = document["zones"].clone();
        let delta = Point { x: -11.25, y: 23.0 };
        translate(
            &mut document,
            &["semantic-zone".into(), "domain".into(), "inside".into()],
            &delta,
            false,
        )
        .unwrap();
        assert_eq!(
            document["equipment"][0]["layout"],
            json!({"x":8.75,"y":53.0})
        );
        assert_eq!(
            document["equipment"][1]["layout"],
            json!({"x":38.75,"y":83.0})
        );
        assert_eq!(document["equipment"][2]["layout"], json!({"x":400,"y":500}));
        assert_eq!(
            document["semanticZones"][0]["layout"],
            json!({"x":-6.25,"y":30.0})
        );
        assert_eq!(document["zones"], spaces_before);
        assert_eq!(
            document["connections"][0]["route"][0],
            json!({"x":23.75,"y":68.0})
        );
    }

    #[test]
    fn actual_physical_space_translation_preserves_typed_space_records() {
        let original =
            crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
        let space = &original.zones[0];
        let domain = space.air_space.as_ref().unwrap();
        let before = original
            .equipment
            .iter()
            .find(|node| &node.id == domain)
            .unwrap();
        for roots in [
            vec![space.id.clone()],
            vec![space.id.clone(), domain.clone()],
        ] {
            let mut value = serde_json::to_value(&original).unwrap();
            translate(&mut value, &roots, &Point { x: 21.5, y: -12.25 }, false).unwrap();
            let after: crate::ProjectDocument = serde_json::from_value(value).unwrap();
            assert_eq!(after.zones, original.zones);
            let moved = after
                .equipment
                .iter()
                .find(|node| &node.id == domain)
                .unwrap();
            assert_eq!(moved.layout.x, before.layout.x + 21.5);
            assert_eq!(moved.layout.y, before.layout.y - 12.25);
        }
    }

    #[test]
    fn associated_domain_space_inspector_layout_edit_is_valid_and_atomic() {
        use super::super::{apply_operation, EditorField, EditorOperation, EditorRequest};
        let original =
            crate::parse(include_str!("../../../../examples/single-duct-vav.json")).unwrap();
        let domain = original.zones[0].air_space.clone().unwrap();
        let change = apply_operation(&EditorRequest {
            document: original.clone(),
            operation: EditorOperation::Set {
                target: target(EditorKind::Equipment, domain.clone()),
                field: EditorField::LayoutX,
                value: json!(1750.0),
            },
        });
        assert!(change.applied, "{:?}", change.diagnostics);
        assert_eq!(change.document.zones, original.zones);
        assert_eq!(
            change
                .document
                .equipment
                .iter()
                .find(|node| node.id == domain)
                .unwrap()
                .layout
                .x,
            1750.0
        );
    }
}
