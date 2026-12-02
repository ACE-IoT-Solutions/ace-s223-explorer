use pid_model::{Diagnostic, ProjectDocument};
use s223_rdf::Graph;
use std::collections::{BTreeMap, BTreeSet};
mod graph;
mod water;
use graph::{
    asks, base, diag, mapped_child, port_iri, source_boundary, verified_air_edges, RDF_TYPE, S223,
};

#[derive(Clone, Debug)]
pub(crate) struct AirTopology {
    pub air_path: Vec<String>,
    pub water_path: Vec<String>,
    pub mixer_id: String,
    pub zone_space_id: String,
    pub exhaust_boundary: String,
    pub outdoor_damper_id: String,
    pub return_damper_id: String,
    pub supply_fan_id: String,
}

pub(crate) fn derive_topology(
    project: &ProjectDocument,
    graph: &Graph,
) -> Result<AirTopology, Vec<Diagnostic>> {
    let ahus = project
        .equipment
        .iter()
        .filter(|e| e.template == "air-handling-unit")
        .collect::<Vec<_>>();
    if ahus.len() != 1 {
        return Err(vec![diag(
            "UnsupportedTopology",
            "Simulation requires exactly one AHU",
            ahus.iter().map(|e| e.id.clone()).collect(),
        )]);
    }
    let ahu = ahus[0].id.as_str();
    let outdoor = source_boundary(project, graph, ahu, "outdoor-air").map_err(|d| vec![d])?;
    let return_air = source_boundary(project, graph, ahu, "return-air").map_err(|d| vec![d])?;
    let supply = source_boundary(project, graph, ahu, "supply-air").map_err(|d| vec![d])?;
    let outdoor_damper =
        mapped_child(project, graph, ahu, &outdoor.id, "damper", "inlet").map_err(|d| vec![d])?;
    let return_damper = mapped_child(project, graph, ahu, &return_air.id, "damper", "inlet")
        .map_err(|d| vec![d])?;
    let supply_fan =
        mapped_child(project, graph, ahu, &supply.id, "fan", "outlet").map_err(|d| vec![d])?;
    let mixers = project
        .equipment
        .iter()
        .filter(|e| e.template == "junction")
        .collect::<Vec<_>>();
    if mixers.len() != 1 {
        return Err(vec![diag(
            "UnsupportedTopology",
            "One air mixing Junction is required",
            mixers.iter().map(|e| e.id.clone()).collect(),
        )]);
    }
    let mixer = mixers[0].id.as_str();
    let mixer_iri = format!("{}{mixer}", base(project));
    if !asks(
        graph,
        &format!("<{mixer_iri}> <{RDF_TYPE}> <{S223}Junction> ."),
    ) {
        return Err(vec![diag(
            "GraphMixerMismatch",
            "Compiled graph does not type the declared mixing node as s223:Junction",
            vec![mixer.into()],
        )]);
    }
    let ahu_resource = format!("{}{ahu}", base(project));
    if !asks(
        graph,
        &format!("<{ahu_resource}> <{S223}contains> <{mixer_iri}> ."),
    ) {
        return Err(vec![diag(
            "GraphContainmentMismatch",
            "Compiled graph does not preserve the mixer host AHU",
            vec![ahu.into(), mixer.into()],
        )]);
    }
    let zones = project
        .zones
        .iter()
        .filter_map(|z| z.air_space.as_deref())
        .collect::<Vec<_>>();
    if zones.len() != 1 {
        return Err(vec![diag(
            "UnsupportedTopology",
            "Exactly one served HVAC DomainSpace must be declared",
            vec![],
        )]);
    }
    let zone_space = zones[0];
    let space = project
        .equipment
        .iter()
        .find(|e| e.id == zone_space && e.template == "zone-air-space")
        .ok_or_else(|| {
            vec![diag(
                "MissingAirDomain",
                "Served Zone DomainSpace is missing",
                vec![zone_space.into()],
            )]
        })?;
    let exhaust = space
        .ports
        .iter()
        .filter(|p| {
            p.boundary_role.as_deref() == Some("exhaust-air")
                && p.role == "outlet"
                && p.medium == "air"
        })
        .collect::<Vec<_>>();
    if exhaust.len() != 1 {
        return Err(vec![diag(
            "MissingAirBoundary",
            "Served DomainSpace needs one explicit exhaust-air outlet",
            vec![zone_space.into()],
        )]);
    }
    let exhaust = exhaust[0];
    let exhaust_iri = port_iri(project, zone_space, &exhaust.id);
    if !asks(
        graph,
        &format!(
            "<{exhaust_iri}> <{}airBoundaryRole> \"exhaust-air\" .",
            pid_model::APP_NS
        ),
    ) || !asks(
        graph,
        &format!(
            "<{}{}> <{S223}hasOptionalConnectionPoint> <{exhaust_iri}> .",
            base(project),
            zone_space
        ),
    ) {
        return Err(vec![diag(
            "GraphBoundaryMismatch",
            "Compiled graph lacks DomainSpace exhaust boundary",
            vec![zone_space.into(), exhaust.id.clone()],
        )]);
    }
    let zone_iri = format!("{}{zone_space}", base(project));
    if !asks(
        graph,
        &format!("<{zone_iri}> <{RDF_TYPE}> <{S223}DomainSpace> ."),
    ) {
        return Err(vec![diag(
            "GraphAirDomainMismatch",
            "Served air space is not compiled as s223:DomainSpace",
            vec![zone_space.into()],
        )]);
    }
    let physical_space = project
        .zones
        .iter()
        .find(|zone| zone.air_space.as_deref() == Some(zone_space))
        .ok_or_else(|| {
            vec![diag(
                "MissingAirDomain",
                "DomainSpace is not enclosed by a modeled PhysicalSpace",
                vec![zone_space.into()],
            )]
        })?;
    let physical_iri = format!("{}{}", base(project), physical_space.id);
    if !asks(
        graph,
        &format!("<{physical_iri}> <{S223}encloses> <{zone_iri}> ."),
    ) {
        return Err(vec![diag(
            "GraphAirDomainMismatch",
            "Compiled PhysicalSpace does not enclose this DomainSpace",
            vec![physical_space.id.clone(), zone_space.into()],
        )]);
    }
    let edges = verified_air_edges(project, graph).map_err(|d| vec![d])?;
    let mut adjacency: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (from, to) in &edges {
        adjacency.entry(from).or_default().push(to);
    }
    if adjacency.get(outdoor_damper).map(Vec::as_slice) != Some([mixer].as_slice())
        || adjacency.get(return_damper).map(Vec::as_slice) != Some([mixer].as_slice())
        || adjacency.get(zone_space).map(Vec::as_slice) != Some([return_damper].as_slice())
    {
        return Err(vec![diag("UnsupportedMixTopology", "Outdoor and return dampers must feed the mixer, with the DomainSpace return connected to its mapped damper", vec![mixer.into(), zone_space.into()])]);
    }
    let mut air_path = Vec::new();
    let mut current = mixer;
    let mut seen = BTreeSet::new();
    seen.insert(current);
    loop {
        let next = adjacency.get(current).map(Vec::as_slice).unwrap_or(&[]);
        if next.len() != 1 {
            return Err(vec![diag(
                "UnsupportedAirBranch",
                "Supply path must have one downstream connection at each node",
                vec![current.into()],
            )]);
        }
        current = next[0];
        if current == zone_space {
            break;
        }
        if !seen.insert(current) {
            return Err(vec![diag(
                "UnsupportedAirCycle",
                "Supply path contains a cycle before the served DomainSpace",
                vec![current.into()],
            )]);
        }
        if current == outdoor_damper || current == return_damper || current == ahu {
            return Err(vec![diag(
                "UnsupportedAirPath",
                "Supply path enters an intake or AHU boundary unexpectedly",
                vec![current.into()],
            )]);
        }
        air_path.push(current.to_string());
    }
    for template in ["water-coil", "fan"] {
        if !air_path.iter().any(|id| {
            project
                .equipment
                .iter()
                .any(|e| e.id == *id && e.template == template)
        }) {
            return Err(vec![diag(
                "UnsupportedTopology",
                format!("Derived supply path lacks required {template}"),
                air_path.clone(),
            )]);
        }
    }
    let vavs = project
        .equipment
        .iter()
        .filter(|e| e.template == "vav-terminal")
        .collect::<Vec<_>>();
    if vavs.len() != 1 {
        return Err(vec![diag(
            "UnsupportedTopology",
            "Exactly one VAV terminal must serve the modeled DomainSpace",
            vavs.iter().map(|e| e.id.clone()).collect(),
        )]);
    }
    let vav = vavs[0];
    let vav_in = vav
        .ports
        .iter()
        .filter(|p| p.medium == "air" && p.role == "inlet")
        .collect::<Vec<_>>();
    let vav_out = vav
        .ports
        .iter()
        .filter(|p| p.medium == "air" && p.role == "outlet")
        .collect::<Vec<_>>();
    if vav_in.len() != 1 || vav_out.len() != 1 {
        return Err(vec![diag(
            "UnsupportedVavInterface",
            "VAV terminal needs one air inlet and one air outlet",
            vec![vav.id.clone()],
        )]);
    }
    let vav_damper_in = mapped_child(project, graph, &vav.id, &vav_in[0].id, "damper", "inlet")
        .map_err(|d| vec![d])?;
    let vav_damper_out = mapped_child(project, graph, &vav.id, &vav_out[0].id, "damper", "outlet")
        .map_err(|d| vec![d])?;
    if vav_damper_in != vav_damper_out
        || !air_path.iter().any(|id| id == vav_damper_in)
        || !asks(
            graph,
            &format!(
                "<{}{}> <{S223}contains> <{}{}> .",
                base(project),
                vav.id,
                base(project),
                vav_damper_in
            ),
        )
    {
        return Err(vec![diag(
            "GraphVavMismatch",
            "Compiled flow path must traverse the damper contained by and mapped to both VAV ports",
            vec![vav.id.clone(), vav_damper_in.into()],
        )]);
    }
    if !air_path.iter().any(|id| id == supply_fan)
        || air_path
            .iter()
            .filter(|id| {
                project
                    .equipment
                    .iter()
                    .any(|e| e.id == ***id && e.template == "water-coil")
            })
            .count()
            != 1
    {
        return Err(vec![diag(
            "UnsupportedTopology",
            "Derived path must include exactly one mapped fan and one coil",
            air_path.clone(),
        )]);
    }
    let air_nodes = project
        .equipment
        .iter()
        .filter(|e| {
            e.ports.iter().any(|p| p.medium == "air")
                && e.template != "air-handling-unit"
                && e.template != "vav-terminal"
                && e.template != "temperature-sensor"
        })
        .map(|e| e.id.as_str())
        .collect::<BTreeSet<_>>();
    let expected_nodes = air_path
        .iter()
        .map(String::as_str)
        .chain([mixer, zone_space, outdoor_damper, return_damper])
        .collect::<BTreeSet<_>>();
    if air_nodes != expected_nodes || edges.len() != air_path.len() + 4 {
        return Err(vec![diag("UnsupportedAirBranch", "Every modeled air component must lie on the two intake branches, one supply path, or return branch", air_nodes.difference(&expected_nodes).map(|id| (*id).into()).collect())]);
    }
    let water_path = water::derive_water_path(project, graph)?;
    let ahu_iri = format!("{}{ahu}", base(project));
    for child in project.equipment.iter().filter(|e| {
        e.contained_in.as_deref() == Some(ahu)
            && e.template != "junction"
            && e.template != "zone-air-space"
    }) {
        let child_iri = format!("{}{}", base(project), child.id);
        if !asks(
            graph,
            &format!("<{ahu_iri}> <{S223}contains> <{child_iri}> ."),
        ) {
            return Err(vec![diag(
                "GraphContainmentMismatch",
                "Compiled graph does not contain declared AHU child equipment",
                vec![ahu.into(), child.id.clone()],
            )]);
        }
    }
    Ok(AirTopology {
        air_path,
        water_path,
        mixer_id: mixer.into(),
        zone_space_id: zone_space.into(),
        exhaust_boundary: exhaust.id.clone(),
        outdoor_damper_id: outdoor_damper.into(),
        return_damper_id: return_damper.into(),
        supply_fan_id: supply_fan.into(),
    })
}

pub(crate) fn resolve_actuated_valve(
    project: &ProjectDocument,
    graph: &Graph,
    water_path: &[String],
    function: &pid_model::FunctionBlock,
) -> Result<String, Vec<Diagnostic>> {
    let property_id = function
        .bindings
        .iter()
        .find(|b| b.port == "y")
        .map(|b| b.property.as_str())
        .ok_or_else(|| {
            vec![diag(
                "MissingActuationBinding",
                "Controller output y must bind a valve command property",
                vec![function.id.clone()],
            )]
        })?;
    let property = project
        .properties
        .iter()
        .find(|p| p.id == property_id)
        .ok_or_else(|| {
            vec![diag(
                "MissingActuationProperty",
                "Controller output property is absent",
                vec![function.id.clone(), property_id.into()],
            )]
        })?;
    let valve = project
        .equipment
        .iter()
        .find(|e| e.id == property.owner)
        .filter(|e| e.template == "control-valve")
        .ok_or_else(|| {
            vec![diag(
                "InvalidActuatorOwner",
                "Controller output property owner must be a control valve",
                vec![property_id.into(), property.owner.clone()],
            )]
        })?;
    let valve_iri = format!("{}{valve_id}", base(project), valve_id = valve.id);
    let property_iri = format!("{}{property_id}", base(project));
    if !water_path.contains(&valve.id)
        || !asks(
            graph,
            &format!("<{valve_iri}> <{S223}actuatedByProperty> <{property_iri}> ."),
        )
    {
        return Err(vec![diag(
            "UnconnectedActuator",
            "Bound valve owner must be on the compiled water path and graph-actuated by its command property",
            vec![function.id.clone(), valve.id.clone(), property_id.into()],
        )]);
    }
    Ok(valve.id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflicting_compiled_boundary_role_is_rejected() {
        let project =
            pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let graph = pid_model::compile(&project).unwrap();
        graph
            .add_literal(
                "urn:pid:reference-vav:port:ahu:outdoor-air-in",
                "urn:ace:s223-portal:airBoundaryRole",
                "return-air",
            )
            .unwrap();
        let errors = derive_topology(&project, &graph).unwrap_err();
        assert!(errors.iter().any(|d| d.code == "GraphBoundaryMismatch"));
    }
}
