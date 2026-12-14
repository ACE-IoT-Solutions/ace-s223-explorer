//! Pinned Brick substance annotation from declared S223 media.
use crate::source::{Model, S223};
use crate::{Entity, EntityKind, Relationship, BRICK_NS};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn project(model: &Model, entities: &BTreeMap<String, Entity>) -> Vec<Relationship> {
    let mut result = Vec::new();
    for entity in entities
        .values()
        .filter(|e| e.kind != EntityKind::Collection)
    {
        let mut locations: BTreeSet<_> = model
            .iris(&entity.source_id, &format!("{S223}hasConnectionPoint"))
            .into_iter()
            .collect();
        locations.insert(entity.source_id.clone());
        let mut targets: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for location in locations {
            for medium in model
                .iris(&location, &format!("{S223}hasMedium"))
                .into_iter()
                .chain(model.iris(&location, &format!("{S223}ofMedium")))
            {
                let Some(local) = medium.strip_prefix(S223) else {
                    continue;
                };
                let class = if s223_model::class_is_a(local, "Water-ChilledWater") {
                    "Chilled_Water"
                } else if s223_model::class_is_a(local, "Water-HotWater") {
                    "Hot_Water"
                } else if s223_model::class_is_a(local, "Water-Steam") {
                    "Steam"
                } else if s223_model::class_is_a(local, "Water-GlycolSolution") {
                    "Glycol"
                } else if s223_model::class_is_a(local, "Fluid-Water") {
                    "Water"
                } else if s223_model::class_is_a(local, "Fluid-Air") {
                    "Air"
                } else {
                    continue;
                };
                targets
                    .entry(format!("{BRICK_NS}{class}"))
                    .or_default()
                    .extend([location.clone(), medium]);
            }
        }
        for (target_id, evidence) in targets {
            result.push(Relationship {
                source_id: entity.source_id.clone(),
                predicate_iri: format!("{BRICK_NS}hasSubstance"),
                target_id,
                source_ids: evidence.into_iter().collect(),
            });
        }
    }
    result
}
