use super::{
    diagnostic, graph_asks, Assignment, BlockClass, BlockKind, Connection, ControlArtifacts,
    DataType, Diagnostic, Direction, Document, Endpoint, Instance, Meta, ProjectDocument,
    PropertyBinding, TS,
};
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn generate(
    graph: &s223_rdf::Graph,
    project: &ProjectDocument,
    exports: bool,
) -> Result<ControlArtifacts, Vec<Diagnostic>> {
    let library = if project
        .function_blocks
        .iter()
        .any(|f| f.class_iri == s223_model::SUPPLY_AIR_CONTROL)
    {
        super::factory::library()?
    } else {
        cxf::core_library()
    };
    let graph = graph
        .application_union()
        .map_err(|e| vec![diagnostic("ControlMetadata", e.to_string(), vec![])])?;
    let mut library = library;
    let mut root = BlockClass::new("urn:ace:s223-cdl:GeneratedControl", BlockKind::Composite);
    let mut children = vec![];
    let mut connections = vec![];
    let mut bindings = vec![];
    let mut linked = BTreeSet::new();
    let mut produced = BTreeMap::<String, (String, String)>::new();
    for f in &project.function_blocks {
        let class = library.classes.get(f.class_iri.as_str()).ok_or_else(|| {
            vec![diagnostic(
                "UnknownCdlClass",
                "Class is absent from the pinned core/application library",
                vec![f.id.clone()],
            )]
        })?;
        let fi = pid_model::resource_iri(project, &f.id);
        if !graph_asks(
            &graph,
            &format!(
                "<{fi}> a <{}Function>; <{}implementationClass> <{}>",
                s223_rdf::S223_NS,
                pid_model::APP_NS,
                f.class_iri
            ),
        ) && !graph_asks(
            &graph,
            &format!(
                "<{fi}> a <{}Function>, <{}>",
                s223_rdf::S223_NS,
                f.class_iri
            ),
        ) {
            return Err(vec![diagnostic(
                "FunctionNotInGraph",
                "Function implementation disagrees with graph",
                vec![f.id.clone()],
            )]);
        }
        super::graph_coherence::function(&graph, project, f)?;
        let mut child = Instance::new(s223_model::control_instance_name(&f.id), class.id.clone());
        for (name, value) in &super::model_values::assignments(project, f)? {
            if !super::generic_ports::literal(value) {
                return Err(vec![diagnostic(
                    "UnsupportedControlParameter",
                    "Execution requires finite typed literal parameter values without authored expressions",
                    vec![f.id.clone(), name.clone()],
                )]);
            }
            child.assignments.push(Assignment {
                name: name.clone(),
                value: value.to_cdl(),
                meta: Meta::default(),
            });
        }
        for binding in &f.bindings {
            let port = super::generic_ports::connector(f, class, &binding.port)?;
            let p = project
                .properties
                .iter()
                .find(|p| p.id == binding.property)
                .ok_or_else(|| {
                    vec![diagnostic(
                        "MissingControlProperty",
                        "Binding Property is absent",
                        vec![binding.property.clone()],
                    )]
                })?;
            let output = port.direction == Direction::Output;
            super::graph_coherence::binding(&graph, project, f, binding, p, output)?;
            let relation = if output { "hasOutput" } else { "hasInput" };
            let pi = pid_model::resource_iri(project, &p.id);
            if !graph_asks(
                &graph,
                &format!("<{fi}> <{}{relation}> <{pi}>", s223_rdf::S223_NS),
            ) {
                return Err(vec![diagnostic(
                    "FunctionBindingMismatch",
                    "Bound Property missing from Function graph",
                    vec![f.id.clone(), p.id.clone()],
                )]);
            }
            let valid = match &port.data_type {
                DataType::Boolean => p
                    .enumeration_kind
                    .as_deref()
                    .is_some_and(s223_model::is_boolean_enumeration_kind),
                DataType::Real | DataType::Integer => p.enumeration_kind.is_none(),
                _ => false,
            };
            if !valid
                || port
                    .units
                    .unit
                    .as_ref()
                    .is_some_and(|unit| s223_model::control_qudt_iri(unit) != p.unit)
                || port
                    .units
                    .quantity_kind
                    .as_ref()
                    .is_some_and(|kind| s223_model::control_qudt_iri(kind) != p.quantity_kind)
            {
                return Err(vec![diagnostic(
                    "ControlPropertyTypeMismatch",
                    "Property must satisfy actual registry type and constrained units",
                    vec![f.id.clone(), p.id.clone()],
                )]);
            }
            if output
                && produced
                    .insert(p.id.clone(), (f.id.clone(), port.name.clone()))
                    .is_some()
            {
                return Err(vec![diagnostic(
                    "MultipleControlProducers",
                    "A Property must have one producing Function output",
                    vec![p.id.clone()],
                )]);
            }
        }
        children.push(child);
    }
    for wire in project.function_wires.iter().flatten() {
        let signal = pid_model::control_signal_iri(project, wire);
        let from = pid_model::resource_iri(project, &wire.from.function_id);
        let to = pid_model::resource_iri(project, &wire.to.function_id);
        if !graph_asks(
            &graph,
            &format!(
                "<{from}> <{}hasOutput> <{signal}>. <{to}> <{}hasInput> <{signal}>",
                s223_rdf::S223_NS,
                s223_rdf::S223_NS
            ),
        ) {
            return Err(vec![diagnostic(
                "ControlWireGraphMismatch",
                "Wire does not carry one shared graph Property",
                vec![wire.id.clone()],
            )]);
        }
        linked.insert((wire.to.function_id.clone(), wire.to.port.clone()));
        for (endpoint, direction) in [
            (&wire.from, "internal-output"),
            (&wire.to, "internal-input"),
        ] {
            let cdl_port = format!(
                "{}.{}",
                s223_model::control_instance_name(&endpoint.function_id),
                endpoint.port
            );
            if !bindings.iter().any(|b: &PropertyBinding| {
                b.function_id == endpoint.function_id
                    && b.port_name == endpoint.port
                    && b.direction == direction
                    && b.property_id == signal
            }) {
                bindings.push(PropertyBinding {
                    function_id: endpoint.function_id.clone(),
                    cdl_port,
                    property_id: signal.clone(),
                    port_name: endpoint.port.clone(),
                    direction: direction.into(),
                });
            }
        }
        connections.push(Connection {
            a: Endpoint::child(
                s223_model::control_instance_name(&wire.from.function_id),
                &wire.from.port,
            ),
            b: Endpoint::child(
                s223_model::control_instance_name(&wire.to.function_id),
                &wire.to.port,
            ),
            meta: Meta::default(),
        });
    }
    for f in &project.function_blocks {
        let class = &library.classes[f.class_iri.as_str()];
        let instance = s223_model::control_instance_name(&f.id);
        for binding in &f.bindings {
            let port = super::generic_ports::connector(f, class, &binding.port)?;
            let output = port.direction == Direction::Output;
            if !output {
                if let Some((producer, port)) = produced.get(&binding.property) {
                    if !linked.insert((f.id.clone(), binding.port.clone())) {
                        return Err(vec![diagnostic(
                            "MultipleControlDrivers",
                            "Input has both a wire and a producing Property",
                            vec![f.id.clone(), binding.port.clone()],
                        )]);
                    }
                    // A shared Property creates a real internal connection even
                    // when no authored FunctionWire record was needed.
                    for (function_id, port_name, direction) in [
                        (producer.as_str(), port.as_str(), "internal-output"),
                        (f.id.as_str(), binding.port.as_str(), "internal-input"),
                    ] {
                        if !bindings.iter().any(|b: &PropertyBinding| {
                            b.function_id == function_id
                                && b.port_name == port_name
                                && b.direction == direction
                                && b.property_id == binding.property
                        }) {
                            bindings.push(PropertyBinding {
                                function_id: function_id.into(),
                                cdl_port: format!(
                                    "{}.{}",
                                    s223_model::control_instance_name(function_id),
                                    port_name
                                ),
                                property_id: binding.property.clone(),
                                port_name: port_name.into(),
                                direction: direction.into(),
                            });
                        }
                    }
                    connections.push(Connection {
                        a: Endpoint::child(s223_model::control_instance_name(producer), port),
                        b: Endpoint::child(&instance, &binding.port),
                        meta: Meta::default(),
                    });
                    continue;
                }
            }
            let boundary_name = super::generic_ports::boundary_name(&instance, &port.name);
            let mut boundary = port.clone();
            boundary.name = boundary_name.clone();
            let property = project
                .properties
                .iter()
                .find(|p| p.id == binding.property)
                .unwrap();
            boundary.meta.label = Some(property.name.clone());
            boundary.meta.description = Some(format!(
                "S223 Property {}",
                pid_model::resource_iri(project, &property.id)
            ));
            if boundary.units.unit.is_none() && !property.unit.is_empty() {
                boundary.units.unit = Some(property.unit.clone());
            }
            if boundary.units.quantity_kind.is_none() && !property.quantity_kind.is_empty() {
                boundary.units.quantity_kind = Some(property.quantity_kind.clone());
            }
            let child = Endpoint::child(&instance, &port.name);
            let outside = Endpoint::boundary(&boundary_name);
            if output {
                root.outputs.push(boundary);
                connections.push(Connection {
                    a: child,
                    b: outside,
                    meta: Meta::default(),
                });
            } else {
                root.inputs.push(boundary);
                connections.push(Connection {
                    a: outside,
                    b: child,
                    meta: Meta::default(),
                });
            }
            bindings.push(PropertyBinding {
                function_id: f.id.clone(),
                cdl_port: boundary_name,
                property_id: binding.property.clone(),
                port_name: port.name.clone(),
                direction: if output { "output" } else { "input" }.into(),
            });
        }
    }
    let body = root.body.as_mut().unwrap();
    body.instances = children;
    body.connections = connections;
    library.classes.insert(root.id.clone(), root.clone());
    super::finish::artifacts(
        Document {
            library,
            root: Instance::new("control", root.id),
        },
        bindings,
        exports,
    )
}
