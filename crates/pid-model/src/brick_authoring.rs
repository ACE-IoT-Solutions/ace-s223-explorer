//! Brick class presets materialize actual S223 entities, never parallel assets.
use crate::{Diagnostic, Equipment, Point, Port, ProjectDocument, SemanticZone, Severity, System};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
mod preset_contents;
mod preset_points;
mod water_system;

/// Ancestors of a class declared by the pinned Brick/REC release.
/// Unknown classes return None; class existence does not imply a supported recipe.
pub fn class_ancestors(iri: &str) -> Option<&'static [String]> {
    static INDEX: std::sync::OnceLock<std::collections::BTreeMap<String, Vec<String>>> =
        std::sync::OnceLock::new();
    INDEX
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../ontology/brick/class-index.json"))
                .expect("source-checked pinned Brick/REC class index")
        })
        .get(iri)
        .map(Vec::as_slice)
}

/// An authoring recipe checked against pinned Brick/REC and S223 classes.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrickPreset {
    /// Stable palette key.
    pub id: String,
    /// Brick or current REC presentation class.
    pub class_iri: String,
    /// Human-readable palette label.
    pub label: String,
    /// Actual emitted S223 type.
    pub semantic_class_iri: String,
    /// equipment, system or zone.
    pub kind: String,
    /// Equipment catalog template when the recipe creates Equipment.
    pub template: Option<String>,
    /// physicalComponent, systemMember or domainSpace.
    pub member_kind: String,
}

/// Supported class recipes; the CI source witness checks every declared class.
pub fn catalog() -> &'static [BrickPreset] {
    static CATALOG: std::sync::OnceLock<Vec<BrickPreset>> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../ontology/brick/container-presets.json"
        ))
        .expect("source-checked Brick authoring catalog")
    })
}

fn recipe(class: &str) -> Option<BrickPreset> {
    // Normalize the removed Brick spelling only at the legacy authoring boundary.
    let class = match class {
        "https://brickschema.org/schema/Brick#HVAC_Zone" => "https://w3id.org/rec#HVACZone",
        "https://brickschema.org/schema/Brick#Air_Handling_Unit"
        | "https://brickschema.org/schema/Brick#Air_Handler_Unit" => {
            "https://brickschema.org/schema/Brick#AHU"
        }
        other => other,
    };
    catalog()
        .into_iter()
        .find(|recipe| recipe.class_iri == class)
        .cloned()
}

fn error(code: &str, message: impl Into<String>, ids: Vec<String>) -> Vec<Diagnostic> {
    vec![crate::diag(code, Severity::Error, message.into(), ids)]
}

fn used(doc: &ProjectDocument, id: &str) -> bool {
    doc.equipment.iter().any(|v| v.id == id)
        || doc.connections.iter().any(|v| v.id == id)
        || doc.zones.iter().any(|v| v.id == id)
        || doc.properties.iter().any(|v| v.id == id)
        || doc.sensors.iter().any(|v| v.id == id)
        || doc.function_blocks.iter().any(|v| v.id == id)
        || doc.systems.iter().flatten().any(|v| v.id == id)
        || doc.semantic_zones.iter().flatten().any(|v| v.id == id)
        || doc.brick_containers.iter().any(|v| v.id == id)
}

/// Create a real semantic entity carrying only its authored presentation preset.
/// Empty membership is permitted while the user composes the model.
fn instantiate_recipe(
    doc: &ProjectDocument,
    class: &str,
    id: &str,
    name: &str,
    layout: Point,
    thermal_mode: Option<&str>,
    complete_recipe: bool,
) -> Result<ProjectDocument, Vec<Diagnostic>> {
    let preset = recipe(class).ok_or_else(|| {
        let known = class_ancestors(class).is_some();
        error(
            if known {
                "UnsupportedBrickContainerClass"
            } else {
                "UnknownBrickClass"
            },
            if known {
                "Pinned Brick/REC class exists but has no supported authoring recipe"
            } else {
                "Class is not declared by the pinned Brick/REC release"
            },
            vec![id.into(), class.into()],
        )
    })?;
    if !crate::valid_id(id) || used(doc, id) || !layout.x.is_finite() || !layout.y.is_finite() {
        return Err(error(
            "InvalidBrickContainer",
            "Container needs a unique valid id and finite location",
            vec![id.into()],
        ));
    }
    let mut next = doc.clone();
    let name = if name.trim().is_empty() {
        preset.label.clone()
    } else {
        name.trim().into()
    };
    match preset.kind.as_str() {
        "equipment" => {
            let template_id = preset
                .template
                .as_deref()
                .expect("equipment recipe template");
            let template = s223_model::equipment_catalog()
                .iter()
                .find(|v| v.id == template_id)
                .cloned()
                .ok_or_else(|| {
                    error(
                        "MissingBrickPresetTemplate",
                        "Preset template is unavailable",
                        vec![id.into()],
                    )
                })?;
            let ports = template
                .ports
                .into_iter()
                .map(|port| {
                    let paired_with = template.paired_ports.iter().find_map(|pair| {
                        if pair[0] == port.id {
                            Some(pair[1].clone())
                        } else if pair[1] == port.id {
                            Some(pair[0].clone())
                        } else {
                            None
                        }
                    });
                    let mut p = Port {
                        id: port.id,
                        medium: port.medium,
                        role: port.role,
                        boundary_role: port.boundary_role,
                        semantic_role: None,
                        is_boundary: Some(true),
                        is_optional: None,
                        paired_with,
                        maps_to: None,
                    };
                    p.semantic_role = p.semantic_role_name().map(str::to_owned);
                    p.boundary_role = None;
                    p
                })
                .collect();
            next.equipment.push(Equipment {
                physical_location: None,
                id: id.into(),
                template: template_id.into(),
                name,
                contained_in: None,
                domain: None,
                roles: if template.equipment_roles.is_empty() {
                    None
                } else {
                    Some(template.equipment_roles)
                },
                actuates: None,
                layout,
                brick_container: None,
                brick_class_iri: Some(preset.class_iri),
                ports,
            });
        }
        "system" => next.systems.get_or_insert_with(Vec::new).push(System {
            id: id.into(),
            name,
            members: vec![],
            boundary_connection_points: vec![],
            assembly_equipment_id: None,
            brick_class_iri: Some(preset.class_iri),
            layout: Some(layout),
        }),
        "zone" => next
            .semantic_zones
            .get_or_insert_with(Vec::new)
            .push(SemanticZone {
                id: id.into(),
                name,
                domain: "Domain-HVAC".into(),
                domain_spaces: vec![],
                brick_class_iri: Some(preset.class_iri),
                layout: Some(layout),
            }),
        _ => unreachable!("source-checked recipe kind"),
    }
    if complete_recipe {
        if let Some(package) = water_system::complete(&next, id) {
            return Ok(package);
        }
        if let Some(mut package) = preset_contents::complete(&next, id) {
            preset_points::add(&mut package, id);
            return Ok(package);
        }
    }
    if complete_recipe && preset.kind == "zone" {
        let mut package = crate::zone_recipe::complete(&next, id);
        let spaces = package
            .semantic_zones
            .iter()
            .flatten()
            .find(|zone| zone.id == id)
            .map(|zone| zone.domain_spaces.clone())
            .unwrap_or_default();
        for space in spaces {
            preset_points::add(&mut package, &space);
        }
        return Ok(package);
    }
    if complete_recipe
        && next
            .equipment
            .iter()
            .any(|e| e.id == id && crate::equipment_composites::supported(&e.template))
    {
        let mut package = crate::equipment_composites::complete(&next, id, thermal_mode)?;
        preset_points::add(&mut package, id);
        return Ok(package);
    }
    if complete_recipe && preset.kind == "equipment" {
        preset_points::add(&mut next, id);
    }
    Ok(next)
}

/// Create an atomic composition preset with an explicit service choice where required.
pub fn instantiate_with_mode(
    doc: &ProjectDocument,
    class: &str,
    id: &str,
    name: &str,
    layout: Point,
    thermal_mode: Option<&str>,
) -> Result<ProjectDocument, Vec<Diagnostic>> {
    instantiate_recipe(doc, class, id, name, layout, thermal_mode, true)
}

/// Create a preset that needs no service choice; FCU callers must use instantiate_with_mode.
pub fn instantiate(
    doc: &ProjectDocument,
    class: &str,
    id: &str,
    name: &str,
    layout: Point,
) -> Result<ProjectDocument, Vec<Diagnostic>> {
    instantiate_with_mode(doc, class, id, name, layout, None)
}

/// Assign members using the underlying S223 relation, without a second member list.
pub fn set_members(
    doc: &ProjectDocument,
    id: &str,
    members: &[String],
) -> Result<ProjectDocument, Vec<Diagnostic>> {
    let mut next = doc.clone();
    let unique: std::collections::BTreeSet<_> = members.iter().cloned().collect();
    if unique.contains(id) {
        return Err(error(
            "BrickContainerCycle",
            "A container cannot contain itself",
            vec![id.into()],
        ));
    }
    if next
        .equipment
        .iter()
        .any(|e| e.id == id && e.brick_class_iri.is_some())
    {
        for member in &unique {
            let Some(child) = next.equipment.iter().find(|e| &e.id == member) else {
                return Err(error(
                    "InvalidBrickContainerMember",
                    "Physical members must be modeled Equipment or Junctions",
                    vec![id.into(), member.clone()],
                ));
            };
            let class = s223_model::equipment_catalog()
                .iter()
                .find(|t| t.id == child.template)
                .map(|t| t.s223_class.clone());
            if class.as_deref() == Some("DomainSpace")
                || child.contained_in.as_deref().is_some_and(|p| p != id)
            {
                return Err(error(
                    "BrickContainerMembershipConflict",
                    "Member has incompatible kind or explicit physical parent",
                    vec![id.into(), member.clone()],
                ));
            }
            let mut parent = Some(id);
            let mut seen = std::collections::BTreeSet::new();
            while let Some(current) = parent {
                if current == member || !seen.insert(current) {
                    return Err(error(
                        "BrickContainerCycle",
                        "Physical containment would contain a cycle",
                        vec![id.into(), member.clone()],
                    ));
                }
                parent = next
                    .equipment
                    .iter()
                    .find(|e| e.id == current)
                    .and_then(|e| e.contained_in.as_deref());
            }
        }
        for child in &mut next.equipment {
            if unique.contains(&child.id) {
                child.contained_in = Some(id.into());
                for port in &mut child.ports {
                    port.is_boundary = None;
                }
            } else if child.contained_in.as_deref() == Some(id) {
                child.contained_in = None;
                for port in &mut child.ports {
                    port.maps_to = None;
                }
            }
        }
    } else if let Some(system) = next
        .systems
        .as_mut()
        .and_then(|v| v.iter_mut().find(|v| v.id == id))
    {
        if unique.iter().any(|m| {
            !doc.equipment.iter().any(|e| {
                &e.id == m
                    && s223_model::equipment_catalog()
                        .iter()
                        .any(|t| t.id == e.template && t.s223_class != "DomainSpace")
            }) && !doc.systems.iter().flatten().any(|s| &s.id == m)
        }) {
            return Err(error(
                "InvalidBrickContainerMember",
                "System member is not Equipment, Junction or System",
                vec![id.into()],
            ));
        }
        let mut pending: Vec<_> = unique.iter().map(String::as_str).collect();
        let mut seen = std::collections::BTreeSet::new();
        while let Some(member) = pending.pop() {
            if member == id {
                return Err(error(
                    "BrickContainerCycle",
                    "System membership would contain a cycle",
                    vec![id.into()],
                ));
            }
            if seen.insert(member) {
                if let Some(child) = doc.systems.iter().flatten().find(|s| s.id == member) {
                    pending.extend(child.members.iter().map(String::as_str));
                }
            }
        }
        system.members = unique.into_iter().collect();
    } else if let Some(zone) = next
        .semantic_zones
        .as_mut()
        .and_then(|v| v.iter_mut().find(|v| v.id == id))
    {
        let valid = unique.iter().all(|m| {
            doc.equipment.iter().find(|e| &e.id == m).is_some_and(|e| {
                s223_model::equipment_catalog()
                    .iter()
                    .any(|t| t.id == e.template && t.s223_class == "DomainSpace")
                    && e.domain.as_deref().unwrap_or("Domain-HVAC") == zone.domain
            })
        });
        if !valid {
            return Err(error(
                "InvalidBrickZoneMember",
                "Zone members must be same-domain DomainSpaces",
                vec![id.into()],
            ));
        }
        zone.domain_spaces = unique.into_iter().collect();
    } else {
        return Err(error(
            "MissingBrickContainer",
            "Container is unavailable",
            vec![id.into()],
        ));
    }
    Ok(next)
}

/// Check authored class markers against supported recipes and real semantic kinds.
pub fn validate_presets(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let equipment = doc.equipment.iter().filter_map(|e| {
        e.brick_class_iri.as_ref().map(|c| {
            let ty = s223_model::equipment_catalog()
                .iter()
                .find(|t| t.id == e.template)
                .map(|t| t.s223_class.clone())
                .unwrap_or_default();
            (
                &e.id,
                c,
                "equipment",
                format!("{}{ty}", s223_model::S223_NS),
            )
        })
    });
    let systems = doc.systems.iter().flatten().filter_map(|s| {
        s.brick_class_iri
            .as_ref()
            .map(|c| (&s.id, c, "system", format!("{}System", s223_model::S223_NS)))
    });
    let zones = doc.semantic_zones.iter().flatten().filter_map(|s| {
        s.brick_class_iri
            .as_ref()
            .map(|c| (&s.id, c, "zone", format!("{}Zone", s223_model::S223_NS)))
    });
    equipment
        .chain(systems)
        .chain(zones)
        .filter_map(|(id, class, kind, semantic)| {
            if recipe(class).is_some_and(|r| {
                r.class_iri == *class && r.kind == kind && r.semantic_class_iri == semantic
                    && (class != "https://w3id.org/rec#HVACZone"
                        || doc.semantic_zones.iter().flatten().any(|zone| {
                            zone.id == *id && zone.domain == "Domain-HVAC"
                        }))
            }) {
                None
            } else {
                Some(crate::diag(
                    "InvalidBrickPreset",
                    Severity::Error,
                    "Authored class must match a pinned recipe, the actual S223 entity kind and domain"
                        .into(),
                    vec![id.clone()],
                ))
            }
        })
        .collect()
}

/// Emit authored preset provenance; compiler isolation moves it to the app graph.
pub fn emit_markers(doc: &ProjectDocument, graph: &s223_rdf::Graph) -> Result<(), Vec<Diagnostic>> {
    let items = doc
        .equipment
        .iter()
        .filter_map(|e| e.brick_class_iri.as_ref().map(|c| (&e.id, c)))
        .chain(
            doc.systems
                .iter()
                .flatten()
                .filter_map(|s| s.brick_class_iri.as_ref().map(|c| (&s.id, c))),
        )
        .chain(
            doc.semantic_zones
                .iter()
                .flatten()
                .filter_map(|s| s.brick_class_iri.as_ref().map(|c| (&s.id, c))),
        );
    for (id, class) in items {
        graph
            .add_iri(
                &format!("urn:pid:{}:entity:{id}", doc.project.id),
                &format!("{}authoredBrickClass", crate::APP_NS),
                class,
            )
            .map_err(|e| error("RdfError", e.to_string(), vec![id.clone()]))?;
    }
    Ok(())
}

mod legacy;
pub use legacy::materialize_legacy;
#[cfg(test)]
mod tests;
