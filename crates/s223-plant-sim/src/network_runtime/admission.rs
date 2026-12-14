//! Initial-run checks shared with simulation's native preparation path.
use super::*;
pub(crate) fn check(
    project: &ProjectDocument,
    graph: &Graph,
    request: &SimulationRequest,
) -> Result<(), Vec<Diagnostic>> {
    let mut params = request.network.clone().unwrap_or_default();
    if let Some(faults) = &request.faults {
        params.faults = Some(faults.clone());
    }
    let prepared = prepare::prepare_network(project, graph, request, &params)?;
    let network = &prepared.network;
    let ducts = air_duct::Model::prepare(project, graph, network, &params)?;
    mixing_damper::Model::prepare(project, graph, network, request, &params)?;
    let fan = fan::Model::prepare(project, network, &params, prepared.controller.as_ref())?;
    let multiplier = fan_fault::prepare(network, &params)?;
    let faults = faults::Faults::prepare(project, graph, network, params.faults.as_ref())?;
    if let Some(controller) = prepared.controller.as_ref() {
        let mut physical = fan.observations()?;
        if let Some(ducts) = ducts {
            physical.extend(ducts.observations()?);
        }
        let mut running = network
            .nodes
            .iter()
            .filter(|n| n.template == "fan" && n.medium == FlowMedium::Air)
            .map(|n| (n.id.clone(), multiplier > 0.))
            .collect::<BTreeMap<_, _>>();
        running.extend(fan.running());
        physical.extend(watch::operating(project, network, request, &running)?);
        control_inputs::values(
            controller,
            project,
            graph,
            network,
            &prepared.temperatures,
            &faults,
            &physical,
        )?;
    }
    Ok(())
}
