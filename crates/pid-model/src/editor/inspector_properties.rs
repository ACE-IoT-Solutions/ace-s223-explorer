//! Quantity, enumeration, and relation inspector fields.
use super::{
    catalog::catalog_ref,
    inspector::{choice, display, field, select, strings, target_error, text},
    inspector_candidates as candidates,
    types::*,
};
use crate::{Diagnostic, ProjectDocument};
pub(super) fn fields(
    doc: &ProjectDocument,
    target: &EditorTarget,
) -> Result<Vec<super::state_types::EditorFieldView>, Diagnostic> {
    use EditorField as F;
    use EditorKind as K;
    let cat =
        catalog_ref().map_err(|m| super::records::error("EditorCatalogUnavailable", m, vec![]))?;
    let mut out = Vec::new();
    match target.kind {
        K::Property => {
            let p = doc
                .properties
                .iter()
                .find(|x| x.id == target.id)
                .ok_or_else(|| target_error(target))?;
            out.push(text(target, F::Name, "Name", &p.name));
            out.push(field(target,F::ExternalReferences,"External references","json",serde_json::to_value(&p.external_references).unwrap(),vec![],false,Some("BACnet reference records remain attached to this property; editing does not open a network connection.".into())));
            out.push(field(
                target,
                F::Aspects,
                "Aspects",
                "multiselect",
                serde_json::to_value(&p.aspects).unwrap(),
                s223_model::class_descendants("EnumerationKind")
                    .iter()
                    .filter(|name| **name != "EnumerationKind")
                    .map(|name| {
                        choice(
                            *name,
                            name.strip_prefix("Aspect-")
                                .unwrap_or(name)
                                .replace('-', " "),
                            Some(format!("{}{name}", s223_model::S223_NS)),
                        )
                    })
                    .collect(),
                false,
                None,
            ));

            out.push(select(
                target,
                F::Owner,
                "Owner",
                &p.owner,
                candidates::resource_choices(doc),
                true,
            ));
            out.push(select(
                target,
                F::QuantityKind,
                "Quantity kind",
                &p.quantity_kind,
                cat.quantities
                    .iter()
                    .map(|q| choice(q.value.clone(), q.label.clone(), Some(q.value.clone())))
                    .collect(),
                false,
            ));
            let units = cat
                .quantities
                .iter()
                .find(|q| q.value == p.quantity_kind)
                .map(|q| {
                    q.units
                        .iter()
                        .filter_map(|u| cat.units.iter().find(|x| &x.value == u).cloned())
                        .collect()
                })
                .unwrap_or_default();
            out.push(select(target, F::Unit, "Unit", &p.unit, units, false));
            out.push(field(
                target,
                F::Value,
                "Value",
                "nullableNumberText",
                serde_json::to_value(&p.value).unwrap(),
                vec![],
                false,
                None,
            ));
            let kinds = s223_model::class_descendants("EnumerationKind")
                .iter()
                .copied()
                .filter(|v| v.starts_with("EnumerationKind-") && *v != "EnumerationKind")
                .map(|v| {
                    choice(
                        v,
                        v.strip_prefix("EnumerationKind-")
                            .unwrap_or(v)
                            .replace('-', " "),
                        Some(format!("{}{v}", s223_model::S223_NS)),
                    )
                })
                .collect();
            out.push(select(
                target,
                F::EnumerationKind,
                "Enumeration kind",
                &p.enumeration_kind,
                kinds,
                false,
            ));
            let values = p
                .enumeration_kind
                .as_deref()
                .map(s223_model::class_descendants)
                .unwrap_or(&[])
                .iter()
                .copied()
                .filter(|v| Some(*v) != p.enumeration_kind.as_deref())
                .map(|v| {
                    choice(
                        v,
                        v.strip_prefix("EnumerationKind-")
                            .unwrap_or(v)
                            .replace('-', " "),
                        Some(format!("{}{v}", s223_model::S223_NS)),
                    )
                })
                .collect();
            out.push(select(
                target,
                F::EnumerationValue,
                "Enumeration value",
                &p.enumeration_value,
                values,
                false,
            ));
            out.push(select(
                target,
                F::Behavior,
                "Behavior",
                &p.behavior,
                strings(
                    ["observable", "actuatable", "observable-actuatable", "value"]
                        .into_iter()
                        .map(str::to_owned),
                ),
                false,
            ));
            out.push(select(
                target,
                F::OfMedium,
                "Of medium",
                &p.of_medium,
                cat.media.clone(),
                false,
            ));
            out.push(select(
                target,
                F::OfSubstance,
                "Of substance",
                &p.of_substance,
                s223_model::class_descendants("EnumerationKind-Substance")
                    .iter()
                    .filter(|s| **s != "EnumerationKind-Substance")
                    .map(|s| {
                        choice(
                            *s,
                            s.replace('-', " "),
                            Some(format!("{}{s}", s223_model::S223_NS)),
                        )
                    })
                    .collect(),
                false,
            ));
            let rel: Vec<EditorChoice> = doc
                .properties
                .iter()
                .filter(|q| {
                    q.id != p.id
                        && s223_model::qudt::quantity_kinds_compatible(
                            &q.quantity_kind,
                            &p.quantity_kind,
                        )
                        && s223_model::qudt::conversion(&q.unit, &p.unit).is_ok()
                })
                .map(|q| {
                    choice(
                        q.id.clone(),
                        display(&q.id, &q.name),
                        Some(crate::resource_iri(doc, &q.id)),
                    )
                })
                .collect();
            out.push(select(
                target,
                F::Setpoint,
                "Setpoint",
                &p.setpoint,
                rel.clone(),
                false,
            ));
            out.push(select(
                target,
                F::Deadband,
                "Deadband",
                &p.deadband,
                rel,
                false,
            ));
            return Ok(out);
        }
        _ => return Err(target_error(target)),
    }
}
