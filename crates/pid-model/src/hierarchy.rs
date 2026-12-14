use super::*;

pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for node in &doc.equipment {
        if node.template == "junction" {
            let media = node
                .ports
                .iter()
                .map(|port| port.medium.as_str())
                .collect::<std::collections::BTreeSet<_>>();
            if media.len() != 1 {
                diagnostics.push(diag(
                    "InvalidJunctionMedium",
                    Severity::Error,
                    "A Junction must have one declared fluid medium shared by all its ports".into(),
                    vec![node.id.clone()],
                ));
            }
        }
        if let Some(parent) = &node.contained_in {
            if parent == &node.id
                || !doc.equipment.iter().any(|candidate| {
                    &candidate.id == parent
                        && !["junction", "zone-air-space"].contains(&candidate.template.as_str())
                })
            {
                diagnostics.push(diag(
                    "InvalidContainment",
                    Severity::Error,
                    "Containing node must be distinct supported equipment".into(),
                    vec![node.id.clone(), parent.clone()],
                ));
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut current = Some(node.id.as_str());
        while let Some(id) = current {
            if !seen.insert(id) {
                diagnostics.push(diag(
                    "CyclicContainment",
                    Severity::Error,
                    "Equipment containment cannot form a cycle".into(),
                    vec![node.id.clone()],
                ));
                break;
            }
            current = doc
                .equipment
                .iter()
                .find(|candidate| candidate.id == id)
                .and_then(|candidate| candidate.contained_in.as_deref());
        }
        for port in &node.ports {
            if let Some(role) = port.semantic_role_name() {
                if !vocabulary_is(role, "EnumerationKind-Role") {
                    diagnostics.push(diag(
                        "InvalidSemanticRole",
                        Severity::Error,
                        "Semantic roles must identify a pinned EnumerationKind-Role resource"
                            .into(),
                        vec![node.id.clone(), port.id.clone()],
                    ));
                }
            }
            if port.is_boundary == Some(true)
                && (node.contained_in.is_some()
                    || endpoint_connected(doc, &node.id, &port.id)
                    || port.maps_to.is_some()
                    || node.template == "zone-air-space")
            {
                diagnostics.push(diag("InvalidSystemBoundaryConnectionPoint", Severity::Error, "A model boundary must be an exposed, unconnected port of top-level System member equipment".into(), vec![node.id.clone(), port.id.clone()]));
            }
            if let Some(mapping) = &port.maps_to {
                let target = doc
                    .equipment
                    .iter()
                    .find(|candidate| candidate.id == mapping.equipment)
                    .and_then(|candidate| candidate.ports.iter().find(|p| p.id == mapping.port));
                if node.contained_in.as_deref() != Some(mapping.equipment.as_str())
                    || target.is_none_or(|target| {
                        !s223_model::media_compatible(&target.medium, &port.medium)
                            || target.role != port.role
                    })
                {
                    diagnostics.push(diag("InvalidPortMapping",Severity::Error,"Child port must map to a same-medium, same-direction port of its containing equipment".into(),vec![node.id.clone(),port.id.clone(),mapping.equipment.clone()]));
                }
            }
        }
    }
    for zone in &doc.zones {
        if let Some(space) = &zone.air_space {
            if !doc
                .equipment
                .iter()
                .any(|node| &node.id == space && node.template == "zone-air-space")
            {
                diagnostics.push(diag(
                    "InvalidZoneAirSpace",
                    Severity::Error,
                    "PhysicalSpace must enclose a modeled zone-air-space DomainSpace".into(),
                    vec![zone.id.clone(), space.clone()],
                ));
            }
        }
    }
    diagnostics
}

pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let base = format!("urn:pid:{}:entity:", doc.project.id);
    let ports = format!("urn:pid:{}:port:", doc.project.id);
    let ns = s223_rdf::S223_NS;
    let error = |error: s223_rdf::RdfError| {
        vec![diag("RdfError", Severity::Error, error.to_string(), vec![])]
    };
    for node in &doc.equipment {
        if let Some(parent) = &node.contained_in {
            if node.template == "zone-air-space" {
                graph
                    .add_iri(
                        &format!("{base}{}", node.id),
                        &format!("{APP_NS}hostedBy"),
                        &format!("{base}{parent}"),
                    )
                    .map_err(error)?;
            } else {
                graph
                    .add_iri(
                        &format!("{base}{parent}"),
                        &format!("{ns}contains"),
                        &format!("{base}{}", node.id),
                    )
                    .map_err(error)?;
            }
        }
        for port in &node.ports {
            let iri = format!("{ports}{}:{}", node.id, port.id);
            if let Some(role) = port.semantic_role_name() {
                graph
                    .add_iri(&iri, &format!("{ns}hasRole"), &vocabulary_iri(role))
                    .map_err(error)?;
            }
            if port.is_boundary == Some(true)
                && !doc.systems.iter().flatten().any(|s| {
                    s.boundary_connection_points
                        .iter()
                        .any(|cp| cp.equipment == node.id && cp.port == port.id)
                })
            {
                graph
                    .add_iri(
                        &format!("urn:pid:{}:system", doc.project.id),
                        &format!("{ns}hasBoundaryConnectionPoint"),
                        &iri,
                    )
                    .map_err(error)?;
            }
            if port.is_optional == Some(true) {
                graph
                    .add_iri(
                        &format!("{base}{}", node.id),
                        &format!("{ns}hasOptionalConnectionPoint"),
                        &iri,
                    )
                    .map_err(error)?;
            }
            if let Some(mapping) = &port.maps_to {
                graph
                    .add_iri(
                        &iri,
                        &format!("{ns}mapsTo"),
                        &format!("{ports}{}:{}", mapping.equipment, mapping.port),
                    )
                    .map_err(error)?;
            }
        }
        if node.template == "junction" {
            graph
                .add_iri(
                    &format!("{base}{}", node.id),
                    &format!("{ns}hasMedium"),
                    &format!(
                        "{ns}{}",
                        s223_model::medium_class(&node.ports[0].medium).expect("validated medium")
                    ),
                )
                .map_err(error)?;
        }
        if node.template == "zone-air-space" {
            graph
                .add_iri(
                    &format!("{base}{}", node.id),
                    &format!("{ns}hasDomain"),
                    &vocabulary_iri(node.domain.as_deref().unwrap_or("Domain-HVAC")),
                )
                .map_err(error)?;
        }
    }
    for zone in &doc.zones {
        if let Some(space) = &zone.air_space {
            graph
                .add_iri(
                    &format!("{base}{}", zone.id),
                    &format!("{ns}encloses"),
                    &format!("{base}{space}"),
                )
                .map_err(error)?;
        }
    }
    Ok(())
}
