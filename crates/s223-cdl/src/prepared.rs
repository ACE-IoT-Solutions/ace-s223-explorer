use super::{diagnostic, generate, Diagnostic, ProjectDocument, PropertyBinding};
/// One independent execution session built from the actual exported/read CXF graph.
/// Native plant adapters reuse its state rather than generating a second controller model.
pub struct PreparedControls {
    /// Authoritative external semantic Property-to-root-port bindings.
    pub bindings: Vec<PropertyBinding>,
    /// Immutable published executor program (including array handles and event alignment).
    pub program: cdl_exec::Program,
    /// Independent initialized execution state for thermal/control stepping.
    pub state: cdl_exec::State,
}
/// Generate the control graph, read exported CXF through the published reader, require exact
/// typed graph identity and compile that parsed document using the published registry.
pub fn prepare_controls(
    graph: &s223_rdf::Graph,
    project: &ProjectDocument,
) -> Result<PreparedControls, Vec<Diagnostic>> {
    let artifacts = generate(graph, project)?;
    let document = cxf::from_json(&artifacts.cxf_json, s223_model::control_library())
        .map_err(|error| vec![diagnostic("ControlCxfRead", format!("{error:?}"), vec![])])?;
    if document != artifacts.document {
        return Err(vec![diagnostic(
            "ControlGraphDivergence",
            "Exported CXF changed the executed typed graph",
            vec![],
        )]);
    }
    let program = cdl_exec::Program::compile(
        &document,
        &cdl_blocks::Registry::new(document.library.clone()),
    )
    .map_err(|error| vec![diagnostic("ControlCompile", error.to_string(), vec![])])?;
    let state = program.instantiate();
    Ok(PreparedControls {
        bindings: artifacts
            .bindings
            .into_iter()
            .filter(|b| !b.direction.starts_with("internal-"))
            .collect(),
        program,
        state,
    })
}
