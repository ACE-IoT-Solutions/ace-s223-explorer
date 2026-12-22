use super::{diagnostic, ControlArtifacts, Diagnostic, Document, Endpoint, PropertyBinding, TS};
pub(super) fn artifacts(
    mut document: Document,
    bindings_out: Vec<PropertyBinding>,
    exports: bool,
) -> Result<ControlArtifacts, Vec<Diagnostic>> {
    super::si_boundary::normalize(&mut document)?;
    // CXF/RDF connection statements are unordered. Match the published reader's
    // endpoint ordering so round trips retain identical typed graphs; parameter/array element order is never changed.
    let endpoint = |e: &Endpoint| {
        e.instance.as_ref().map_or_else(
            || e.connector.clone(),
            |i| format!("instance.{i}.{}", e.connector),
        )
    };
    for class in document.library.classes.values_mut() {
        if let Some(body) = &mut class.body {
            body.connections
                .sort_by_key(|wire| (endpoint(&wire.a), endpoint(&wire.b)));
            body.instances.sort_by(|a, b| a.name.cmp(&b.name));
            class.inputs.sort_by(|a, b| a.name.cmp(&b.name));
            class.outputs.sort_by(|a, b| a.name.cmp(&b.name));
        }
    }
    let model_errors = cdl_model::validate(&document);
    if !model_errors.is_empty() {
        return Err(vec![diagnostic(
            "InvalidCdlDocument",
            format!("{model_errors:?}"),
            vec![],
        )]);
    }
    let cxf_json = if exports {
        cxf::to_json(&document)
            .map_err(|e| vec![diagnostic("CxfSerialization", format!("{e:?}"), vec![])])?
    } else {
        String::new()
    };
    let modelica = if exports {
        cdl_modelica::to_modelica(&document)
            .map_err(|e| vec![diagnostic("ModelicaLowering", e.0, vec![])])?
    } else {
        String::new()
    };
    // Compile against the published executor registry to ensure every emitted class is executable.
    let registry = cdl_blocks::Registry::new(document.library.clone());
    cdl_exec::Program::compile(&document, &registry)
        .map_err(|e| vec![diagnostic("CdlCompile", e.to_string(), vec![])])?;
    Ok(ControlArtifacts {
        document,
        cxf_json,
        modelica,
        bindings: bindings_out,
    })
}
