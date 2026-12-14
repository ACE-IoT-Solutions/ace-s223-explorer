//! Validated field writes. Browser labels never reinterpret serialized semantics.
use super::{records::*, types::*};
use crate::{Diagnostic, Endpoint};
use serde_json::{json, Value};

fn allowed(value: &Value, choices: impl IntoIterator<Item = String>) -> Result<(), Diagnostic> {
    let text = string(value)?;
    if choices.into_iter().any(|choice| choice == text) {
        Ok(())
    } else {
        Err(error(
            "EditorInvalidChoice",
            "Choose an available value from this field's catalog.",
            vec![text.into()],
        ))
    }
}
fn reference(document: &Value, kind: EditorKind, value: &Value) -> Result<(), Diagnostic> {
    if let Some(key) = nullable_string(value)? {
        if find(document, &kind, key).is_none() {
            return Err(error(
                "EditorMissingReference",
                "Choose an existing referenced record.",
                vec![key.into()],
            ));
        }
    }
    Ok(())
}
fn key(kind: &EditorKind, field: &EditorField) -> Option<&'static str> {
    use EditorField as F;
    use EditorKind as K;
    match (kind, field) {
        (_, F::Name) if *kind != K::Port => Some("name"),
        (K::Port, F::Medium) => Some("medium"),
        (K::Port, F::Direction) => Some("role"),
        (K::Port, F::SemanticRole) => Some("semanticRole"),
        (K::Port, F::Boundary) => Some("isBoundary"),
        (K::Port, F::Optional) => Some("isOptional"),
        (K::Port, F::PairedWith) => Some("pairedWith"),
        (K::Equipment, F::EquipmentRoles) => Some("roles"),
        (K::Port, F::Mapping) => Some("mapsTo"),
        (K::Equipment | K::Space, F::ContainedIn) => Some("containedIn"),
        (K::Equipment, F::Domain) => Some("domain"),
        (K::Equipment, F::Actuates) => Some("actuates"),
        (K::Equipment, F::PhysicalLocation) => Some("physicalLocation"),
        (K::Equipment, F::BrickContainer) => Some("brickContainer"),
        (K::Property, F::Owner) => Some("owner"),
        (K::Property, F::QuantityKind) => Some("quantityKind"),
        (K::Property, F::Unit) => Some("unit"),
        (K::Property, F::Value) => Some("value"),
        (K::Property, F::Setpoint) => Some("setpoint"),
        (K::Property, F::Deadband) => Some("deadband"),
        (K::Property, F::EnumerationKind) => Some("enumerationKind"),
        (K::Property, F::EnumerationValue) => Some("enumerationValue"),
        (K::Property, F::Behavior) => Some("behavior"),
        (K::Property, F::OfMedium) => Some("ofMedium"),
        (K::Property, F::OfSubstance) => Some("ofSubstance"),
        (K::BrickGroup, F::BrickClass) => Some("classIri"),
        (K::BrickGroup, F::Members) => Some("members"),
        (K::Property, F::ExternalReferences) => Some("externalReferences"),
        (K::Property, F::Aspects) => Some("aspects"),
        (K::Sensor, F::Observes) => Some("observes"),
        (K::Sensor, F::OutputProperty) => Some("property"),
        (K::Sensor, F::Host) => Some("equipment"),
        (K::Sensor, F::ObservationLocation) => Some("observationLocation"),
        (K::Sensor, F::ReferenceLocation) => Some("referenceLocation"),
        (K::Control, F::Host) => Some("equipment"),
        (K::Control, F::Implementation) => Some("classIri"),
        (K::Space, F::AirSpace) => Some("airSpace"),
        (K::System, F::Members) => Some("members"),
        (K::System, F::Boundaries) => Some("boundaryConnectionPoints"),
        (K::System, F::Assembly) => Some("assemblyEquipmentId"),
        (K::SemanticZone, F::DomainSpaces) => Some("domainSpaces"),
        (K::SemanticZone, F::Domain) => Some("domain"),
        _ => None,
    }
}

pub(super) fn set(
    document: &mut Value,
    target: &EditorTarget,
    field: &EditorField,
    value: &Value,
    catalog: &EditorCatalog,
) -> Result<(), Diagnostic> {
    use EditorField as F;
    if matches!(field, F::Members) && target.kind == EditorKind::Equipment {
        return super::membership::set(document, target, value, catalog);
    }
    if matches!(field, F::LayoutX | F::LayoutY) {
        return super::session::layout(document, target, field, value);
    }
    if matches!(field, F::Identifier) {
        return rename_port(document, target, string(value)?);
    }
    if matches!(field, F::Binding) {
        return binding(document, target, value, catalog);
    }
    let key = key(&target.kind, field).ok_or_else(|| {
        error(
            "EditorUnsupportedField",
            "This field does not belong to the selected record.",
            vec![target.id.clone()],
        )
    })?;
    match field {
        F::PhysicalLocation => reference(document, EditorKind::Space, value)?,
        F::Name => {
            string(value)?;
        }
        F::Medium => allowed(
            value,
            catalog.media.iter().map(|choice| choice.value.clone()),
        )?,
        F::Direction => allowed(
            value,
            catalog.directions.iter().map(|choice| choice.value.clone()),
        )?,
        F::SemanticRole if !value.is_null() => allowed(
            value,
            catalog.roles.iter().map(|choice| choice.value.clone()),
        )?,
        F::Boundary | F::Optional => {
            if !value.is_null() && !value.is_boolean() {
                return Err(error(
                    "EditorInvalidValue",
                    "Boundary status must be true, false, or unset.",
                    vec![],
                ));
            }
        }
        F::PairedWith if !value.is_null() => {
            let owner = target.owner.as_deref().unwrap_or("");
            let node = find(document, &EditorKind::Equipment, owner).ok_or_else(|| {
                error(
                    "EditorMissingTarget",
                    "Choose an equipment port.",
                    vec![owner.into()],
                )
            })?;
            if !node["ports"].as_array().into_iter().flatten().any(|port| {
                port["id"].as_str() == value.as_str() && value.as_str() != Some(target.id.as_str())
            }) {
                return Err(error(
                    "EditorInvalidPair",
                    "Choose a distinct connection point on this owner.",
                    vec![target.id.clone()],
                ));
            }
        }
        F::EquipmentRoles => {
            let roles: Vec<String> = serde_json::from_value(value.clone()).map_err(|_| {
                error(
                    "EditorInvalidValue",
                    "Choose role enumeration values.",
                    vec![target.id.clone()],
                )
            })?;
            for role in roles {
                if !s223_model::accepted_semantic_roles().contains(&role.as_str()) {
                    return Err(error(
                        "EditorInvalidChoice",
                        "Choose a pinned role enumeration value.",
                        vec![role],
                    ));
                }
            }
        }
        F::QuantityKind => allowed(
            value,
            catalog.quantities.iter().map(|choice| choice.value.clone()),
        )?,
        F::Unit => {
            let quantity = find(document, &EditorKind::Property, &target.id)
                .and_then(|row| row["quantityKind"].as_str())
                .unwrap_or("");
            allowed(
                value,
                catalog
                    .quantities
                    .iter()
                    .filter(|kind| kind.value == quantity)
                    .flat_map(|kind| kind.units.clone()),
            )?;
        }
        F::OfMedium if !value.is_null() => allowed(
            value,
            catalog.media.iter().map(|choice| choice.value.clone()),
        )?,
        F::OfSubstance if !value.is_null() => {
            if find(document, &EditorKind::Property, &target.id)
                .is_none_or(|p| p["ofMedium"].as_str().is_none())
            {
                return Err(error(
                    "EditorMissingPropertyMedium",
                    "Choose the measured medium before its substance.",
                    vec![target.id.clone()],
                ));
            }
            if !nullable_string(value)?
                .is_some_and(|s| crate::vocabulary_is(s, "EnumerationKind-Substance"))
            {
                return Err(error(
                    "EditorInvalidSubstance",
                    "Choose a pinned constituent or particulate.",
                    vec![target.id.clone()],
                ));
            }
        }
        F::Setpoint | F::Deadband | F::Observes | F::OutputProperty => {
            reference(document, EditorKind::Property, value)?
        }
        F::Owner | F::ObservationLocation | F::ReferenceLocation | F::Actuates => {
            if let Some(resource) = nullable_string(value)? {
                let typed =
                    serde_json::from_value(document.clone()).expect("current document parses");
                let exists = if matches!(field, F::ObservationLocation | F::ReferenceLocation) {
                    crate::observation_resource_exists(&typed, resource)
                } else {
                    crate::resource_exists(&typed, resource)
                };
                if !exists {
                    return Err(error(
                        "EditorMissingReference",
                        "Choose an existing modeled resource.",
                        vec![resource.into()],
                    ));
                }
            }
        }
        F::Implementation => allowed(
            value,
            catalog
                .controls
                .iter()
                .map(|choice| choice.class_iri.clone()),
        )?,
        F::Mapping => check_mapping(document, target, value)?,
        F::ContainedIn => {
            reference(
                document,
                if target.kind == EditorKind::Space {
                    EditorKind::Space
                } else {
                    EditorKind::Equipment
                },
                value,
            )?;
            if let Some(parent) = nullable_string(value)? {
                if super::movement::closure(document, &[target.id.clone()]).contains(parent) {
                    return Err(error(
                        "EditorContainmentCycle",
                        "A component cannot contain its ancestor.",
                        vec![target.id.clone(), parent.into()],
                    ));
                }
            }
        }
        _ => {}
    }
    if matches!(field, F::Setpoint | F::Deadband) {
        if let Some(reference_id) = nullable_string(value)? {
            let source = find(document, &EditorKind::Property, &target.id);
            let reference = find(document, &EditorKind::Property, reference_id);
            if reference_id == target.id
                || source.zip(reference).is_none_or(|(source, reference)| {
                    !s223_model::qudt::quantity_kinds_compatible(
                        source["quantityKind"].as_str().unwrap_or(""),
                        reference["quantityKind"].as_str().unwrap_or(""),
                    ) || s223_model::qudt::conversion(
                        source["unit"].as_str().unwrap_or(""),
                        reference["unit"].as_str().unwrap_or(""),
                    )
                    .is_err()
                })
            {
                return Err(error(
                    "EditorIncompatibleRelation",
                    "Choose a distinct property with commensurate quantity kind and units.",
                    vec![target.id.clone(), reference_id.into()],
                ));
            }
        }
    }
    let converted = if matches!(field, F::Unit) {
        super::property_units::converted_value(document, &target.id, string(value)?)?
    } else {
        None
    };
    record_mut(document, target)?[key] = value.clone();
    if let Some(converted) = converted {
        record_mut(document, target)?["value"] = json!(converted);
    }
    if matches!(field, F::QuantityKind) {
        let quantity = string(value)?;
        let units = &catalog
            .quantities
            .iter()
            .find(|kind| kind.value == quantity)
            .expect("validated quantity")
            .units;
        let record = record_mut(document, target)?;
        if !units
            .iter()
            .any(|unit| record["unit"].as_str() == Some(unit))
        {
            record["unit"] = json!(units.first().expect("quantities have applicable units"));
        }
    }
    if matches!(field, F::ContainedIn) && target.kind == EditorKind::Equipment {
        let child = find(document, &EditorKind::Equipment, &target.id)
            .expect("updated child")
            .clone();
        let parent = child["containedIn"]
            .as_str()
            .and_then(|id| find(document, &EditorKind::Equipment, id));
        let invalid: Vec<_> = child["ports"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|port| !port["mapsTo"].is_null())
            .filter(|port| {
                let mapping = &port["mapsTo"];
                parent.is_none_or(|parent| {
                    mapping["equipment"] != parent["id"]
                        || !parent["ports"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .any(|candidate| {
                                candidate["id"] == mapping["port"]
                                    && candidate["medium"] == port["medium"]
                                    && candidate["role"] == port["role"]
                            })
                })
            })
            .map(|port| id(port).to_owned())
            .collect();
        for port in record_mut(document, target)?["ports"]
            .as_array_mut()
            .into_iter()
            .flatten()
        {
            if invalid.iter().any(|key| key == id(port)) {
                port.as_object_mut().unwrap().remove("mapsTo");
            }
        }
    }
    if matches!(field, F::SemanticRole) {
        record_mut(document, target)?
            .as_object_mut()
            .unwrap()
            .remove("boundaryRole");
    }
    Ok(())
}
fn check_mapping(document: &Value, target: &EditorTarget, value: &Value) -> Result<(), Diagnostic> {
    if value.is_null() {
        return Ok(());
    }
    let endpoint: Endpoint = serde_json::from_value(value.clone()).map_err(|_| {
        error(
            "EditorInvalidEndpoint",
            "Choose a parent connection point.",
            vec![],
        )
    })?;
    let owner = target.owner.as_deref().unwrap_or("");
    let child = find(document, &EditorKind::Equipment, owner)
        .ok_or_else(|| error("EditorMissingTarget", "Choose an equipment port.", vec![]))?;
    let source = child["ports"]
        .as_array()
        .and_then(|ports| ports.iter().find(|port| id(port) == target.id));
    let destination = find(document, &EditorKind::Equipment, &endpoint.equipment)
        .and_then(|node| node["ports"].as_array())
        .and_then(|ports| ports.iter().find(|port| id(port) == endpoint.port));
    if child["containedIn"].as_str() != Some(endpoint.equipment.as_str())
        || source.zip(destination).is_none_or(|(a, b)| {
            !s223_model::media_compatible(
                a["medium"].as_str().unwrap_or(""),
                b["medium"].as_str().unwrap_or(""),
            ) || a["role"] != b["role"]
        })
    {
        return Err(error(
            "EditorIncompatibleMapping",
            "Choose a compatible port on the immediate physical parent.",
            vec![owner.into()],
        ));
    }
    Ok(())
}
fn rename_port(document: &mut Value, target: &EditorTarget, next: &str) -> Result<(), Diagnostic> {
    if target.kind != EditorKind::Port || !crate::valid_id(next) {
        return Err(error(
            "EditorInvalidId",
            "Choose a valid local connection-point identifier.",
            vec![],
        ));
    }
    let owner = target.owner.as_deref().unwrap_or("");
    let node = find(document, &EditorKind::Equipment, owner)
        .ok_or_else(|| error("EditorMissingTarget", "Choose an equipment port.", vec![]))?;
    if next != target.id
        && node["ports"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|port| id(port) == next)
    {
        return Err(error(
            "EditorDuplicateId",
            "This equipment already has that connection point.",
            vec![next.into()],
        ));
    }
    record_mut(document, target)?["id"] = json!(next);
    let equipment = EditorTarget {
        kind: EditorKind::Equipment,
        id: owner.into(),
        owner: None,
    };
    for port in record_mut(document, &equipment)?["ports"]
        .as_array_mut()
        .into_iter()
        .flatten()
    {
        if port["pairedWith"].as_str() == Some(&target.id) {
            port["pairedWith"] = json!(next);
        }
    }
    fn visit(value: &mut Value, owner: &str, before: &str, next: &str) {
        match value {
            Value::Object(object) => {
                if object.get("equipment").and_then(Value::as_str) == Some(owner)
                    && object.get("port").and_then(Value::as_str) == Some(before)
                {
                    object.insert("port".into(), json!(next));
                }
                for (field, child) in object.iter_mut() {
                    if matches!(
                        field.as_str(),
                        "owner" | "observationLocation" | "referenceLocation"
                    ) && child.as_str() == Some(&format!("{owner}:{before}"))
                    {
                        *child = json!(format!("{owner}:{next}"));
                    } else {
                        visit(child, owner, before, next);
                    }
                }
            }
            Value::Array(array) => {
                for child in array {
                    visit(child, owner, before, next);
                }
            }
            _ => {}
        }
    }
    visit(document, owner, &target.id, next);
    Ok(())
}
fn binding(
    document: &mut Value,
    target: &EditorTarget,
    value: &Value,
    _catalog: &EditorCatalog,
) -> Result<(), Diagnostic> {
    if target.kind != EditorKind::Control {
        return Err(error(
            "EditorUnsupportedField",
            "Bindings belong to control functions.",
            vec![],
        ));
    }
    let port = string(&value["port"])?;
    let typed = serde_json::from_value(document.clone()).expect("current typed document");
    let endpoint = crate::ControlEndpoint {
        function_id: target.id.clone(),
        port: port.into(),
    };
    let property = value["property"].as_str().filter(|value| !value.is_empty());
    let next = super::control_edit::bind(&typed, &endpoint, property)?;
    *document = serde_json::to_value(next).expect("typed binding edit serializes");
    Ok(())
}
