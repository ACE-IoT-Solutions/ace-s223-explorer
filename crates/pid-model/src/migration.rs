use super::*;
use serde_json::{json, Value};

pub(crate) fn migrate(input: &str) -> Result<String, String> {
    let mut value: Value = serde_json::from_str(input).map_err(|e| format!("InvalidJson: {e}"))?;
    let schema = value
        .get("schema")
        .and_then(Value::as_str)
        .ok_or("MissingSchema")?;
    match schema {
        SCHEMA => {}
        "pid-project-v0" => {
            let root = value
                .as_object_mut()
                .ok_or("InvalidJson: expected object")?;
            root.insert("schema".into(), json!(SCHEMA));
            for field in [
                "properties",
                "sensors",
                "functionBlocks",
                "brickContainers",
                "zones",
                "connections",
            ] {
                root.entry(field).or_insert(json!([]));
            }
            let equipment = root
                .get_mut("equipment")
                .and_then(Value::as_array_mut)
                .ok_or("InvalidJson: equipment must be an array")?;
            for (index, item) in equipment.iter_mut().enumerate() {
                let item = item
                    .as_object_mut()
                    .ok_or("InvalidJson: equipment record must be an object")?;
                item.entry("layout")
                    .or_insert(json!({"x":80+index*160,"y":80}));
                item.entry("brickContainer").or_insert(Value::Null);
            }
            let connections = root
                .get_mut("connections")
                .and_then(Value::as_array_mut)
                .ok_or("InvalidJson: connections must be an array")?;
            for item in connections {
                item.as_object_mut()
                    .ok_or("InvalidJson: connection record must be an object")?
                    .entry("route")
                    .or_insert(json!([]));
            }
        }
        unsupported => return Err(format!("UnsupportedSchema: {unsupported}")),
    }
    normalize_v1_roles(&mut value);
    let project = parse(&value.to_string())?;
    let mut project = crate::brick_authoring::materialize_legacy(&project)
        .map_err(|d| format!("InvalidBrickPreset: {}", serde_json::to_string(&d).unwrap()))?;
    crate::editor::normalize_legacy_demo_routes(&mut project);
    stable_json(&project).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_v0_upgrades_and_roundtrips() {
        let legacy = include_str!("../../../examples/legacy-v0.json");
        let migrated = migrate(legacy).unwrap();
        let current = parse(&migrated).unwrap();
        assert_eq!(current.schema, SCHEMA);
        assert_eq!(current.equipment[0].layout, Point { x: 80.0, y: 80.0 });
        assert!(current.function_blocks.is_empty());
        assert_eq!(migrated, migrate(&migrated).unwrap());
    }
    #[test]
    fn migration_does_not_drop_unknown_fields_or_invalid_references() {
        let mut legacy: Value =
            serde_json::from_str(include_str!("../../../examples/legacy-v0.json")).unwrap();
        legacy["unknown"] = json!(true);
        assert!(migrate(&legacy.to_string()).is_err());
    }
}

fn normalize_v1_roles(value: &mut Value) {
    let connected: std::collections::BTreeSet<(String, String)> = value["connections"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|c| [&c["from"], &c["to"]])
        .filter_map(|e| {
            Some((
                e["equipment"].as_str()?.to_owned(),
                e["port"].as_str()?.to_owned(),
            ))
        })
        .collect();
    if let Some(systems) = value.get_mut("systems").and_then(Value::as_array_mut) {
        for system in systems {
            if let Some(points) = system
                .get_mut("boundaryConnectionPoints")
                .and_then(Value::as_array_mut)
            {
                points.retain(|e| {
                    !connected.contains(&(
                        e["equipment"].as_str().unwrap_or_default().to_owned(),
                        e["port"].as_str().unwrap_or_default().to_owned(),
                    ))
                });
            }
        }
    }
    let links: Vec<(String, String)> = value["functionBlocks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|b| b["classIri"] == s223_model::SUPPLY_AIR_CONTROL)
        .filter_map(|b| {
            let bindings = b["bindings"].as_array()?;
            let target = |name: &str| {
                bindings.iter().find(|p| p["port"] == name)?["property"]
                    .as_str()
                    .map(str::to_owned)
            };
            Some((target("u_m")?, target("u_s")?))
        })
        .collect();
    if let Some(properties) = value["properties"].as_array_mut() {
        for (measured, setpoint) in links {
            if let Some(property) = properties.iter_mut().find(|p| p["id"] == measured) {
                property
                    .as_object_mut()
                    .unwrap()
                    .entry("setpoint")
                    .or_insert(json!(setpoint));
            }
        }
    }
    if let Some(equipment) = value["equipment"].as_array_mut() {
        for node in equipment {
            let id = node["id"].as_str().unwrap_or_default().to_owned();
            let exposed = node.get("containedIn").is_none_or(Value::is_null)
                && node["template"] != "zone-air-space";
            if let Some(ports) = node["ports"].as_array_mut() {
                for port in ports {
                    if let Some(old) = port.as_object_mut().and_then(|p| p.remove("boundaryRole")) {
                        if let Some(old) = old.as_str() {
                            let role = match old {
                                "outdoor-air" => "Role-OutdoorAirIntake",
                                "supply-air" => "Role-Supply",
                                "return-air" => "Role-Return",
                                "exhaust-air" => "Role-Exhaust",
                                "relief-air" => "Role-Relief",
                                other => other,
                            };
                            port["semanticRole"] = json!(role);
                            if exposed
                                && !connected.contains(&(
                                    id.clone(),
                                    port["id"].as_str().unwrap_or_default().to_owned(),
                                ))
                                && port.get("mapsTo").is_none_or(Value::is_null)
                            {
                                port["isBoundary"] = json!(true);
                            }
                        }
                    }
                }
            }
        }
    }
}
