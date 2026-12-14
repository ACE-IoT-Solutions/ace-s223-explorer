//! Multi-zone AHU predicates: G36-2021, Addendum p (2024), Table 5.16.14.7.
//! Temperatures are Celsius, differences kelvin, pressure Pa, commands fractions.
use super::Parameters;
use std::collections::BTreeMap;
/// Semantic input roles needed by each condition, apart from mode/fan proof.
pub(super) fn required(number: u8) -> &'static [&'static str] {
    match number {
        1 => &["ductPressure", "ductPressureSetpoint", "fanSpeed"],
        2 | 3 => &["mixed", "return", "outdoor"],
        4 => &["operatingStateChanges"],
        5 | 8 | 12 => &["supply", "mixed"],
        6 => &[
            "return",
            "outdoor",
            "outdoorFraction",
            "minimumOutdoorFraction",
        ],
        7 => &["supply", "setpoint", "heating"],
        9 | 11 => &["outdoor", "setpoint"],
        10 => &["mixed", "outdoor"],
        13 => &["supply", "setpoint", "cooling"],
        14 => &["coolingEntering", "coolingLeaving"],
        15 => &["heatingEntering", "heatingLeaving"],
        _ => &[],
    }
}
pub(super) fn modes(number: u8) -> &'static [u8] {
    match number {
        1..=4 => &[1, 2, 3, 4, 5],
        5 | 7 => &[1],
        6 => &[1, 4],
        8 | 9 => &[2],
        10 | 11 => &[3],
        12 => &[2, 3, 4],
        13 => &[3, 4],
        14 => &[1, 2],
        15 => &[2, 3, 4],
        _ => &[],
    }
}
// None denotes missing/nonfinite evidence, never a healthy condition.
pub(super) fn violation(number: u8, v: &BTreeMap<String, f64>, p: &Parameters) -> Option<bool> {
    if required(number)
        .iter()
        .any(|key| !v.get(*key).is_some_and(|value| value.is_finite()))
    {
        return None;
    }
    let x = |key: &str| v.get(key).copied().unwrap_or(f64::NAN);
    Some(match number {
        1 => {
            x("ductPressure") < x("ductPressureSetpoint") - p.pressure_error_pa
                && x("fanSpeed") >= 0.99 - p.fan_speed_error
        }
        2 => {
            x("mixed") + p.mixed_error_c
                < (x("return") - p.return_error_c).min(x("outdoor") - p.outdoor_error_c)
        }
        3 => {
            x("mixed") - p.mixed_error_c
                > (x("return") + p.return_error_c).max(x("outdoor") + p.outdoor_error_c)
        }
        4 => x("operatingStateChanges") > p.maximum_state_changes as f64,
        5 => x("supply") + p.supply_error_c <= x("mixed") - p.mixed_error_c + p.fan_rise_c,
        6 => {
            (x("return") - x("outdoor")).abs() >= p.minimum_temperature_difference_c
                && (x("outdoorFraction") - x("minimumOutdoorFraction")).abs() > p.airflow_error
        }
        7 => x("supply") < x("setpoint") - p.supply_error_c && x("heating") >= 0.99,
        8 => {
            (x("supply") - p.fan_rise_c - x("mixed")).abs()
                > p.supply_error_c.hypot(p.mixed_error_c)
        }
        9 => x("outdoor") - p.outdoor_error_c > x("setpoint") - p.fan_rise_c + p.supply_error_c,
        10 => (x("mixed") - x("outdoor")).abs() > p.mixed_error_c.hypot(p.outdoor_error_c),
        11 => x("outdoor") + p.outdoor_error_c < x("setpoint") - p.fan_rise_c - p.supply_error_c,
        12 => x("supply") - p.supply_error_c - p.fan_rise_c >= x("mixed") + p.mixed_error_c,
        13 => x("supply") > x("setpoint") + p.supply_error_c && x("cooling") >= 0.99,
        14 => {
            x("coolingEntering") - x("coolingLeaving")
                >= p.cooling_entering_error_c.hypot(p.cooling_leaving_error_c)
                    + p.cooling_sensor_fan_correction_c
        }
        15 => {
            x("heatingLeaving") - x("heatingEntering")
                >= p.heating_entering_error_c.hypot(p.heating_leaving_error_c)
                    + p.heating_sensor_fan_correction_c
        }
        _ => return None,
    })
}

/// Describe the tested condition without claiming a specific root cause.
pub(super) fn label(number: u8) -> &'static str {
    match number {
        1 => "Duct pressure below setpoint at maximum fan speed",
        2 => "Mixed air colder than outdoor and return air",
        3 => "Mixed air warmer than outdoor and return air",
        4 => "Frequent operating-state changes",
        5 => "Insufficient temperature rise during heating",
        6 => "Outdoor air fraction differs from its minimum target",
        7 => "Supply air below setpoint at maximum heating",
        8 => "Unexpected supply-to-mixed air temperature difference",
        9 => "Outdoor air too warm for economizer-only cooling",
        10 => "Mixed air differs from outdoor air at full outdoor intake",
        11 => "Mechanical cooling active with cold outdoor air",
        12 => "Unexpected temperature rise with heating off",
        13 => "Supply air above setpoint at maximum cooling",
        14 => "Temperature drop across an inactive cooling coil",
        15 => "Temperature rise across an inactive heating coil",
        _ => "Unknown fault condition",
    }
}
