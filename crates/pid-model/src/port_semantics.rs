use super::*;
pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut diagnostics = vec![];
    for equipment in &doc.equipment {
        for role in equipment.roles.iter().flatten() {
            if !vocabulary_is(role, "EnumerationKind-Role") {
                diagnostics.push(diag(
                    "InvalidEquipmentRole",
                    Severity::Error,
                    "Equipment roles must be pinned EnumerationKind-Role values".into(),
                    vec![equipment.id.clone(), role.clone()],
                ));
            }
        }
        let mut assigned = std::collections::BTreeMap::new();
        for port in &equipment.ports {
            if let Some(pair) = &port.paired_with {
                for (from, to) in [(&port.id, pair), (pair, &port.id)] {
                    if assigned.insert(from, to).is_some_and(|old| old != to) {
                        diagnostics.push(diag(
                            "ConflictingPairedConnectionPoint",
                            Severity::Error,
                            "Each CP can participate in at most one pair".into(),
                            vec![equipment.id.clone(), from.clone()],
                        ));
                    }
                }
                let target = equipment.ports.iter().find(|p| p.id == *pair);
                if pair == &port.id
                    || target.is_none_or(|other| {
                        !s223_model::media_compatible(&port.medium, &other.medium)
                            || port.role == other.role && port.role != "bidirectional"
                            || other
                                .paired_with
                                .as_ref()
                                .is_some_and(|reverse| reverse != &port.id)
                    })
                {
                    diagnostics.push(diag("InvalidPairedConnectionPoint",Severity::Error,"Pair must identify a distinct compatible same-owner opposite-direction or bidirectional CP without conflicting pairing".into(),vec![equipment.id.clone(),port.id.clone(),pair.clone()]));
                }
            }
        }
    }
    diagnostics
}
pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let error = |e: s223_rdf::RdfError| {
        vec![diag(
            "PortSemanticsRdf",
            Severity::Error,
            e.to_string(),
            vec![],
        )]
    };
    for equipment in &doc.equipment {
        let roles = equipment.roles.as_ref();
        for role in roles.into_iter().flatten() {
            graph
                .add_iri(
                    &resource_iri(doc, &equipment.id),
                    &format!("{ns}hasRole"),
                    &vocabulary_iri(role),
                )
                .map_err(error)?;
        }
        for port in &equipment.ports {
            let paired = port.paired_with.as_ref();
            if let Some(pair) = paired.filter(|id| equipment.ports.iter().any(|p| p.id == **id)) {
                let a = resource_iri(doc, &format!("{}:{}", equipment.id, port.id));
                let b = resource_iri(doc, &format!("{}:{pair}", equipment.id));
                graph
                    .add_iri(&a, &format!("{ns}pairedConnectionPoint"), &b)
                    .map_err(error)?;
                graph
                    .add_iri(&b, &format!("{ns}pairedConnectionPoint"), &a)
                    .map_err(error)?;
            }
        }
    }
    Ok(())
}
