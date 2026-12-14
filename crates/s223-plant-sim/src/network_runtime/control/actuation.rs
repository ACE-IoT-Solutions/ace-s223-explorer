//! Preserve the command Property identity while resolving an explicit Actuator target.
use super::*;

pub(super) fn target(
    graph: &s223_rdf::Graph,
    project: &ProjectDocument,
    property: &pid_model::Property,
    data_type: &cdl_model::DataType,
    dimensions: &[usize],
    network: &Network,
) -> Result<Option<String>, Vec<Diagnostic>> {
    let owner = project.equipment.iter().find(|e| e.id == property.owner);
    let is_actuator = owner.is_some_and(|e| {
        s223_model::equipment_catalog()
            .iter()
            .any(|t| t.id == e.template && s223_model::class_is_a(&t.s223_class, "Actuator"))
    });
    let graph_command = graph_actuator_output(graph, project, property);
    let physical = if is_actuator {
        let subject = pid_model::resource_iri(project, &property.owner);
        let query = format!(
            "SELECT DISTINCT ?target WHERE {{ <{subject}> <{}actuates> ?target }}",
            s223_rdf::S223_NS
        );
        let mut targets = vec![];
        if let Ok(s223_rdf::QueryResults::Solutions(rows)) = graph.query(&query) {
            for row in rows.flatten() {
                targets.push(
                    row[0]
                        .to_string()
                        .trim_start_matches('<')
                        .trim_end_matches('>')
                        .to_owned(),
                );
            }
        }
        let target = if targets.len() == 1 {
            project
                .equipment
                .iter()
                .find(|e| pid_model::resource_iri(project, &e.id) == targets[0])
        } else {
            None
        };
        let unit = s223_model::qudt::unit_definition(&property.unit);
        let compatible = graph_command
            && *data_type == cdl_model::DataType::Real
            && dimensions.is_empty()
            && property.quantity_kind.rsplit(['#', '/']).next() == Some("DimensionlessRatio")
            && unit.is_some_and(|u| u.value == "http://qudt.org/vocab/unit/UNITLESS");
        if !compatible
            || target
                .is_none_or(|e| !["control-valve", "damper", "fan"].contains(&e.template.as_str()))
        {
            let mut ids = vec![property.owner.clone(), property.id.clone()];
            ids.extend(targets);
            return Err(error("UnsupportedActuatorPhysics","Actuator-owned physical commands require one explicit modeled valve, damper or fan target and a scalar Real dimensionless-ratio command in UNITLESS",ids));
        }
        target.unwrap().id.clone()
    } else if graph_command
        && owner.is_some_and(|e| ["control-valve", "damper", "fan"].contains(&e.template.as_str()))
    {
        if *data_type == cdl_model::DataType::Boolean && owner.is_some_and(|e| e.template == "fan")
        {
            return Ok(None);
        }
        property.owner.clone()
    } else {
        return Ok(None);
    };
    let template = project
        .equipment
        .iter()
        .find(|e| e.id == physical)
        .map(|e| e.template.as_str())
        .unwrap_or("");
    if template == "control-valve" && !connected_water_valve(network, &physical) {
        return Err(error(
            "UnconnectedActuator",
            "Connect both valve water ports into a continuous loop through a coil and pump before running the commanded valve.",
            vec![property.owner.clone(), physical, property.id.clone()],
        ));
    }
    if *data_type != cdl_model::DataType::Real || !dimensions.is_empty() {
        return Err(error(
            "UnsupportedValveCommandType",
            "Physical valve actuation requires a scalar Real output",
            vec![property.owner.clone(), physical, property.id.clone()],
        ));
    }
    Ok(Some(physical))
}
