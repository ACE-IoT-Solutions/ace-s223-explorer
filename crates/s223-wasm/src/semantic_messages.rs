//! Readable SHACL findings while retaining machine constraint metadata.
/// Human-readable repair context; machine constraint metadata remains separately available.
pub(super) fn semantic_message(issue: &s223_shacl::SemanticIssue) -> String {
    if !issue.message.trim().is_empty() {
        return issue.message.clone();
    }
    let field = issue
        .path
        .as_deref()
        .map(|path| {
            path.trim_matches(['<', '>'])
                .rsplit(['#', '/'])
                .next()
                .unwrap_or(path)
        })
        .unwrap_or("the model relationships");
    let requirement = match issue.component.rsplit(['#', '/']).next().unwrap_or("") {
        "MinCountConstraintComponent" => "Add the required value",
        "MaxCountConstraintComponent" => "Remove conflicting extra values",
        "ClassConstraintComponent" => "Choose a resource with the required class",
        "DatatypeConstraintComponent" => "Use a literal with the required datatype",
        "XoneConstraintComponent" => "Choose exactly one permitted relationship pattern",
        "SPARQLConstraintComponent" => {
            "Check the resource against the required S223 relationship pattern"
        }
        _ => "Check the required values and relationships",
    };
    format!("{requirement} for {field}. Select Focus to inspect the affected resource and its relationships.")
}
