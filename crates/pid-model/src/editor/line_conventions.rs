//! Shared source-derived engineering service and direction presentation.
/// Classify an accepted project medium key or an actual S223 medium IRI.
/// No condenser-water service is invented for an unqualified water declaration.
pub fn line_class(medium: Option<&str>) -> &'static str {
    line_class_with_roles(medium, &[])
}
/// Use explicit endpoint/owner role evidence only for otherwise generic water.
/// Explicit chilled/hot-water media retain their declared service.
pub fn line_class_with_roles(medium: Option<&str>, roles: &[&str]) -> &'static str {
    let Some(local) = medium.and_then(|value| {
        s223_model::medium_class(value).or_else(|| value.strip_prefix(s223_rdf::S223_NS))
    }) else {
        return "unclassified";
    };
    if local == "Water-ChilledWater" {
        "pipe-chilled-water"
    } else if local == "Water-HotWater" {
        "pipe-hot-water"
    } else if local == "Fluid-Water"
        && roles
            .iter()
            .any(|role| role.strip_prefix(s223_rdf::S223_NS).unwrap_or(role) == "Role-Condenser")
    {
        "pipe-condenser-water"
    } else if s223_model::class_is_a(local, "Fluid-Air") {
        "duct-air"
    } else if s223_model::class_is_a(local, "Fluid-Water") {
        "pipe-water"
    } else if s223_model::class_is_a(local, "Signal") {
        "signal"
    } else if s223_model::class_is_a(local, "Constituent-Electricity") {
        "electrical"
    } else {
        "unclassified"
    }
}
/// Direction relative to authored from/to endpoint order. Unknown remains explicit.
pub fn flow_direction(from: &str, to: &str) -> &'static str {
    match (from == "outlet", to == "outlet") {
        (true, false) => "forward",
        (false, true) => "reverse",
        _ => "unknown",
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_and_rdf_services_share_conventions_without_guessing_generic_water() {
        for (key, class, expected) in [
            ("air", "Fluid-Air", "duct-air"),
            ("water", "Fluid-Water", "pipe-water"),
            ("chilled-water", "Water-ChilledWater", "pipe-chilled-water"),
            ("hot-water", "Water-HotWater", "pipe-hot-water"),
            ("electricity", "Constituent-Electricity", "electrical"),
        ] {
            assert_eq!(line_class(Some(key)), expected);
            assert_eq!(
                line_class(Some(&format!("{}{class}", s223_rdf::S223_NS))),
                expected
            );
        }
        assert_eq!(line_class(Some("made-up-fluid")), "unclassified");
    }
    #[test]
    fn condenser_requires_explicit_role_and_never_overrides_declared_hot_or_chilled_service() {
        let roles = ["Role-Condenser"];
        assert_eq!(
            line_class_with_roles(Some("water"), &roles),
            "pipe-condenser-water"
        );
        assert_eq!(
            line_class_with_roles(Some("water"), &["Condenser pump"]),
            "pipe-water"
        );
        assert_eq!(
            line_class_with_roles(Some("chilled-water"), &roles),
            "pipe-chilled-water"
        );
        assert_eq!(
            line_class_with_roles(Some("hot-water"), &roles),
            "pipe-hot-water"
        );
        assert_eq!(line_class_with_roles(Some("air"), &roles), "duct-air");
        let iri = format!("{}Role-Condenser", s223_rdf::S223_NS);
        assert_eq!(
            line_class_with_roles(Some("water"), &[&iri]),
            "pipe-condenser-water"
        );
    }
    #[test]
    fn arrow_follows_actual_outlet_and_never_guesses_bidirectional_flow() {
        assert_eq!(flow_direction("outlet", "inlet"), "forward");
        assert_eq!(flow_direction("inlet", "outlet"), "reverse");
        assert_eq!(flow_direction("bidirectional", "bidirectional"), "unknown");
        assert_eq!(flow_direction("inlet", "bidirectional"), "unknown");
    }
}
