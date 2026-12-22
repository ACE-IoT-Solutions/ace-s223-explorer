//! Prepare one exact resource substitution table per artifact, not per JSON string.
use std::collections::BTreeMap;
type Entries<'a> = Vec<(&'a String, &'a String)>;
fn entries(resources: &BTreeMap<String, String>) -> Entries<'_> {
    let mut entries: Vec<_> = resources
        .iter()
        .filter(|(internal, original)| internal != original)
        .collect();
    entries.sort_by_key(|(key, _)| std::cmp::Reverse(key.len()));
    entries
}
fn text(input: &str, entries: &Entries<'_>) -> String {
    let mut result = input.to_owned();
    for (internal, original) in entries {
        if original.starts_with("_:") {
            let wrapped = format!("<{internal}>");
            if result.contains(&wrapped) {
                result = result.replace(&wrapped, original);
            }
        }
        if result.contains(internal.as_str()) {
            result = result.replace(internal.as_str(), original);
        }
    }
    result
}
pub(super) fn restore_text(resources: &BTreeMap<String, String>, input: &str) -> String {
    text(input, &entries(resources))
}
pub(super) fn restore_strings<'a>(
    resources: &BTreeMap<String, String>,
    values: impl IntoIterator<Item = &'a mut String>,
) {
    let entries = entries(resources);
    if !entries.is_empty() {
        for value in values {
            *value = text(value, &entries);
        }
    }
}
pub(super) fn restore_json(resources: &BTreeMap<String, String>, value: &mut serde_json::Value) {
    fn apply(value: &mut serde_json::Value, entries: &Entries<'_>) {
        match value {
            serde_json::Value::String(input) => *input = text(input, entries),
            serde_json::Value::Array(items) => {
                for item in items {
                    apply(item, entries)
                }
            }
            serde_json::Value::Object(items) => {
                for item in items.values_mut() {
                    apply(item, entries)
                }
            }
            _ => {}
        }
    }
    let entries = entries(resources);
    if !entries.is_empty() {
        apply(value, &entries);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_names_overlapping_iris_and_scoped_blanks_are_restored_without_identity_churn() {
        let resources = BTreeMap::from([
            ("urn:test:node1".into(), "https://example.org/one".into()),
            ("urn:test:node10".into(), "_:scoped-blank".into()),
            ("urn:test:unchanged".into(), "urn:test:unchanged".into()),
        ]);
        let input = "<urn:test:node10> relates urn:test:node1 and urn:test:unchanged";
        let expected = "_:scoped-blank relates https://example.org/one and urn:test:unchanged";
        assert_eq!(restore_text(&resources, input), expected);
        let mut value =
            serde_json::json!({"message":input,"nested":[{"source":"urn:test:node1"},true,12]});
        restore_json(&resources, &mut value);
        assert_eq!(value["message"], expected);
        assert_eq!(value["nested"][0]["source"], "https://example.org/one");
        assert_eq!(value["nested"][1], true);
        assert_eq!(value["nested"][2], 12);
    }
}
