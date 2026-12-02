//! Translate editor function bindings into typed CDL, CXF and Modelica artifacts.
#![deny(missing_docs)]

use cdl_model::{
    Assignment, BlockClass, BlockKind, ClassId, Connection, Connector, DataType, Direction,
    Document, Endpoint, Instance, Meta, Units, Value,
};
use pid_model::{Diagnostic, ProjectDocument, Severity};
use serde::Serialize;
use ts_rs::TS;

/// Generated control artifacts for the supported supply-air temperature loop.
#[derive(Clone, Debug)]
pub struct ControlArtifacts {
    /// Typed composite and its elementary dependencies.
    pub document: Document,
    /// CXF JSON-LD serialization.
    pub cxf_json: String,
    /// Modelica source text.
    pub modelica: String,
    /// Mapping from source S223 property resources to executable CDL ports.
    pub bindings: Vec<PropertyBinding>,
}

/// One source property to generated control connector mapping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PropertyBinding {
    /// Source Function identifier, disambiguating multiple control loops.
    pub function_id: String,
    /// Exact root CDL connector name.
    pub cdl_port: String,
    /// Stable editor property identifier.
    pub property_id: String,
    /// Function connector key such as `u_m` or `y`.
    pub port_name: String,
    /// Input or output direction relative to the Function.
    pub direction: String,
}

fn diagnostic(code: &str, message: impl Into<String>, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        code: code.into(),
        severity: Severity::Error,
        message: message.into(),
        targets,
    }
}

fn graph_asks(graph: &s223_rdf::Graph, pattern: &str) -> bool {
    matches!(
        graph.query(&format!("ASK {{ {pattern} }}")),
        Ok(s223_rdf::QueryResults::Boolean(true))
    )
}

/// Build a typed CDL composite from S223 Functions and editor property bindings.
///
/// This first catalog supports only the app-local supply-air temperature controller mapped to
/// the published CDL `LimPID` behavior. Unsupported functions or missing bindings are errors.
pub fn generate(
    graph: &s223_rdf::Graph,
    project: &ProjectDocument,
) -> Result<ControlArtifacts, Vec<Diagnostic>> {
    let invalid = pid_model::validate(project)
        .into_iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Error)
        .collect::<Vec<_>>();
    if !invalid.is_empty() {
        return Err(invalid);
    }
    let definition = s223_model::control_catalog()
        .into_iter()
        .find(|entry| entry.class_iri == s223_model::SUPPLY_AIR_CONTROL)
        .expect("supported control registry");
    let functions = project
        .function_blocks
        .iter()
        .filter(|f| f.class_iri == "urn:ace:s223-cdl:SupplyAirTemperatureControl")
        .collect::<Vec<_>>();
    if functions.is_empty() {
        return Err(vec![diagnostic(
            "NoSupportedFunction",
            "Project has no supported supply-air temperature function",
            vec![],
        )]);
    }
    let mut diagnostics = Vec::new();
    let mut library = cxf::core_library();
    let aliases = cdl_blocks::legacy_catalog_classes(&library)
        .map_err(|e| vec![diagnostic("CdlCatalog", e.to_string(), vec![])])?;
    let pid_id: ClassId = definition.cdl_class_iri.as_str().into();
    let pid = aliases
        .into_iter()
        .find(|c| c.id == pid_id)
        .ok_or_else(|| {
            vec![diagnostic(
                "CdlCatalog",
                "Pinned CDL LimPID interface is unavailable",
                vec![],
            )]
        })?;
    library.classes.insert(pid.id.clone(), pid);
    let app_id: ClassId = definition.class_iri.as_str().into();
    let mut app_class = BlockClass::new(definition.class_iri.clone(), BlockKind::Composite);
    for spec in &definition.ports {
        let direction = match spec.direction {
            s223_model::ControlDirection::Input => Direction::Input,
            s223_model::ControlDirection::Output => Direction::Output,
        };
        let mut connector = Connector::new(&spec.name, direction, DataType::Real);
        connector.units = Units {
            unit: Some(spec.unit.clone()),
            quantity_kind: Some(spec.quantity_kind.clone()),
            ..Units::default()
        };
        if direction == Direction::Input {
            app_class.inputs.push(connector);
        } else {
            app_class.outputs.push(connector);
        }
    }
    let app_body = app_class.body.as_mut().expect("application composite body");
    let mut pid_instance = Instance::new("pid", pid_id.clone());
    pid_instance.assignments = vec![
        Assignment {
            name: "k".into(),
            value: Value::Real(0.5),
            meta: Meta::default(),
        },
        Assignment {
            name: "Ti".into(),
            value: Value::Real(60.0),
            meta: Meta::default(),
        },
        Assignment {
            name: "yMin".into(),
            value: Value::Real(0.0),
            meta: Meta::default(),
        },
        Assignment {
            name: "yMax".into(),
            value: Value::Real(1.0),
            meta: Meta::default(),
        },
        Assignment {
            name: "reverseActing".into(),
            value: Value::Boolean(false),
            meta: Meta::default(),
        },
    ];
    app_body.instances.push(pid_instance);
    for (port, input) in [("u_s", true), ("u_m", true), ("y", false)] {
        let endpoint = Endpoint::child("pid", port);
        let boundary = Endpoint::boundary(port);
        app_body.connections.push(Connection {
            a: if input {
                boundary.clone()
            } else {
                endpoint.clone()
            },
            b: if input { endpoint } else { boundary },
            meta: Meta::default(),
        });
    }
    library.classes.insert(app_id.clone(), app_class);
    let mut children = Vec::new();
    let mut wires = Vec::new();
    let mut bindings_out = Vec::new();
    for function in functions {
        let f_iri = format!("urn:pid:{}:entity:{}", project.project.id, function.id);
        let rdf_type = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
        let s223_function = "http://data.ashrae.org/standard223#Function";
        let function_type = format!("<{f_iri}> <{rdf_type}> <{s223_function}> .");
        let implementation = format!(
            "<{f_iri}> <urn:ace:s223-portal:implementationClass> <{}> .",
            function.class_iri
        );
        let host_iri = format!(
            "urn:pid:{}:entity:{}",
            project.project.id, function.equipment
        );
        let host = format!("<{f_iri}> <urn:ace:s223-portal:hostedBy> <{host_iri}> .");
        let conflicting_host = format!(
            "<{f_iri}> <urn:ace:s223-portal:hostedBy> ?host . FILTER(?host != <{host_iri}>)"
        );
        if !graph_asks(graph, &function_type)
            || !graph_asks(graph, &implementation)
            || !graph_asks(graph, &host)
            || graph_asks(graph, &conflicting_host)
        {
            diagnostics.push(diagnostic(
                "FunctionNotInGraph",
                "Controller identity, host, or implementation does not match compiled S223 Function",
                vec![function.id.clone()],
            ));
            continue;
        }
        let mut ports = std::collections::BTreeMap::new();
        for binding in &function.bindings {
            ports.insert(binding.port.as_str(), binding.property.as_str());
        }
        for port in ["u_s", "u_m", "y"] {
            if !ports.contains_key(port) {
                diagnostics.push(diagnostic(
                    "MissingFunctionBinding",
                    format!("Function requires {port} binding"),
                    vec![function.id.clone()],
                ));
            }
        }
        for binding in &function.bindings {
            let output = binding.port == "y";
            let direction = if output { "output" } else { "input" };
            let binding_iri = format!(
                "urn:pid:{}:binding:{}:{}",
                project.project.id, function.id, binding.port
            );
            let property_iri =
                format!("urn:pid:{}:entity:{}", project.project.id, binding.property);
            let binding_pattern = format!("<{f_iri}> <urn:ace:s223-portal:hasBinding> <{binding_iri}> . <{binding_iri}> <urn:ace:s223-portal:portName> \"{}\"; <urn:ace:s223-portal:direction> \"{direction}\"; <urn:ace:s223-portal:boundProperty> <{property_iri}> .", binding.port);
            let conflict_pattern = format!("<{f_iri}> <urn:ace:s223-portal:hasBinding> <{binding_iri}> . <{binding_iri}> <urn:ace:s223-portal:portName> ?port; <urn:ace:s223-portal:direction> ?direction; <urn:ace:s223-portal:boundProperty> ?property . FILTER(?port != \"{}\" || ?direction != \"{direction}\" || ?property != <{property_iri}>)", binding.port);
            let relation = if output { "hasOutput" } else { "hasInput" };
            let s223_pattern = format!(
                "<{f_iri}> <http://data.ashrae.org/standard223#{relation}> <{property_iri}> ."
            );
            if !graph_asks(graph, &binding_pattern)
                || graph_asks(graph, &conflict_pattern)
                || !graph_asks(graph, &s223_pattern)
            {
                diagnostics.push(diagnostic(
                    "FunctionBindingMismatch",
                    format!(
                        "Compiled graph binding for {} does not match editor property {}",
                        binding.port, binding.property
                    ),
                    vec![function.id.clone(), binding.property.clone()],
                ));
            }
            let property = project.properties.iter().find(|p| p.id == binding.property);
            let Some(spec) = definition
                .ports
                .iter()
                .find(|port| port.name == binding.port)
            else {
                diagnostics.push(diagnostic(
                    "UnsupportedFunctionPort",
                    "Connector is not in the authoritative control registry",
                    vec![function.id.clone(), binding.port.clone()],
                ));
                continue;
            };
            if let Some(target_template) = &spec.actuation_target_template {
                if let Some(property) = property {
                    let owner_iri =
                        format!("urn:pid:{}:entity:{}", project.project.id, property.owner);
                    let target_class = s223_model::equipment_catalog()
                        .into_iter()
                        .find(|item| &item.id == target_template)
                        .expect("supported actuator template")
                        .s223_class;
                    if !graph_asks(graph,&format!("<{owner_iri}> a <http://data.ashrae.org/standard223#{target_class}>; <http://data.ashrae.org/standard223#hasProperty> <{property_iri}>; <http://data.ashrae.org/standard223#actuatedByProperty> <{property_iri}> .")) {diagnostics.push(diagnostic("ActuationGraphMismatch","Command property must be graph-owned by its declared physical actuator",vec![property.id.clone(),property.owner.clone()]));}
                }
            }
            let (quantity, unit) = (spec.quantity_kind.as_str(), spec.unit.as_str());
            let unit_predicate = "http://qudt.org/schema/qudt/hasUnit";
            let quantity_predicate = "http://qudt.org/schema/qudt/hasQuantityKind";
            let expected_units = format!("<{property_iri}> <{unit_predicate}> <{unit}>; <{quantity_predicate}> <{quantity}> .");
            let conflict_units = format!("<{property_iri}> <{unit_predicate}> ?unit; <{quantity_predicate}> ?quantity . FILTER(?unit != <{unit}> || ?quantity != <{quantity}>)");
            if property.is_none_or(|p| p.unit != unit || p.quantity_kind != quantity)
                || !graph_asks(graph, &expected_units)
                || graph_asks(graph, &conflict_units)
            {
                diagnostics.push(diagnostic(
                    "UnsupportedFunctionUnits",
                    format!("{} requires {} in {}", binding.port, quantity, unit),
                    vec![binding.property.clone()],
                ));
            }
            bindings_out.push(PropertyBinding {
                function_id: function.id.clone(),
                cdl_port: format!(
                    "{}_{}",
                    s223_model::control_instance_name(&function.id),
                    binding.port
                ),
                property_id: binding.property.clone(),
                port_name: binding.port.clone(),
                direction: direction.into(),
            });
        }
        if diagnostics.iter().any(|d| d.targets.contains(&function.id)) {
            continue;
        }
        let instance_name = s223_model::control_instance_name(&function.id);
        children.push(Instance::new(&instance_name, app_id.clone()));
        for (port, input) in [("u_s", true), ("u_m", true), ("y", false)] {
            let endpoint = Endpoint::child(&instance_name, port);
            let boundary = Endpoint::boundary(format!("{}_{}", instance_name, port));
            wires.push(Connection {
                a: if input {
                    boundary.clone()
                } else {
                    endpoint.clone()
                },
                b: if input { endpoint } else { boundary },
                meta: Meta::default(),
            });
        }
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let mut root_class = BlockClass::new("urn:ace:s223-cdl:GeneratedControl", BlockKind::Composite);
    let body = root_class.body.as_mut().expect("composite body");
    for child in children {
        body.instances.push(child);
    }
    body.connections = wires;
    // Flatten root port declarations from generated child wiring.
    for connection in &body.connections {
        if connection.a.instance.is_none() {
            let name = connection.a.connector.clone();
            root_class
                .inputs
                .push(Connector::new(name, Direction::Input, DataType::Real));
        }
        if connection.b.instance.is_none() {
            let name = connection.b.connector.clone();
            root_class
                .outputs
                .push(Connector::new(name, Direction::Output, DataType::Real));
        }
    }
    library
        .classes
        .insert(root_class.id.clone(), root_class.clone());
    let document = Document {
        library,
        root: Instance::new("control", root_class.id),
    };
    let model_errors = cdl_model::validate(&document);
    if !model_errors.is_empty() {
        return Err(vec![diagnostic(
            "InvalidCdlDocument",
            format!("{model_errors:?}"),
            vec![],
        )]);
    }
    let cxf_json = cxf::to_json(&document)
        .map_err(|e| vec![diagnostic("CxfSerialization", format!("{e:?}"), vec![])])?;
    let modelica = cdl_modelica::to_modelica(&document)
        .map_err(|e| vec![diagnostic("ModelicaLowering", e.0, vec![])])?;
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

#[cfg(test)]
mod tests;
