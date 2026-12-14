//! Reject contradictory graph facts rather than choosing one value arbitrarily.
use super::*;

pub(super) fn function(
    graph: &s223_rdf::Graph,
    project: &ProjectDocument,
    function: &pid_model::FunctionBlock,
) -> Result<(), Vec<Diagnostic>> {
    let iri = pid_model::resource_iri(project, &function.id);
    let host = pid_model::resource_iri(project, &function.equipment);
    let ns = s223_rdf::S223_NS;
    let app = pid_model::APP_NS;
    // A standards-only logical System groups interface Properties; it is not
    // Equipment and must not acquire an invented executes assertion. Accept only
    // the same unique explicit interface owner selected by graph projection.
    let present = format!(
        "{{ <{host}> <{ns}executes> <{iri}> }} UNION {{ <{iri}> <{app}hostedBy> <{host}> }} UNION {{ <{host}> a <{ns}System>; <{ns}hasProperty> ?interface . <{iri}> (<{ns}hasInput>|<{ns}hasOutput>) ?interface . FILTER NOT EXISTS {{ ?other a <{ns}System>; <{ns}hasProperty> ?otherInterface . <{iri}> (<{ns}hasInput>|<{ns}hasOutput>) ?otherInterface . FILTER(?other != <{host}>) }} }}"
    );
    let conflict = format!("{{ <{iri}> <{app}hostedBy> ?host }} UNION {{ ?host <{ns}executes> <{iri}> }} FILTER(?host != <{host}>)");
    let implementation_conflict = format!(
        "<{iri}> <{app}implementationClass> ?class FILTER(?class != <{}>)",
        function.class_iri
    );
    if !graph_asks(graph, &present)
        || graph_asks(graph, &conflict)
        || graph_asks(graph, &implementation_conflict)
    {
        return Err(vec![diagnostic(
            "FunctionNotInGraph",
            "Function host or implementation conflicts with its graph facts",
            vec![function.id.clone()],
        )]);
    }
    Ok(())
}

pub(super) fn binding(
    graph: &s223_rdf::Graph,
    project: &ProjectDocument,
    function: &pid_model::FunctionBlock,
    binding: &pid_model::Binding,
    property: &pid_model::Property,
    output: bool,
) -> Result<(), Vec<Diagnostic>> {
    let fi = pid_model::resource_iri(project, &function.id);
    let pi = pid_model::resource_iri(project, &property.id);
    let app = pid_model::APP_NS;
    let key = if binding.port.contains('[') {
        s223_model::control_instance_name(&binding.port)
    } else {
        binding.port.clone()
    };
    let descriptor = format!(
        "urn:pid:{}:binding:{}:{key}",
        project.project.id, function.id
    );
    let port = serde_json::to_string(&binding.port).expect("String serialization");
    let direction = if output { "output" } else { "input" };
    // Application descriptors are optional in standards-only imports. If retained,
    // every supplied value must agree with the semantic binding.
    let conflict = format!("{{ <{descriptor}> <{app}portName> ?value FILTER(?value != {port}) }} UNION {{ <{descriptor}> <{app}direction> ?value FILTER(?value != \"{direction}\") }} UNION {{ <{descriptor}> <{app}boundProperty> ?value FILTER(?value != <{pi}>) }}");
    if graph_asks(graph, &conflict) {
        return Err(vec![diagnostic(
            "FunctionBindingMismatch",
            "Retained binding metadata conflicts with its semantic Property or connector",
            vec![function.id.clone(), property.id.clone()],
        )]);
    }
    for (predicate, expected) in [
        ("hasUnit", property.unit.as_str()),
        ("hasQuantityKind", property.quantity_kind.as_str()),
    ] {
        let predicate = format!("http://qudt.org/schema/qudt/{predicate}");
        let exists = graph_asks(graph, &format!("<{pi}> <{predicate}> ?value"));
        let agrees = !expected.is_empty()
            && graph_asks(graph, &format!("<{pi}> <{predicate}> <{expected}>"))
            && !graph_asks(
                graph,
                &format!("<{pi}> <{predicate}> ?value FILTER(?value != <{expected}>)"),
            );
        if exists != !expected.is_empty() || exists && !agrees {
            return Err(vec![diagnostic(
                "UnsupportedFunctionUnits",
                "Property unit and quantity facts must be unique and match the executable interface",
                vec![property.id.clone()],
            )]);
        }
    }
    Ok(())
}
