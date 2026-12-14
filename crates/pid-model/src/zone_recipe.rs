//! A new semantic Zone starts with an enclosed DomainSpace, not an invalid empty list.
use crate::{Equipment, Point, ProjectDocument, Zone};
/// Complete one newly authored HVAC Zone with a port-free area and its physical enclosure.
/// Ports are added explicitly when the author models actual service interfaces.
pub(crate) fn complete(doc: &ProjectDocument, id: &str) -> ProjectDocument {
    let mut next = doc.clone();
    let zone = next
        .semantic_zones
        .as_ref()
        .and_then(|zs| zs.iter().find(|z| z.id == id))
        .expect("created Zone");
    if !zone.domain_spaces.is_empty() {
        return next;
    }
    let point = zone.layout.clone().unwrap_or(Point { x: 80.0, y: 80.0 });
    let name = zone.name.clone();
    let domain = zone.domain.clone();
    let domain_id = crate::equipment_composites::allocate(&next, &format!("{id}-domain-space"));
    next.equipment.push(Equipment {
        physical_location: None,
        id: domain_id.clone(),
        name: format!("{name} air domain"),
        template: "zone-air-space".into(),
        roles: None,
        actuates: None,
        contained_in: None,
        domain: Some(domain),
        layout: Point {
            x: point.x + 48.0,
            y: point.y + 96.0,
        },
        brick_container: None,
        brick_class_iri: None,
        ports: vec![],
    });
    let physical = crate::equipment_composites::allocate(&next, &format!("{id}-physical-space"));
    next.zones.push(Zone {
        id: physical,
        name: format!("{name} physical space"),
        air_space: Some(domain_id.clone()),
        contained_in: None,
    });
    next.semantic_zones
        .as_mut()
        .unwrap()
        .iter_mut()
        .find(|z| z.id == id)
        .unwrap()
        .domain_spaces
        .push(domain_id);
    next
}

/// Put a directly authored DomainSpace in a Zone, with an explicit physical enclosure when needed.
pub(crate) fn attach(doc: &ProjectDocument, domain_id: &str, enclose: bool) -> ProjectDocument {
    let mut next = doc.clone();
    let domain = next
        .equipment
        .iter()
        .find(|e| e.id == domain_id)
        .expect("authored DomainSpace")
        .clone();
    if !next
        .semantic_zones
        .iter()
        .flatten()
        .any(|z| z.domain_spaces.iter().any(|id| id == domain_id))
    {
        let key = crate::equipment_composites::allocate(&next, &format!("{domain_id}-zone"));
        next.semantic_zones
            .get_or_insert_with(Vec::new)
            .push(crate::SemanticZone {
                id: key,
                name: format!("{} zone", domain.name),
                domain: domain
                    .domain
                    .clone()
                    .unwrap_or_else(|| "Domain-HVAC".into()),
                domain_spaces: vec![domain_id.into()],
                layout: Some(Point {
                    x: domain.layout.x - 32.0,
                    y: domain.layout.y - 64.0,
                }),
                brick_class_iri: None,
            });
    }
    if enclose
        && !next
            .zones
            .iter()
            .any(|z| z.air_space.as_deref() == Some(domain_id))
    {
        let key =
            crate::equipment_composites::allocate(&next, &format!("{domain_id}-physical-space"));
        next.zones.push(Zone {
            id: key,
            name: format!("{} physical space", domain.name),
            air_space: Some(domain_id.into()),
            contained_in: None,
        });
    }
    next
}
