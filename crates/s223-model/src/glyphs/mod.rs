//! Neutral 48×32 equipment marks shared by authoring and generated diagrams.
//! These are portal conventions, not construction-document certification.
mod marks;
mod text;
pub use text::{escape, fit_text, text_width};

/// Local SVG geometry; no layout, document IDs, or editor card geometry is embedded.
/// `measurement` is an ISA first-letter code derived from actual property metadata.
#[must_use]
pub fn equipment_mark(class: &str, measurement: Option<&str>) -> String {
    if crate::class_is_a(class, "Sensor") {
        let letter = measurement.unwrap_or("X");
        return format!("<circle cx='24' cy='16' r='14'/><text x='24' y='21' text-anchor='middle' class='instrument-letter' fill='currentColor' stroke='none'>{}</text>",escape(letter));
    }
    marks::mark(class).to_owned()
}

/// Render a Sensor instrument bubble with generated function letters and loop ordinal.
/// Both inputs are native presentation metadata; text remains escaped for SVG safety.
#[must_use]
pub fn instrument_bubble(code: &str, tag: &str) -> String {
    let split = tag.find(|c: char| c.is_ascii_digit()).unwrap_or(tag.len());
    let (letters, ordinal) = tag.split_at(split);
    let letters = if letters.is_empty() { code } else { letters };
    format!("<circle cx='24' cy='16' r='14'/><text x='24' y='14' text-anchor='middle' class='instrument-letter' fill='currentColor' stroke='none' style='font-size:11px'>{}</text><text x='24' y='24' text-anchor='middle' class='instrument-letter' fill='currentColor' stroke='none' style='font-size:9px'>{}</text>",escape(letters),escape(ordinal))
}

/// Render a real Controller host with one PID loop, or an explicit multiple-loop aggregate.
/// An aggregate retains every exact Function label in its accessible title.
#[must_use]
pub fn controller_bubble(tags: &[String], identities: &[String]) -> String {
    let title = escape(&format!(
        "Presentation PID loops: {}; Functions: {}",
        tags.join("; "),
        identities.join("; ")
    ));
    if tags.len() == 1 {
        return format!(
            "<g><title>{title}</title>{}</g>",
            instrument_bubble("", &tags[0])
        );
    }
    format!("<g class='controller-loop-aggregate' aria-label='{title}'><title>{title}</title><circle cx='24' cy='16' r='14'/><text x='24' y='14' text-anchor='middle' class='instrument-letter' fill='currentColor' stroke='none' style='font-size:11px'>IC</text><text x='24' y='24' text-anchor='middle' class='instrument-letter' fill='currentColor' stroke='none' style='font-size:9px'>×{}</text></g>",tags.len())
}

/// Measurement code from the observed Property, never from a Sensor class label.
/// `A` covers analysis quantities; `X` explicitly denotes unclassified measurements.
#[must_use]
pub fn measurement_code(
    quantity_kind: &str,
    enumeration_kind: Option<&str>,
    differential: bool,
) -> &'static str {
    let kind = quantity_kind
        .rsplit(['#', '/'])
        .next()
        .unwrap_or(quantity_kind);
    match kind {
        "Temperature" | "ThermodynamicTemperature" => {
            if differential {
                "TD"
            } else {
                "T"
            }
        }
        "TemperatureDifference" => "TD",
        "Pressure" | "GaugePressure" => {
            if differential {
                "PD"
            } else {
                "P"
            }
        }
        "PressureDifference" => "PD",
        "VolumeFlowRate" | "MassFlowRate" => "F",
        "ElectricCurrent" => "I",
        "Voltage" | "ElectricPotential" => "E",
        "Power" | "ElectricPower" => "J",
        "Population" | "Count" => "Q",
        "Illuminance" | "LuminousFlux" | "Irradiance" => "R",
        "Frequency" | "AngularVelocity" | "Speed" => "S",
        "RelativeHumidity"
        | "Humidity"
        | "Concentration"
        | "MassConcentration"
        | "MoleFraction"
        | "CorrelatedColorTemperature"
        | "Duv" => "A",
        _ if enumeration_kind.is_some_and(|kind| {
            kind.contains("Occupancy") || kind.contains("Motion") || kind.contains("Presence")
        }) =>
        {
            "Y"
        }
        _ => "X",
    }
}

/// Format a presentation loop label, not an authored plant tag.
/// Only registered PID controllers should request `controller=true`.
#[must_use]
pub fn instrument_tag(code: &str, ordinal: usize, controller: bool) -> String {
    format!("{}{}{}", code, if controller { "IC" } else { "T" }, ordinal)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marks_and_tags_preserve_semantic_distinctions() {
        assert_ne!(
            equipment_mark("ThreeWayValve", None),
            equipment_mark("TwoWayValve", None)
        );
        assert_ne!(
            equipment_mark("CoolingCoil", None),
            equipment_mark("HeatingCoil", None)
        );
        assert_ne!(equipment_mark("Motor", None), equipment_mark("Fan", None));
        assert!(equipment_mark("Sensor", None).contains(">X</text>"));
        assert_eq!(
            measurement_code(
                "http://qudt.org/vocab/quantitykind/Temperature",
                None,
                false
            ),
            "T"
        );
        assert_eq!(measurement_code("", None, false), "X");
        assert_eq!(instrument_tag("T", 101, false), "TT101");
        assert_eq!(instrument_tag("T", 101, true), "TIC101");
        let bubble = instrument_bubble("T", "TT101");
        assert!(bubble.contains(">TT</text>"));
        assert!(bubble.contains(">101</text>"));
    }

    #[test]
    fn blind_review_gaps_do_not_reintroduce_false_equipment() {
        let junction = equipment_mark("Junction", None);
        // Preserve connectivity across the full symbol width without an instrument ring.
        assert!(junction.contains("M0 16h48"));
        assert!(junction.contains("r='3' fill='currentColor'"));
        assert!(!junction.contains("r='16'"));
        assert!(!junction.contains("M24 0v32"));

        for class in ["DomainSpace", "PhysicalSpace"] {
            let space = equipment_mark(class, None);
            assert!(space.contains("volume-boundary"));
            assert!(space.contains("volume-airflow"));
            assert!(!space.contains("M8 8h32M8 16h32M8 24h32"));
        }
        let cooling = equipment_mark("CoolingCoil", None);
        assert!(cooling.contains("coil-tube"));
        assert!(cooling.contains("cooling-service"));
        for class in ["Coil", "HeatingCoil"] {
            assert!(!equipment_mark(class, None).contains("cooling-service"));
        }
    }
}

#[cfg(test)]
mod appliance_identity_tests {
    #[test]
    fn eighteen_appliance_marks_keep_distinct_geometry_including_inherited_microwave() {
        let classes = [
            "Thermostat",
            "Humidistat",
            "ClothesWasher",
            "ElectricClothesDryer",
            "CoffeeMaker",
            "CopyMachine",
            "Dishwasher",
            "Door",
            "ElectricCooktop",
            "ElectricOven",
            "ElectricWaterDispenser",
            "Elevator",
            "Escalator",
            "FumeHood",
            "IceMaker",
            "MicrowaveOven",
            "Refrigerator",
            "WindowShade",
        ];
        let marks: std::collections::BTreeSet<_> = classes
            .iter()
            .map(|class| super::equipment_mark(class, None))
            .collect();
        assert_eq!(marks.len(), classes.len());
    }
}
