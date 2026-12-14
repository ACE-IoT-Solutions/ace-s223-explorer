use super::*;

/// Compile a valid editor project into an S223 RDF graph.
///
/// Resource ids are scoped under a project-specific URN; S223 class and relation IRIs come from
/// the bundled ontology vocabulary. Brick presentation metadata remains editor-side.
pub fn compile(doc: &ProjectDocument) -> Result<s223_rdf::Graph, Vec<Diagnostic>> {
    if doc.rdf_source.is_some() {
        return crate::retained_rdf::compile(doc);
    }
    let canonical = crate::brick_authoring::materialize_legacy(doc)?;
    let doc = &canonical;
    let diagnostics = crate::validation::validate_current(doc);
    if diagnostics.iter().any(|d| d.severity == Severity::Error) {
        return Err(diagnostics);
    }
    let g = s223_rdf::Graph::new()
        .map_err(|e| vec![diag("RdfError", Severity::Error, e.to_string(), vec![])])?;
    let base = format!("urn:pid:{}:entity:", doc.project.id);
    let port_base = format!("urn:pid:{}:port:", doc.project.id);
    let ns = s223_rdf::S223_NS;
    let add = |s: &str, p: &str, o: &str| {
        g.add_iri(s, p, o)
            .map_err(|e| vec![diag("RdfError", Severity::Error, e.to_string(), vec![])])
    };
    let rdf = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
    let rdfs = "http://www.w3.org/2000/01/rdf-schema#label";
    for e in &doc.equipment {
        let subject = format!("{base}{}", e.id);
        let template = s223_model::equipment_catalog()
            .into_iter()
            .find(|t| t.id == e.template)
            .expect("validate checks template");
        add(&subject, rdf, &format!("{ns}{}", template.s223_class))?;
        g.add_literal(&subject, &format!("{APP_NS}equipmentTemplate"), &e.template)
            .map_err(|error| {
                vec![diag(
                    "RdfError",
                    Severity::Error,
                    error.to_string(),
                    vec![e.id.clone()],
                )]
            })?;
        g.add_literal(&subject, rdfs, &e.name).map_err(|x| {
            vec![diag(
                "RdfError",
                Severity::Error,
                x.to_string(),
                vec![e.id.clone()],
            )]
        })?;
        for p in &e.ports {
            let cp = format!("{port_base}{}:{}", e.id, p.id);
            add(&subject, &format!("{ns}hasConnectionPoint"), &cp)?;
            add(&cp, rdf, &format!("{ns}ConnectionPoint"))?;
            let class = match p.role.as_str() {
                "inlet" => "InletConnectionPoint",
                "outlet" => "OutletConnectionPoint",
                _ => "BidirectionalConnectionPoint",
            };
            add(&cp, rdf, &format!("{ns}{class}"))?;
            let resolved = crate::service_media::port_medium(
                doc,
                &Endpoint {
                    equipment: e.id.clone(),
                    port: p.id.clone(),
                },
            )
            .unwrap_or(&p.medium);
            let medium = s223_model::medium_class(resolved).expect("validated medium");
            add(&cp, &format!("{ns}hasMedium"), &format!("{ns}{medium}"))?;
        }
    }
    for c in &doc.connections {
        let subject = format!("{base}{}", c.id);
        add(&subject, rdf, &format!("{ns}Connection"))?;
        let medium_key = connection_medium(doc, c).expect("validated endpoints");
        let class = match s223_model::medium_family(medium_key) {
            "air" => "Duct",
            "electricity" => "Conductor",
            _ => "Pipe",
        };
        let medium = s223_model::medium_class(medium_key).expect("validated medium");
        add(&subject, rdf, &format!("{ns}{class}"))?;
        add(
            &subject,
            &format!("{ns}hasMedium"),
            &format!("{ns}{medium}"),
        )?;
        for ep in [&c.from, &c.to]
            .into_iter()
            .chain(c.branches.iter().flatten())
        {
            let cp = format!("{port_base}{}:{}", ep.equipment, ep.port);
            add(&subject, &format!("{ns}connectsAt"), &cp)?;
        }
    }
    for z in &doc.zones {
        add(
            &format!("{base}{}", z.id),
            rdf,
            &format!("{ns}PhysicalSpace"),
        )?;
    }
    for p in &doc.properties {
        let subject = format!("{base}{}", p.id);
        add(&subject, rdf, &format!("{ns}Property"))?;
        add(
            &resource_iri(doc, &p.owner),
            &format!("{ns}hasProperty"),
            &subject,
        )?;
        g.add_literal(&subject, rdfs, &p.name).map_err(|x| {
            vec![diag(
                "RdfError",
                Severity::Error,
                x.to_string(),
                vec![p.id.clone()],
            )]
        })?;
    }
    crate::generated_controls::emit(doc, &g)?;
    crate::design_values::emit(doc, &g)?;
    crate::physical_location::emit(doc, &g)?;
    crate::observation::emit(doc, &g)?;
    crate::semantic::emit_semantics(doc, &g)?;
    crate::standard_controls::emit(doc, &g)?;
    crate::hierarchy::emit(doc, &g)?;
    crate::port_semantics::emit(doc, &g)?;
    crate::resources::emit(doc, &g)?;
    crate::systems::emit(doc, &g)?;
    crate::brick_authoring::emit_markers(doc, &g)?;
    crate::brick_groups::emit(doc, &g)?;
    g.isolate_namespace(APP_NS, APP_GRAPH)
        .map_err(|error| vec![diag("RdfError", Severity::Error, error.to_string(), vec![])])?;
    Ok(g)
}

/// Resolve one connection service using both compatible endpoint media.
/// A specific subclass service wins over a generic Fluid-Water/Fluid-Air endpoint.
pub fn connection_medium<'a>(doc: &'a ProjectDocument, connection: &Connection) -> Option<&'a str> {
    let a = crate::service_media::port_medium(doc, &connection.from)?;
    let b = crate::service_media::port_medium(doc, &connection.to)?;
    let ac = s223_model::medium_class(a)?;
    let bc = s223_model::medium_class(b)?;
    Some(if s223_model::class_is_a(bc, ac) { b } else { a })
}
