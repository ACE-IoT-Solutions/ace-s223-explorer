//! Single-source design values: numeric data lives on S223 Properties; metadata only binds uses.
use crate::*;
/// Associates one existing model Property with exact layer/sequence parameter keys.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DesignValueBinding {
    /// Existing S223 Property identifier, carrying the value, quantity kind and unit.
    pub property: String,
    /// Exact context keys or sequence-class-IRI#parameter names; these carry no numeric copies.
    pub keys: Vec<String>,
}
pub(crate) fn emit(
    document: &ProjectDocument,
    graph: &s223_rdf::Graph,
) -> Result<(), Vec<Diagnostic>> {
    for binding in document.design_values.iter().flatten() {
        for key in &binding.keys {
            graph
                .add_literal(
                    &resource_iri(document, &binding.property),
                    &format!("{APP_NS}parameterFor"),
                    key,
                )
                .map_err(|e| {
                    vec![diag(
                        "DesignValueRdf",
                        Severity::Error,
                        e.to_string(),
                        vec![binding.property.clone()],
                    )]
                })?;
        }
    }
    Ok(())
}
pub(crate) fn validate(document: &ProjectDocument) -> Vec<Diagnostic> {
    document
        .design_values
        .iter()
        .flatten()
        .filter(|binding| {
            binding.keys.is_empty()
                || binding.keys.iter().any(|key| {
                    !(key.starts_with("urn:")
                        || key.starts_with("http:")
                        || key.starts_with("https:"))
                })
                || !document.properties.iter().any(|p| {
                    p.id == binding.property && (p.value.is_some() || p.enumeration_value.is_some())
                })
        })
        .map(|b| {
            diag(
                "InvalidDesignValue",
                Severity::Error,
                "Design context must refer to one valued model Property and exact parameter IRIs"
                    .into(),
                vec![b.property.clone()],
            )
        })
        .collect()
}
/// A valued S223 Property supporting one or more exact context keys.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NumericDesignValue {
    /// Actual model Property IRI.
    pub iri: String,
    /// Property label.
    pub label: String,
    /// Numeric lexical value; unit is kept explicit.
    pub value: f64,
    /// QUDT unit IRI.
    pub unit: String,
}
/// Resolve one exact context key within an Equipment/System owner, rejecting ambiguity.
pub fn model_design_value(
    graph: &s223_rdf::Graph,
    owner: Option<&str>,
    key: &str,
) -> Result<Option<NumericDesignValue>, Vec<Diagnostic>> {
    let rows = graph
        .store()
        .iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| {
            vec![diag(
                "DesignValueRdf",
                Severity::Error,
                e.to_string(),
                vec![],
            )]
        })?;
    let mut owners = std::collections::BTreeSet::new();
    if let Some(owner) = owner {
        owners.insert(format!("<{owner}>"));
        loop {
            let count = owners.len();
            for q in &rows {
                if owners.contains(&q.subject.to_string())
                    && [
                        format!("{}contains", s223_rdf::S223_NS),
                        format!("{}hasMember", s223_rdf::S223_NS),
                    ]
                    .contains(&q.predicate.as_str().to_owned())
                {
                    owners.insert(q.object.to_string());
                }
            }
            if count == owners.len() {
                break;
            }
        }
    }
    let mut properties = std::collections::BTreeSet::new();
    for q in &rows {
        if q.predicate.as_str() == format!("{APP_NS}parameterFor")
            && matches!(&q.object,s223_rdf::RdfTerm::Literal(v) if v.value()==key)
        {
            let subject = q.subject.to_string();
            if owner.is_none_or(|owner| {
                rows.iter().any(|q| {
                    owners.contains(&q.subject.to_string())
                        && q.predicate.as_str() == format!("{}hasProperty", s223_rdf::S223_NS)
                        && q.object.to_string() == subject
                })
            }) {
                properties.insert(subject);
            }
        }
    }
    if properties.len() > 1 {
        return Err(vec![diag(
            "AmbiguousModelDesignValue",
            Severity::Error,
            format!("Choose one valued model Property for {key}"),
            properties
                .into_iter()
                .map(|p| p.trim_matches(['<', '>']).to_owned())
                .collect(),
        )]);
    }
    let Some(subject) = properties.into_iter().next() else {
        return Ok(None);
    };
    let get = |predicate: &str| {
        rows.iter()
            .find(|q| q.subject.to_string() == subject && q.predicate.as_str() == predicate)
            .map(|q| match &q.object {
                s223_rdf::RdfTerm::Literal(v) => v.value().to_owned(),
                s223_rdf::RdfTerm::NamedNode(v) => v.as_str().to_owned(),
                _ => String::new(),
            })
    };
    let value = get(&format!("{}hasValue", s223_rdf::S223_NS)).and_then(|v| v.parse::<f64>().ok());
    Ok(value.map(|value| NumericDesignValue {
        iri: subject.trim_matches(['<', '>']).into(),
        label: get("http://www.w3.org/2000/01/rdf-schema#label").unwrap_or_else(|| key.into()),
        value,
        unit: get("http://qudt.org/schema/qudt/hasUnit").unwrap_or_default(),
    }))
}
