use super::graph::{self, RDF_TYPE, S223};
use super::{FlowMedium, Network, NetworkEdge, NetworkNode};
use pid_model::{Diagnostic, ProjectDocument};
use s223_rdf::Graph;
use std::collections::{BTreeMap, BTreeSet};
mod flow;
mod linear;
mod pressure;
mod valve;
pub(crate) use flow::solve_flows;
mod observation;
pub(crate) use observation::{resolve_measurement_node, resolve_observation_node};
#[cfg(test)]
mod tests;
/// Build air and water networks from verified S223 connection triples.
pub(crate) fn derive_network(
    project: &ProjectDocument,
    graph: &Graph,
) -> Result<Network, Vec<Diagnostic>> {
    let catalog = s223_model::equipment_catalog();
    let known_connections = project
        .connections
        .iter()
        .map(|c| format!("<{}{}>", graph::base(project), c.id))
        .collect::<BTreeSet<_>>();
    let excluded = if known_connections.is_empty() {
        String::new()
    } else {
        format!(
            "FILTER({})",
            known_connections
                .iter()
                .map(|id| format!("?c != {id}"))
                .collect::<Vec<_>>()
                .join(" && ")
        )
    };
    let project_prefix = format!("urn:pid:{}:entity:", project.project.id);
    if graph::asks(graph,&format!("?c <{RDF_TYPE}> <{S223}Connection> . FILTER(STRSTARTS(STR(?c), \"{project_prefix}\")) {excluded}"))
        || graph::asks(graph,&format!("?c <{S223}connectsAt> ?p . FILTER(STRSTARTS(STR(?c), \"{project_prefix}\")) {excluded}")) {
        return Err(vec![graph::diag("GraphConnectionMismatch","Compiled graph contains an undeclared project connection",vec![])]);
    }
    let mut nodes = BTreeMap::<(FlowMedium, String), NetworkNode>::new();
    let mut edges = Vec::new();
    for connection in &project.connections {
        if connection
            .branches
            .as_ref()
            .is_some_and(|ends| !ends.is_empty())
        {
            return Err(vec![graph::diag("UnsupportedNaryFlowConnection","The physical solver requires explicit two-ended connections around a Junction. Preserve this multi-ended RDF connection for authoring, or model its branch junction before simulation.",vec![connection.id.clone()])]);
        }
        let (Some(fp), Some(tp)) = (
            graph::entity_port(project, &connection.from.equipment, &connection.from.port),
            graph::entity_port(project, &connection.to.equipment, &connection.to.port),
        ) else {
            continue;
        };
        if !s223_model::media_compatible(&fp.medium, &tp.medium) {
            return Err(vec![graph::diag(
                "MixedMediumConnection",
                "A connection must keep one flow medium",
                vec![connection.id.clone()],
            )]);
        }
        let medium = match s223_model::medium_family(&fp.medium) {
            "air" => FlowMedium::Air,
            "water" => FlowMedium::Water,
            other => {
                return Err(vec![graph::diag(
                    "UnsupportedFlowMedium",
                    format!("No flow solver is defined for medium {other}"),
                    vec![connection.id.clone()],
                )])
            }
        };
        if !((fp.role == "outlet" && tp.role == "inlet")
            || (fp.role == "bidirectional" && tp.role == "bidirectional"))
        {
            return Err(vec![graph::diag(
                "InvalidFlowDirection",
                "Flow edges must connect outlet to inlet ports (or bidirectional pairs)",
                vec![connection.id.clone()],
            )]);
        }
        let from = flatten_alias(
            project,
            graph,
            &connection.from.equipment,
            &connection.from.port,
        )?;
        let to = flatten_alias(
            project,
            graph,
            &connection.to.equipment,
            &connection.to.port,
        )?;
        let from_iri = graph::port_iri(project, &connection.from.equipment, &connection.from.port);
        let to_iri = graph::port_iri(project, &connection.to.equipment, &connection.to.port);
        let conn_iri = format!("{}{}", graph::base(project), connection.id);
        let from_class = match fp.role.as_str() {
            "outlet" => "OutletConnectionPoint",
            "inlet" => "InletConnectionPoint",
            _ => "BidirectionalConnectionPoint",
        };
        let to_class = match tp.role.as_str() {
            "outlet" => "OutletConnectionPoint",
            "inlet" => "InletConnectionPoint",
            _ => "BidirectionalConnectionPoint",
        };
        // The compiler propagates one specific water service through generic
        // valve/pump ports. Validate that exact resolved service, not the raw
        // generic editor declaration that intentionally remains editable.
        let resolved =
            pid_model::connection_medium(project, connection).expect("validated endpoints");
        let from_medium = if fp.medium == "water" {
            resolved
        } else {
            &fp.medium
        };
        let to_medium = if tp.medium == "water" {
            resolved
        } else {
            &tp.medium
        };
        let medium_iri = format!(
            "{S223}{}",
            s223_model::medium_class(from_medium).expect("validated medium")
        );
        let to_medium_iri = format!(
            "{S223}{}",
            s223_model::medium_class(to_medium).expect("validated medium")
        );
        if !graph::asks(graph,&format!("<{conn_iri}> <{RDF_TYPE}> <{S223}Connection> .")) || !graph::asks(
            graph,
            &format!("<{conn_iri}> <{S223}connectsAt> <{from_iri}>, <{to_iri}> ."),
        ) || graph::asks(graph,&format!("<{conn_iri}> <{S223}connectsAt> ?extra . FILTER(?extra != <{from_iri}> && ?extra != <{to_iri}>)"))
            || !graph::asks(graph,&format!("<{from_iri}> <{RDF_TYPE}> <{S223}{from_class}>; <{S223}hasMedium> <{medium_iri}> ."))
            || !graph::asks(graph,&format!("<{to_iri}> <{RDF_TYPE}> <{S223}{to_class}>; <{S223}hasMedium> <{to_medium_iri}> .")) {
            return Err(vec![graph::diag(
                "GraphConnectionMismatch",
                "Compiled S223 graph does not preserve this directed connection",
                vec![connection.id.clone()],
            )]);
        }
        let opposite_from = match from_class {
            "OutletConnectionPoint" => "InletConnectionPoint",
            "InletConnectionPoint" => "OutletConnectionPoint",
            _ => "",
        };
        let opposite_to = match to_class {
            "OutletConnectionPoint" => "InletConnectionPoint",
            "InletConnectionPoint" => "OutletConnectionPoint",
            _ => "",
        };
        if (!opposite_from.is_empty()
            && graph::asks(
                graph,
                &format!("<{from_iri}> <{RDF_TYPE}> <{S223}{opposite_from}> ."),
            ))
            || (!opposite_to.is_empty()
                && graph::asks(
                    graph,
                    &format!("<{to_iri}> <{RDF_TYPE}> <{S223}{opposite_to}> ."),
                ))
        {
            return Err(vec![graph::diag(
                "GraphPortMismatch",
                "Compiled graph assigns an incompatible flow direction to a connected port",
                vec![connection.id.clone()],
            )]);
        }
        for (id, endpoint_role) in [(&from, fp.air_role()), (&to, tp.air_role())] {
            let eq = project
                .equipment
                .iter()
                .find(|e| e.id == *id)
                .ok_or_else(|| {
                    vec![graph::diag(
                        "MissingFlowNode",
                        "Flattened connection endpoint is not equipment",
                        vec![id.clone()],
                    )]
                })?;
            let definition = catalog
                .iter()
                .find(|t| t.id == eq.template)
                .ok_or_else(|| {
                    vec![graph::diag(
                        "UnsupportedFlowComponent",
                        "Connected component template has no supported S223 class",
                        vec![eq.id.clone(), eq.template.clone()],
                    )]
                })?;
            if !graph::asks(
                graph,
                &format!(
                    "<{}{}> <{RDF_TYPE}> <{S223}{}> .",
                    graph::base(project),
                    eq.id,
                    definition.s223_class
                ),
            ) || catalog.iter().any(|known| {
                known.s223_class != definition.s223_class
                    && !s223_model::class_is_a(&definition.s223_class, &known.s223_class)
                    && graph::asks(
                        graph,
                        &format!(
                            "<{}{}> <{RDF_TYPE}> <{S223}{}> .",
                            graph::base(project),
                            eq.id,
                            known.s223_class
                        ),
                    )
            }) {
                return Err(vec![graph::diag(
                    "GraphComponentMismatch",
                    "Compiled graph type does not match the supported component template",
                    vec![eq.id.clone(), eq.template.clone()],
                )]);
            }
            let prescribed_water = project
                .properties
                .iter()
                .find(|p| {
                    p.owner == eq.id
                        && p.value.is_some()
                        && [
                            "http://qudt.org/vocab/quantitykind/Temperature",
                            "http://qudt.org/vocab/quantitykind/ThermodynamicTemperature",
                        ]
                        .contains(&p.quantity_kind.as_str())
                })
                .and_then(|p| {
                    p.value.as_deref()?.parse::<f64>().ok().map(|value| {
                        (
                            p.id.clone(),
                            if p.unit == "http://qudt.org/vocab/unit/K" {
                                value - 273.15
                            } else {
                                value
                            },
                        )
                    })
                });
            let entry = nodes.entry((medium, id.clone())).or_insert(NetworkNode {
                id: id.clone(),
                medium,
                template: eq.template.clone(),
                service: pid_model::connection_medium(project, connection)
                    .unwrap_or("water")
                    .into(),
                prescribed_water_c: prescribed_water.as_ref().map(|(_, value)| *value),
                prescribed_water_property: prescribed_water.map(|(property, _)| property),
                volume_m3: None,
                boundary_role: None,
                boundary_roles: Vec::new(),
            });
            if let Some(role) = endpoint_role {
                if !entry.boundary_roles.iter().any(|item| item == role) {
                    entry.boundary_roles.push(role.to_owned());
                }
            }
            if entry.boundary_role.is_none() {
                entry.boundary_role = endpoint_role.map(str::to_owned);
            }
        }
        edges.push(NetworkEdge {
            id: connection.id.clone(),
            from,
            to,
            medium,
        });
    }
    if edges.is_empty() {
        return Err(vec![graph::diag(
            "EmptyFlowNetwork",
            "No supported air or water connections were found",
            vec![],
        )]);
    }
    for equipment in &project.equipment {
        for port in equipment.ports.iter().filter(|p| p.air_role().is_some()) {
            let medium = match s223_model::medium_family(&port.medium) {
                "air" => FlowMedium::Air,
                "water" => FlowMedium::Water,
                _ => continue,
            };
            let node_id = flatten_alias(project, graph, &equipment.id, &port.id)?;
            let Some(node) = nodes.get_mut(&(medium, node_id.clone())) else {
                continue;
            };
            let role = port.air_role().unwrap();
            let iri = graph::port_iri(project, &equipment.id, &port.id);
            let standard_role = port.semantic_role_name().expect("known role");
            if !graph::asks(
                graph,
                &format!("<{iri}> <{S223}hasRole> <{S223}{standard_role}> ."),
            ) {
                return Err(vec![graph::diag(
                    "GraphBoundaryMismatch",
                    "Compiled graph does not preserve the declared boundary role",
                    vec![equipment.id.clone(), port.id.clone()],
                )]);
            }
            if !node.boundary_roles.iter().any(|r| r == role) {
                node.boundary_roles.push(role.into());
            }
            if node.boundary_role.is_none() {
                node.boundary_role = Some(role.into());
            }
        }
    }
    edges.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(Network {
        nodes: nodes.into_values().collect(),
        edges,
    })
}

fn flatten_alias(
    project: &ProjectDocument,
    graph: &Graph,
    equipment: &str,
    port: &str,
) -> Result<String, Vec<Diagnostic>> {
    let mut current = (equipment.to_string(), port.to_string());
    let mut seen = BTreeSet::new();
    loop {
        if !seen.insert(current.clone()) {
            return Err(vec![graph::diag(
                "PortMappingCycle",
                "mapsTo aliases contain a cycle",
                vec![current.0, current.1],
            )]);
        }
        let mut aliases = Vec::new();
        for e in &project.equipment {
            for p in &e.ports {
                if p.maps_to
                    .as_ref()
                    .is_some_and(|m| m.equipment == current.0 && m.port == current.1)
                {
                    aliases.push((e, p));
                }
            }
        }
        if aliases.len() > 1 {
            return Err(vec![graph::diag(
                "AmbiguousPortMapping",
                "Multiple physical ports map to the same container port",
                vec![current.0, current.1],
            )]);
        }
        let Some((child, child_port)) = aliases.first().copied() else {
            return Ok(current.0);
        };
        let parent_port = graph::entity_port(project, &current.0, &current.1).ok_or_else(|| {
            vec![graph::diag(
                "MissingFlowEndpoint",
                "mapsTo target port is not declared",
                vec![current.0.clone(), current.1.clone()],
            )]
        })?;
        if !s223_model::media_compatible(&child_port.medium, &parent_port.medium)
            || child_port.role != parent_port.role
        {
            return Err(vec![graph::diag(
                "InvalidPortMapping",
                "Mapped endpoint medium or direction differs from its parent",
                vec![child.id.clone(), child_port.id.clone()],
            )]);
        }
        let child_iri = graph::port_iri(project, &child.id, &child_port.id);
        let parent_iri = graph::port_iri(project, &current.0, &current.1);
        if !graph::asks(
            graph,
            &format!("<{child_iri}> <{S223}mapsTo> <{parent_iri}> ."),
        ) || graph::asks(
            graph,
            &format!("<{child_iri}> <{S223}mapsTo> ?other . FILTER(?other != <{parent_iri}>)"),
        ) {
            return Err(vec![graph::diag(
                "GraphMappingMismatch",
                "Compiled graph does not preserve mapsTo alias",
                vec![child.id.clone(), child_port.id.clone()],
            )]);
        }
        current = (child.id.clone(), child_port.id.clone());
    }
}
