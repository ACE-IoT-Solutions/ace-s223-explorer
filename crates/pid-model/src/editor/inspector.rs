//! Selection-scoped generic inspector fields and native candidate tables.
use super::{
    catalog::catalog_ref, inspector_candidates as candidates, records::error,
    state_types::EditorFieldView, types::*,
};
use crate::{Diagnostic, ProjectDocument};
use serde::Serialize;
use serde_json::{json, Value};

fn as_value<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}
pub(super) fn choice(
    value: impl Into<String>,
    label: impl Into<String>,
    source_id: Option<String>,
) -> EditorChoice {
    EditorChoice {
        value: value.into(),
        label: label.into(),
        source_id,
    }
}
pub(super) fn display(id: &str, name: &str) -> String {
    if name.is_empty() {
        id.into()
    } else {
        format!("{name} ({id})")
    }
}
pub(super) fn field(
    target: &EditorTarget,
    kind: EditorField,
    label: &str,
    input: &str,
    value: Value,
    choices: Vec<EditorChoice>,
    required: bool,
    help: Option<String>,
) -> EditorFieldView {
    EditorFieldView {
        target: target.clone(),
        field: kind,
        label: label.into(),
        input: input.into(),
        value,
        choices,
        required,
        help,
    }
}
pub(super) fn text(
    target: &EditorTarget,
    f: EditorField,
    label: &str,
    value: impl Serialize,
) -> EditorFieldView {
    field(
        target,
        f,
        label,
        "text",
        as_value(&value),
        vec![],
        false,
        None,
    )
}
pub(super) fn select(
    target: &EditorTarget,
    f: EditorField,
    label: &str,
    value: impl Serialize,
    choices: Vec<EditorChoice>,
    required: bool,
) -> EditorFieldView {
    field(
        target,
        f,
        label,
        "select",
        as_value(&value),
        choices,
        required,
        None,
    )
}
pub(super) fn strings(values: impl IntoIterator<Item = String>) -> Vec<EditorChoice> {
    values
        .into_iter()
        .map(|v| choice(v.clone(), v, None))
        .collect()
}
#[cfg(test)]
#[path = "inspector_tests.rs"]
mod inspector_tests;
pub(super) fn target_error(target: &EditorTarget) -> Diagnostic {
    error(
        "EditorMissingTarget",
        "This record is no longer in the model.",
        vec![target.id.clone()],
    )
}

/// Describe editable fields only for the requested target; candidates are native and document-scoped.
pub(super) fn fields(
    doc: &ProjectDocument,
    target: &EditorTarget,
) -> Result<Vec<EditorFieldView>, Diagnostic> {
    use EditorField as F;
    use EditorKind as K;
    let cat = catalog_ref().map_err(|m| error("EditorCatalogUnavailable", m, vec![]))?;
    let mut out = Vec::new();
    match target.kind {
        K::Project => {
            out.push(text(target, F::Name, "Project name", &doc.project.name));
            return Ok(out);
        }
        K::Equipment => {
            let e = doc
                .equipment
                .iter()
                .find(|x| x.id == target.id)
                .ok_or_else(|| target_error(target))?;
            out.push(text(target, F::Name, "Name", &e.name));
            out.push(field(target,F::Members,"Contained components","multiselect",as_value(&doc.equipment.iter().filter(|child|child.contained_in.as_deref()==Some(e.id.as_str())).map(|child|child.id.clone()).collect::<Vec<_>>()),super::membership::choices(doc,&e.id),false,Some("Physical contains relationships; logical System membership is edited separately.".into())));
            out.push(field(
                target,
                F::EquipmentRoles,
                "Equipment roles",
                "multiselect",
                as_value(&e.roles),
                cat.roles.clone(),
                false,
                None,
            ));
            out.push(select(
                target,
                F::PhysicalLocation,
                "Physical location",
                &e.physical_location,
                doc.zones
                    .iter()
                    .map(|space| {
                        choice(
                            space.id.clone(),
                            display(&space.id, &space.name),
                            Some(crate::resource_iri(doc, &space.id)),
                        )
                    })
                    .collect(),
                false,
            ));
            let parents = candidates::containment_parents(doc, &e.id);
            out.push(select(
                target,
                F::ContainedIn,
                "Contained in",
                &e.contained_in,
                parents,
                false,
            ));
            out.push(select(
                target,
                F::Domain,
                "Domain",
                &e.domain,
                candidates::domain_choices(doc),
                false,
            ));
            out.push(select(
                target,
                F::Actuates,
                "Actuates",
                &e.actuates,
                doc.equipment
                    .iter()
                    .filter(|n| {
                        !candidates::template_is(doc, &n.template, "Actuator") && n.id != e.id
                    })
                    .map(|n| candidates::named_choice(doc, &n.id, &n.name))
                    .collect(),
                false,
            ));
            return Ok(out);
        }
        K::Port => return super::inspector_ports::fields(doc, target),
        K::Property => return super::inspector_properties::fields(doc, target),
        K::Sensor => {
            let s = doc
                .sensors
                .iter()
                .find(|x| x.id == target.id)
                .ok_or_else(|| target_error(target))?;
            let sensor_class = cat
                .equipment
                .iter()
                .find(|t| {
                    t.id == doc
                        .equipment
                        .iter()
                        .find(|e| e.id == s.equipment)
                        .map(|e| e.template.as_str())
                        .unwrap_or("")
                })
                .map(|t| t.s223_class.as_str());
            let prop: Vec<EditorChoice> = doc
                .properties
                .iter()
                .filter(|p| {
                    sensor_class.is_some_and(|class| {
                        s223_model::sensor_property_compatible(
                            class,
                            &p.quantity_kind,
                            p.enumeration_kind.as_deref(),
                        )
                    }) && !doc
                        .sensors
                        .iter()
                        .any(|other| other.id != s.id && other.observes == p.id)
                })
                .map(|p| {
                    choice(
                        p.id.clone(),
                        display(&p.id, &p.name),
                        Some(crate::resource_iri(doc, &p.id)),
                    )
                })
                .collect();
            let observed_property = doc.properties.iter().find(|p| p.id == s.observes);
            let observed_qk = observed_property.map(|p| p.quantity_kind.as_str());
            let output_choices = doc
                .properties
                .iter()
                .filter(|p| {
                    Some(p.quantity_kind.as_str()) == observed_qk
                        && sensor_class.is_some_and(|class| {
                            s223_model::sensor_property_compatible(
                                class,
                                &p.quantity_kind,
                                p.enumeration_kind.as_deref(),
                            )
                        })
                })
                .map(|p| candidates::named_choice(doc, &p.id, &p.name))
                .collect();
            out.push(select(
                target,
                F::Observes,
                "Observes",
                &s.observes,
                prop.clone(),
                true,
            ));
            out.push(select(
                target,
                F::OutputProperty,
                "Output property",
                &s.property,
                output_choices,
                false,
            ));
            out.push(select(
                target,
                F::Host,
                "Sensor equipment",
                &s.equipment,
                doc.equipment
                    .iter()
                    .filter(|e| {
                        !doc.sensors
                            .iter()
                            .any(|other| other.id != s.id && other.equipment == e.id)
                            && cat.equipment.iter().any(|t| {
                                t.id == e.template
                                    && t.sensor
                                    && observed_property.is_some_and(|p| {
                                        s223_model::sensor_property_compatible(
                                            &t.s223_class,
                                            &p.quantity_kind,
                                            p.enumeration_kind.as_deref(),
                                        )
                                    })
                            })
                    })
                    .map(|e| {
                        choice(
                            e.id.clone(),
                            display(&e.id, &e.name),
                            Some(crate::resource_iri(doc, &e.id)),
                        )
                    })
                    .collect(),
                true,
            ));
            let resources = candidates::resource_choices(doc);
            out.push(select(
                target,
                F::ObservationLocation,
                "Measurement location",
                &s.observation_location,
                resources.clone(),
                false,
            ));
            out.push(select(
                target,
                F::ReferenceLocation,
                "Reference location",
                &s.reference_location,
                resources,
                false,
            ));
            return Ok(out);
        }
        K::Control => {
            let c = doc
                .function_blocks
                .iter()
                .find(|x| x.id == target.id)
                .ok_or_else(|| target_error(target))?;
            out.push(select(
                target,
                F::Implementation,
                "Implementation",
                &c.class_iri,
                cat.controls
                    .iter()
                    .map(|x| {
                        choice(
                            x.class_iri.clone(),
                            x.label.clone(),
                            Some(x.class_iri.clone()),
                        )
                    })
                    .collect(),
                true,
            ));
            let hosts = doc
                .equipment
                .iter()
                .map(|e| {
                    choice(
                        e.id.clone(),
                        display(&e.id, &e.name),
                        Some(crate::resource_iri(doc, &e.id)),
                    )
                })
                .chain(doc.systems.iter().flatten().map(|s| {
                    choice(
                        s.id.clone(),
                        display(&s.id, &s.name),
                        Some(crate::resource_iri(doc, &s.id)),
                    )
                }))
                .collect();
            out.push(select(target, F::Host, "Host", &c.equipment, hosts, true));
            let implementation = cat.controls.iter().find(|x| x.class_iri == c.class_iri);
            if let Some(implementation) = implementation {
                for port in &implementation.ports {
                    let endpoint = crate::ControlEndpoint {
                        function_id: c.id.clone(),
                        port: port.name.clone(),
                    };
                    let mut props = vec![choice(
                        json!({"port":port.name,"property":null}).to_string(),
                        "No external Property binding",
                        None,
                    )];
                    props.extend(
                        super::control_edit::binding_candidates(doc, &endpoint)
                            .into_iter()
                            .map(|p| {
                                choice(
                                    json!({"port":port.name,"property":p.id}).to_string(),
                                    p.label,
                                    Some(p.source_id),
                                )
                            }),
                    );
                    let current = c
                        .bindings
                        .iter()
                        .find(|b| b.port == port.name)
                        .map(|b| json!({"port":b.port,"property":b.property}))
                        .unwrap_or_else(|| json!({"port":port.name,"property":null}));
                    out.push(field(
                        target,
                        F::Binding,
                        &port.name,
                        "selectJson",
                        as_value(&current),
                        props,
                        false,
                        None,
                    ));
                }
            }
            return Ok(out);
        }
        K::Space | K::System | K::SemanticZone | K::BrickGroup => {
            return super::inspector_containers::fields(doc, target)
        }
        K::ControlWire => return Ok(out),
        K::Connection | K::BrickContainer => {
            if target.kind == K::Connection && !doc.connections.iter().any(|x| x.id == target.id)
                || target.kind == K::BrickContainer
                    && !doc.brick_containers.iter().any(|x| x.id == target.id)
            {
                return Err(target_error(target));
            }
            return Ok(out);
        }
    };
}
