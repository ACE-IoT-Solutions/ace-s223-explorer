//! Native choices for physical experiments; browsers forward IDs without inferring classes.
use pid_model::{Diagnostic, ProjectDocument};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// One physically supported fault target from the actual model.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FaultInput {
    /// Existing physical equipment or Sensor Property identifier.
    pub id: String,
    /// Existing authored display label.
    pub label: String,
    /// Exact PhysicalFaults field accepting this target.
    pub field: String,
    /// Display unit for this input; never a new semantic quantity assertion.
    pub unit: String,
    /// Suggested finite UI lower bound.
    pub minimum: f64,
    /// Suggested finite UI upper bound.
    pub maximum: f64,
}
/// Model-specific choices for the native physical experiment API.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SimulationInputs {
    /// Whether this topology has the supported native physical primitives.
    pub supported: bool,
    /// Actual named model capability diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Available fault fields and exact targets.
    pub faults: Vec<FaultInput>,
    /// This API accepts an explicit occupied operating boundary.
    pub occupied: bool,
    /// Consumed model Property ID → connected physical Equipment ID, using local project IDs.
    pub model_properties: std::collections::BTreeMap<String, String>,
    /// Eligible quantitative hasSetpoint links: measured Property ID → linked setpoint Property ID.
    pub paired_properties: std::collections::BTreeMap<String, String>,
}
/// Build model-specific physical choices from connected fluid nodes and actual Sensor bindings.
pub fn simulation_inputs(project: &ProjectDocument) -> Result<SimulationInputs, Vec<Diagnostic>> {
    let unavailable = |diagnostics| {
        Ok(SimulationInputs {
            supported: false,
            diagnostics,
            faults: vec![],
            occupied: true,
            model_properties: Default::default(),
            paired_properties: Default::default(),
        })
    };
    let graph = match pid_model::compile(project) {
        Ok(graph) => graph,
        Err(d) => return unavailable(d),
    };
    let network = match crate::topology::derive_network(project, &graph) {
        Ok(network) => network,
        Err(d) => return unavailable(d),
    };
    if let Err(d) = crate::network_runtime::physics_support::validate(project, &network) {
        return unavailable(d);
    }
    let mut faults = Vec::new();
    for node in &network.nodes {
        let field = if node.template == "control-valve"
            && node.medium == crate::topology::FlowMedium::Water
        {
            Some("stuckValvePositions")
        } else if node.template == "damper"
            && node.boundary_roles.iter().any(|r| r == "outdoor-air")
        {
            Some("stuckDamperPositions")
        } else if node.template == "fan"
            && network.nodes.iter().filter(|n| n.template == "fan").count() == 1
        {
            Some("fanSpeedMultipliers")
        } else {
            None
        };
        if let Some(field) = field {
            let label = project
                .equipment
                .iter()
                .find(|e| e.id == node.id)
                .map(|e| e.name.clone())
                .unwrap_or_else(|| node.id.clone());
            faults.push(FaultInput {
                id: node.id.clone(),
                label,
                field: field.into(),
                unit: if field == "fanSpeedMultipliers" {
                    "speed multiplier0–1"
                } else {
                    "position0–1"
                }
                .into(),
                minimum: 0.,
                maximum: 1.,
            });
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for sensor in &project.sensors {
        if sensor.reference_location.is_some() || !seen.insert(sensor.observes.clone()) {
            continue;
        }
        let Some(property) = project.properties.iter().find(|p| p.id == sensor.observes) else {
            continue;
        };
        if ![
            "http://qudt.org/vocab/quantitykind/Temperature",
            "http://qudt.org/vocab/quantitykind/ThermodynamicTemperature",
        ]
        .contains(&property.quantity_kind.as_str())
        {
            continue;
        }
        if crate::topology::resolve_observation_node(
            project,
            &graph,
            &network,
            &sensor.id,
            &property.id,
        )
        .is_err()
        {
            continue;
        }
        faults.push(FaultInput {
            id: property.id.clone(),
            label: property.name.clone(),
            field: "temperatureSensorBiasC".into(),
            unit: "°C difference".into(),
            minimum: -20.,
            maximum: 20.,
        });
    }
    faults.sort_by(|a, b| a.field.cmp(&b.field).then_with(|| a.id.cmp(&b.id)));
    let (pairs, pair_diagnostics) = crate::paired_trends::derive(project, &graph, &[]);
    Ok(SimulationInputs {
        supported: true,
        diagnostics: pair_diagnostics,
        paired_properties: pairs
            .into_iter()
            .map(|pair| (pair.measured_property, pair.setpoint_property))
            .collect(),
        faults,
        occupied: true,
        model_properties: network
            .nodes
            .iter()
            .filter_map(|node| {
                node.model_water_temperature()?;
                Some((node.prescribed_water_property.clone()?, node.id.clone()))
            })
            .collect(),
    })
}
