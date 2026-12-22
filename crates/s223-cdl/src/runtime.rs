use super::{
    diagnostic, prepare_controls, ControlRunRequest, ControlRunResult, ControlRunSample,
    Diagnostic, PreparedControls,
};
use cdl_exec::{PortHandle, Scalar};
use s223_model::ControlValue;
use std::collections::{BTreeMap, BTreeSet};
fn error(code: &str, message: impl Into<String>, targets: Vec<String>) -> Vec<Diagnostic> {
    vec![diagnostic(code, message, targets)]
}
fn flatten(value: &ControlValue, shape: &[usize], out: &mut Vec<Scalar>) -> Result<(), String> {
    if let Some((size, rest)) = shape.split_first() {
        let ControlValue::Array(values) = value else {
            return Err("Expected a nested array with the declared rank".into());
        };
        if values.len() != *size {
            return Err(format!(
                "Array extent must be {size}; found {}",
                values.len()
            ));
        }
        for value in values {
            flatten(value, rest, out)?;
        }
        return Ok(());
    }
    out.push(match value{ControlValue::Real(v)if v.is_finite()=>Scalar::Real(*v),ControlValue::Integer(v)if v.unsigned_abs()<=9007199254740991=>Scalar::Integer(*v),ControlValue::Boolean(v)=>Scalar::Boolean(*v),_=>return Err("Host values must be finite Real, safe Integer or Boolean scalars with exact declared array shape".into())});
    Ok(())
}
fn scalar(value: Scalar) -> Result<ControlValue, String> {
    match value {
        Scalar::Real(v) if v.is_finite() => Ok(ControlValue::Real(v)),
        Scalar::Integer(v) if v.unsigned_abs() <= 9007199254740991 => Ok(ControlValue::Integer(v)),
        Scalar::Boolean(v) => Ok(ControlValue::Boolean(v)),
        _ => Err("Output is nonfinite or outside the safe integer range".into()),
    }
}
fn nested(values: &[Scalar], shape: &[usize]) -> Result<ControlValue, String> {
    if let Some((size, rest)) = shape.split_first() {
        let stride = rest.iter().product::<usize>();
        (0..*size)
            .map(|index| nested(&values[index * stride..(index + 1) * stride], rest))
            .collect::<Result<Vec<_>, _>>()
            .map(ControlValue::Array)
    } else {
        scalar(*values.first().ok_or("Output has no scalar value")?)
    }
}
/// Execute a graph-derived typed controller by reading its actual exported CXF through the
/// published reader, then running the published executor. No embedded project JSON is read.
pub fn run_controls_graph(
    graph: &s223_rdf::Graph,
    request: &ControlRunRequest,
) -> Result<ControlRunResult, Vec<Diagnostic>> {
    if request.steps == 0 || request.steps > 20000 || request.timestep_seconds == 0 {
        return Err(error(
            "InvalidControlRun",
            "Request1–20000steps and a positive whole-second interval",
            vec![],
        ));
    }
    let projection = pid_model::project_graph(graph, None)?;
    if !projection.control_diagnostics.is_empty() {
        return Err(projection.control_diagnostics);
    }
    let mut normalized = request.clone();
    normalized.inputs = request
        .inputs
        .iter()
        .map(|(key, values)| {
            (
                projection.original_id(&projection.model_id(key)),
                values.clone(),
            )
        })
        .collect();
    let request = &normalized;
    let PreparedControls {
        bindings,
        program,
        mut state,
    } = prepare_controls(&projection.graph, &projection.document)?;
    let aligned = program
        .aligned_step(request.timestep_seconds)
        .map_err(|e| error("ControlStepAlignment", e.to_string(), vec![]))?;
    if aligned != request.timestep_seconds {
        return Err(error(
            "ControlStepAlignment",
            format!("Requested interval must be exactly aligned; use {aligned}s"),
            vec![],
        ));
    }
    let units = projection
        .document
        .properties
        .iter()
        .map(|p| {
            (
                projection.original_id(&p.id),
                (p.quantity_kind.clone(), p.unit.clone()),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut boundary_traces = BTreeSet::new();
    let mut inputs = Vec::<(String, PortHandle)>::new();
    let mut traces = BTreeMap::<String, PortHandle>::new();
    for binding in &bindings {
        if binding.direction.starts_with("internal-") {
            continue;
        }
        let property = projection.original_id(&binding.property_id);
        boundary_traces.insert(property.clone());
        let handle = if binding.direction == "input" {
            let handle = program
                .input(&binding.cdl_port)
                .map_err(|e| error("ControlInputPort", e.to_string(), vec![property.clone()]))?;
            inputs.push((property.clone(), handle.clone()));
            handle
        } else {
            program
                .output(&binding.cdl_port)
                .map_err(|e| error("ControlOutputPort", e.to_string(), vec![property.clone()]))?
        };
        if let Some(old) = traces.insert(property.clone(), handle.clone()) {
            if old.data_type() != handle.data_type() || old.dimensions() != handle.dimensions() {
                return Err(error(
                    "ControlPropertyShapeConflict",
                    "One Property has incompatible typed connector bindings",
                    vec![property],
                ));
            }
        }
    }
    for wire in projection.document.function_wires.iter().flatten() {
        let signal = pid_model::control_signal_iri(&projection.document, wire);
        let property = projection
            .document
            .properties
            .iter()
            .find(|p| pid_model::resource_iri(&projection.document, &p.id) == signal)
            .map_or_else(
                || projection.restore_text(&signal),
                |p| projection.original_id(&p.id),
            );
        let path = format!(
            "{}.{}.{}",
            "control",
            s223_model::control_instance_name(&wire.from.function_id),
            wire.from.port
        );
        let handle = program
            .trace(&path)
            .map_err(|e| error("ControlWireTrace", e.to_string(), vec![wire.id.clone()]))?;
        boundary_traces.remove(&property);
        traces.insert(property, handle);
    }
    let expected = inputs
        .iter()
        .map(|(property, _)| property.as_str())
        .collect::<BTreeSet<_>>();
    if let Some(key) = request
        .inputs
        .keys()
        .find(|key| !expected.contains(key.as_str()))
    {
        return Err(error(
            "UnknownControlInput",
            "Input Property is not an external controller input",
            vec![key.clone()],
        ));
    }
    for (property, _) in &inputs {
        if request
            .inputs
            .get(property)
            .is_none_or(|frames| frames.len() != request.steps)
        {
            return Err(error(
                "MissingControlInputFrames",
                format!("Provide exactly {} frames", request.steps),
                vec![property.clone()],
            ));
        }
    }
    let dimensions: BTreeMap<String, Vec<usize>> = traces
        .iter()
        .map(|(property, handle)| (property.clone(), handle.dimensions().to_vec()))
        .collect();
    let mut samples = vec![];
    for step in 0..request.steps {
        for (property, handle) in &inputs {
            let mut values = vec![];
            let (kind, unit) = &units[property];
            let input = super::boundary_value(kind, unit, &request.inputs[property][step], true)
                .map_err(|e| error("ControlBoundaryUnit", e, vec![property.clone()]))?;
            flatten(&input, handle.dimensions(), &mut values)
                .map_err(|e| error("ControlInputShape", e, vec![property.clone()]))?;
            if handle.dimensions().is_empty() {
                state.set(handle, values[0])
            } else {
                state.set_values(handle, &values)
            }
            .map_err(|e| error("ControlInputType", e.to_string(), vec![property.clone()]))?;
        }
        state
            .step(aligned as f64)
            .map_err(|e| error("ControlStep", e.to_string(), vec![]))?;
        let mut values = BTreeMap::new();
        for (property, handle) in &traces {
            let raw = state
                .get_values(handle)
                .map_err(|e| error("ControlRead", e.to_string(), vec![property.clone()]))?;
            let mut value = nested(&raw, handle.dimensions())
                .map_err(|e| error("ControlOutputValue", e, vec![property.clone()]))?;
            if boundary_traces.contains(property) {
                let (kind, unit) = &units[property];
                value = super::boundary_value(kind, unit, &value, false)
                    .map_err(|e| error("ControlBoundaryUnit", e, vec![property.clone()]))?;
            }
            values.insert(projection.source_iri(property), value);
        }
        samples.push(ControlRunSample {
            time_seconds: (step + 1) as f64 * aligned as f64,
            values,
        });
    }
    Ok(ControlRunResult {
        timestep_seconds: aligned,
        dimensions: dimensions
            .into_iter()
            .map(|(key, value)| (projection.source_iri(&key), value))
            .collect(),
        samples,
    })
}
