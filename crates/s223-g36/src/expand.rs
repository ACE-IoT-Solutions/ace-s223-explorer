//! Mechanical composite expansion into the same elementary S223 Function/wire representation as authored control.
use cdl_model::{BlockKind, DataType, Direction, Document, Endpoint};
use pid_model::{Binding, ControlEndpoint, FunctionBlock, FunctionWire, Property};
use std::collections::{BTreeMap, BTreeSet};
/// One source-root expansion, retaining exact source connector mappings.
pub struct ExpandedSequence {
    /// Elementary Functions with exact imported parameter values.
    pub functions: Vec<FunctionBlock>,
    /// Actual informational connections, including fan-out.
    pub wires: Vec<FunctionWire>,
    /// Newly required semantic output Properties.
    pub properties: Vec<Property>,
    /// Root source connector to exact project Property identifier.
    pub boundary_properties: BTreeMap<String, String>,
    /// Original hierarchical connector path to its actual elementary producer.
    pub source_signals: BTreeMap<String, ControlEndpoint>,
}
pub(super) fn output_property(
    id: &str,
    owner: &str,
    port: &cdl_model::Connector,
) -> Result<Property, String> {
    let boolean = port.data_type == DataType::Boolean;
    serde_json::from_value(serde_json::json!({"id":id,"owner":owner,"name":port.meta.label.clone().unwrap_or_else(||port.name.clone()),"quantityKind":if boolean{""}else{port.units.quantity_kind.as_deref().unwrap_or("http://qudt.org/vocab/quantitykind/Dimensionless")},"unit":if boolean{""}else{port.units.unit.as_deref().unwrap_or("http://qudt.org/vocab/unit/UNITLESS")},"enumerationKind":if boolean{Some("Binary-Logical")}else{None},"enumerationValue":null,"value":null,"behavior":"value"})).map_err(|e|e.to_string())
}
fn root(parents: &mut BTreeMap<String, String>, key: &str) -> String {
    let parent = parents
        .entry(key.into())
        .or_insert_with(|| key.into())
        .clone();
    if parent == key {
        return parent;
    }
    let result = root(parents, &parent);
    parents.insert(key.into(), result.clone());
    result
}
fn key(path: &str, end: &Endpoint) -> String {
    match &end.instance {
        Some(child) => format!("{path}.{child}.{}", end.connector),
        None => format!("{path}.{}", end.connector),
    }
}
/// Expand connections through every composite boundary without synthesizing control logic.
/// Root input bindings and existing actuator outputs use actual model Properties.
pub fn expand_document(
    document: &Document,
    namespace: &str,
    host: &str,
    owner: &str,
    boundaries: &BTreeMap<String, String>,
) -> Result<ExpandedSequence, String> {
    let flat = document
        .instances()
        .map_err(|e| format!("Imported composite traversal: {e:?}"))?;
    let mut parents = BTreeMap::new();
    for item in &flat {
        let path = item.path.to_string();
        for port in item.class.inputs.iter().chain(&item.class.outputs) {
            let k = format!("{path}.{}", port.name);
            parents.insert(k.clone(), k);
        }
    }
    for item in &flat {
        if let Some(body) = &item.class.body {
            for edge in &body.connections {
                let a = key(&item.path.to_string(), &edge.a);
                let b = key(&item.path.to_string(), &edge.b);
                let ra = root(&mut parents, &a);
                let rb = root(&mut parents, &b);
                parents.insert(rb, ra);
            }
        }
    }
    let mut groups = BTreeMap::<String, Vec<(String, String, Direction)>>::new();
    let mut functions = Vec::new();
    let mut ids = BTreeMap::new();
    for item in &flat {
        if item.class.kind == BlockKind::Composite {
            continue;
        }
        let path = item.path.to_string();
        let relative = path
            .strip_prefix(&(document.root.name.clone() + "."))
            .unwrap_or(&path);
        let id = format!("{namespace}.{relative}");
        ids.insert(path.clone(), id.clone());
        let parameters = item
            .instance
            .assignments
            .iter()
            .map(|a| (a.name.clone(), s223_model::ControlValue::from_cdl(&a.value)))
            .collect::<BTreeMap<_, _>>();
        functions.push(FunctionBlock {
            id: id.clone(),
            equipment: host.into(),
            class_iri: item.class.id.0.clone(),
            bindings: Vec::new(),
            parameters: (!parameters.is_empty()).then_some(parameters),
            layout: None,
        });
        for port in item.class.inputs.iter().chain(&item.class.outputs) {
            let k = format!("{path}.{}", port.name);
            let r = root(&mut parents, &k);
            groups
                .entry(r)
                .or_default()
                .push((id.clone(), port.name.clone(), port.direction));
        }
    }
    let drivers = groups
        .iter()
        .filter_map(|(group, ports)| {
            let outputs = ports
                .iter()
                .filter(|(_, _, direction)| *direction == Direction::Output)
                .collect::<Vec<_>>();
            (outputs.len() == 1).then(|| {
                (
                    group.clone(),
                    ControlEndpoint {
                        function_id: outputs[0].0.clone(),
                        port: outputs[0].1.clone(),
                    },
                )
            })
        })
        .collect::<BTreeMap<_, _>>();
    let mut source_signals = BTreeMap::new();
    for path in parents.clone().keys() {
        let group = root(&mut parents, path);
        if let Some(endpoint) = drivers.get(&group) {
            source_signals.insert(path.clone(), endpoint.clone());
        }
    }
    let root_class = &document.library.classes[&document.root.class];
    let mut resolved = BTreeMap::new();
    let mut properties = Vec::new();
    let mut group_properties = BTreeMap::<String, String>::new();
    for port in root_class.inputs.iter().chain(&root_class.outputs) {
        let property = if let Some(id) = boundaries.get(&port.name) {
            id.clone()
        } else if port.direction == Direction::Output {
            let id = format!("{namespace}.output.{}", port.name);
            properties.push(output_property(&id, owner, port)?);
            id
        } else {
            return Err(format!(
                "Source input {} has no model Property binding",
                port.name
            ));
        };
        let r = root(
            &mut parents,
            &format!("{}.{}", document.root.name, port.name),
        );
        if let Some(old) = group_properties.insert(r, property.clone()) {
            if old != property {
                return Err(format!(
                    "Source alias has conflicting model Properties: {old} / {property}"
                ));
            }
        }
        resolved.insert(port.name.clone(), property);
    }
    let mut wires = Vec::new();
    for (group, ports) in groups {
        let outputs: Vec<_> = ports
            .iter()
            .filter(|(_, _, d)| *d == Direction::Output)
            .collect();
        let inputs: Vec<_> = ports
            .iter()
            .filter(|(_, _, d)| *d == Direction::Input)
            .collect();
        // Imported source blocks may have deliberately unused outputs. Retain
        // their actual signal as a derived Property so the S223 Function still
        // has a semantic output even when no downstream block consumes it.
        if inputs.is_empty() && !group_properties.contains_key(&group) {
            if let Some((function_id, port_name, _)) = outputs.first() {
                let function = functions.iter().find(|f| f.id == *function_id).unwrap();
                let port = document.library.classes[function.class_iri.as_str()]
                    .outputs
                    .iter()
                    .find(|p| p.name == *port_name)
                    .ok_or("Imported output declaration absent")?;
                let id = format!("{function_id}.unconsumed-output.{port_name}");
                properties.push(output_property(&id, owner, port)?);
                group_properties.insert(group.clone(), id);
            }
        }
        let property = group_properties.get(&group);
        if outputs.len() > 1 {
            return Err(format!(
                "Imported signal has multiple elementary drivers: {group}"
            ));
        }
        if let Some(source) = outputs.first() {
            if let Some(property) = property {
                functions
                    .iter_mut()
                    .find(|f| f.id == source.0)
                    .unwrap()
                    .bindings
                    .push(Binding {
                        port: source.1.clone(),
                        property: property.clone(),
                    });
            }
            for target in inputs {
                wires.push(FunctionWire {
                    id: format!("{namespace}.wire.{}", wires.len()),
                    from: ControlEndpoint {
                        function_id: source.0.clone(),
                        port: source.1.clone(),
                    },
                    to: ControlEndpoint {
                        function_id: target.0.clone(),
                        port: target.1.clone(),
                    },
                    property: property.cloned(),
                });
            }
        } else {
            let property = property
                .ok_or_else(|| format!("Imported signal has no driver or model input: {group}"))?;
            for target in inputs {
                functions
                    .iter_mut()
                    .find(|f| f.id == target.0)
                    .unwrap()
                    .bindings
                    .push(Binding {
                        port: target.1.clone(),
                        property: property.clone(),
                    });
            }
        }
    }
    // Every imported elementary input must have exactly its original driver or source-root Property.
    let wired: BTreeSet<_> = wires
        .iter()
        .map(|w| (&w.to.function_id, &w.to.port))
        .collect();
    for function in &functions {
        let class = &document.library.classes[function.class_iri.as_str()];
        for input in &class.inputs {
            if input.required
                && !wired.contains(&(&function.id, &input.name))
                && !function.bindings.iter().any(|b| b.port == input.name)
            {
                return Err(format!(
                    "Unbound imported input {}.{}",
                    function.id, input.name
                ));
            }
        }
    }
    Ok(ExpandedSequence {
        functions,
        wires,
        properties,
        boundary_properties: resolved,
        source_signals,
    })
}
