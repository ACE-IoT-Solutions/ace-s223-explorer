use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// Validate System ids, membership, nesting, assembly associations, and boundary ports.
pub fn validate_systems(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let systems: BTreeMap<&str, &System> = doc
        .systems
        .iter()
        .flatten()
        .map(|system| (system.id.as_str(), system))
        .collect();
    let equipment: BTreeMap<&str, &Equipment> = doc
        .equipment
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect();
    let mut ids = BTreeSet::new();
    let mut assemblies = BTreeSet::new();
    let mut boundary_owners = BTreeMap::new();
    for system in doc.systems.iter().flatten() {
        if !valid_id(&system.id) || !ids.insert(system.id.as_str()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Invalid or duplicate System id {}", system.id),
                vec![system.id.clone()],
            ));
        }
        let mut members = BTreeSet::new();
        for member in &system.members {
            if !members.insert(member.as_str()) {
                out.push(diag(
                    "DuplicateSystemMember",
                    Severity::Error,
                    "A System member may appear only once".into(),
                    vec![system.id.clone(), member.clone()],
                ));
            }
            if let Some(item) = equipment.get(member.as_str()) {
                if item.template == "zone-air-space" {
                    out.push(diag("InvalidSystemMemberType", Severity::Error,
                        "S223 System members must be Equipment, Junction, or nested System resources".into(),
                        vec![system.id.clone(), member.clone()]));
                }
            } else if !systems.contains_key(member.as_str()) {
                out.push(diag(
                    "MissingSystemMember",
                    Severity::Error,
                    "System member must reference equipment or another System".into(),
                    vec![system.id.clone(), member.clone()],
                ));
            }
        }
        if let Some(assembly) = &system.assembly_equipment_id {
            if !members.contains(assembly.as_str()) || !equipment.contains_key(assembly.as_str()) {
                out.push(diag(
                    "InvalidAssemblyEquipment",
                    Severity::Error,
                    "assemblyEquipmentId must identify direct equipment membership".into(),
                    vec![system.id.clone(), assembly.clone()],
                ));
            }
            if !assemblies.insert(assembly.as_str()) {
                out.push(diag(
                    "DuplicateAssemblyEquipment",
                    Severity::Error,
                    "Equipment can be the visible assembly frame for only one System".into(),
                    vec![system.id.clone(), assembly.clone()],
                ));
            }
        }
        let mut descendants = BTreeSet::new();
        let mut pending = system.members.clone();
        while let Some(member) = pending.pop() {
            if descendants.insert(member.clone()) {
                if let Some(nested) = systems.get(member.as_str()) {
                    pending.extend(nested.members.iter().cloned());
                }
            }
        }
        for endpoint in &system.boundary_connection_points {
            let cp = format!("{}:{}", endpoint.equipment, endpoint.port);
            if let Some(previous) = boundary_owners.insert(cp.clone(), system.id.clone()) {
                out.push(diag(
                    "DuplicateSystemBoundaryOwner",
                    Severity::Error,
                    "A boundary ConnectionPoint belongs to one System.".into(),
                    vec![previous, system.id.clone(), cp],
                ));
            }
            let port_exists = equipment
                .get(endpoint.equipment.as_str())
                .is_some_and(|item| item.ports.iter().any(|port| port.id == endpoint.port));
            if !descendants.contains(&endpoint.equipment)
                || !port_exists
                || endpoint_connected(doc, &endpoint.equipment, &endpoint.port)
                || equipment
                    .get(endpoint.equipment.as_str())
                    .is_some_and(|node| node.contained_in.is_some())
            {
                out.push(diag("InvalidSystemBoundaryConnectionPoint", Severity::Error,
                    "Boundary connection point must belong to equipment reachable through System membership".into(),
                    vec![system.id.clone(), endpoint.equipment.clone(), endpoint.port.clone()]));
            }
        }
    }
    fn visit<'a>(
        id: &'a str,
        systems: &BTreeMap<&'a str, &'a System>,
        visiting: &mut BTreeSet<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> bool {
        if done.contains(id) {
            return false;
        }
        if !visiting.insert(id) {
            return true;
        }
        let cycle = systems.get(id).is_some_and(|system| {
            system
                .members
                .iter()
                .filter(|member| systems.contains_key(member.as_str()))
                .any(|member| visit(member, systems, visiting, done))
        });
        visiting.remove(id);
        done.insert(id);
        cycle
    }
    let mut done = BTreeSet::new();
    for system in doc.systems.iter().flatten() {
        if visit(
            system.id.as_str(),
            &systems,
            &mut BTreeSet::new(),
            &mut done,
        ) {
            out.push(diag(
                "CyclicSystemMembership",
                Severity::Error,
                "Nested System membership cannot form a cycle".into(),
                vec![system.id.clone()],
            ));
        }
    }
    out
}

pub(crate) fn emit(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let base = format!("urn:pid:{}:entity:", doc.project.id);
    let ports = format!("urn:pid:{}:port:", doc.project.id);
    let ns = s223_rdf::S223_NS;
    for system in doc.systems.iter().flatten() {
        let subject = format!("{base}{}", system.id);
        for (predicate, object) in [(
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            format!("{ns}System"),
        )] {
            graph
                .add_iri(&subject, predicate, &object)
                .map_err(rdf_error)?;
        }
        graph
            .add_literal(
                &subject,
                "http://www.w3.org/2000/01/rdf-schema#label",
                &system.name,
            )
            .map_err(rdf_error)?;
        for member in &system.members {
            graph
                .add_iri(
                    &subject,
                    &format!("{ns}hasMember"),
                    &format!("{base}{member}"),
                )
                .map_err(rdf_error)?;
        }
        for cp in &system.boundary_connection_points {
            graph
                .add_iri(
                    &subject,
                    &format!("{ns}hasBoundaryConnectionPoint"),
                    &format!("{ports}{}:{}", cp.equipment, cp.port),
                )
                .map_err(rdf_error)?;
        }
        if let Some(equipment) = &system.assembly_equipment_id {
            graph
                .add_iri(
                    &subject,
                    &format!("{APP_NS}assemblyEquipment"),
                    &format!("{base}{equipment}"),
                )
                .map_err(rdf_error)?;
        }
    }
    Ok(())
}

fn rdf_error(error: s223_rdf::RdfError) -> Vec<Diagnostic> {
    vec![diag("RdfError", Severity::Error, error.to_string(), vec![])]
}
