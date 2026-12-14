//! Property-to-Point projection, using declared quantities, locations and roles.
use crate::source::{Model, QUDT, S223};
use crate::{diag, Entity, EntityKind, Point, Relationship, BRICK_NS};
use pid_model::Diagnostic;
use std::collections::{BTreeMap, BTreeSet};

fn owners(
    model: &Model,
    resource: &str,
    entities: &BTreeMap<String, Entity>,
    seen: &mut BTreeSet<String>,
) -> BTreeSet<String> {
    if !seen.insert(resource.into()) {
        return BTreeSet::new();
    }
    if model.typed(resource, "Actuator") {
        let targets: BTreeSet<_> = model
            .iris(resource, &format!("{S223}actuates"))
            .iter()
            .flat_map(|target| owners(model, target, entities, seen))
            .collect();
        if !targets.is_empty() {
            return targets;
        }
    }
    if entities
        .get(resource)
        .is_some_and(|entity| matches!(entity.kind, EntityKind::Equipment | EntityKind::Space))
    {
        return [resource.into()].into_iter().collect();
    }
    let mut result = BTreeSet::new();
    let mut next = model.inverse(&format!("{S223}hasConnectionPoint"), resource);
    next.extend(model.inverse(&format!("{S223}contains"), resource));
    next.extend(model.iris(resource, &format!("{S223}connectsAt")));
    next.extend(model.iris(resource, &format!("{S223}hasObservationLocation")));
    for observed in model.iris(resource, &format!("{S223}observes")) {
        next.extend(model.inverse(&format!("{S223}hasProperty"), &observed));
    }
    for owner in next {
        result.extend(owners(model, &owner, entities, seen));
    }
    result
}

/// A measurement/control point inherits context from its actual owner/location,
/// or from the measured property when reached by hasSetpoint/observes.
fn context(model: &Model, property: &str) -> BTreeSet<String> {
    let mut result: BTreeSet<_> = model
        .inverse(&format!("{S223}hasProperty"), property)
        .into_iter()
        .collect();
    result.extend(model.inverse(&format!("{S223}actuatedByProperty"), property));
    for measured in model.inverse(&format!("{S223}hasSetpoint"), property) {
        result.extend(model.inverse(&format!("{S223}hasProperty"), &measured));
    }
    for owner in result.clone() {
        result.extend(model.iris(&owner, &format!("{S223}hasObservationLocation")));
        for observed in model.iris(&owner, &format!("{S223}observes")) {
            result.extend(model.inverse(&format!("{S223}hasProperty"), &observed));
        }
    }
    let mut pending: Vec<_> = result.iter().cloned().collect();
    while let Some(location) = pending.pop() {
        for alias in model
            .iris(&location, &format!("{S223}mapsTo"))
            .into_iter()
            .chain(model.inverse(&format!("{S223}mapsTo"), &location))
        {
            if result.insert(alias.clone()) {
                pending.push(alias);
            }
        }
    }
    result
}

pub(crate) fn project(
    model: &Model,
    entities: &BTreeMap<String, Entity>,
    relationships: &mut Vec<Relationship>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Point> {
    let mut result = Vec::new();
    for property in model.subjects() {
        let types = model.types(property);
        if !types.iter().any(|t| t.ends_with("Property")) {
            continue;
        }
        let internal_signal = model.boolean(
            property,
            &format!("{}generatedControlSignal", crate::source::APP),
        ) == Some(true)
            || (!model.typed(property, "QuantifiableProperty")
                && !model.typed(property, "EnumerableProperty")
                && model.subjects().any(|port| {
                    model.has(
                        port,
                        "http://www.w3.org/1999/02/22-rdf-syntax-ns#value",
                        property,
                    ) && !model
                        .iris(port, "http://data.ashrae.org/S231#isConnectedTo")
                        .is_empty()
                }));
        let internal_signal = internal_signal
            || model
                .inverse(&format!("{S223}hasProperty"), property)
                .iter()
                .any(|owner| model.typed(owner, "Function"));
        if internal_signal {
            continue;
        }
        let raw_owners = context(model, property);
        let mut owner_ids = BTreeSet::new();
        for owner in &raw_owners {
            owner_ids.extend(owners(model, owner, entities, &mut BTreeSet::new()));
        }
        // hasPoint has one owner. Explicit hasProperty ownership wins over
        // context expanded through aliases or a physical parent's containment.
        let mut declared = BTreeSet::new();
        for owner in model.inverse(&format!("{S223}hasProperty"), property) {
            declared.extend(owners(model, &owner, entities, &mut BTreeSet::new()));
        }
        if declared.len() == 1 {
            owner_ids = declared;
        }
        if owner_ids.len() > 1 {
            diagnostics.push(diag(
                "AmbiguousBrickPointOwner",
                "Multiple physical owners remain; no arbitrary hasPoint owner was selected".into(),
                vec![property.clone()],
            ));
            owner_ids.clear();
        }
        let quantity = model.first_iri(property, &format!("{QUDT}hasQuantityKind"));
        let unit = model
            .first_iri(property, &format!("{QUDT}hasUnit"))
            .or_else(|| model.first_iri(property, &format!("{QUDT}unit")));
        let is_setpoint = !model
            .inverse(&format!("{S223}hasSetpoint"), property)
            .is_empty()
            || model.has(
                property,
                &format!("{S223}hasAspect"),
                &format!("{S223}Aspect-Setpoint"),
            );
        let occupancy = model
            .first_iri(property, &format!("{S223}hasEnumerationKind"))
            .is_some_and(|k| k.contains("Occupancy"));
        let status = model.has(
            property,
            &format!("{S223}hasAspect"),
            &format!("{S223}Aspect-OperatingStatus"),
        );
        let role = if is_setpoint {
            "setpoint"
        } else if types.iter().any(|t| t.contains("Actuatable")) {
            "command"
        } else if types.iter().any(|t| t.contains("Observable")) || occupancy || status {
            "sensor"
        } else {
            "parameter"
        };
        let mut locations: BTreeSet<_> = model
            .iris(property, &format!("{S223}ofMedium"))
            .into_iter()
            .collect();
        if locations.is_empty() {
            for owner in &raw_owners {
                locations.extend(model.iris(owner, &format!("{S223}hasMedium")));
            }
        }
        if locations.is_empty() {
            for owner in &raw_owners {
                for cp in model.iris(owner, &format!("{S223}hasConnectionPoint")) {
                    locations.extend(model.iris(&cp, &format!("{S223}hasMedium")));
                }
            }
        }
        let has_air = locations.iter().any(|s| {
            s.strip_prefix(S223)
                .is_some_and(|local| s223_model::class_is_a(local, "Fluid-Air"))
        });
        let has_water = locations.iter().any(|s| {
            s.strip_prefix(S223)
                .is_some_and(|local| s223_model::class_is_a(local, "Fluid-Water"))
        });
        let air = has_air && !has_water;
        let water = has_water && !has_air;
        let role_context = raw_owners
            .iter()
            .cloned()
            .chain(model.iris(property, &format!("{S223}hasAspect")))
            .collect::<BTreeSet<_>>();
        let supply = model.has(
            property,
            &format!("{S223}hasAspect"),
            &format!("{S223}Role-Supply"),
        ) || role_context
            .iter()
            .any(|s| model.has(s, &format!("{S223}hasRole"), &format!("{S223}Role-Supply")));
        let air_role = ["Role-Return", "Role-OutdoorAirIntake", "Role-Exhaust"]
            .into_iter()
            .find(|role| {
                model.has(
                    property,
                    &format!("{S223}hasAspect"),
                    &format!("{S223}{role}"),
                ) || role_context
                    .iter()
                    .any(|s| model.has(s, &format!("{S223}hasRole"), &format!("{S223}{role}")))
            });
        let q = quantity
            .as_deref()
            .and_then(|s| s.rsplit(['#', '/']).next())
            .unwrap_or("");
        let enumeration = model
            .first_iri(property, &format!("{S223}hasEnumerationKind"))
            .unwrap_or_default();
        let class = match (role, q) {
            ("setpoint", "Pressure") => "Static_Pressure_Setpoint",
            ("setpoint", "Temperature") if air && supply => "Supply_Air_Temperature_Setpoint",
            ("setpoint", "Temperature") => "Temperature_Setpoint",
            ("setpoint", _) => "Setpoint",
            ("sensor", "Temperature") if air && supply => "Supply_Air_Temperature_Sensor",
            ("sensor", "Temperature") if air && air_role == Some("Role-Return") => {
                "Return_Air_Temperature_Sensor"
            }
            ("sensor", "Temperature") if air && air_role == Some("Role-OutdoorAirIntake") => {
                "Outside_Air_Temperature_Sensor"
            }
            ("sensor", "Temperature") if air && air_role == Some("Role-Exhaust") => {
                "Exhaust_Air_Temperature_Sensor"
            }
            ("sensor", "Temperature") if air => "Air_Temperature_Sensor",
            ("sensor", "Temperature") if water => "Water_Temperature_Sensor",
            ("sensor", "Temperature") => "Temperature_Sensor",
            ("sensor", "Pressure") if air && supply => "Supply_Air_Static_Pressure_Sensor",
            ("sensor", "Pressure") => {
                let differential = model
                    .inverse(&format!("{S223}observes"), property)
                    .iter()
                    .any(|s| {
                        model
                            .first_iri(s, &format!("{S223}hasReferenceLocation"))
                            .is_some()
                    });
                if differential {
                    "Differential_Pressure_Sensor"
                } else if water {
                    "Water_Pressure_Sensor"
                } else {
                    "Pressure_Sensor"
                }
            }
            ("sensor", "VolumeFlowRate" | "MassFlowRate") if air => "Air_Flow_Sensor",
            ("sensor", "VolumeFlowRate" | "MassFlowRate") if water => "Water_Flow_Sensor",
            ("sensor", "VolumeFlowRate" | "MassFlowRate") => "Flow_Sensor",
            ("sensor", "RelativeHumidity" | "Humidity") => "Humidity_Sensor",
            ("sensor", _) if enumeration.contains("Occupancy") => "Occupancy_Status",
            ("sensor", _) if status && owner_ids.iter().any(|s| model.typed(s, "Fan")) => {
                "Fan_Status"
            }
            ("sensor", _) if !enumeration.is_empty() => "Status",
            ("sensor", _) => "Sensor",
            ("command", _) if types.iter().any(|t| t.contains("Enumerated")) => "Command",
            ("command", _)
                if owner_ids
                    .iter()
                    .any(|s| model.types(s).iter().any(|t| t.ends_with("Valve"))) =>
            {
                "Valve_Command"
            }
            ("command", _) if owner_ids.iter().any(|s| model.typed(s, "Damper")) => {
                "Damper_Position_Command"
            }
            (
                "command",
                "Dimensionless"
                | "DimensionlessRatio"
                | "AngularVelocity"
                | "AngularFrequency"
                | "RotationalFrequency"
                | "Frequency",
            ) if owner_ids.iter().any(|s| model.typed(s, "Fan")) => "Fan_Speed_Command",
            ("command", _) => "Command",
            _ => "Parameter",
        };
        let class = crate::point_specific::classify(
            model,
            property,
            &raw_owners,
            &owner_ids,
            role,
            q,
            &locations,
            &enumeration,
        )
        .unwrap_or(class);
        let class_iri = crate::point_class::authored(model, property, role, diagnostics)
            .unwrap_or_else(|| format!("{BRICK_NS}{class}"));
        if owner_ids.is_empty() {
            diagnostics.push(diag(
                "UnlocatedBrickPoint",
                "Point retained but no mapped physical owner/location was found".into(),
                vec![property.clone()],
            ));
        }
        for owner in &owner_ids {
            relationships.push(Relationship {
                source_id: owner.clone(),
                predicate_iri: format!("{BRICK_NS}hasPoint"),
                target_id: property.clone(),
                source_ids: raw_owners
                    .iter()
                    .cloned()
                    .chain([property.clone()])
                    .collect(),
            });
        }
        let sources: BTreeSet<_> = raw_owners
            .into_iter()
            .chain([property.clone()])
            .chain(model.inverse(&format!("{S223}observes"), property))
            .collect();
        result.push(Point {
            source_id: property.clone(),
            class_iri,
            label: model.label(property),
            role: role.into(),
            quantity_kind: quantity,
            unit,
            owner_ids: owner_ids.into_iter().collect(),
            source_ids: sources.into_iter().collect(),
        });
    }
    result
}
