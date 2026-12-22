//! Internal graph-derived semantic adapter. No sourceProject document is read.
use super::*;
use s223_rdf::{Graph, QueryResults, RdfTerm};
use std::collections::{BTreeMap, BTreeSet};
mod brick_metadata;
mod cache;
mod control_authority;
#[cfg(test)]
mod control_authority_tests;
mod control_wires;
mod index;
mod index_wires;
mod layout;
mod nodes;
mod restoration;
mod standard_controls;
mod values;
const NS: &str = s223_rdf::S223_NS;
const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const LABEL: &str = "http://www.w3.org/2000/01/rdf-schema#label";
/// Graph-only semantic input for generators, with reversible resource identifiers.
/// The document is derived exclusively from RDF; layout hints never supply domain facts.
#[derive(Clone)]
pub struct GraphProjection {
    /// Semantic records read from the graph, with deterministic automatic layout.
    pub document: ProjectDocument,
    /// Same RDF dataset under reversible internal names, plus pinned RDFS-entailed types.
    pub graph: Graph,
    /// Internal RDF identifier to original RDF identifier.
    pub resources: BTreeMap<String, String>,
    /// Missing or ambiguous graph prerequisites, retained for callers.
    pub diagnostics: Vec<Diagnostic>,
    /// Invalid authored control context; does not invalidate physical projections.
    pub control_diagnostics: Vec<Diagnostic>,
}
impl GraphProjection {
    /// Exact source RDF identity, including for canonical authored projects.
    pub fn source_iri(&self, key: &str) -> String {
        if key.starts_with("http:")
            || key.starts_with("https:")
            || key.starts_with("urn:")
            || key.starts_with("_:")
        {
            return self
                .resources
                .get(key)
                .cloned()
                .unwrap_or_else(|| key.into());
        }
        let iri = resource_iri(&self.document, key);
        self.resources.get(&iri).cloned().unwrap_or(iri)
    }

    /// Restore original graph resource identifiers in an artifact's serialized text.
    pub fn restore_text(&self, text: &str) -> String {
        restoration::restore_text(&self.resources, text)
    }
    /// Restore typed artifact string fields using one prepared substitution map.
    pub fn restore_strings<'a>(&self, values: impl IntoIterator<Item = &'a mut String>) {
        restoration::restore_strings(&self.resources, values);
    }
    /// Original entity key, retaining legacy local IDs for canonical project resources.
    pub fn original_id(&self, key: &str) -> String {
        if let Some(original) = self.resources.get(key) {
            return original.clone();
        }
        let normalized = resource_iri(&self.document, key);
        match self.resources.get(&normalized) {
            Some(original) if original == &normalized => key.into(),
            Some(original) => original.clone(),
            None => key.into(),
        }
    }
    /// Translate an original graph identifier into its reversible internal entity/CP key.
    /// Unknown identifiers remain unchanged so the domain validator can diagnose them.
    pub fn model_id(&self, original: &str) -> String {
        let Some((internal, _)) = self
            .resources
            .iter()
            .find(|(_, source)| source.as_str() == original)
        else {
            return original.into();
        };
        internal
            .strip_prefix(&format!("urn:pid:{}:entity:", self.document.project.id))
            .or_else(|| {
                internal.strip_prefix(&format!("urn:pid:{}:port:", self.document.project.id))
            })
            .unwrap_or(original)
            .to_owned()
    }
    /// Restore identifiers in a JSON artifact without interpreting literal data as a model.
    pub fn restore_json(&self, value: &mut serde_json::Value) {
        restoration::restore_json(&self.resources, value)
    }
}
struct Reader<'a> {
    graph: &'a Graph,
    index: index::Index,
    project: ProjectDocument,
    mapping: BTreeMap<String, String>,
    ids: BTreeMap<String, String>,
    diagnostics: Vec<Diagnostic>,
}
impl Reader<'_> {
    fn assign(&mut self, resource: &str, fallback: String) -> String {
        if let Some(id) = self.ids.get(resource) {
            return id.clone();
        }
        let prefix = format!("urn:pid:{}:entity:", self.project.project.id);
        let mut id = resource
            .strip_prefix(&prefix)
            .filter(|s| valid_id(s))
            .unwrap_or(&fallback)
            .to_owned();
        let mut suffix = 1;
        while self.ids.values().any(|used| used == &id) {
            id = format!("{fallback}-{suffix}");
            suffix += 1;
        }
        self.ids.insert(resource.into(), id.clone());
        self.mapping
            .insert(resource.into(), resource_iri(&self.project, &id));
        id
    }
    fn key(&self, resource: &str) -> Option<String> {
        self.ids.get(resource).cloned()
    }
    fn issue(&mut self, code: &str, message: &str, resource: &str) {
        self.diagnostics.push(diag(
            code,
            Severity::Warning,
            message.into(),
            vec![resource.into()],
        ));
    }
}
fn term(value: &RdfTerm) -> String {
    match value {
        RdfTerm::NamedNode(n) => n.as_str().into(),
        RdfTerm::BlankNode(b) => format!("_:{b}"),
        RdfTerm::Literal(v) => v.value().into(),
    }
}
fn rows(graph: &Graph, body: &str) -> Result<Vec<Vec<Option<RdfTerm>>>, Vec<Diagnostic>> {
    match graph.query(body).map_err(|e| {
        vec![diag(
            "GraphProjectionQuery",
            Severity::Error,
            e.to_string(),
            vec![],
        )]
    })? {
        QueryResults::Solutions(rows) => rows
            .map(|row| {
                row.map(|r| r.values().to_vec()).map_err(|e| {
                    vec![diag(
                        "GraphProjectionQuery",
                        Severity::Error,
                        e.to_string(),
                        vec![],
                    )]
                })
            })
            .collect(),
        _ => Err(vec![diag(
            "GraphProjectionQuery",
            Severity::Error,
            "Expected SELECT rows".into(),
            vec![],
        )]),
    }
}
fn values(graph: &Graph, subject: &str, predicate: &str) -> Result<Vec<String>, Vec<Diagnostic>> {
    let subject = if subject.starts_with("_:") {
        subject.into()
    } else {
        format!("<{subject}>")
    };
    let mut result: Vec<_> = rows(
        graph,
        &format!("SELECT ?v WHERE {{ {subject} <{predicate}> ?v }}"),
    )?
    .into_iter()
    .filter_map(|r| r.first().and_then(Option::as_ref).map(term))
    .collect();
    result.sort();
    result.dedup();
    Ok(result)
}
fn one(graph: &Graph, subject: &str, predicate: &str) -> Option<String> {
    values(graph, subject, predicate).ok()?.into_iter().next()
}
fn type_choices(class: &str) -> String {
    let mut choices = s223_model::class_descendants(class)
        .iter()
        .map(|name| format!("<{NS}{name}>"))
        .collect::<Vec<_>>();
    if choices.is_empty() {
        choices.push(format!("<{NS}{class}>"));
    }
    choices.join(" ")
}
fn subjects(graph: &Graph, class: &str) -> Result<Vec<String>, Vec<Diagnostic>> {
    let choices = type_choices(class);
    let mut result: Vec<_> = rows(graph, &format!("SELECT DISTINCT ?s WHERE {{ VALUES ?class {{ {choices} }} ?s a/<http://www.w3.org/2000/01/rdf-schema#subClassOf>* ?class }}"))?.into_iter().filter_map(|r| r[0].as_ref().map(term)).collect();
    result.sort();
    Ok(result)
}
fn is_a(graph: &Graph, resource: &str, class: &str) -> bool {
    let choices = type_choices(class);
    matches!(graph.query(&format!("ASK {{ VALUES ?class {{ {choices} }} <{resource}> a/<http://www.w3.org/2000/01/rdf-schema#subClassOf>* ?class }}")), Ok(QueryResults::Boolean(true)))
}
/// Derive generator input from an inferred S223 graph, with optional layout-only hints.
/// Works with third-party identifiers and never deserializes embedded application source JSON.
pub fn project_graph(
    graph: &Graph,
    hints: Option<&ProjectDocument>,
) -> Result<GraphProjection, Vec<Diagnostic>> {
    if hints.is_none() {
        return cache::project(graph);
    }
    read_graph(graph, hints)
}
fn read_graph(
    graph: &Graph,
    hints: Option<&ProjectDocument>,
) -> Result<GraphProjection, Vec<Diagnostic>> {
    let union = graph.application_union().map_err(|e| {
        vec![diag(
            "GraphProjection",
            Severity::Error,
            e.to_string(),
            vec![],
        )]
    })?;
    // SPARQL blank-node labels are query variables, not constants. Promote resources
    // bijectively before querying; restore their original scoped identities afterward.
    let mut blanks = BTreeMap::new();
    for quad in union.store().iter() {
        let quad = quad.map_err(|e| {
            vec![diag(
                "GraphProjection",
                Severity::Error,
                e.to_string(),
                vec![],
            )]
        })?;
        let subject = quad.subject.to_string();
        if let Some(id) = subject.strip_prefix("_:") {
            blanks.insert(subject.clone(), format!("urn:ace:projection:blank:{id}"));
        }
        if let RdfTerm::BlankNode(id) = quad.object {
            blanks.insert(format!("_:{id}"), format!("urn:ace:projection:blank:{id}"));
        }
    }
    let application = union.renamed(&blanks).map_err(|e| {
        vec![diag(
            "GraphProjection",
            Severity::Error,
            e.to_string(),
            vec![],
        )]
    })?;
    let project_id = subjects(&application, "System")?
        .iter()
        .find_map(|s| {
            s.strip_prefix("urn:pid:")
                .and_then(|s| s.strip_suffix(":system"))
                .filter(|s| valid_id(s))
        })
        .unwrap_or("imported")
        .to_owned();
    let project_name = one(&application, &format!("urn:pid:{project_id}:system"), LABEL)
        .unwrap_or_else(|| "Imported S223 graph".into());
    let project = ProjectDocument {
        generated_controls: None,
        design_values: None,
        schema: SCHEMA.into(),
        project: ProjectMeta {
            id: project_id,
            name: project_name,
        },
        rdf_source: None,
        equipment: vec![],
        connections: vec![],
        zones: vec![],
        properties: vec![],
        sensors: vec![],
        function_blocks: vec![],
        function_wires: None,
        brick_containers: vec![],
        brick_groups: None,
        legacy_brick_groups: None,
        semantic_zones: None,
        systems: None,
    };
    let mut reader = Reader {
        graph: &application,
        index: index::Index::new(&application)?,
        project,
        mapping: BTreeMap::new(),
        ids: BTreeMap::new(),
        diagnostics: vec![],
    };
    reader.nodes(hints)?;
    reader.brick_metadata()?;
    reader.property_values()?;
    reader.design_values()?;
    let mut control_diagnostics = Vec::new();
    let controls = reader
        .check_standard_wire_metadata()
        .and_then(|_| reader.controls())
        .and_then(|_| reader.control_wires())
        .and_then(|_| reader.standard_wires());
    if let Err(mut errors) = controls {
        control_diagnostics.append(&mut errors);
        reader.project.function_blocks.clear();
        reader.project.function_wires = None;
    }
    // A missing implementation belongs to the exact offending Function. Do
    // not let a downstream unresolved connector obscure that source failure.
    for diagnostic in &reader.diagnostics {
        if matches!(
            diagnostic.code.as_str(),
            "MissingFunctionImplementation"
                | "UnsupportedFunctionImplementation"
                | "UnrepresentedFunctionContext"
        ) {
            let mut diagnostic = diagnostic.clone();
            diagnostic.layer = Some("control".into());
            diagnostic.severity = Severity::Error;
            control_diagnostics.push(diagnostic);
        }
    }
    reader.diagnostics.retain(|d| {
        !matches!(
            d.code.as_str(),
            "MissingFunctionImplementation"
                | "UnsupportedFunctionImplementation"
                | "UnrepresentedFunctionContext"
        )
    });
    for row in rows(
        &application,
        &format!("SELECT ?value WHERE {{ ?context <{APP_NS}controlErrors> ?value }}"),
    )? {
        if let Some(RdfTerm::Literal(value)) = row.first().and_then(Option::as_ref) {
            if let Ok(mut errors) = serde_json::from_str::<Vec<Diagnostic>>(value.value()) {
                control_diagnostics.append(&mut errors);
            }
        }
    }
    reader
        .diagnostics
        .extend(crate::generated_controls::recover(
            &application,
            &mut reader.project,
        ));
    if hints.is_none() {
        layout::place(&mut reader.project);
    }
    let original_blanks: BTreeMap<_, _> = blanks
        .into_iter()
        .map(|(original, promoted)| (promoted, original))
        .collect();
    let mapping: BTreeMap<_, _> = reader
        .mapping
        .into_iter()
        .map(|(original, internal)| {
            (
                original_blanks.get(&original).cloned().unwrap_or(original),
                internal,
            )
        })
        .collect();
    let normalized = graph.renamed(&mapping).map_err(|e| {
        vec![diag(
            "GraphProjection",
            Severity::Error,
            e.to_string(),
            vec![],
        )]
    })?;
    for quad in normalized
        .store()
        .iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| {
            vec![diag(
                "GraphProjection",
                Severity::Error,
                e.to_string(),
                vec![],
            )]
        })?
    {
        if quad.graph_name.is_default_graph() && quad.predicate.as_str() == TYPE {
            if let (Some(subject), RdfTerm::NamedNode(class)) = (
                quad.subject
                    .to_string()
                    .strip_prefix('<')
                    .and_then(|s| s.strip_suffix('>')),
                &quad.object,
            ) {
                if let Some(class) = class.as_str().strip_prefix(NS) {
                    for parent in s223_model::class_ancestors(class) {
                        normalized
                            .add_iri(subject, TYPE, &format!("{NS}{parent}"))
                            .map_err(|e| {
                                vec![diag(
                                    "GraphProjection",
                                    Severity::Error,
                                    e.to_string(),
                                    vec![],
                                )]
                            })?;
                    }
                }
            }
        }
    }
    for diagnostic in &mut control_diagnostics {
        diagnostic.layer = Some("control".into());
    }
    let resources = mapping
        .into_iter()
        .map(|(original, internal)| (internal, original))
        .collect();
    let mut diagnostics = reader.diagnostics;
    for diagnostic in &mut diagnostics {
        for target in &mut diagnostic.targets {
            if let Some(original) = original_blanks.get(target) {
                *target = original.clone();
            }
        }
    }
    Ok(GraphProjection {
        document: reader.project,
        graph: normalized,
        resources,
        diagnostics,
        control_diagnostics,
    })
}
