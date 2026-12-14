use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// Validate ids, references, ports, medium compatibility, and directed roles.
pub fn validate(doc: &ProjectDocument) -> Vec<Diagnostic> {
    match crate::brick_authoring::materialize_legacy(doc) {
        Ok(canonical) => validate_current(&canonical),
        Err(diagnostics) => diagnostics,
    }
}
pub(crate) fn validate_current(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut out = crate::brick_groups::validate(doc);
    let mut ids = BTreeSet::new();
    let mut eq = BTreeMap::new();
    if doc.schema != SCHEMA {
        out.push(diag(
            "UnsupportedSchema",
            Severity::Error,
            format!("Expected {SCHEMA}"),
            vec![],
        ));
    }
    if !valid_id(&doc.project.id) {
        out.push(diag(
            "InvalidId",
            Severity::Error,
            "Project id is not URI-safe".into(),
            vec![doc.project.id.clone()],
        ));
    }
    let catalog = s223_model::equipment_catalog();
    for e in &doc.equipment {
        if !valid_id(&e.id) || !ids.insert(e.id.clone()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Invalid or duplicate id {}", e.id),
                vec![e.id.clone()],
            ));
        }
        eq.insert(e.id.as_str(), e);
        let mut p = BTreeSet::new();
        for port in &e.ports {
            if !s223_model::accepted_media().contains(&port.medium.as_str()) {
                out.push(diag(
                    "UnknownMedium",
                    Severity::Error,
                    format!("Unsupported physical medium {}", port.medium),
                    vec![e.id.clone(), port.id.clone()],
                ));
            }
            if !valid_id(&port.id) || !p.insert(port.id.as_str()) {
                out.push(diag(
                    "InvalidOrDuplicatePort",
                    Severity::Error,
                    format!("Invalid or duplicate port {}", port.id),
                    vec![e.id.clone(), port.id.clone()],
                ));
            }
            if !matches!(port.role.as_str(), "inlet" | "outlet" | "bidirectional") {
                out.push(diag(
                    "InvalidPortRole",
                    Severity::Error,
                    "Port role is unsupported".into(),
                    vec![e.id.clone(), port.id.clone()],
                ));
            }
        }
        if !catalog.iter().any(|t| t.id == e.template) {
            out.push(diag(
                "UnknownTemplate",
                Severity::Error,
                format!("Unknown equipment template {}", e.template),
                vec![e.id.clone()],
            ));
        }
    }
    for z in &doc.zones {
        if !valid_id(&z.id) || !ids.insert(z.id.clone()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Invalid or duplicate id {}", z.id),
                vec![z.id.clone()],
            ));
        }
    }
    let known: BTreeSet<&str> = doc
        .equipment
        .iter()
        .map(|e| e.id.as_str())
        .chain(doc.zones.iter().map(|z| z.id.as_str()))
        .chain(
            doc.systems
                .iter()
                .flatten()
                .map(|system| system.id.as_str()),
        )
        .collect();
    let hosts: BTreeSet<&str> = known
        .iter()
        .copied()
        .filter(|id| !doc.zones.iter().any(|zone| zone.id == *id))
        .collect();
    let props: BTreeSet<&str> = doc.properties.iter().map(|p| p.id.as_str()).collect();
    for p in &doc.properties {
        if !valid_id(&p.id) || !ids.insert(p.id.clone()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Invalid or duplicate id {}", p.id),
                vec![p.id.clone()],
            ));
        }
        if !resource_exists(doc, &p.owner) {
            out.push(diag(
                "MissingPropertyOwner",
                Severity::Error,
                "Property owner does not exist".into(),
                vec![p.id.clone(), p.owner.clone()],
            ));
        }
    }
    for s in &doc.sensors {
        if !valid_id(&s.id) || !ids.insert(s.id.clone()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Invalid or duplicate id {}", s.id),
                vec![s.id.clone()],
            ));
        }
        if !eq.contains_key(s.equipment.as_str())
            || !props.contains(s.observes.as_str())
            || !props.contains(s.property.as_str())
        {
            out.push(diag(
                "MissingSensorReference",
                Severity::Error,
                "Sensor equipment or property reference does not exist".into(),
                vec![
                    s.id.clone(),
                    s.equipment.clone(),
                    s.observes.clone(),
                    s.property.clone(),
                ],
            ));
        }
    }
    let mut blocks = BTreeSet::new();
    for b in &doc.function_blocks {
        if !valid_id(&b.id) || !ids.insert(b.id.clone()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Invalid or duplicate id {}", b.id),
                vec![b.id.clone()],
            ));
        }
        if !hosts.contains(b.equipment.as_str()) {
            out.push(diag(
                "MissingFunctionBlockEquipment",
                Severity::Error,
                "Function host must identify Equipment or a declared System".into(),
                vec![b.id.clone(), b.equipment.clone()],
            ));
        }
        for binding in &b.bindings {
            if !props.contains(binding.property.as_str()) {
                out.push(diag(
                    "MissingBindingProperty",
                    Severity::Error,
                    "Function block binding property does not exist".into(),
                    vec![b.id.clone(), binding.property.clone()],
                ));
            }
            if !blocks.insert((b.id.as_str(), binding.port.as_str())) {
                out.push(diag(
                    "DuplicateBinding",
                    Severity::Error,
                    "Function block port is bound more than once".into(),
                    vec![b.id.clone(), binding.port.clone()],
                ));
            }
        }
    }
    for c in &doc.brick_containers {
        if !valid_id(&c.id) || !ids.insert(c.id.clone()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Invalid or duplicate id {}", c.id),
                vec![c.id.clone()],
            ));
        }
        for m in &c.members {
            if !eq.contains_key(m.as_str()) {
                out.push(diag(
                    "MissingContainerMember",
                    Severity::Error,
                    "Brick container member does not exist".into(),
                    vec![c.id.clone(), m.clone()],
                ));
            }
        }
    }
    for e in &doc.equipment {
        if let Some(c) = &e.brick_container {
            if !doc.brick_containers.iter().any(|x| &x.id == c) {
                out.push(diag(
                    "MissingBrickContainer",
                    Severity::Error,
                    "Equipment Brick container does not exist".into(),
                    vec![e.id.clone(), c.clone()],
                ));
            }
        }
    }
    for c in &doc.connections {
        if !valid_id(&c.id) || !ids.insert(c.id.clone()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Invalid or duplicate id {}", c.id),
                vec![c.id.clone()],
            ));
        }
        let find = |ep: &Endpoint| {
            eq.get(ep.equipment.as_str())
                .and_then(|e| e.ports.iter().find(|p| p.id == ep.port))
        };
        let (Some(a), Some(b)) = (find(&c.from), find(&c.to)) else {
            out.push(diag(
                "MissingEndpoint",
                Severity::Error,
                "Connection refers to a missing equipment or port".into(),
                vec![
                    c.id.clone(),
                    c.from.equipment.clone(),
                    c.from.port.clone(),
                    c.to.equipment.clone(),
                    c.to.port.clone(),
                ],
            ));
            continue;
        };
        if !s223_model::media_compatible(&a.medium, &b.medium) {
            out.push(diag(
                "MediumMismatch",
                Severity::Error,
                "Connected ports use different media".into(),
                vec![
                    c.id.clone(),
                    c.from.equipment.clone(),
                    c.to.equipment.clone(),
                ],
            ));
        }
        for branch in c.branches.iter().flatten() {
            match find(branch) {
                None => out.push(diag(
                    "MissingEndpoint",
                    Severity::Error,
                    "Connection branch names a missing endpoint".into(),
                    vec![c.id.clone(), branch.equipment.clone(), branch.port.clone()],
                )),
                Some(port) if !s223_model::media_compatible(&a.medium, &port.medium) => {
                    out.push(diag(
                        "MediumMismatch",
                        Severity::Error,
                        "Connection branches require compatible media".into(),
                        vec![c.id.clone(), branch.equipment.clone()],
                    ))
                }
                _ => {}
            }
        }
        if a.medium == "water" && crate::service_media::services(doc, &c.from).len() > 1 {
            out.push(diag("ConflictingWaterServices",Severity::Error,"Generic water circuit reaches multiple incompatible declared services; separate its hydraulic circuits.".into(),vec![c.id.clone()]));
        }
        if a.role == "inlet" || b.role == "outlet" {
            out.push(diag(
                "InvalidDirection",
                Severity::Error,
                "Connections must run outlet to inlet".into(),
                vec![c.id.clone(), c.from.port.clone(), c.to.port.clone()],
            ));
        }
    }
    for system in doc.systems.iter().flatten() {
        if !ids.insert(system.id.clone()) {
            out.push(diag(
                "InvalidOrDuplicateId",
                Severity::Error,
                format!("Duplicate id {}", system.id),
                vec![system.id.clone()],
            ));
        }
    }
    out.extend(crate::design_values::validate(doc));
    out.extend(crate::systems::validate_systems(doc));
    out.extend(crate::semantic::validate_semantics(doc));
    out.extend(crate::hierarchy::validate(doc));
    out.extend(crate::port_semantics::validate(doc));
    out.extend(crate::resources::validate(doc));
    out.extend(crate::brick_authoring::validate_presets(doc));
    out.extend(crate::observation::validate(doc));
    out
}
