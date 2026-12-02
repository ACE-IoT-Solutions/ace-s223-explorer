use super::super::graph::{self, RDF_TYPE, S223};
use super::super::{FlowMedium, Network};
use super::flatten_alias;
use pid_model::{Diagnostic, ProjectDocument};
use s223_rdf::{Graph, QueryResults, RdfTerm};
use std::collections::BTreeSet;
/// Resolve a function input to the medium-specific node named by its official S223 observation.
pub(crate) fn resolve_measurement_node(
    project: &ProjectDocument,
    graph: &Graph,
    network: &Network,
    function: &pid_model::FunctionBlock,
    property_id: &str,
) -> Result<(FlowMedium, String), Vec<Diagnostic>> {
    let sensors = project
        .sensors
        .iter()
        .filter(|s| s.property == property_id)
        .collect::<Vec<_>>();
    if sensors.len() != 1 {
        return Err(vec![graph::diag(
            "MissingObservationBinding",
            "Controller measurement needs exactly one physical sensor binding",
            vec![function.id.clone(), property_id.into()],
        )]);
    }
    let sensor = sensors[0];
    let observed = project
        .properties
        .iter()
        .find(|p| p.id == sensor.observes)
        .ok_or_else(|| {
            vec![graph::diag(
                "MissingObservedProperty",
                "Sensor references an absent observed property",
                vec![sensor.id.clone(), sensor.observes.clone()],
            )]
        })?;
    let base = graph::base(project);
    let sensor_iri = format!("{base}{}", sensor.equipment);
    let property_iri = format!("{base}{}", observed.id);
    let owner_iri = format!("{base}{}", observed.owner);
    if !graph::asks(graph,&format!("<{sensor_iri}> <{RDF_TYPE}> <{S223}TemperatureSensor>; <{S223}observes> <{property_iri}> ."))
        || graph::asks(graph,&format!("<{sensor_iri}> <{S223}observes> ?other . FILTER(?other != <{property_iri}>)"))
        || graph::asks(graph,&format!("?other <{S223}observes> <{property_iri}> . FILTER(?other != <{sensor_iri}>)"))
        || !graph::asks(graph,&format!("<{owner_iri}> <{S223}hasProperty> <{property_iri}> .")) {
        return Err(vec![graph::diag("ObservationGraphMismatch","Physical sensor observes/property owner links disagree with the project",vec![sensor.id.clone(),observed.id.clone(),observed.owner.clone()])]);
    }
    let locations_query = format!(
        "SELECT ?location WHERE {{ <{sensor_iri}> <{S223}hasObservationLocation> ?location }}"
    );
    let locations = match graph.query(&locations_query) {
        Ok(QueryResults::Solutions(rows)) => rows
            .map(|row| {
                row.map_err(|e| e.to_string())
                    .and_then(|r| match r.values().first() {
                        Some(Some(RdfTerm::NamedNode(n))) => Ok(n.as_str().to_string()),
                        _ => Err("location is not an IRI".into()),
                    })
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| {
                vec![graph::diag(
                    "ObservationGraphMismatch",
                    e,
                    vec![sensor.id.clone()],
                )]
            })?,
        _ => {
            return Err(vec![graph::diag(
                "ObservationGraphMismatch",
                "Cannot query the physical sensor observation location",
                vec![sensor.id.clone()],
            )])
        }
    };
    if locations.len() != 1 {
        return Err(vec![graph::diag(
            "AmbiguousObservationLocation",
            "Sensor must have exactly one graph observation location",
            vec![sensor.id.clone(), observed.owner.clone()],
        )]);
    }
    let loc = &locations[0];
    let expected_owner = project
        .equipment
        .iter()
        .any(|e| e.id == observed.owner)
        .then(|| format!("{base}{}", observed.owner))
        .or_else(|| {
            project
                .zones
                .iter()
                .find(|z| z.id == observed.owner)
                .and_then(|z| z.air_space.as_ref())
                .map(|id| format!("{base}{id}"))
        });
    if Some(loc.as_str()) != expected_owner.as_deref()
        && !loc.starts_with(&format!("urn:pid:{}:port:", project.project.id))
    {
        return Err(vec![graph::diag("ObservationOwnerMismatch","S223 observation location is neither the declared property owner nor one of its connection points",vec![sensor.id.clone(),observed.owner.clone()])]);
    }
    if let Some((equipment, port)) = project.equipment.iter().find_map(|e| {
        e.ports
            .iter()
            .find(|p| graph::port_iri(project, &e.id, &p.id) == *loc)
            .map(|p| (e, p))
    }) {
        if equipment.id != observed.owner
            && !maps_to_owner(
                project,
                equipment.id.as_str(),
                port.id.as_str(),
                &observed.owner,
            )
        {
            return Err(vec![graph::diag(
                "ObservationOwnerMismatch",
                "Observed ConnectionPoint is not owned by or mapped to the declared property owner",
                vec![
                    sensor.id.clone(),
                    observed.owner.clone(),
                    equipment.id.clone(),
                    port.id.clone(),
                ],
            )]);
        }
        let class = format!("<{loc}> <{RDF_TYPE}> <{S223}ConnectionPoint> .");
        let medium_iri = if port.medium == "air" {
            format!("{S223}Fluid-Air")
        } else {
            format!("{S223}Fluid-Water")
        };
        if !graph::asks(graph, &class)
            || !graph::asks(
                graph,
                &format!("<{loc}> <{S223}hasMedium> <{medium_iri}> ."),
            )
        {
            return Err(vec![graph::diag(
                "ObservationGraphMismatch",
                "Observation ConnectionPoint class or medium disagrees with the project",
                vec![sensor.id.clone(), equipment.id.clone(), port.id.clone()],
            )]);
        }
        let medium = medium_of(&port.medium).ok_or_else(|| {
            vec![graph::diag(
                "UnsupportedObservationMedium",
                "Observation point medium has no thermal model",
                vec![loc.clone()],
            )]
        })?;
        let node = flatten_alias(project, graph, &equipment.id, &port.id)?;
        return require_observation_node(network, medium, node, function, property_id);
    }
    let id = loc.strip_prefix(&base).ok_or_else(|| {
        vec![graph::diag(
            "UnknownObservationLocation",
            "Observation resource is outside the project namespace",
            vec![loc.clone()],
        )]
    })?;
    if let Some(zone) = project.zones.iter().find(|z| z.id == observed.owner) {
        let space = zone.air_space.clone().ok_or_else(|| {
            vec![graph::diag(
                "MissingObservationSpace",
                "Observed zone has no HVAC DomainSpace",
                vec![zone.id.clone()],
            )]
        })?;
        return require_observation_node(network, FlowMedium::Air, space, function, property_id);
    }
    let owner = project
        .equipment
        .iter()
        .find(|e| e.id == observed.owner)
        .ok_or_else(|| {
            vec![graph::diag(
                "UnknownObservationOwner",
                "Property owner is not modeled equipment or a zone",
                vec![observed.owner.clone()],
            )]
        })?;
    let boundary_ports = owner
        .ports
        .iter()
        .filter(|p| p.boundary_role.as_deref() == Some("supply-air"))
        .collect::<Vec<_>>();
    if !boundary_ports.is_empty() {
        if boundary_ports.len() != 1 {
            return Err(vec![graph::diag(
                "AmbiguousSupplyBoundary",
                "AHU observation requires exactly one declared supply-air boundary",
                vec![owner.id.clone()],
            )]);
        }
        let p = boundary_ports[0];
        let node = flatten_alias(project, graph, &owner.id, &p.id)?;
        return require_observation_node(network, FlowMedium::Air, node, function, property_id);
    }
    let media = owner
        .ports
        .iter()
        .filter_map(|p| medium_of(&p.medium))
        .collect::<BTreeSet<_>>();
    if media.len() == 1 {
        let medium = *media.iter().next().unwrap();
        if network
            .nodes
            .iter()
            .any(|n| n.id == id && n.medium == medium)
        {
            return require_observation_node(network, medium, id.into(), function, property_id);
        }
        let outlets = owner
            .ports
            .iter()
            .filter(|p| p.role == "outlet" && medium_of(&p.medium) == Some(medium))
            .collect::<Vec<_>>();
        let mapped = outlets
            .iter()
            .map(|p| flatten_alias(project, graph, &owner.id, &p.id).map(|id| (medium, id)))
            .collect::<Result<BTreeSet<_>, _>>()?;
        if mapped.len() == 1 {
            let (m, id) = mapped.into_iter().next().unwrap();
            return require_observation_node(network, m, id, function, property_id);
        }
    }
    Err(vec![graph::diag("AmbiguousObservationLocation","Property owner does not identify one flowing node and medium; bind the observation to a physical ConnectionPoint",vec![function.id.clone(),property_id.into(),owner.id.clone()])])
}

fn maps_to_owner(project: &ProjectDocument, equipment: &str, port: &str, owner: &str) -> bool {
    let mut current = (equipment.to_string(), port.to_string());
    let mut seen = BTreeSet::new();
    while seen.insert(current.clone()) {
        let Some(p) = graph::entity_port(project, &current.0, &current.1) else {
            return false;
        };
        let Some(next) = p.maps_to.as_ref() else {
            return false;
        };
        if next.equipment == owner {
            return true;
        }
        current = (next.equipment.clone(), next.port.clone());
    }
    false
}

fn medium_of(key: &str) -> Option<FlowMedium> {
    match key {
        "air" => Some(FlowMedium::Air),
        "water" => Some(FlowMedium::Water),
        _ => None,
    }
}

fn require_observation_node(
    network: &Network,
    medium: FlowMedium,
    id: String,
    function: &pid_model::FunctionBlock,
    property: &str,
) -> Result<(FlowMedium, String), Vec<Diagnostic>> {
    if network
        .nodes
        .iter()
        .any(|n| n.id == id && n.medium == medium)
    {
        Ok((medium, id))
    } else {
        Err(vec![graph::diag(
            "UnresolvedMeasurementLocation",
            "Observation location does not resolve to a node in the derived flow network",
            vec![function.id.clone(), property.into(), id],
        )])
    }
}
