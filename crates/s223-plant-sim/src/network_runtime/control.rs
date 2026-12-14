//! Stateful typed CDL adapter for the graph-derived thermal solver.
use crate::topology::{FlowMedium, Network};
use cdl_exec::{PortHandle, Scalar};
use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_model::ControlValue;
use std::collections::{BTreeMap, BTreeSet};
mod actuation;

/// Provenance of an external control input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InputSource {
    /// Bound by an S223 Sensor observation and expected from the live thermal network.
    Observed,
    /// Has a valid authored static property value; callers may still override it per step.
    Static,
    /// Has no observation or usable authored value and must be supplied by the caller.
    Missing,
}
/// One external CXF input binding resolved to a semantic Property.
#[derive(Clone, Debug)]
pub(super) struct ControlInput {
    /// Source S223 Function id.
    pub function_id: String,
    /// External root CXF connector name.
    pub cdl_port: String,
    /// Bound semantic Property id.
    pub property_id: String,
    /// Function-local connector name.
    pub port_name: String,
    /// Published CDL connector data type.
    pub data_type: cdl_model::DataType,
    /// Declared vector extents.
    pub dimensions: Vec<usize>,
    /// Property QUDT unit IRI.
    pub unit: String,
    /// Property QUDT quantity-kind IRI.
    pub quantity_kind: String,
    /// Provenance used to distinguish live measurements from static/missing inputs.
    pub source: InputSource,
    /// Immutable qualified physical observation node, validated once per run.
    pub observation_node: Option<String>,
}
/// One stateful published-CDL execution session.
pub(super) struct ControlSession {
    program: cdl_exec::Program,
    state: cdl_exec::State,
    inputs: Vec<(ControlInput, PortHandle)>,
    outputs: Vec<(s223_cdl::PropertyBinding, PortHandle)>,
    static_inputs: BTreeMap<String, ControlValue>,
    boundary_units: BTreeMap<String, (String, String)>,
    pub(super) actuators: BTreeMap<String, (String, String)>,
}
/// Typed values produced by one controller step.
pub(super) struct ControlStep {
    /// All external output properties, including nonactuating telemetry.
    pub telemetry: BTreeMap<String, ControlValue>,
    /// Explicitly authorized physical valve commands, keyed by owner equipment id.
    pub actuations: BTreeMap<String, f64>,
}

fn error(code: &str, message: impl Into<String>, targets: Vec<String>) -> Vec<Diagnostic> {
    vec![Diagnostic {
        layer: Some("simulation".into()),
        code: code.into(),
        severity: Severity::Error,
        message: message.into(),
        targets,
    }]
}
fn ask(graph: &s223_rdf::Graph, pattern: &str) -> bool {
    matches!(
        graph.query(&format!("ASK {{ {pattern} }}")),
        Ok(s223_rdf::QueryResults::Boolean(true))
    )
}
fn observed(graph: &s223_rdf::Graph, property: &str) -> bool {
    let ns = s223_rdf::S223_NS;
    ask(
        graph,
        &format!("?sensor <{ns}observes> ?source; <{ns}hasObservationLocation> ?location . <{property}> <{ns}hasInternalReference>* ?source ."),
    )
}
mod values;
use values::*;
fn static_value(
    property: &pid_model::Property,
    data_type: &cdl_model::DataType,
    shape: &[usize],
) -> Result<Option<ControlValue>, String> {
    if matches!(data_type, cdl_model::DataType::Boolean) {
        if let Some(value) = property.enumeration_value.as_deref() {
            if let Some(boolean) = property
                .enumeration_kind
                .as_deref()
                .and_then(|kind| s223_model::boolean_enumeration_value(kind, value))
            {
                return Ok(Some(ControlValue::Boolean(boolean)));
            }
            if property.value.is_none() {
                return Err(format!(
                    "Binary value {value:?} has no supported Boolean mapping"
                ));
            }
        }
    }
    let Some(raw) = property.value.as_deref() else {
        return Ok(None);
    };
    if !shape.is_empty() {
        return Err(
            "Static array Property values are not represented by the scalar S223 property schema"
                .into(),
        );
    }
    let parsed = match data_type {
        cdl_model::DataType::Real => raw
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map(ControlValue::Real),
        cdl_model::DataType::Integer => raw
            .parse::<i64>()
            .ok()
            .filter(|v| v.unsigned_abs() <= 9_007_199_254_740_991)
            .map(ControlValue::Integer),
        cdl_model::DataType::Boolean => match raw {
            "true" | "1" => Some(ControlValue::Boolean(true)),
            "false" | "0" => Some(ControlValue::Boolean(false)),
            _ => None,
        },
        _ => None,
    };
    parsed
        .map(Some)
        .ok_or_else(|| format!("Authored value {raw:?} does not match the external connector type"))
}
fn graph_actuator_output(
    graph: &s223_rdf::Graph,
    project: &ProjectDocument,
    property: &pid_model::Property,
) -> bool {
    let p = pid_model::resource_iri(project, &property.id);
    let owner = pid_model::resource_iri(project, &property.owner);
    let ns = s223_rdf::S223_NS;
    ask(
        graph,
        &format!(
            "<{owner}> <{ns}actuatedByProperty> <{p}> . <{p}> a <{ns}QuantifiableActuatableProperty> ."
        ),
    )
}
fn connected_water_valve(network: &Network, owner: &str) -> bool {
    network
        .nodes
        .iter()
        .any(|n| n.id == owner && n.template == "control-valve" && n.medium == FlowMedium::Water)
        && network
            .edges
            .iter()
            .any(|e| e.medium == FlowMedium::Water && e.to == owner)
        && network
            .edges
            .iter()
            .any(|e| e.medium == FlowMedium::Water && e.from == owner)
}

impl ControlSession {
    pub fn aligned_step(&self, seconds: f64) -> Result<f64, Vec<Diagnostic>> {
        if !seconds.is_finite() || seconds <= 0. || seconds.fract() != 0. {
            return Err(error(
                "InvalidControlStep",
                "Control interval must be a positive whole number of seconds",
                vec![],
            ));
        }
        self.program
            .aligned_step(seconds as u64)
            .map(|n| n as f64)
            .map_err(|e| error("UnalignedTimestep", e.to_string(), vec![]))
    }
    pub fn actuator_commands(&self, values: &BTreeMap<String, f64>) -> BTreeMap<String, f64> {
        self.actuators
            .iter()
            .filter_map(|(owner, (_, function))| values.get(owner).map(|v| (function.clone(), *v)))
            .collect()
    }

    /// Prepare from the generated/read-back CXF session and bind its ports to graph Properties.
    pub fn prepare(
        graph: &s223_rdf::Graph,
        project: &ProjectDocument,
        network: &Network,
    ) -> Result<Self, Vec<Diagnostic>> {
        let application = graph
            .application_union()
            .map_err(|e| error("ControlMetadata", e.to_string(), vec![]))?;
        let prepared = s223_cdl::prepare_controls(graph, project)?;
        let s223_cdl::PreparedControls {
            bindings,
            program,
            state,
        } = prepared;
        let mut inputs = Vec::new();
        let mut outputs = Vec::new();
        let mut static_inputs = BTreeMap::new();
        let mut actuators = BTreeMap::<String, (String, String)>::new();
        let mut shapes = BTreeMap::<String, (cdl_model::DataType, Vec<usize>)>::new();
        for binding in bindings {
            let property = project
                .properties
                .iter()
                .find(|p| p.id == binding.property_id)
                .ok_or_else(|| {
                    error(
                        "MissingBoundProperty",
                        "CXF control binding refers to an absent source Property",
                        vec![binding.function_id.clone(), binding.property_id.clone()],
                    )
                })?;
            let handle = if binding.direction == "input" {
                program.input(&binding.cdl_port).map_err(|e| {
                    error(
                        "ControlInputPort",
                        e.to_string(),
                        vec![binding.property_id.clone()],
                    )
                })?
            } else {
                program.output(&binding.cdl_port).map_err(|e| {
                    error(
                        "ControlOutputPort",
                        e.to_string(),
                        vec![binding.property_id.clone()],
                    )
                })?
            };
            let data_type = handle.data_type().clone();
            let dimensions = handle.dimensions().to_vec();
            if let Some((old_type, old_shape)) = shapes.get(&binding.property_id) {
                if old_type != &data_type || old_shape != &dimensions {
                    return Err(error(
                        "ControlPropertyShapeConflict",
                        "One Property has incompatible typed controller bindings",
                        vec![binding.property_id.clone()],
                    ));
                }
            } else {
                shapes.insert(
                    binding.property_id.clone(),
                    (data_type.clone(), dimensions.clone()),
                );
            }
            if binding.direction == "input" {
                let source = if observed(
                    &application,
                    &pid_model::resource_iri(project, &property.id),
                ) {
                    InputSource::Observed
                } else if property.value.is_some() || property.enumeration_value.is_some() {
                    InputSource::Static
                } else {
                    InputSource::Missing
                };
                let observation_node = if source == InputSource::Observed
                    && dimensions.is_empty()
                    && data_type == cdl_model::DataType::Real
                    && property.quantity_kind == "http://qudt.org/vocab/quantitykind/Temperature"
                {
                    let function = project
                        .function_blocks
                        .iter()
                        .find(|f| f.id == binding.function_id)
                        .expect("Validated Function");
                    let (medium, node) = crate::topology::resolve_measurement_node(
                        project,
                        graph,
                        network,
                        function,
                        &property.id,
                    )?;
                    Some(super::qualified(medium, &node))
                } else {
                    None
                };
                let descriptor = ControlInput {
                    function_id: binding.function_id.clone(),
                    cdl_port: binding.cdl_port.clone(),
                    property_id: property.id.clone(),
                    port_name: binding.port_name.clone(),
                    data_type: data_type.clone(),
                    dimensions: dimensions.clone(),
                    unit: property.unit.clone(),
                    quantity_kind: property.quantity_kind.clone(),
                    source,
                    observation_node,
                };
                if source == InputSource::Static {
                    if let Some(value) =
                        static_value(property, &data_type, &dimensions).map_err(|e| {
                            error("InvalidStaticControlInput", e, vec![property.id.clone()])
                        })?
                    {
                        if let Some(previous) =
                            static_inputs.insert(property.id.clone(), value.clone())
                        {
                            if previous != value {
                                return Err(error(
                                    "ControlPropertyShapeConflict",
                                    "Duplicate static inputs disagree",
                                    vec![property.id.clone()],
                                ));
                            }
                        }
                    }
                }
                inputs.push((descriptor, handle));
            } else {
                if let Some(owner) = actuation::target(
                    &application,
                    project,
                    property,
                    &data_type,
                    &dimensions,
                    network,
                )? {
                    if let Some((old_property, _)) = actuators.get(&owner) {
                        return Err(error(
                            "ConflictingControllerActuation",
                            "Multiple scalar speed or position outputs actuate the same physical equipment",
                            vec![owner, old_property.clone(), property.id.clone()],
                        ));
                    }
                    actuators.insert(owner, (property.id.clone(), binding.function_id.clone()));
                }
                outputs.push((binding, handle));
            }
        }
        Ok(Self {
            program,
            state,
            inputs,
            outputs,
            static_inputs,
            actuators,
            boundary_units: project
                .properties
                .iter()
                .map(|p| (p.id.clone(), (p.quantity_kind.clone(), p.unit.clone())))
                .collect(),
        })
    }
    /// External typed input bindings, with observation/static/missing provenance.
    pub fn inputs(&self) -> Vec<ControlInput> {
        self.inputs.iter().map(|(b, _)| b.clone()).collect()
    }
    /// Authored scalar inputs available as the initial fallback for each Property.
    pub fn static_inputs(&self) -> &BTreeMap<String, ControlValue> {
        &self.static_inputs
    }
    /// Execute one control interval; caller values override static defaults by source Property id.
    pub fn step(
        &mut self,
        seconds: f64,
        values: &BTreeMap<String, ControlValue>,
    ) -> Result<ControlStep, Vec<Diagnostic>> {
        if !seconds.is_finite() || seconds <= 0.0 || seconds.fract() != 0.0 {
            return Err(error(
                "InvalidControlStep",
                "Control timestep must be a positive whole number of seconds",
                vec![],
            ));
        }
        let aligned = self
            .program
            .aligned_step(seconds as u64)
            .map_err(|e| error("ControlStepAlignment", e.to_string(), vec![]))?;
        if (aligned as f64 - seconds).abs() > f64::EPSILON {
            return Err(error(
                "ControlStepAlignment",
                format!("Requested timestep must align to {aligned}s"),
                vec![],
            ));
        }
        let known: BTreeSet<_> = self
            .inputs
            .iter()
            .map(|(b, _)| b.property_id.as_str())
            .collect();
        if let Some(unknown) = values.keys().find(|key| !known.contains(key.as_str())) {
            return Err(error(
                "UnknownControlInput",
                "Value is not bound to an external controller input Property",
                vec![unknown.clone()],
            ));
        }
        for (binding, handle) in &self.inputs {
            let value = values
                .get(&binding.property_id)
                .or_else(|| self.static_inputs.get(&binding.property_id))
                .ok_or_else(|| {
                    error(
                        "MissingControlInput",
                        "External input has no observed sample or authored static value",
                        vec![binding.function_id.clone(), binding.property_id.clone()],
                    )
                })?;
            let mut flat = Vec::new();
            let value =
                s223_cdl::boundary_value(&binding.quantity_kind, &binding.unit, value, true)
                    .map_err(|e| {
                        error("ControlBoundaryUnit", e, vec![binding.property_id.clone()])
                    })?;
            flatten(&value, &binding.dimensions, &mut flat)
                .map_err(|e| error("ControlInputShape", e, vec![binding.property_id.clone()]))?;
            let set = if binding.dimensions.is_empty() {
                self.state.set(handle, flat[0])
            } else {
                self.state.set_values(handle, &flat)
            };
            set.map_err(|e| {
                error(
                    "ControlInputType",
                    e.to_string(),
                    vec![binding.property_id.clone()],
                )
            })?;
        }
        self.state
            .step(seconds)
            .map_err(|e| error("CdlStep", e.to_string(), vec![]))?;
        let mut telemetry = BTreeMap::new();
        let mut actuations = BTreeMap::new();
        for (binding, handle) in &self.outputs {
            let raw = self.state.get_values(handle).map_err(|e| {
                error(
                    "ControlOutput",
                    e.to_string(),
                    vec![binding.property_id.clone()],
                )
            })?;
            let value = nested(&raw, handle.dimensions())
                .map_err(|e| error("ControlOutputValue", e, vec![binding.property_id.clone()]))?;
            let (kind, unit) = &self.boundary_units[&binding.property_id];
            let value = s223_cdl::boundary_value(kind, unit, &value, false)
                .map_err(|e| error("ControlBoundaryUnit", e, vec![binding.property_id.clone()]))?;
            if let Some((owner, _)) = self
                .actuators
                .iter()
                .find(|(_, (property, _))| property == &binding.property_id)
            {
                let ControlValue::Real(command) = value else {
                    return Err(error(
                        "InvalidValveCommand",
                        "Valve output must be a finite Real value",
                        vec![binding.function_id.clone(), binding.property_id.clone()],
                    ));
                };
                if !(0.0..=1.0).contains(&command) {
                    return Err(error(
                        "InvalidValveCommand",
                        "Valve command must remain within its declared [0,1] range",
                        vec![binding.function_id.clone(), binding.property_id.clone()],
                    ));
                }
                actuations.insert(owner.clone(), command);
            }
            telemetry.insert(binding.property_id.clone(), value);
        }
        Ok(ControlStep {
            telemetry,
            actuations,
        })
    }
}
