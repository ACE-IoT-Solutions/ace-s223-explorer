//! Editable graph projections with lossless retained RDF, not sourceProject dependence.
use crate::*;
use s223_rdf::{Graph, QueryResults};
use std::collections::BTreeMap;
fn error(message: impl Into<String>) -> Vec<Diagnostic> {
    vec![diag(
        "RdfEditingUnavailable",
        Severity::Warning,
        message.into(),
        vec![],
    )]
}
fn snapshot(text: &str) -> Result<Graph, Vec<Diagnostic>> {
    let graph = Graph::new().map_err(|e| error(e.to_string()))?;
    graph
        .load_trig_snapshot(text)
        .map_err(|e| error(e.to_string()))?;
    Ok(graph)
}
fn scalar_conflict(graph: &Graph) -> Result<(), Vec<Diagnostic>> {
    // These model fields have one representable value. Never silently select one
    // and leave a contradictory cardinality in the retained graph.
    let predicates = [
        "hasMedium",
        "hasDomain",
        "hasObservationLocation",
        "hasReferenceLocation",
        "hasEnumerationKind",
        "ofMedium",
        "ofSubstance",
        "hasSetpoint",
        "hasDeadband",
        "hasValue",
    ];
    for p in predicates {
        let query = format!(
            "SELECT ?s WHERE {{ ?s <{}{p}> ?v }} GROUP BY ?s HAVING(COUNT(DISTINCT ?v)>1)",
            s223_rdf::S223_NS
        );
        if let QueryResults::Solutions(mut rows) =
            graph.query(&query).map_err(|e| error(e.to_string()))?
        {
            if rows.next().is_some() {
                return Err(error(format!("Multiple {p} values cannot be edited unambiguously; the full dataset remains preserved.")));
            }
        }
    }
    for predicate in [
        "http://qudt.org/schema/qudt/hasUnit",
        "http://qudt.org/schema/qudt/unit",
        "http://qudt.org/schema/qudt/hasQuantityKind",
    ] {
        if let QueryResults::Solutions(mut rows)=graph.query(&format!("SELECT ?s WHERE {{ ?s <{predicate}> ?v }} GROUP BY ?s HAVING(COUNT(DISTINCT ?v)>1)")).map_err(|e|error(e.to_string()))? {
            if rows.next().is_some() {return Err(error("Ambiguous quantitative metadata cannot be edited without choosing a source value; the dataset remains preserved."));}
        }
    }
    Ok(())
}
pub(crate) fn recover(
    graph: &Graph,
) -> Result<(ProjectDocument, Vec<Diagnostic>), Vec<Diagnostic>> {
    scalar_conflict(
        &graph
            .application_union()
            .map_err(|e| error(e.to_string()))?,
    )?;
    let projection = project_graph(graph, None)?;
    let mut document = projection.document;
    if document.equipment.is_empty()
        && document.systems.as_ref().is_none_or(Vec::is_empty)
        && document.zones.is_empty()
    {
        return Err(error(
            "No supported editable S223 resources were found; all RDF remains preserved.",
        ));
    }
    let baseline = crate::compiler::compile(&document).map_err(|mut diagnostics| {
        for diagnostic in &mut diagnostics {
            for target in &mut diagnostic.targets {
                let internal = crate::resource_iri(&document, target);
                if let Some(original) = projection.resources.get(&internal) {
                    *target = original.clone();
                }
            }
        }
        diagnostics
    })?;
    document.rdf_source = Some(RdfSource {
        dataset: graph.to_trig().map_err(|e| error(e.to_string()))?,
        baseline: baseline.to_trig().map_err(|e| error(e.to_string()))?,
        resources: projection.resources,
    });
    let mut diagnostics = projection.diagnostics;
    diagnostics.extend(projection.control_diagnostics);
    diagnostics.push(diag("RdfEditableProjection",Severity::Info,"Editable S223 resources recovered from RDF. Original identifiers, unfamiliar assertions and named graphs are retained; edits update only represented statements.".into(),vec![]));
    Ok((document, diagnostics))
}
pub(crate) fn compile(document: &ProjectDocument) -> Result<Graph, Vec<Diagnostic>> {
    let source = document.rdf_source.as_ref().expect("retained RDF");
    let mut native = document.clone();
    native.rdf_source = None;
    let reverse = source
        .resources
        .iter()
        .map(|(internal, original)| (original, internal))
        .collect::<BTreeMap<_, _>>();
    for group in native.brick_groups.iter_mut().flatten() {
        for member in &mut group.members {
            if let Some(internal) = reverse.get(member) {
                *member = (*internal).clone();
            }
        }
    }
    let current = crate::compiler::compile(&native)?;
    let before = snapshot(&source.baseline)?
        .renamed(&source.resources)
        .map_err(|e| error(e.to_string()))?;
    let after = current
        .renamed(&source.resources)
        .map_err(|e| error(e.to_string()))?;
    let result = snapshot(&source.dataset)?;
    let quads = |graph: &Graph| -> Result<BTreeMap<_, _>, Vec<Diagnostic>> {
        graph
            .store()
            .iter()
            .map(|q| {
                q.map(|q| (q.to_string(), q))
                    .map_err(|e| error(e.to_string()))
            })
            .collect()
    };
    let baseline = quads(&before)?;
    let changed = quads(&after)?;
    // Deleting an editable resource removes its actual source statements and
    // inbound links too, not only the compiler's canonical predicate spelling.
    // This covers authorable cnx and inferred connectsAt without dangling edges.
    let mentioned = |graph: &Graph, iri: &str| {
        graph.store().iter().flatten().any(|q| {
            q.subject.to_string()
                == if iri.starts_with("_:") {
                    iri.to_string()
                } else {
                    format!("<{iri}>")
                }
                || q.object.to_string()
                    == if iri.starts_with("_:") {
                        iri.to_string()
                    } else {
                        format!("<{iri}>")
                    }
        })
    };
    let removed = source
        .resources
        .values()
        .filter(|iri| mentioned(&before, iri) && !mentioned(&after, iri))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    for quad in result
        .store()
        .iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| error(e.to_string()))?
    {
        if removed.iter().any(|iri| {
            quad.subject.to_string()
                == if iri.starts_with("_:") {
                    iri.to_string()
                } else {
                    format!("<{iri}>")
                }
                || quad.object.to_string()
                    == if iri.starts_with("_:") {
                        iri.to_string()
                    } else {
                        format!("<{iri}>")
                    }
        }) {
            result
                .store()
                .remove(&quad)
                .map_err(|e| error(e.to_string()))?;
        }
    }

    let is_source = |predicate: &str| predicate == format!("{APP_NS}sourceProject");
    for (key, quad) in &baseline {
        if !changed.contains_key(key) && !is_source(quad.predicate.as_str()) {
            result
                .store()
                .remove(quad)
                .map_err(|e| error(e.to_string()))?;
        }
    }
    for (key, quad) in changed {
        if !baseline.contains_key(&key) && !is_source(quad.predicate.as_str()) {
            result.insert(quad).map_err(|e| error(e.to_string()))?;
        }
    }
    let root = format!("urn:pid:{}:system", document.project.id);
    if matches!(
        result.query(&format!(
            "ASK {{ <{root}> <{}hasMember> ?member }}",
            s223_rdf::S223_NS
        )),
        Ok(QueryResults::Boolean(true))
    ) {
        result
            .add_iri(
                &root,
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &format!("{}System", s223_rdf::S223_NS),
            )
            .map_err(|e| error(e.to_string()))?;
    }
    // Source JSON is editable provenance, never an authority for imported model
    // facts. Replace only this specific application predicate with the new source.
    for quad in result.store().iter() {
        let quad = quad.map_err(|e| error(e.to_string()))?;
        if is_source(quad.predicate.as_str()) {
            result
                .store()
                .remove(&quad)
                .map_err(|e| error(e.to_string()))?;
        }
    }
    let metadata = Graph::new().map_err(|e| error(e.to_string()))?;
    metadata
        .add_literal(
            &format!("urn:pid:{}:system", document.project.id),
            &format!("{APP_NS}sourceProject"),
            &stable_json(document).map_err(|e| error(e.to_string()))?,
        )
        .map_err(|e| error(e.to_string()))?;
    metadata
        .isolate_namespace(APP_NS, APP_GRAPH)
        .map_err(|e| error(e.to_string()))?;
    result
        .copy_named_from(&metadata)
        .map_err(|e| error(e.to_string()))?;
    Ok(result)
}
