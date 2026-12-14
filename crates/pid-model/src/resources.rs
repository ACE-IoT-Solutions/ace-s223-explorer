use super::*;
thread_local! {
    static VOCABULARY: s223_rdf::Graph = {
        let graph = s223_rdf::Graph::new().expect("in-memory graph");
        graph.load_turtle(include_str!("../../../ontology/223p.ttl")).expect("pinned vocabulary");
        graph
    };
}
/// Resolve a declared entity id or equipment:port key to its RDF identifier.
pub fn resource_iri(doc: &ProjectDocument, key: &str) -> String {
    if doc.brick_groups.iter().flatten().any(|g| g.id == key) {
        return crate::brick_groups::brick_group_iri(doc, key);
    }
    let internal = if let Some((equipment, port)) = key.split_once(':') {
        format!("urn:pid:{}:port:{equipment}:{port}", doc.project.id)
    } else {
        format!("urn:pid:{}:entity:{key}", doc.project.id)
    };
    doc.rdf_source
        .as_ref()
        .and_then(|s| s.resources.get(&internal))
        .cloned()
        .unwrap_or(internal)
}
/// Whether a property/location resource key names an authored object.
pub fn resource_exists(doc: &ProjectDocument, key: &str) -> bool {
    if let Some((equipment, port)) = key.split_once(':') {
        return doc
            .equipment
            .iter()
            .any(|e| e.id == equipment && e.ports.iter().any(|p| p.id == port));
    }
    doc.equipment.iter().any(|e| e.id == key)
        || doc.connections.iter().any(|c| c.id == key)
        || doc.zones.iter().any(|z| z.id == key)
        || doc.systems.iter().flatten().any(|s| s.id == key)
        || doc.semantic_zones.iter().flatten().any(|z| z.id == key)
}
/// Whether a resource may be an S223 Sensor observation/reference location.
pub fn observation_resource_exists(doc: &ProjectDocument, key: &str) -> bool {
    if key.contains(':') {
        return resource_exists(doc, key);
    }
    doc.equipment.iter().any(|e| e.id == key) || doc.connections.iter().any(|c| c.id == key)
}
/// Resolve an S223 local name while retaining an explicitly authored absolute IRI.
pub fn vocabulary_iri(term: &str) -> String {
    if term.contains(':') {
        term.into()
    } else {
        format!("{}{term}", s223_rdf::S223_NS)
    }
}
/// Check a vocabulary resource's declared type/subclass closure in the pinned ontology.
pub fn vocabulary_is(term: &str, class: &str) -> bool {
    let term = vocabulary_iri(term);
    let class = vocabulary_iri(class);
    if s223_rdf::validate_iri(&term).is_err() || s223_rdf::validate_iri(&class).is_err() {
        return false;
    }
    VOCABULARY.with(|graph| matches!(graph.query(&format!("ASK {{ <{term}> (a|<http://www.w3.org/2000/01/rdf-schema#subClassOf>)* <{class}> }}")), Ok(s223_rdf::QueryResults::Boolean(true))))
}

pub(crate) fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut ids: std::collections::BTreeSet<_> = doc
        .equipment
        .iter()
        .map(|e| e.id.as_str())
        .chain(doc.zones.iter().map(|z| z.id.as_str()))
        .chain(doc.properties.iter().map(|p| p.id.as_str()))
        .chain(doc.connections.iter().map(|c| c.id.as_str()))
        .chain(doc.systems.iter().flatten().map(|s| s.id.as_str()))
        .collect();
    for zone in doc.semantic_zones.iter().flatten() {
        if !valid_id(&zone.id) || !ids.insert(&zone.id) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                "Semantic Zone id must be unique".into(),
                vec![zone.id.clone()],
            ));
        }
        if !vocabulary_is(&zone.domain, "EnumerationKind-Domain")
            || zone.domain_spaces.is_empty()
            || zone.domain_spaces.iter().any(|id| {
                !doc.equipment.iter().any(|e| {
                    e.id == *id
                        && e.template == "zone-air-space"
                        && e.domain.as_deref().unwrap_or("Domain-HVAC") == zone.domain
                })
            })
        {
            out.push(diag(
                "InvalidSemanticZone",
                Severity::Error,
                "A Zone requires a pinned domain and at least one same-domain DomainSpace".into(),
                vec![zone.id.clone()],
            ));
        }
    }
    for equipment in &doc.equipment {
        if equipment.domain.as_deref().is_some_and(|d| {
            equipment.template != "zone-air-space" || !vocabulary_is(d, "EnumerationKind-Domain")
        }) {
            out.push(diag(
                "InvalidDomain",
                Severity::Error,
                "A DomainSpace domain must be from the pinned EnumerationKind-Domain".into(),
                vec![equipment.id.clone()],
            ));
        }
        if let Some(target) = &equipment.actuates {
            if equipment.template != "actuator"
                || target == &equipment.id
                || !doc.equipment.iter().any(|e| {
                    e.id == *target
                        && !["junction", "zone-air-space"].contains(&e.template.as_str())
                })
            {
                out.push(diag(
                    "InvalidActuatorTarget",
                    Severity::Error,
                    "Only an Actuator can actuate distinct Equipment".into(),
                    vec![equipment.id.clone(), target.clone()],
                ));
            }
        }
    }
    for space in &doc.zones {
        let mut seen = std::collections::BTreeSet::new();
        let mut parent = Some(space.id.as_str());
        while let Some(id) = parent {
            if !seen.insert(id) {
                out.push(diag(
                    "CyclicPhysicalSpace",
                    Severity::Error,
                    "PhysicalSpace containment cannot cycle".into(),
                    vec![space.id.clone()],
                ));
                break;
            }
            let candidate = doc.zones.iter().find(|s| s.id == id);
            if candidate.is_none() {
                out.push(diag(
                    "MissingPhysicalSpace",
                    Severity::Error,
                    "Containing PhysicalSpace does not exist".into(),
                    vec![space.id.clone(), id.into()],
                ));
                break;
            }
            parent = candidate.and_then(|s| s.contained_in.as_deref());
        }
    }
    out
}

pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let ns = s223_rdf::S223_NS;
    let error =
        |e: s223_rdf::RdfError| vec![diag("RdfError", Severity::Error, e.to_string(), vec![])];
    for zone in doc.semantic_zones.iter().flatten() {
        let subject = resource_iri(doc, &zone.id);
        graph
            .add_iri(
                &subject,
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &format!("{ns}Zone"),
            )
            .map_err(error)?;
        graph
            .add_literal(
                &subject,
                "http://www.w3.org/2000/01/rdf-schema#label",
                &zone.name,
            )
            .map_err(error)?;
        graph
            .add_iri(
                &subject,
                &format!("{ns}hasDomain"),
                &vocabulary_iri(&zone.domain),
            )
            .map_err(error)?;
        for space in &zone.domain_spaces {
            graph
                .add_iri(
                    &subject,
                    &format!("{ns}hasDomainSpace"),
                    &resource_iri(doc, space),
                )
                .map_err(error)?;
        }
    }
    for space in &doc.zones {
        if let Some(parent) = &space.contained_in {
            graph
                .add_iri(
                    &resource_iri(doc, parent),
                    &format!("{ns}contains"),
                    &resource_iri(doc, &space.id),
                )
                .map_err(error)?;
        }
    }
    for equipment in &doc.equipment {
        if let Some(target) = &equipment.actuates {
            graph
                .add_iri(
                    &resource_iri(doc, &equipment.id),
                    &format!("{ns}actuates"),
                    &resource_iri(doc, target),
                )
                .map_err(error)?;
        }
    }
    Ok(())
}
