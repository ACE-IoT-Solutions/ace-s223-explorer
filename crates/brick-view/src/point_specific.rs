//! Specific Point classes requiring source evidence beyond a quantity alone.
use crate::source::{Model, S223};
use std::collections::BTreeSet;

pub(crate) fn classify(
    model: &Model,
    property: &str,
    locations: &BTreeSet<String>,
    owners: &BTreeSet<String>,
    role: &str,
    quantity: &str,
    media: &BTreeSet<String>,
    enumeration: &str,
) -> Option<&'static str> {
    let water = media.iter().any(|medium| {
        medium
            .strip_prefix(S223)
            .is_some_and(|s| s223_model::class_is_a(s, "Fluid-Water"))
    });
    let air = media.iter().any(|medium| {
        medium
            .strip_prefix(S223)
            .is_some_and(|s| s223_model::class_is_a(s, "Fluid-Air"))
    });
    let aspect = |name: &str| {
        model.has(
            property,
            &format!("{S223}hasAspect"),
            &format!("{S223}{name}"),
        ) || locations.iter().any(|location| {
            model.has(
                location,
                &format!("{S223}hasRole"),
                &format!("{S223}{name}"),
            )
        })
    };
    if role == "sensor" {
        if quantity == "Temperature" && locations.iter().any(|s| model.typed(s, "DomainSpace")) {
            return Some("Zone_Air_Temperature_Sensor");
        }
        if quantity == "Temperature" && aspect("Role-Discharge") {
            return Some("Discharge_Air_Temperature_Sensor");
        }
        if matches!(quantity, "VolumeFlowRate" | "MassFlowRate") && aspect("Role-Discharge") {
            return Some("Discharge_Air_Flow_Sensor");
        }
        if quantity == "Pressure" && aspect("Role-Discharge") {
            return Some("Discharge_Air_Static_Pressure_Sensor");
        }
        if matches!(
            quantity,
            "Dimensionless" | "DimensionlessRatio" | "PlaneAngle"
        ) {
            if owners.iter().any(|owner| model.typed(owner, "Damper")) {
                return Some("Damper_Position_Sensor");
            }
            if owners.iter().any(|owner| model.typed(owner, "Valve")) {
                return Some("Valve_Position_Sensor");
            }
        }
        if matches!(
            quantity,
            "MoleFraction" | "VolumeFraction" | "DimensionlessRatio"
        ) && model.has(
            property,
            &format!("{S223}ofSubstance"),
            &format!("{S223}Constituent-CO2"),
        ) {
            return Some("CO2_Sensor");
        }
    }
    if role == "sensor" && quantity == "Temperature" {
        if water && !air {
            let chilled = media.iter().any(|m| {
                m.strip_prefix(S223)
                    .is_some_and(|s| s223_model::class_is_a(s, "Water-ChilledWater"))
            });
            let hot = media.iter().any(|m| {
                m.strip_prefix(S223)
                    .is_some_and(|s| s223_model::class_is_a(s, "Water-HotWater"))
            });
            let inlet = locations
                .iter()
                .any(|s| model.typed(s, "InletConnectionPoint"));
            let outlet = locations
                .iter()
                .any(|s| model.typed(s, "OutletConnectionPoint"));
            if chilled && !hot {
                return Some(if outlet && !inlet {
                    "Leaving_Chilled_Water_Temperature_Sensor"
                } else if inlet && !outlet {
                    "Entering_Chilled_Water_Temperature_Sensor"
                } else {
                    "Chilled_Water_Temperature_Sensor"
                });
            }
            if hot && !chilled {
                return if outlet && !inlet {
                    Some("Leaving_Hot_Water_Temperature_Sensor")
                } else if inlet && !outlet {
                    Some("Entering_Hot_Water_Temperature_Sensor")
                } else {
                    None
                };
            }
        }
        if air
            && !water
            && locations.iter().any(|cp| {
                model.typed(cp, "OutletConnectionPoint")
                    && model
                        .inverse(&format!("{S223}hasConnectionPoint"), cp)
                        .iter()
                        .any(|junction| {
                            model.typed(junction, "Junction")
                                && model
                                    .iris(junction, &format!("{S223}hasConnectionPoint"))
                                    .iter()
                                    .filter(|p| {
                                        model.typed(p, "InletConnectionPoint")
                                            && model
                                                .iris(p, &format!("{S223}hasMedium"))
                                                .iter()
                                                .any(|m| {
                                                    m.strip_prefix(S223).is_some_and(|s| {
                                                        s223_model::class_is_a(s, "Fluid-Air")
                                                    })
                                                })
                                    })
                                    .count()
                                    >= 2
                        })
            })
        {
            return Some("Mixed_Air_Temperature_Sensor");
        }
    }
    if role == "command" {
        if owners.iter().any(|owner| model.typed(owner, "Valve"))
            && (matches!(
                quantity,
                "Dimensionless" | "DimensionlessRatio" | "PlaneAngle"
            ) || enumeration == format!("{S223}Binary-Position"))
        {
            return Some("Valve_Position_Command");
        }
        if enumeration == format!("{S223}Binary-OnOff") {
            return Some("Start_Stop_Command");
        }
    }
    None
}
