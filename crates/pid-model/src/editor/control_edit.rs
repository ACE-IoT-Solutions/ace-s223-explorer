//! Atomic control edits checked against the same registry as export/execution.
use super::{control_types::EditorControlCandidate, records::error};
use crate::{Binding, ControlEndpoint, Diagnostic, FunctionBlock, FunctionWire, ProjectDocument};
use s223_model::{ControlDirection, ControlPortSpec, ControlValue};
use std::collections::BTreeSet;

fn function<'a>(
    doc: &'a ProjectDocument,
    endpoint: &ControlEndpoint,
) -> Result<&'a FunctionBlock, Diagnostic> {
    doc.function_blocks
        .iter()
        .find(|f| f.id == endpoint.function_id)
        .ok_or_else(|| {
            error(
                "EditorMissingControl",
                "Choose an existing control Function.",
                vec![endpoint.function_id.clone()],
            )
        })
}

pub(super) fn port_spec(
    doc: &ProjectDocument,
    endpoint: &ControlEndpoint,
) -> Result<ControlPortSpec, Diagnostic> {
    let f = function(doc, endpoint)?;
    s223_model::resolved_control_port(&f.class_iri, f.parameters.as_ref(), &endpoint.port).map_err(
        |reason| {
            error(
                "EditorInvalidControlPort",
                reason,
                vec![f.id.clone(), endpoint.port.clone()],
            )
        },
    )
}

fn elements(
    doc: &ProjectDocument,
    endpoint: &ControlEndpoint,
) -> Result<BTreeSet<String>, Diagnostic> {
    let f = function(doc, endpoint)?;
    s223_model::control_port_elements(&f.class_iri, f.parameters.as_ref(), &endpoint.port)
        .map(|v| v.into_iter().collect())
        .map_err(|reason| {
            error(
                "EditorInvalidControlShape",
                reason,
                vec![f.id.clone(), endpoint.port.clone()],
            )
        })
}

fn overlaps(doc: &ProjectDocument, a: &ControlEndpoint, b: &ControlEndpoint) -> bool {
    a.function_id == b.function_id
        && elements(doc, a)
            .ok()
            .zip(elements(doc, b).ok())
            .is_some_and(|(a, b)| !a.is_disjoint(&b))
}
fn same_port(doc: &ProjectDocument, a: &ControlEndpoint, b: &ControlEndpoint) -> bool {
    a == b
        || (a.function_id == b.function_id
            && port_spec(doc, a)
                .ok()
                .zip(port_spec(doc, b).ok())
                .is_some_and(|(a, b)| a.name == b.name))
}

fn property_matches(
    doc: &ProjectDocument,
    endpoint: &ControlEndpoint,
    property: &crate::Property,
) -> bool {
    let Ok(spec) = super::control_context::spec(doc, endpoint) else {
        return false;
    };
    property_matches_spec(doc, &spec, property)
}
fn property_matches_spec(
    doc: &ProjectDocument,
    spec: &ControlPortSpec,
    property: &crate::Property,
) -> bool {
    let data = match spec.data_type.as_str() {
        "boolean" => property
            .enumeration_kind
            .as_deref()
            .is_some_and(s223_model::is_boolean_enumeration_kind),
        "real" | "integer" => property.enumeration_kind.is_none(),
        _ => false,
    };
    data && (spec.unit.is_empty() || spec.unit == property.unit)
        && (spec.quantity_kind.is_empty() || spec.quantity_kind == property.quantity_kind)
        && spec
            .actuation_target_template
            .as_ref()
            .is_none_or(|template| {
                doc.equipment
                    .iter()
                    .any(|e| e.id == property.owner && e.template == *template)
            })
}

fn other_producer(doc: &ProjectDocument, endpoint: &ControlEndpoint, property: &str) -> bool {
    doc.function_blocks.iter().any(|f| {
        f.bindings.iter().any(|b| {
            b.property == property && {
                let other = ControlEndpoint {
                    function_id: f.id.clone(),
                    port: b.port.clone(),
                };
                !same_port(doc, &other, endpoint)
                    && port_spec(doc, &other).is_ok_and(|p| p.direction == ControlDirection::Output)
            }
        })
    }) || doc
        .function_wires
        .iter()
        .flatten()
        .any(|w| w.property.as_deref() == Some(property) && !same_port(doc, &w.from, endpoint))
}

pub(super) fn binding_candidates(
    doc: &ProjectDocument,
    endpoint: &ControlEndpoint,
) -> Vec<EditorControlCandidate> {
    let Ok(spec) = super::control_context::spec(doc, endpoint) else {
        return vec![];
    };
    let output = spec.direction == ControlDirection::Output;
    doc.properties
        .iter()
        .filter(|p| {
            property_matches_spec(doc, &spec, p)
                && (!output
                    || super::control_context::property(doc, endpoint).is_none_or(|anchor| {
                        anchor.behavior.as_deref() != Some("actuatable")
                            || p.behavior.as_deref() == Some("actuatable")
                    }))
                && (!output || !other_producer(doc, endpoint, &p.id))
        })
        .map(|p| EditorControlCandidate {
            id: p.id.clone(),
            source_id: crate::resource_iri(doc, &p.id),
            label: format!("{} · {}", p.name, p.owner),
            owner_canvas_id: super::control_owner::canvas_id(doc, &p.owner),
        })
        .collect()
}

fn checked_property(
    doc: &ProjectDocument,
    endpoint: &ControlEndpoint,
    id: &str,
) -> Result<(), Diagnostic> {
    if !doc
        .properties
        .iter()
        .any(|p| p.id == id && property_matches(doc, endpoint, p))
    {
        return Err(error("EditorControlPropertyMismatch",
            "Property must match the connector's declared data type, constrained units and physical target.",
            vec![endpoint.function_id.clone(),endpoint.port.clone(),id.into()]));
    }
    if port_spec(doc, endpoint)?.direction == ControlDirection::Output
        && other_producer(doc, endpoint, id)
    {
        return Err(error(
            "EditorMultipleControlProducers",
            "A Property has one producing Function output.",
            vec![id.into()],
        ));
    }
    Ok(())
}

fn check_change(before: &ProjectDocument, after: &ProjectDocument) -> Result<(), Diagnostic> {
    let relevant =
        |d: &Diagnostic| d.severity == crate::Severity::Error && d.code != "MissingFunctionBinding";
    let old: Vec<_> = crate::semantic::validate_semantics(before)
        .into_iter()
        .filter(relevant)
        .collect();
    if let Some(diagnostic) = crate::semantic::validate_semantics(after)
        .into_iter()
        .filter(relevant)
        .find(|d| !old.contains(d))
    {
        return Err(diagnostic);
    }
    Ok(())
}

/// Replace only overlapping destination drivers; all other fan-out edges survive.
pub(super) fn wire(
    doc: &ProjectDocument,
    from: &ControlEndpoint,
    to: &ControlEndpoint,
    property: Option<&str>,
) -> Result<(ProjectDocument, String), Diagnostic> {
    let a = port_spec(doc, from)?;
    let b = port_spec(doc, to)?;
    let canonical_from = ControlEndpoint {
        function_id: from.function_id.clone(),
        port: a.name.clone(),
    };
    let canonical_to = ControlEndpoint {
        function_id: to.function_id.clone(),
        port: b.name.clone(),
    };
    let (from, to) = (&canonical_from, &canonical_to);
    if a.direction != ControlDirection::Output
        || b.direction != ControlDirection::Input
        || a.data_type != b.data_type
        || a.dimensions != b.dimensions
        || a.enumeration_type != b.enumeration_type
        || (!a.unit.is_empty() && !b.unit.is_empty() && a.unit != b.unit)
        || (!a.quantity_kind.is_empty()
            && !b.quantity_kind.is_empty()
            && a.quantity_kind != b.quantity_kind)
    {
        return Err(error("EditorControlWireMismatch","Wire requires compatible output and input types, dimensions, enumeration and constrained units.",
            vec![from.function_id.clone(),from.port.clone(),to.function_id.clone(),to.port.clone()]));
    }
    if let Some(property) = property {
        checked_property(doc, from, property)?;
    }
    let bound = function(doc, from)?
        .bindings
        .iter()
        .find(|b| {
            same_port(
                doc,
                &ControlEndpoint {
                    function_id: from.function_id.clone(),
                    port: b.port.clone(),
                },
                from,
            )
        })
        .map(|b| b.property.as_str());
    let existing = doc
        .function_wires
        .iter()
        .flatten()
        .filter(|w| same_port(doc, &w.from, from))
        .find_map(|w| w.property.as_deref());
    if property
        .zip(bound.or(existing))
        .is_some_and(|(new, old)| new != old)
    {
        return Err(error(
            "EditorControlFanoutIdentity",
            "Fan-out must preserve its source output Property identity.",
            vec![from.function_id.clone(), from.port.clone()],
        ));
    }
    let property = property.or(bound).or(existing).map(str::to_owned);
    let mut next = doc.clone();
    next.function_wires
        .get_or_insert_with(Vec::new)
        .retain(|w| !overlaps(doc, &w.to, to));
    if let Some(f) = next
        .function_blocks
        .iter_mut()
        .find(|f| f.id == to.function_id)
    {
        f.bindings.retain(|b| {
            !overlaps(
                doc,
                &ControlEndpoint {
                    function_id: f.id.clone(),
                    port: b.port.clone(),
                },
                to,
            )
        });
    }
    let value = serde_json::to_value(&next).expect("document serializes");
    let id = super::records::allocate("wire", &super::records::all_ids(&value));
    next.function_wires.as_mut().unwrap().push(FunctionWire {
        id: id.clone(),
        from: from.clone(),
        to: to.clone(),
        property,
    });
    check_change(doc, &next)?;
    Ok((next, id))
}

pub(super) fn bind(
    doc: &ProjectDocument,
    endpoint: &ControlEndpoint,
    property: Option<&str>,
) -> Result<ProjectDocument, Diagnostic> {
    let spec = port_spec(doc, endpoint)?;
    let canonical = ControlEndpoint {
        function_id: endpoint.function_id.clone(),
        port: spec.name.clone(),
    };
    let endpoint = &canonical;
    if let Some(id) = property {
        checked_property(doc, endpoint, id)?;
    }
    let mut next = doc.clone();
    let f = next
        .function_blocks
        .iter_mut()
        .find(|f| f.id == endpoint.function_id)
        .unwrap();
    f.bindings.retain(|b| {
        !overlaps(
            doc,
            &ControlEndpoint {
                function_id: f.id.clone(),
                port: b.port.clone(),
            },
            endpoint,
        )
    });
    if let Some(id) = property {
        f.bindings.push(Binding {
            port: endpoint.port.clone(),
            property: id.into(),
        });
    }
    if spec.direction == ControlDirection::Input {
        // Removing an external binding must not remove an unrelated signal wire.
        if property.is_some() {
            if let Some(wires) = &mut next.function_wires {
                wires.retain(|w| !overlaps(doc, &w.to, endpoint));
            }
        }
    } else {
        for wire in next
            .function_wires
            .iter_mut()
            .flatten()
            .filter(|w| same_port(doc, &w.from, endpoint))
        {
            wire.property = property.map(str::to_owned);
        }
    }
    check_change(doc, &next)?;
    Ok(next)
}

pub(super) fn parameter(
    doc: &ProjectDocument,
    id: &str,
    name: &str,
    value: Option<&ControlValue>,
) -> Result<ProjectDocument, Diagnostic> {
    let endpoint = ControlEndpoint {
        function_id: id.into(),
        port: String::new(),
    };
    let f = function(doc, &endpoint)?;
    s223_model::control_implementation(&f.class_iri)
        .and_then(|c| c.parameters.iter().find(|p| p.name == name))
        .ok_or_else(|| {
            error(
                "EditorUnknownControlParameter",
                "Choose a parameter declared by this class.",
                vec![id.into(), name.into()],
            )
        })?;
    if matches!(value, Some(ControlValue::Expression(_))) {
        return Err(error("EditorUnsupportedControlExpression","Authored execution overrides require typed literal values; registry default expressions remain unchanged.",vec![id.into(),name.into()]));
    }
    let mut next = doc.clone();
    let edited = next
        .function_blocks
        .iter_mut()
        .find(|f| f.id == id)
        .unwrap();
    if let Some(value) = value {
        edited
            .parameters
            .get_or_insert_with(Default::default)
            .insert(name.into(), value.clone());
    } else if let Some(parameters) = &mut edited.parameters {
        parameters.remove(name);
        if parameters.is_empty() {
            edited.parameters = None;
        }
    }
    if value.is_some() {
        s223_model::resolved_control_parameter(&edited.class_iri, edited.parameters.as_ref(), name)
            .map_err(|reason| {
                error(
                    "EditorInvalidControlParameter",
                    reason,
                    vec![id.into(), name.into()],
                )
            })?;
    }
    check_change(doc, &next)?;
    Ok(next)
}

pub(super) fn move_to(
    doc: &ProjectDocument,
    id: &str,
    point: &crate::Point,
    snap: bool,
) -> Result<ProjectDocument, Diagnostic> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err(error(
            "EditorInvalidPosition",
            "Control positions must be finite world coordinates.",
            vec![id.into()],
        ));
    }
    let mut next = doc.clone();
    let f = next
        .function_blocks
        .iter_mut()
        .find(|f| f.id == id)
        .ok_or_else(|| {
            error(
                "EditorMissingControl",
                "The Function no longer exists.",
                vec![id.into()],
            )
        })?;
    let coordinate = |v: f64| if snap { (v / 10.0).round() * 10.0 } else { v };
    f.layout = Some(crate::Point {
        x: coordinate(point.x),
        y: coordinate(point.y),
    });
    Ok(next)
}
