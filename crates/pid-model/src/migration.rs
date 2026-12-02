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
    let project = parse(&value.to_string())?;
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
