use super::graph::{asks, base, canonical_node, diag, entity_port, port_iri, RDF_TYPE, S223};
use pid_model::ProjectDocument;
use s223_rdf::Graph;

pub(super) fn derive_water_path(
    project: &ProjectDocument,
    graph: &Graph,
) -> Result<Vec<String>, Vec<pid_model::Diagnostic>> {
    let water_nodes = project
        .equipment
        .iter()
        .filter(|e| {
            e.template != "air-handling-unit" && e.ports.iter().any(|p| p.medium == "water")
        })
        .collect::<Vec<_>>();
    let mut edges = Vec::new();
    for connection in &project.connections {
        let (Some(from), Some(to)) = (
            entity_port(project, &connection.from.equipment, &connection.from.port),
            entity_port(project, &connection.to.equipment, &connection.to.port),
        ) else {
            continue;
        };
        if from.medium != "water" && to.medium != "water" {
            continue;
        }
        if from.medium != "water"
            || to.medium != "water"
            || from.role != "outlet"
            || to.role != "inlet"
        {
            return Err(vec![diag(
                "UnsupportedWaterConnection",
                "Water edges must connect an outlet to an inlet",
                vec![connection.id.clone()],
            )]);
        }
        let from_iri = port_iri(project, &connection.from.equipment, &connection.from.port);
        let to_iri = port_iri(project, &connection.to.equipment, &connection.to.port);
        let connection_iri = format!("{}{id}", base(project), id = connection.id);
        let graph_link = asks(
            graph,
            &format!("<{connection_iri}> <{S223}connectsAt> <{from_iri}>, <{to_iri}> ."),
        );
        let graph_ports = asks(
            graph,
            &format!("<{from_iri}> <{RDF_TYPE}> <{S223}OutletConnectionPoint> ."),
        ) && asks(
            graph,
            &format!("<{to_iri}> <{RDF_TYPE}> <{S223}InletConnectionPoint> ."),
        );
        if !graph_link || !graph_ports {
            return Err(vec![diag(
                "GraphConnectionMismatch",
                "Compiled S223 water Connection does not match the declared directed edge",
                vec![connection.id.clone()],
            )]);
        }
        let from_node = canonical_node(
            project,
            graph,
            &connection.from.equipment,
            &connection.from.port,
        )
        .map_err(|diagnostic| vec![diagnostic])?;
        let to_node = canonical_node(
            project,
            graph,
            &connection.to.equipment,
            &connection.to.port,
        )
        .map_err(|diagnostic| vec![diagnostic])?;
        edges.push((connection.id.as_str(), from_node, to_node));
    }
    let pumps = water_nodes
        .iter()
        .filter(|e| e.template == "pump")
        .collect::<Vec<_>>();
    if pumps.len() != 1 || water_nodes.len() != edges.len() {
        return Err(vec![diag("UnsupportedWaterTopology", "Water circuit must contain one pump and one compiled connection per physical water node", water_nodes.iter().map(|e| e.id.clone()).collect())]);
    }
    let mut path = vec![pumps[0].id.clone()];
    let mut current = pumps[0].id.as_str();
    for _ in 0..water_nodes.len() {
        let next = edges
            .iter()
            .filter(|(_, from, _)| from == current)
            .collect::<Vec<_>>();
        if next.len() != 1 {
            return Err(vec![diag(
                "UnsupportedWaterBranch",
                "Water circuit must have exactly one downstream edge",
                vec![current.into()],
            )]);
        }
        current = next[0].2.as_str();
        path.push(current.into());
        if current == pumps[0].id {
            break;
        }
    }
    let has_valve = path.iter().any(|id| {
        water_nodes
            .iter()
            .any(|e| &e.id == id && e.template == "control-valve")
    });
    let has_coil = path.iter().any(|id| {
        water_nodes
            .iter()
            .any(|e| &e.id == id && e.template == "water-coil")
    });
    if current != pumps[0].id || path.len() != water_nodes.len() + 1 || !has_valve || !has_coil {
        return Err(vec![diag(
            "UnsupportedWaterTopology",
            "Circuit must close through one control valve and one water coil",
            path,
        )]);
    }
    Ok(path)
}
