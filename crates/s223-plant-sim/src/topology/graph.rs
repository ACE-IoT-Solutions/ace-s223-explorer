use pid_model::{Diagnostic, ProjectDocument, Severity};
use s223_rdf::{Graph, QueryResults};

pub(super) const S223: &str = "http://data.ashrae.org/standard223#";
pub(super) const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

pub(super) fn diag(code: &str, message: impl Into<String>, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        code: code.into(),
        severity: Severity::Error,
        message: message.into(),
        targets,
    }
}

pub(super) fn asks(graph: &Graph, pattern: &str) -> bool {
    matches!(
        graph.query(&format!("ASK {{ {pattern} }}")),
        Ok(QueryResults::Boolean(true))
    )
}

pub(super) fn base(project: &ProjectDocument) -> String {
    format!("urn:pid:{}:entity:", project.project.id)
}

pub(super) fn port_iri(project: &ProjectDocument, equipment: &str, port: &str) -> String {
    format!("urn:pid:{}:port:{equipment}:{port}", project.project.id)
}

pub(super) fn entity_port<'a>(
    project: &'a ProjectDocument,
    equipment: &str,
    port: &str,
) -> Option<&'a pid_model::Port> {
    project
        .equipment
        .iter()
        .find(|e| e.id == equipment)?
        .ports
        .iter()
        .find(|p| p.id == port)
}

pub(super) fn source_boundary<'a>(
    project: &'a ProjectDocument,
    graph: &Graph,
    ahu: &str,
    role: &str,
) -> Result<&'a pid_model::Port, Diagnostic> {
    let matches = project
        .equipment
        .iter()
        .find(|e| e.id == ahu)
        .into_iter()
        .flat_map(|e| e.ports.iter())
        .filter(|p| p.boundary_role.as_deref() == Some(role))
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err(diag(
            "MissingAirBoundary",
            format!("AHU needs one {role} boundary"),
            vec![ahu.into()],
        ));
    }
    let port = matches[0];
    let iri = port_iri(project, ahu, &port.id);
    let system = format!("urn:pid:{}:system", project.project.id);
    if !asks(
        graph,
        &format!(
            "<{iri}> <{}airBoundaryRole> \"{role}\" .",
            pid_model::APP_NS
        ),
    ) || asks(
        graph,
        &format!(
            "<{iri}> <{}airBoundaryRole> ?role . FILTER(?role != \"{role}\")",
            pid_model::APP_NS
        ),
    ) || !asks(
        graph,
        &format!("<{system}> <{S223}hasBoundaryConnectionPoint> <{iri}> ."),
    ) {
        return Err(diag(
            "GraphBoundaryMismatch",
            format!("Compiled graph lacks {role} boundary metadata"),
            vec![ahu.into(), port.id.clone()],
        ));
    }
    Ok(port)
}

pub(super) fn mapped_child<'a>(
    project: &'a ProjectDocument,
    graph: &Graph,
    ahu: &str,
    parent_port: &str,
    template: &str,
    direction: &str,
) -> Result<&'a str, Diagnostic> {
    let candidates = project
        .equipment
        .iter()
        .filter(|e| e.contained_in.as_deref() == Some(ahu) && e.template == template)
        .flat_map(|e| {
            e.ports
                .iter()
                .filter(move |p| {
                    p.role == direction
                        && p.maps_to
                            .as_ref()
                            .is_some_and(|m| m.equipment == ahu && m.port == parent_port)
                })
                .map(move |_| e.id.as_str())
        })
        .collect::<Vec<_>>();
    if candidates.len() != 1 {
        return Err(diag(
            "MissingMappedAirBoundary",
            format!("Expected one contained {template} {direction} mapped to AHU {parent_port}"),
            vec![ahu.into(), parent_port.into()],
        ));
    }
    let child = candidates[0];
    let child_port = project
        .equipment
        .iter()
        .find(|e| e.id == child)
        .unwrap()
        .ports
        .iter()
        .find(|p| {
            p.role == direction
                && p.maps_to
                    .as_ref()
                    .is_some_and(|m| m.equipment == ahu && m.port == parent_port)
        })
        .unwrap();
    let child_iri = port_iri(project, child, &child_port.id);
    let parent_iri = port_iri(project, ahu, parent_port);
    if !asks(
        graph,
        &format!("<{child_iri}> <{S223}mapsTo> <{parent_iri}> ."),
    ) || asks(
        graph,
        &format!("<{child_iri}> <{S223}mapsTo> ?target . FILTER(?target != <{parent_iri}>)"),
    ) {
        return Err(diag(
            "GraphMappingMismatch",
            "Compiled graph lacks declared AHU mapsTo boundary",
            vec![child.into(), child_port.id.clone()],
        ));
    }
    let ahu_iri = format!("{}{ahu}", base(project));
    let child_iri = format!("{}{child}", base(project));
    let containment = if template == "junction" {
        format!(
            "<{child_iri}> <{}hostedBy> <{ahu_iri}> .",
            pid_model::APP_NS
        )
    } else {
        format!("<{ahu_iri}> <{S223}contains> <{child_iri}> .")
    };
    if !asks(graph, &containment) {
        return Err(diag(
            "GraphContainmentMismatch",
            "Compiled graph does not preserve the AHU hierarchy",
            vec![ahu.into(), child.into()],
        ));
    }
    Ok(child)
}

pub(super) fn canonical_node(
    project: &ProjectDocument,
    graph: &Graph,
    equipment: &str,
    port: &str,
) -> Result<String, Diagnostic> {
    let Some(source) = entity_port(project, equipment, port) else {
        return Err(diag(
            "MissingFlowEndpoint",
            "Air connection endpoint is absent",
            vec![equipment.into(), port.into()],
        ));
    };
    let aliases = project
        .equipment
        .iter()
        .flat_map(|e| {
            e.ports
                .iter()
                .filter(move |p| {
                    p.maps_to
                        .as_ref()
                        .is_some_and(|m| m.equipment == equipment && m.port == port)
                })
                .map(move |p| (e, p))
        })
        .collect::<Vec<_>>();
    if aliases.len() > 1 {
        return Err(diag(
            "AmbiguousPortMapping",
            "More than one physical connection point maps to this container port",
            vec![equipment.into(), port.into()],
        ));
    }
    if let Some((child, child_port)) = aliases.first().copied() {
        let child_iri = port_iri(project, &child.id, &child_port.id);
        let parent_iri = port_iri(project, equipment, port);
        if !asks(
            graph,
            &format!("<{child_iri}> <{S223}mapsTo> <{parent_iri}> ."),
        ) || asks(
            graph,
            &format!("<{child_iri}> <{S223}mapsTo> ?target . FILTER(?target != <{parent_iri}>)"),
        ) {
            return Err(diag(
                "GraphMappingMismatch",
                "Compiled graph lacks endpoint alias mapsTo",
                vec![child.id.clone(), child_port.id.clone()],
            ));
        }
        if child_port.medium != source.medium || child_port.role != source.role {
            return Err(diag(
                "InvalidPortMapping",
                "Mapped endpoint medium or direction differs",
                vec![child.id.clone(), child_port.id.clone()],
            ));
        }
        return Ok(child.id.clone());
    }
    Ok(equipment.into())
}

pub(super) fn verified_air_edges(
    project: &ProjectDocument,
    graph: &Graph,
) -> Result<Vec<(String, String)>, Diagnostic> {
    let mut edges = Vec::new();
    for connection in &project.connections {
        let Some(from) = entity_port(project, &connection.from.equipment, &connection.from.port)
        else {
            continue;
        };
        let Some(to) = entity_port(project, &connection.to.equipment, &connection.to.port) else {
            continue;
        };
        if from.medium != "air" && to.medium != "air" {
            continue;
        }
        if from.medium != "air" || to.medium != "air" || from.role != "outlet" || to.role != "inlet"
        {
            return Err(diag(
                "UnsupportedAirConnection",
                "Air flow edges must connect an air outlet to an air inlet",
                vec![connection.id.clone()],
            ));
        }
        let connection_iri = format!("{}{}", base(project), connection.id);
        let from_iri = port_iri(project, &connection.from.equipment, &connection.from.port);
        let to_iri = port_iri(project, &connection.to.equipment, &connection.to.port);
        if !asks(
            graph,
            &format!("<{connection_iri}> <{S223}connectsAt> <{from_iri}>, <{to_iri}> ."),
        ) || !asks(
            graph,
            &format!("<{from_iri}> <{RDF_TYPE}> <{S223}OutletConnectionPoint> ."),
        ) || !asks(
            graph,
            &format!("<{to_iri}> <{RDF_TYPE}> <{S223}InletConnectionPoint> ."),
        ) {
            return Err(diag(
                "GraphConnectionMismatch",
                "Compiled S223 Connection does not match the declared directed air edge",
                vec![connection.id.clone()],
            ));
        }
        edges.push((
            canonical_node(
                project,
                graph,
                &connection.from.equipment,
                &connection.from.port,
            )?,
            canonical_node(
                project,
                graph,
                &connection.to.equipment,
                &connection.to.port,
            )?,
        ));
    }
    Ok(edges)
}
