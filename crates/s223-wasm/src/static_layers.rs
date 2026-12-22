//! Bounded exact-input caches for static model projections, independent of run context.
use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::{Graph, RdfTerm};
use std::cell::RefCell;
use std::collections::{BTreeSet, VecDeque};
const LIMIT: usize = 4;
const APP: &str = pid_model::APP_NS;
const S231: &str = "http://data.ashrae.org/S231#";
const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
type Cached<T> = VecDeque<([u8; 32], Result<T, Vec<Diagnostic>>)>;
thread_local! {
    static BRICK: RefCell<Cached<brick_view::BrickArtifact>> = const {RefCell::new(VecDeque::new())};
    static SCENE: RefCell<Cached<s223_graphics::Scene>> = const {RefCell::new(VecDeque::new())};
    static FDD: RefCell<Cached<s223_fdd::RuleSet>> = const {RefCell::new(VecDeque::new())};
    static EVALUATIONS: RefCell<[u64;3]> = const {RefCell::new([0;3])};
}
/// Static projection results; control generation always reads the current full graph separately.
pub(crate) struct StaticLayers {
    pub brick: Option<brick_view::BrickArtifact>,
    pub scene: Option<s223_graphics::Scene>,
    pub svg: Option<String>,
    pub fdd: Option<s223_fdd::RuleSet>,
    pub diagnostics: Vec<Diagnostic>,
}
fn failure(error: impl ToString) -> Diagnostic {
    Diagnostic {
        layer: None,
        code: "StaticProjectionInput".into(),
        severity: Severity::Error,
        message: error.to_string(),
        targets: vec![],
    }
}
fn context_error(error: Diagnostic) -> StaticLayers {
    StaticLayers {
        brick: None,
        scene: None,
        svg: None,
        fdd: None,
        diagnostics: vec![error],
    }
}
/// Full sorted RDF 1.1 quad terms are the key, not a digest or normalized literal
/// value. Scoped blank-node identifiers stay in the key: this conservatively
/// misses across renamed scopes rather than returning stale source provenance.
fn exact_key(graph: &Graph) -> Result<[u8; 32], Diagnostic> {
    graph.store().fingerprint().map_err(failure)
}
fn cached<T: Clone + 'static>(
    cache: &'static std::thread::LocalKey<RefCell<Cached<T>>>,
    key: [u8; 32],
    index: usize,
    generate: impl FnOnce() -> Result<T, Vec<Diagnostic>>,
) -> Result<T, Vec<Diagnostic>> {
    if let Some(found) = cache.with(|cache| {
        cache
            .borrow()
            .iter()
            .find(|(old, _)| old == &key)
            .map(|(_, value)| value.clone())
    }) {
        return found;
    }
    let value = generate();
    EVALUATIONS.with(|count| count.borrow_mut()[index] += 1);
    cache.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.push_back((key, value.clone()));
        while cache.len() > LIMIT {
            cache.pop_front();
        }
    });
    value
}
fn parameter_subjects(graph: &Graph) -> Result<BTreeSet<String>, Diagnostic> {
    let quads = graph
        .store()
        .iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(failure)?;
    let mut subjects = BTreeSet::new();
    for quad in &quads {
        if quad.predicate.as_str() == format!("{S231}hasParameter") {
            subjects.insert(quad.object.to_string());
        }
        if quad.predicate.as_str() == TYPE
            && matches!(&quad.object,RdfTerm::NamedNode(class) if class.as_str()==format!("{S231}Parameter"))
        {
            subjects.insert(quad.subject.to_string());
        }
    }
    loop {
        let previous = subjects.len();
        for quad in &quads {
            if subjects.contains(&quad.subject.to_string())
                && matches!(
                    quad.predicate.as_str(),
                    "http://data.ashrae.org/S231#value"
                        | "http://www.w3.org/1999/02/22-rdf-syntax-ns#first"
                        | "http://www.w3.org/1999/02/22-rdf-syntax-ns#rest"
                )
                && matches!(&quad.object, RdfTerm::NamedNode(_) | RdfTerm::BlankNode(_))
            {
                subjects.insert(quad.object.to_string());
            }
        }
        if previous == subjects.len() {
            return Ok(subjects);
        }
    }
}
fn keys(graph: &Graph) -> Result<[[u8; 32]; 3], Diagnostic> {
    let pure = crate::prepared_model::pure(graph)?;
    let brick = pure.clone();
    let scene = pure.clone();
    let fdd = pure;
    let parameters = parameter_subjects(graph)?;
    let mut wrappers = BTreeSet::new();
    for quad in graph.store().iter().filter_map(Result::ok) {
        if quad.predicate.as_str() == TYPE
            && matches!(&quad.object,RdfTerm::NamedNode(class) if class.as_str()==format!("{APP}BrickPresentationGroup") || pid_model::brick_groups::brick_container_class(class.as_str()))
        {
            wrappers.insert(quad.subject.to_string());
        }
    }
    for quad in graph
        .store()
        .iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(failure)?
    {
        let predicate = quad.predicate.as_str();
        let object_type = if predicate == TYPE {
            match &quad.object {
                RdfTerm::NamedNode(class) => class.as_str(),
                _ => "",
            }
        } else {
            ""
        };
        let private = predicate.strip_prefix(APP);
        let shared_presentation = matches!(
            private,
            Some("projectRoot" | "assemblyEquipment" | "hostedBy")
        );
        let brick_context = wrappers.contains(&quad.subject.to_string())
            || predicate.starts_with(brick_view::BRICK_NS)
            || predicate.starts_with(brick_view::REC_NS)
            || object_type.starts_with(brick_view::BRICK_NS)
            || object_type.starts_with(brick_view::REC_NS)
            || matches!(private, Some("authoredBrickClass"));
        if shared_presentation || brick_context {
            brick.insert(quad.clone()).map_err(failure)?;
        }
        let control_structure = !parameters.contains(&quad.subject.to_string())
            && (predicate.starts_with(S231) && predicate != format!("{S231}hasParameter")
                || object_type.starts_with(S231)
                || matches!(
                    private,
                    Some(
                        "implementationClass"
                            | "hasBinding"
                            | "boundProperty"
                            | "observedProperty"
                            | "outputProperty"
                            | "sensorEquipment"
                            | "portName"
                            | "generatedControlSignal"
                            | "generatedProperty"
                            | "fromFunction"
                            | "fromPort"
                            | "toFunction"
                            | "toPort"
                            | "wireId"
                    )
                )
                || predicate == "http://www.w3.org/1999/02/22-rdf-syntax-ns#value");
        if shared_presentation || control_structure {
            scene.insert(quad.clone()).map_err(failure)?;
        }
        // Shared design-value/sequence-role associations change analytics
        // binding, while numeric S231 parameter edits do not. Keep their exact
        // RDF terms in this layer's key without rerunning ontology inference.
        if shared_presentation
            || matches!(
                private,
                Some("parameterFor" | "runtimeParameterFor" | "runtimeParameterOwner")
            )
        {
            fdd.insert(quad).map_err(failure)?;
        }
    }
    Ok([exact_key(&brick)?, exact_key(&scene)?, exact_key(&fdd)?])
}
fn take<T>(value: Result<T, Vec<Diagnostic>>, diagnostics: &mut Vec<Diagnostic>) -> Option<T> {
    match value {
        Ok(value) => Some(value),
        Err(mut errors) => {
            diagnostics.append(&mut errors);
            None
        }
    }
}
/// Generate static layers from actual RDF. The P&ID generator deliberately ignores
/// editor layout hints; no source document or old parameter snapshot is cached.
pub(crate) fn generate(graph: &Graph, hints: Option<&ProjectDocument>) -> StaticLayers {
    generate_selected(graph, hints, true, true, true)
}
/// Evaluate only requested consumers; key construction does not execute a projector.
pub(crate) fn generate_selected(
    graph: &Graph,
    hints: Option<&ProjectDocument>,
    want_brick: bool,
    want_scene: bool,
    want_fdd: bool,
) -> StaticLayers {
    selected_mode(graph, hints, want_brick, want_scene, want_fdd, true)
}
pub(crate) fn selected_mode(
    graph: &Graph,
    hints: Option<&ProjectDocument>,
    want_brick: bool,
    want_scene: bool,
    want_fdd: bool,
    render: bool,
) -> StaticLayers {
    let [brick_key, scene_key, fdd_key] = match keys(graph) {
        Ok(keys) => keys,
        Err(error) => return context_error(error),
    };
    let mut diagnostics = vec![];
    let brick = if want_brick {
        take(
            cached(&BRICK, brick_key, 0, || brick_view::generate_graph(graph)),
            &mut diagnostics,
        )
    } else {
        None
    };
    let scene = if want_scene {
        take(
            cached(&SCENE, scene_key, 1, || {
                s223_graphics::generate_graph(graph, hints)
            }),
            &mut diagnostics,
        )
    } else {
        None
    };
    let svg = if render {
        scene.as_ref().map(s223_graphics::to_svg)
    } else {
        None
    };
    let fdd = if want_fdd {
        take(
            cached(&FDD, fdd_key, 2, || s223_fdd::generate_graph(graph)),
            &mut diagnostics,
        )
    } else {
        None
    };
    StaticLayers {
        brick,
        scene,
        svg,
        fdd,
        diagnostics,
    }
}
#[cfg(test)]
pub(crate) fn evaluations() -> [u64; 3] {
    EVALUATIONS.with(|count| *count.borrow())
}
#[cfg(test)]
pub(crate) fn clear() {
    BRICK.with(|cache| cache.borrow_mut().clear());
    SCENE.with(|cache| cache.borrow_mut().clear());
    FDD.with(|cache| cache.borrow_mut().clear());
    EVALUATIONS.with(|count| *count.borrow_mut() = [0; 3]);
}
#[cfg(test)]
#[path = "static_layers_tests.rs"]
mod tests;
