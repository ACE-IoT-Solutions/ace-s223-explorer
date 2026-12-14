//! Physical interface widgets from pinned native vocabularies and actual owner topology.
use super::{
    catalog::catalog_ref,
    inspector::{choice, field, select, target_error, text},
    inspector_candidates as candidates,
    types::*,
};
use crate::{Diagnostic, ProjectDocument};
fn as_value(value: impl serde::Serialize) -> serde_json::Value {
    serde_json::to_value(value).unwrap()
}
pub(super) fn fields(
    doc: &ProjectDocument,
    target: &EditorTarget,
) -> Result<Vec<super::EditorFieldView>, Diagnostic> {
    use EditorField as F;
    let cat = catalog_ref()
        .map_err(|message| super::records::error("EditorCatalogUnavailable", message, vec![]))?;
    let mut out = Vec::new();

    let e = doc
        .equipment
        .iter()
        .find(|x| Some(x.id.as_str()) == target.owner.as_deref())
        .ok_or_else(|| target_error(target))?;
    let p = e
        .ports
        .iter()
        .find(|x| x.id == target.id)
        .ok_or_else(|| target_error(target))?;
    out.push(text(target, F::Identifier, "Identifier", &p.id));
    out.push(select(
        target,
        F::Medium,
        "Medium",
        &p.medium,
        cat.media.clone(),
        true,
    ));
    out.push(select(
        target,
        F::Direction,
        "Direction",
        &p.role,
        cat.directions.clone(),
        true,
    ));
    out.push(select(
        target,
        F::SemanticRole,
        "Semantic role",
        &p.semantic_role,
        cat.roles.clone(),
        false,
    ));
    out.push(field(
        target,
        F::Boundary,
        "System boundary",
        "nullableBoolean",
        as_value(&p.is_boundary),
        vec![],
        false,
        None,
    ));
    out.push(field(target,F::Optional,"Optional connection point","nullableBoolean",as_value(&p.is_optional),vec![],false,Some("An explicit optional interface declaration; it is not inferred from being disconnected.".into())));
    out.push(select(
        target,
        F::PairedWith,
        "Paired connection point",
        &p.paired_with,
        e.ports
            .iter()
            .filter(|other| {
                other.id != p.id
                    && s223_model::media_compatible(&other.medium, &p.medium)
                    && (other.role != p.role || p.role == "bidirectional")
                    && other.paired_with.as_deref().is_none_or(|pair| pair == p.id)
            })
            .map(|other| {
                choice(
                    other.id.clone(),
                    other.id.clone(),
                    Some(crate::resource_iri(doc, &format!("{}:{}", e.id, other.id))),
                )
            })
            .collect(),
        false,
    ));
    let parent = e.contained_in.as_deref();
    let maps = parent
        .and_then(|id| doc.equipment.iter().find(|x| x.id == id))
        .map(|parent| {
            parent
                .ports
                .iter()
                .filter(|q| s223_model::media_compatible(&q.medium, &p.medium) && q.role == p.role)
                .map(|q| {
                    candidates::endpoint_choice(
                        doc,
                        &crate::Endpoint {
                            equipment: parent.id.clone(),
                            port: q.id.clone(),
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    out.push(field(
        target,
        F::Mapping,
        "Maps to parent port",
        "selectJson",
        as_value(&p.maps_to),
        maps,
        false,
        None,
    ));
    return Ok(out);
}
