//! Explicit cascade policy for authored records; invalid requests are rejected atomically.
use super::{records::*, types::*};
use crate::Diagnostic;
use serde_json::Value;
use std::collections::BTreeSet;

fn references(record: &Value, removed: &BTreeSet<String>) -> bool {
    match record {
        Value::Object(object) => object.iter().any(|(field, value)| {
            if matches!(
                field.as_str(),
                "owner"
                    | "equipment"
                    | "observes"
                    | "property"
                    | "airSpace"
                    | "setpoint"
                    | "deadband"
                    | "observationLocation"
                    | "referenceLocation"
                    | "actuates"
                    | "functionId"
            ) {
                value.as_str().is_some_and(|key| {
                    removed.contains(key)
                        || removed.iter().any(|id| key.starts_with(&format!("{id}:")))
                })
            } else if matches!(field.as_str(), "from" | "to" | "bindings" | "branches") {
                references(value, removed)
            } else {
                false
            }
        }),
        Value::Array(array) => array.iter().any(|item| references(item, removed)),
        _ => false,
    }
}

pub(super) fn delete(
    document: &mut Value,
    target: &EditorTarget,
    cascade: bool,
) -> Result<(), Diagnostic> {
    if target.kind == EditorKind::Project {
        return Err(error(
            "EditorCannotDeleteProject",
            "Create a new project to replace the complete document.",
            vec![],
        ));
    }
    if target.kind == EditorKind::Port {
        return delete_port(document, target, cascade);
    }
    if target.kind == EditorKind::ControlWire {
        if find(document, &target.kind, &target.id).is_none() {
            return Err(error(
                "EditorMissingTarget",
                "The signal wire no longer exists.",
                vec![target.id.clone()],
            ));
        }
        // Wire IDs are presentation identities, not physical Connection IDs.
        rows_mut(document, "functionWires").retain(|w| id(w) != target.id);
        return Ok(());
    }
    let section_name = section(&target.kind).ok_or_else(|| {
        error(
            "EditorUnsupportedDelete",
            "This target cannot be deleted directly.",
            vec![],
        )
    })?;
    if find(document, &target.kind, &target.id).is_none() {
        return Err(error(
            "EditorMissingTarget",
            "The selected record no longer exists.",
            vec![target.id.clone()],
        ));
    }
    let mut removed = BTreeSet::from([target.id.clone()]);
    loop {
        let previous = removed.len();
        for zone in rows(document, "semanticZones") {
            if zone["domainSpaces"].as_array().is_some_and(|spaces| {
                !spaces.is_empty()
                    && spaces
                        .iter()
                        .all(|m| m.as_str().is_some_and(|id| removed.contains(id)))
            }) {
                removed.insert(id(zone).to_string());
            }
        }
        for equipment in rows(document, "equipment") {
            if equipment["actuates"]
                .as_str()
                .is_some_and(|id| removed.contains(id))
            {
                removed.insert(id(equipment).into());
            }
        }
        for key in [
            "connections",
            "properties",
            "sensors",
            "functionBlocks",
            "zones",
        ] {
            for row in rows(document, key) {
                if references(row, &removed) {
                    removed.insert(id(row).into());
                }
            }
        }
        if previous == removed.len() {
            break;
        }
    }
    let has_membership = rows(document, "systems").iter().any(|row| {
        row["members"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|member| member.as_str().is_some_and(|id| removed.contains(id)))
    }) || rows(document, "equipment")
        .iter()
        .any(|row| row["containedIn"].as_str() == Some(target.id.as_str()));
    let has_control_wires = rows(document, "functionWires")
        .iter()
        .any(|wire| references(wire, &removed));
    if !cascade && (removed.len() > 1 || has_membership || has_control_wires) {
        return Err(error("EditorReferencedTarget","This record has dependent records or membership. Choose cascade deletion or rebind them first.",removed.into_iter().collect()));
    }
    if document.get("designValues").is_some() {
        rows_mut(document, "designValues").retain(|r| !references(r, &removed));
    }
    for key in [
        "equipment",
        "connections",
        "properties",
        "sensors",
        "functionBlocks",
        "zones",
        "systems",
        "semanticZones",
        "brickContainers",
        "brickGroups",
    ] {
        rows_mut(document, key).retain(|row| {
            !(removed.contains(id(row))
                && (key == section_name
                    || !matches!(
                        key,
                        "equipment" | "systems" | "semanticZones" | "brickContainers"
                    )))
        });
    }
    rows_mut(document, "functionWires").retain(|wire| !references(wire, &removed));
    cleanup(document, &removed);
    Ok(())
}
fn cleanup(document: &mut Value, removed: &BTreeSet<String>) {
    let typed: crate::ProjectDocument =
        serde_json::from_value(document.clone()).expect("typed cleanup");
    let deleted_sources = removed
        .iter()
        .flat_map(|id| {
            [
                crate::resource_iri(&typed, id),
                crate::brick_groups::brick_group_iri(&typed, id),
            ]
        })
        .collect::<BTreeSet<_>>();
    for group in rows_mut(document, "brickGroups") {
        if let Some(members) = group.get_mut("members").and_then(Value::as_array_mut) {
            members.retain(|m| !m.as_str().is_some_and(|s| deleted_sources.contains(s)));
        }
    }

    loop {
        let empty = rows(document, "brickGroups")
            .iter()
            .filter(|g| g["members"].as_array().is_some_and(Vec::is_empty))
            .map(|g| id(g).to_string())
            .collect::<BTreeSet<_>>();
        if empty.is_empty() {
            break;
        }
        let sources = empty
            .iter()
            .map(|id| crate::brick_groups::brick_group_iri(&typed, id))
            .collect::<BTreeSet<_>>();
        rows_mut(document, "brickGroups").retain(|g| !empty.contains(id(g)));
        for group in rows_mut(document, "brickGroups") {
            if let Some(members) = group["members"].as_array_mut() {
                members.retain(|m| !m.as_str().is_some_and(|s| sources.contains(s)));
            }
        }
    }

    for node in rows_mut(document, "equipment") {
        if node["physicalLocation"]
            .as_str()
            .is_some_and(|id| removed.contains(id))
        {
            node.as_object_mut().unwrap().remove("physicalLocation");
        }

        if node["containedIn"]
            .as_str()
            .is_some_and(|parent| removed.contains(parent))
        {
            node.as_object_mut().unwrap().remove("containedIn");
        }
        for port in node["ports"].as_array_mut().into_iter().flatten() {
            if port["mapsTo"]["equipment"]
                .as_str()
                .is_some_and(|owner| removed.contains(owner))
            {
                port.as_object_mut().unwrap().remove("mapsTo");
            }
        }
    }
    for system in rows_mut(document, "systems") {
        if let Some(members) = system["members"].as_array_mut() {
            members.retain(|member| !member.as_str().is_some_and(|id| removed.contains(id)));
        }
        if let Some(boundaries) = system
            .get_mut("boundaryConnectionPoints")
            .and_then(Value::as_array_mut)
        {
            boundaries.retain(|endpoint| {
                !endpoint["equipment"]
                    .as_str()
                    .is_some_and(|id| removed.contains(id))
            });
        }
        if system["assemblyEquipmentId"]
            .as_str()
            .is_some_and(|id| removed.contains(id))
        {
            system["assemblyEquipmentId"] = Value::Null;
        }
    }
    for zone in rows_mut(document, "semanticZones") {
        if let Some(spaces) = zone["domainSpaces"].as_array_mut() {
            spaces.retain(|member| !member.as_str().is_some_and(|id| removed.contains(id)));
        }
    }
    rows_mut(document, "semanticZones").retain(|zone| {
        zone["domainSpaces"]
            .as_array()
            .is_some_and(|spaces| !spaces.is_empty())
    });
    for space in rows_mut(document, "zones") {
        if space["containedIn"]
            .as_str()
            .is_some_and(|id| removed.contains(id))
        {
            space.as_object_mut().unwrap().remove("containedIn");
        }
    }
}
fn delete_port(
    document: &mut Value,
    target: &EditorTarget,
    cascade: bool,
) -> Result<(), Diagnostic> {
    let owner = target.owner.as_deref().unwrap_or("");
    let endpoint = |value: &Value| {
        value["equipment"].as_str() == Some(owner)
            && value["port"].as_str() == Some(target.id.as_str())
    };
    let dependent: Vec<_> = rows(document, "connections")
        .iter()
        .filter(|connection| {
            endpoint(&connection["from"])
                || endpoint(&connection["to"])
                || connection["branches"]
                    .as_array()
                    .is_some_and(|branches| branches.iter().any(&endpoint))
        })
        .map(|connection| id(connection).to_owned())
        .collect();
    let resource = format!("{owner}:{}", target.id);
    let has_resource = rows(document, "properties")
        .iter()
        .any(|row| row["owner"].as_str() == Some(&resource))
        || rows(document, "sensors").iter().any(|row| {
            ["observationLocation", "referenceLocation"]
                .iter()
                .any(|field| row[*field].as_str() == Some(&resource))
        });
    if has_resource {
        return Err(error(
            "EditorObservedPort",
            "Rebind properties and measurement locations before deleting this connection point.",
            vec![resource],
        ));
    }
    if !cascade && !dependent.is_empty() {
        return Err(error(
            "EditorConnectedPort",
            "Disconnect this port or choose cascade deletion.",
            dependent,
        ));
    }
    let node = rows_mut(document, "equipment")
        .iter_mut()
        .find(|node| id(node) == owner)
        .ok_or_else(|| {
            error(
                "EditorMissingTarget",
                "The port owner no longer exists.",
                vec![owner.into()],
            )
        })?;
    node["ports"]
        .as_array_mut()
        .expect("typed ports")
        .retain(|port| id(port) != target.id);
    rows_mut(document, "connections").retain(|row| !dependent.iter().any(|key| key == id(row)));
    for node in rows_mut(document, "equipment") {
        for port in node["ports"].as_array_mut().into_iter().flatten() {
            if endpoint(&port["mapsTo"]) {
                port.as_object_mut().unwrap().remove("mapsTo");
            }
        }
    }
    for system in rows_mut(document, "systems") {
        if let Some(boundaries) = system
            .get_mut("boundaryConnectionPoints")
            .and_then(Value::as_array_mut)
        {
            boundaries.retain(|point| !endpoint(point));
        }
    }
    Ok(())
}
