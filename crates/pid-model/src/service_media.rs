//! Infer a declared water service through its actual connected hydraulic circuit.
use crate::{Endpoint, ProjectDocument};
use std::collections::BTreeSet;
fn port<'a>(doc: &'a ProjectDocument, ep: &Endpoint) -> Option<&'a crate::Port> {
    doc.equipment
        .iter()
        .find(|e| e.id == ep.equipment)?
        .ports
        .iter()
        .find(|p| p.id == ep.port)
}
fn key(ep: &Endpoint) -> String {
    format!("{}:{}", ep.equipment, ep.port)
}
/// Specific service evidence reachable without crossing a heat exchanger's separate circuits.
pub(crate) fn services<'a>(doc: &'a ProjectDocument, start: &Endpoint) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![start.clone()];
    let mut services = BTreeSet::new();
    while let Some(ep) = pending.pop() {
        if !seen.insert(key(&ep)) {
            continue;
        }
        let Some(p) = port(doc, &ep) else { continue };
        if s223_model::medium_family(&p.medium) != "water" {
            continue;
        }
        if matches!(p.medium.as_str(), "hot-water" | "chilled-water") {
            services.insert(p.medium.as_str());
        }
        if let Some(alias) = &p.maps_to {
            pending.push(alias.clone());
        }
        for owner in &doc.equipment {
            for q in &owner.ports {
                if q.maps_to.as_ref() == Some(&ep) {
                    pending.push(Endpoint {
                        equipment: owner.id.clone(),
                        port: q.id.clone(),
                    });
                }
            }
        }
        let owner = doc.equipment.iter().find(|e| e.id == ep.equipment).unwrap();
        let water: Vec<_> = owner
            .ports
            .iter()
            .filter(|q| s223_model::medium_family(&q.medium) == "water")
            .collect();
        for q in &water {
            if water.len() == 2
                || p.paired_with.as_deref() == Some(&q.id)
                || q.paired_with.as_deref() == Some(&p.id)
            {
                pending.push(Endpoint {
                    equipment: ep.equipment.clone(),
                    port: q.id.clone(),
                });
            }
        }
        for c in &doc.connections {
            let endpoints: Vec<_> = [&c.from, &c.to]
                .into_iter()
                .chain(c.branches.iter().flatten())
                .collect();
            if endpoints.iter().any(|other| **other == ep) {
                pending.extend(endpoints.into_iter().cloned());
            }
        }
    }
    services
}
/// Use unique authored service evidence; generic water never guesses across conflicting services.
pub(crate) fn port_medium<'a>(doc: &'a ProjectDocument, ep: &Endpoint) -> Option<&'a str> {
    let p = port(doc, ep)?;
    if p.medium != "water" {
        return Some(&p.medium);
    }
    let values = services(doc, ep);
    Some(if values.len() == 1 {
        values.into_iter().next().unwrap()
    } else {
        &p.medium
    })
}
