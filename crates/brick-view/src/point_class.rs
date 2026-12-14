//! Resolve explicitly asserted Brick Point types against the pinned class graph.
use crate::source::{Model, RDF_TYPE};
use crate::{diag, BRICK_NS};
use pid_model::Diagnostic;

pub(crate) fn authored(
    model: &Model,
    property: &str,
    role: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let mut supported = Vec::new();
    for class in model
        .iris(property, RDF_TYPE)
        .into_iter()
        .filter(|c| c.starts_with(BRICK_NS))
    {
        let ancestors = pid_model::brick_authoring::class_ancestors(&class);
        let is_a = |name: &str| {
            class == format!("{BRICK_NS}{name}")
                || ancestors.is_some_and(|a| a.contains(&format!("{BRICK_NS}{name}")))
        };
        let valid = ancestors.is_some()
            && is_a("Point")
            && !(is_a("Command") && role != "command")
            && !(is_a("Setpoint") && role != "setpoint")
            && !(is_a("Sensor") && role != "sensor");
        if valid {
            supported.push(class);
        } else {
            diagnostics.push(diag("InvalidBrickPointClass",
                "Ignored Point type absent from the pinned class graph or incompatible with the S223 property role".into(),
                vec![property.into(),class]));
        }
    }
    let specific: Vec<_> = supported
        .iter()
        .filter(|class| {
            !supported.iter().any(|other| {
                other != *class
                    && pid_model::brick_authoring::class_ancestors(other)
                        .is_some_and(|a| a.contains(class))
            })
        })
        .cloned()
        .collect();
    match specific.as_slice() {
        [class] => Some(class.clone()),
        [] => None,
        _ => {
            diagnostics.push(diag(
                "AmbiguousBrickPointClass",
                "Multiple incompatible asserted Point types require a mapping decision".into(),
                std::iter::once(property.to_owned())
                    .chain(specific)
                    .collect(),
            ));
            None
        }
    }
}
