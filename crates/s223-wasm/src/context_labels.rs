//! Human labels for explicit request fields; keys remain unchanged in the protocol.
pub(super) fn label(key: &str) -> String {
    match key {
        "durationSeconds" => "Duration (s)",
        "timestepSeconds" => "Sampling interval (s)",
        "outdoorAirC" => "Outdoor air temperature (°C)",
        "initialSupplyAirC" => "Initial supply air temperature (°C)",
        "chilledWaterC" => "Chilled water supply temperature (°C)",
        "returnAirC" => "Initial room / return air temperature (°C)",
        "initialWaterC" => "Initial water temperature (°C)",
        "airMassFlowKgS" => "Rated air mass flow (kg/s)",
        "waterMassFlowKgS" => "Rated water mass flow (kg/s)",
        "airVolumeM3" => "Air storage volume (m³)",
        "waterVolumeM3" => "Water storage volume (m³)",
        "outdoorAirFraction" => "Fixed-flow outdoor air fraction",
        "coilConductanceRatio" => "Coil conductance ratio",
        "occupied" => "Occupied operating boundary",
        "network" => "Network flow and thermal assumptions",
        "faults" => "Injected physical faults",
        "minimumOutdoorFraction" => "Minimum outdoor air fraction",
        "minimumDamperPosition" => "Minimum damper position",
        "coolingChangeoverC" => "Cooling changeover temperature (°C)",
        "samplePeriodSeconds" => "Analytics sampling interval (s)",
        other => return words(other),
    }
    .into()
}
fn words(key: &str) -> String {
    if key.contains(' ') {
        return key.into();
    }
    let mut output = String::new();
    let mut previous_lower = false;
    for (index, ch) in key.chars().enumerate() {
        if ch.is_uppercase() && previous_lower {
            output.push(' ');
        }
        if index == 0 {
            output.extend(ch.to_uppercase());
        } else {
            output.push(ch);
        }
        previous_lower = ch.is_lowercase() || ch.is_ascii_digit();
    }
    output.replace(['_', '-'], " ")
}
