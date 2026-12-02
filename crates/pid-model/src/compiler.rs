use super::*;

/// Compile a valid editor project into an S223 RDF graph.
///
/// Resource ids are scoped under a project-specific URN; S223 class and relation IRIs come from
/// the bundled ontology vocabulary. Brick presentation metadata remains editor-side.
pub fn compile(doc: &ProjectDocument) -> Result<s223_rdf::Graph, Vec<Diagnostic>> {
    let diagnostics = validate(doc);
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
            add(&subject, &format!("{ns}cnx"), &cp)?;
            add(&cp, rdf, &format!("{ns}ConnectionPoint"))?;
            let class = match p.role.as_str() {
                "inlet" => "InletConnectionPoint",
                "outlet" => "OutletConnectionPoint",
                _ => "BidirectionalConnectionPoint",
            };
            add(&cp, rdf, &format!("{ns}{class}"))?;
            let medium = if p.medium == "air" {
                "Fluid-Air"
            } else {
                "Fluid-Water"
            };
            add(&cp, &format!("{ns}hasMedium"), &format!("{ns}{medium}"))?;
        }
    }
    for c in &doc.connections {
        let subject = format!("{base}{}", c.id);
        add(&subject, rdf, &format!("{ns}Connection"))?;
        let equipment = doc
            .equipment
            .iter()
            .find(|e| e.id == c.from.equipment)
            .expect("validate checks equipment");
        let port = equipment
            .ports
            .iter()
            .find(|p| p.id == c.from.port)
            .expect("validate checks port");
        let (class, medium) = if port.medium == "air" {
            ("Duct", "Fluid-Air")
        } else {
            ("Pipe", "Fluid-Water")
        };
        add(&subject, rdf, &format!("{ns}{class}"))?;
        add(
            &subject,
            &format!("{ns}hasMedium"),
            &format!("{ns}{medium}"),
        )?;
        for ep in [&c.from, &c.to] {
            let cp = format!("{port_base}{}:{}", ep.equipment, ep.port);
            add(&subject, &format!("{ns}connectsAt"), &cp)?;
            add(&subject, &format!("{ns}cnx"), &cp)?;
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
            &format!("{base}{}", p.owner),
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
    crate::observation::emit(doc, &g)?;
    crate::semantic::emit_semantics(doc, &g)?;
    crate::hierarchy::emit(doc, &g)?;
    crate::systems::emit(doc, &g)?;
    Ok(g)
}
