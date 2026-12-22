//! Explicit Boolean interpretation of supported pinned S223 enumerations.
const NS: &str = "http://data.ashrae.org/standard223#";
fn local(value: &str) -> Option<&str> {
    if let Some(value) = value.strip_prefix(NS) {
        Some(value)
    } else if !value.contains(':') {
        Some(value)
    } else {
        None
    }
}
/// Whether a Property kind can represent a supported Boolean control connector.
/// Unrelated two-member enumerations are never guessed to mean true and false.
#[must_use]
pub fn is_boolean_enumeration_kind(kind: &str) -> bool {
    local(kind).is_some_and(|kind| {
        crate::class_is_a(kind, "EnumerationKind-Binary")
            || [
                "Occupancy-Occupied",
                "Occupancy-Motion",
                "Occupancy-Presence",
            ]
            .iter()
            .any(|parent| crate::class_is_a(kind, parent))
    })
}
/// Interpret a declared enumeration value only with its actual pinned kind membership.
#[must_use]
pub fn boolean_enumeration_value(kind: &str, value: &str) -> Option<bool> {
    let (kind, value) = (local(kind)?, local(value)?);
    if !is_boolean_enumeration_kind(kind) || !crate::class_is_a(value, kind) {
        return None;
    }
    match value {
        "Logical-True" | "OnOff-On" | "Position-Open" | "Occupied-True" | "Motion-True"
        | "Presence-True" => Some(true),
        "Logical-False" | "OnOff-Off" | "Position-Closed" | "Occupied-False" | "Motion-False"
        | "Presence-False" => Some(false),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn occupancy_and_binary_values_keep_exact_family_membership() {
        assert_eq!(
            boolean_enumeration_value("Occupancy-Occupied", "Occupied-True"),
            Some(true)
        );
        assert_eq!(
            boolean_enumeration_value("Occupancy-Motion", "Motion-False"),
            Some(false)
        );
        assert_eq!(
            boolean_enumeration_value("Binary-Logical", "Logical-False"),
            Some(false)
        );
        assert_eq!(
            boolean_enumeration_value("Binary-Logical", "Occupied-True"),
            None
        );
        assert_eq!(
            boolean_enumeration_value("Aspect-OperatingStatus", "Logical-True"),
            None
        );
        assert_eq!(
            boolean_enumeration_value("urn:other:Binary-Logical", "Logical-True"),
            None
        );
    }
}
