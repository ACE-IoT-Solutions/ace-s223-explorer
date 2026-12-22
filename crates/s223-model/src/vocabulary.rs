//! Authoritative accepted editing vocabulary, shared by validation and editor choices.

/// Accepted document medium keys and their pinned S223 resources.
pub const MEDIA: &[(&str, &str)] = &[
    ("air", "Fluid-Air"),
    ("water", "Fluid-Water"),
    ("chilled-water", "Water-ChilledWater"),
    ("hot-water", "Water-HotWater"),
    ("mix-fluid", "Mix-Fluid"),
    ("electricity", "Constituent-Electricity"),
];

/// Accepted medium keys; catalog availability does not promise solver support.
#[must_use]
pub fn accepted_media() -> Vec<&'static str> {
    MEDIA.iter().map(|(key, _)| *key).collect()
}

/// Pinned EnumerationKind-Role descendants, independent of medium and direction.
#[must_use]
pub fn accepted_semantic_roles() -> Vec<&'static str> {
    crate::class_descendants("EnumerationKind-Role")
        .iter()
        .copied()
        .filter(|role| *role != "EnumerationKind-Role")
        .collect()
}
/// Pure media are compatible when equal or related by pinned subclass ancestry.
/// Mixture equivalence/composition is deliberately not guessed by this helper.
#[must_use]
pub fn media_compatible(left: &str, right: &str) -> bool {
    match (medium_class(left), medium_class(right)) {
        (Some(a), Some(b)) => a == b || crate::class_is_a(a, b) || crate::class_is_a(b, a),
        _ => false,
    }
}

/// Resolve an accepted medium key to its pinned class/individual local name.
pub fn medium_class(key: &str) -> Option<&'static str> {
    MEDIA
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, class)| *class)
}
