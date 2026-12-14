//! Physical and semantic container inspector fields.
use super::{
    inspector::{choice, display, field, select, target_error, text},
    inspector_candidates as candidates,
    types::*,
};
use crate::{Diagnostic, ProjectDocument};
use serde::Serialize;
use serde_json::Value;
fn value<T: Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}
pub(super) fn fields(
    doc: &ProjectDocument,
    target: &EditorTarget,
) -> Result<Vec<super::state_types::EditorFieldView>, Diagnostic> {
    use EditorField as F;
    use EditorKind as K;
    let mut out = Vec::new();
    match target.kind {
        K::BrickGroup => {
            let group = doc
                .brick_groups
                .iter()
                .flatten()
                .find(|g| g.id == target.id)
                .ok_or_else(|| target_error(target))?;
            out.push(text(target, F::Name, "Name", &group.name));
            out.push(select(
                target,
                F::BrickClass,
                "Brick presentation class",
                &group.class_iri,
                crate::brick_groups::brick_container_classes(),
                true,
            ));
            out.push(field(target,F::Members,"Presentation members","multiselect",value(&group.members),crate::brick_groups::presentation_members(doc).into_iter().filter(|c|c.value!=crate::brick_groups::brick_group_iri(doc,&group.id)).collect(),false,Some("View grouping only. Physical containment, System membership and measurement locations stay independent.".into())));
            return Ok(out);
        }
        K::Space => {
            let z = doc
                .zones
                .iter()
                .find(|x| x.id == target.id)
                .ok_or_else(|| target_error(target))?;
            out.push(text(target, F::Name, "Name", &z.name));
            out.push(select(
                target,
                F::ContainedIn,
                "Contained in",
                &z.contained_in,
                candidates::space_parents(doc, &z.id),
                false,
            ));
            out.push(select(
                target,
                F::AirSpace,
                "Associated DomainSpace",
                &z.air_space,
                doc.equipment
                    .iter()
                    .filter(|e| candidates::template_is(doc, &e.template, "DomainSpace"))
                    .map(|e| {
                        choice(
                            e.id.clone(),
                            display(&e.id, &e.name),
                            Some(crate::resource_iri(doc, &e.id)),
                        )
                    })
                    .collect(),
                false,
            ));
            return Ok(out);
        }
        K::System => {
            let s = doc
                .systems
                .as_ref()
                .and_then(|ss| ss.iter().find(|x| x.id == target.id))
                .ok_or_else(|| target_error(target))?;
            out.push(text(target, F::Name, "Name", &s.name));
            let choices = candidates::system_members(doc, &s.id);
            out.push(field(
                target,
                F::Members,
                "Direct members",
                "multiselect",
                value(&s.members),
                choices,
                false,
                None,
            ));
            let mut boundary = Vec::new();
            for member in &s.members {
                for ep in candidates::transitive_ports(doc, member) {
                    let equipment = doc.equipment.iter().find(|e| e.id == ep.equipment);
                    let port = equipment.and_then(|e| e.ports.iter().find(|p| p.id == ep.port));
                    if equipment.is_some_and(|e| e.contained_in.is_none())
                        && port.is_some_and(|p| p.maps_to.is_none())
                        && !crate::endpoint_connected(doc, &ep.equipment, &ep.port)
                    {
                        boundary.push(candidates::endpoint_choice(doc, &ep));
                    }
                }
            }
            out.push(field(
                target,
                F::Boundaries,
                "Boundary connection points",
                "multiselectJson",
                value(&s.boundary_connection_points),
                boundary,
                false,
                None,
            ));
            let assembl = doc
                .equipment
                .iter()
                .filter(|e| {
                    s.members.contains(&e.id)
                        && !doc.systems.iter().flatten().any(|other| {
                            other.id != s.id
                                && other.assembly_equipment_id.as_deref() == Some(e.id.as_str())
                        })
                })
                .map(|e| {
                    choice(
                        e.id.clone(),
                        display(&e.id, &e.name),
                        Some(crate::resource_iri(doc, &e.id)),
                    )
                })
                .collect();
            out.push(select(
                target,
                F::Assembly,
                "Assembly equipment",
                &s.assembly_equipment_id,
                assembl,
                false,
            ));
            return Ok(out);
        }
        K::SemanticZone => {
            let z = doc
                .semantic_zones
                .as_ref()
                .and_then(|zs| zs.iter().find(|x| x.id == target.id))
                .ok_or_else(|| target_error(target))?;
            out.push(text(target, F::Name, "Name", &z.name));
            let ds: Vec<_> = doc
                .equipment
                .iter()
                .filter(|e| {
                    candidates::template_is(doc, &e.template, "DomainSpace")
                        && e.domain.as_deref().unwrap_or("Domain-HVAC") == z.domain
                })
                .map(|e| {
                    choice(
                        e.id.clone(),
                        display(&e.id, &e.name),
                        Some(crate::resource_iri(doc, &e.id)),
                    )
                })
                .collect();
            out.push(field(
                target,
                F::DomainSpaces,
                "Domain spaces",
                "multiselect",
                value(&z.domain_spaces),
                ds,
                false,
                None,
            ));
            out.push(select(
                target,
                F::Domain,
                "Domain",
                &z.domain,
                candidates::domain_choices(doc),
                true,
            ));
            return Ok(out);
        }
        _ => return Err(target_error(target)),
    }
}
