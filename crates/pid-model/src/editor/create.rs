//! Native creation defaults and globally unique identities.
use super::create_equipment::{equipment, equipment_recipe, RecipeContext};
use super::{records::*, types::*};
use crate::{Diagnostic, Endpoint, ProjectDocument};
use serde_json::{json, Value};

fn property(id: &str, owner: &str, name: &str, quantity: &str, unit: &str) -> Value {
    json!({"id":id,"owner":owner,"name":name,"quantityKind":quantity,"unit":unit,"value":null})
}
pub(super) fn required<'a>(value: Option<&'a str>, label: &str) -> Result<&'a str, Diagnostic> {
    value.ok_or_else(|| error("EditorMissingInput", format!("Choose {label}."), vec![]))
}
pub(super) fn create(
    document: &mut Value,
    kind: &EditorKind,
    options: &CreateOptions,
    catalog: &EditorCatalog,
) -> Result<EditorTarget, Diagnostic> {
    let result = create_inner(document, kind, options, catalog);
    document
        .as_object_mut()
        .expect("document object")
        .remove("_editorReservations");
    result
}
fn create_inner(
    document: &mut Value,
    kind: &EditorKind,
    options: &CreateOptions,
    catalog: &EditorCatalog,
) -> Result<EditorTarget, Diagnostic> {
    if *kind == EditorKind::Sensor && options.template.is_some() {
        required(options.observes.as_deref(), "an existing observed property")?;
        required(options.location.as_deref(), "an exact measurement location")?;
        let mut contextual = options.clone();
        if contextual
            .name
            .as_deref()
            .is_none_or(|name| name.trim().is_empty())
        {
            contextual.name = options
                .observes
                .as_deref()
                .and_then(|id| find(document, &EditorKind::Property, id))
                .and_then(|property| property["name"].as_str())
                .map(|name| format!("{name} sensor"));
        }
        let node = equipment_recipe(document, &contextual, catalog, RecipeContext::Sensor)?;
        contextual.owner = Some(node.id);
        contextual.template = None;
        return create_inner(document, kind, &contextual, catalog);
    }
    if *kind == EditorKind::Equipment {
        return equipment(document, options, catalog);
    }
    let owner = options.owner.as_deref();
    let (base, section_name) = match kind {
        EditorKind::Property => (
            format!("{}-property", required(owner, "a property owner")?),
            "properties",
        ),
        EditorKind::Sensor => (
            format!("{}-sensor", required(owner, "physical Sensor equipment")?),
            "sensors",
        ),
        EditorKind::Control => (
            format!("{}-control", required(owner, "a control host")?),
            "functionBlocks",
        ),
        EditorKind::Space => ("physical-space".into(), "zones"),
        EditorKind::System => ("system".into(), "systems"),
        EditorKind::SemanticZone => ("zone".into(), "semanticZones"),
        EditorKind::Connection => (
            format!(
                "connection-{}-{}",
                required(
                    options.from.as_ref().map(|p| p.equipment.as_str()),
                    "a source port"
                )?,
                required(
                    options.to.as_ref().map(|p| p.equipment.as_str()),
                    "a destination port"
                )?
            ),
            "connections",
        ),
        EditorKind::Port => return add_port(document, required(owner, "equipment")?),
        _ => {
            return Err(error(
                "EditorUnsupportedCreate",
                "This entity is not created directly. Choose an available palette recipe.",
                vec![],
            ))
        }
    };
    let key = requested_id(document, options.id.as_deref(), &base)?;
    if matches!(
        kind,
        EditorKind::Space | EditorKind::Sensor | EditorKind::Control
    ) {
        rows_mut(document, "_editorReservations").push(json!({"id":key}));
    }
    let name = options.name.as_deref().unwrap_or(match kind {
        EditorKind::Property => "New property",
        EditorKind::Space => "Physical space",
        EditorKind::SemanticZone => "HVAC zone",
        EditorKind::System => "System",
        _ => &key,
    });
    let record = match kind {
        EditorKind::Property => {
            let document_typed =
                serde_json::from_value(document.clone()).expect("current document parses");
            if !crate::resource_exists(&document_typed, owner.unwrap()) {
                return Err(error(
                    "EditorMissingOwner",
                    "Choose a modeled property owner.",
                    vec![owner.unwrap().into()],
                ));
            }
            // A property starts with the explicit compatibility temperature interface,
            // never whichever unrelated registry class sorts first.
            let interface = s223_model::control_catalog()
                .into_iter()
                .find(|control| control.class_iri == s223_model::SUPPLY_AIR_CONTROL)
                .and_then(|control| {
                    control
                        .ports
                        .into_iter()
                        .find(|port| !port.quantity_kind.is_empty() && !port.unit.is_empty())
                })
                .ok_or_else(|| {
                    error(
                        "EditorCatalogUnavailable",
                        "The default property interface is unavailable.",
                        vec![],
                    )
                })?;
            let quantity = interface.quantity_kind.as_str();
            let unit = interface.unit.as_str();
            property(&key, owner.unwrap(), name, quantity, unit)
        }
        EditorKind::Connection => {
            let from = options.from.as_ref().unwrap();
            let to = options.to.as_ref().unwrap();
            let endpoint = |point: &Endpoint| {
                rows(document, "equipment")
                    .iter()
                    .find(|node| id(node) == point.equipment)
                    .and_then(|node| {
                        node["ports"]
                            .as_array()?
                            .iter()
                            .find(|port| id(port) == point.port)
                    })
            };
            let (Some(a), Some(b)) = (endpoint(from), endpoint(to)) else {
                return Err(error(
                    "EditorMissingEndpoint",
                    "Choose two existing physical ports.",
                    vec![from.equipment.clone(), to.equipment.clone()],
                ));
            };
            if !s223_model::media_compatible(
                a["medium"].as_str().unwrap_or(""),
                b["medium"].as_str().unwrap_or(""),
            ) || from == to
                || a["role"] == "inlet"
                || b["role"] == "outlet"
            {
                return Err(error(
                    "EditorIncompatiblePorts",
                    "Choose compatible media and an outlet-to-inlet direction.",
                    vec![from.equipment.clone(), to.equipment.clone()],
                ));
            }
            json!({"id":key,"from":from,"to":to,"route":[]})
        }
        EditorKind::System => {
            json!({"id":key,"name":name,"members":options.members,"boundaryConnectionPoints":options.boundaries,"assemblyEquipmentId":options.assembly,"layout":options.point})
        }
        EditorKind::SemanticZone => {
            json!({"id":key,"name":name,"domain":"Domain-HVAC","domainSpaces":options.members,"layout":options.point})
        }
        EditorKind::Space => {
            let domain = equipment_recipe(
                document,
                &CreateOptions {
                    template: Some("zone-air-space".into()),
                    name: Some(format!("{name} air domain")),
                    ..CreateOptions::default()
                },
                catalog,
                RecipeContext::PhysicalSpace,
            )?;
            json!({"id":key,"name":name,"airSpace":domain.id})
        }
        EditorKind::Sensor => return sensor(document, &key, options, catalog),
        EditorKind::Control => return control(document, &key, options, catalog),
        _ => unreachable!("creation categories checked above"),
    };
    let prior_zone_layout = (*kind == EditorKind::SemanticZone
        && options.members.is_empty()
        && options.point.is_none())
    .then(|| document.clone());
    rows_mut(document, section_name).push(record);
    if *kind == EditorKind::SemanticZone && options.members.is_empty() {
        let doc: ProjectDocument = serde_json::from_value(document.clone()).expect("typed Zone");
        *document =
            serde_json::to_value(crate::zone_recipe::complete(&doc, &key)).expect("complete Zone");
        if let Some(prior) = prior_zone_layout {
            let completed: ProjectDocument =
                serde_json::from_value(document.clone()).expect("typed Zone");
            let nodes = super::geometry::nodes(&completed);
            let frames = super::frames::frames(&completed, &nodes)?;
            let frame = frames
                .iter()
                .find(|frame| frame.target.id == key)
                .ok_or_else(|| {
                    error(
                        "EditorMissingZoneGeometry",
                        "Zone has no native footprint.",
                        vec![key.clone()],
                    )
                })?;
            let point =
                super::placement::point_for_size(&prior, frame.bounds.width, frame.bounds.height);
            super::movement::translate(
                document,
                &[key.clone()],
                &crate::Point {
                    x: point.x - frame.bounds.x,
                    y: point.y - frame.bounds.y,
                },
                false,
            )?;
        }
    }
    if *kind == EditorKind::Space {
        let domain = record_mut(document, &target(EditorKind::Space, &key))?["airSpace"]
            .as_str()
            .expect("new physical space domain")
            .to_string();
        let mut context = document.clone();
        context
            .as_object_mut()
            .expect("typed document")
            .remove("_editorReservations");
        let typed = serde_json::from_value(context).expect("typed physical space");
        *document = serde_json::to_value(crate::zone_recipe::attach(&typed, &domain, false))
            .expect("Zone assignment");
    }
    Ok(target(kind.clone(), key))
}

fn add_port(document: &mut Value, owner: &str) -> Result<EditorTarget, Diagnostic> {
    let target = target(EditorKind::Equipment, owner);
    let equipment = record_mut(document, &target)?;
    let used = equipment["ports"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|port| id(port).to_owned())
        .collect();
    let key = allocate("port", &used);
    equipment["ports"]
        .as_array_mut()
        .expect("equipment ports")
        .push(json!({"id":key,"medium":s223_model::accepted_media()[0],"role":"inlet"}));
    Ok(EditorTarget {
        kind: EditorKind::Port,
        id: key,
        owner: Some(owner.into()),
    })
}

fn sensor(
    document: &mut Value,
    key: &str,
    options: &CreateOptions,
    catalog: &EditorCatalog,
) -> Result<EditorTarget, Diagnostic> {
    let owner = options.owner.as_deref().unwrap();
    let node = find(document, &EditorKind::Equipment, owner).ok_or_else(|| {
        error(
            "EditorMissingTarget",
            "Choose physical Sensor equipment.",
            vec![owner.into()],
        )
    })?;
    let template = catalog
        .equipment
        .iter()
        .find(|entry| entry.id == node["template"].as_str().unwrap_or("") && entry.sensor)
        .ok_or_else(|| {
            error(
                "EditorNotSensor",
                "An observation descriptor requires physical Sensor equipment.",
                vec![owner.into()],
            )
        })?;
    // The pinned Sensor shape has maxCount1 for observes and observation location.
    if rows(document, "sensors")
        .iter()
        .any(|sensor| sensor["equipment"].as_str() == Some(owner))
    {
        return Err(error("EditorSensorAlreadyDescribed","This physical Sensor already has an observation binding. Edit that binding instead of adding another.",vec![owner.into()]));
    }
    let observes = required(options.observes.as_deref(), "an observed property")?;
    if rows(document, "sensors")
        .iter()
        .any(|sensor| sensor["observes"].as_str() == Some(observes))
    {
        return Err(error("EditorDuplicateObservation","This property already has an observing Sensor. Create a distinct measurement property before adding another Sensor.",vec![observes.into()]));
    }
    let source = find(document, &EditorKind::Property, observes)
        .cloned()
        .ok_or_else(|| {
            error(
                "EditorMissingProperty",
                "Choose an existing observed property.",
                vec![observes.into()],
            )
        })?;
    if !s223_model::sensor_property_compatible(
        &template.s223_class,
        source["quantityKind"].as_str().unwrap_or(""),
        source["enumerationKind"].as_str(),
    ) {
        return Err(error(
            "EditorIncompatibleObservation",
            "Choose a quantitative or enumerated property supported by this Sensor's pinned shape.",
            vec![owner.into(), observes.into()],
        ));
    }
    if template.requires_reference_location && options.reference.is_none() {
        return Err(error(
            "EditorMissingReference",
            "Choose the differential Sensor's distinct baseline location.",
            vec![owner.into()],
        ));
    }
    let location = required(options.location.as_deref(), "an exact measurement location")?;
    let mut clean = document.clone();
    clean.as_object_mut().unwrap().remove("_editorReservations");
    let typed = serde_json::from_value(clean).expect("typed contextual sensor document");
    if !crate::observation_resource_exists(&typed, location)
        || options.reference.as_deref().is_some_and(|reference| {
            reference == location || !crate::observation_resource_exists(&typed, reference)
        })
    {
        return Err(error(
            "EditorInvalidObservationLocation",
            "Choose existing observation resources and a distinct reference when required.",
            vec![owner.into(), location.into()],
        ));
    }
    let output_id = requested_id(document, None, &format!("{owner}-reading"))?;
    let mut output = source.clone();
    output["id"] = json!(output_id);
    output["owner"] = json!(owner);
    output["name"] = json!(format!(
        "{} reading",
        source["name"].as_str().unwrap_or(observes)
    ));
    output["value"] = Value::Null;
    for field in [
        "setpoint",
        "deadband",
        "behavior",
        "externalReferences",
        "enumerationValue",
    ] {
        output.as_object_mut().unwrap().remove(field);
    }
    rows_mut(document, "properties").push(output);
    rows_mut(document, "sensors").push(json!({"id":key,"equipment":owner,"observes":observes,"property":output_id,"observationLocation":location,"referenceLocation":options.reference}));
    Ok(target(EditorKind::Sensor, key))
}

fn control(
    document: &mut Value,
    key: &str,
    options: &CreateOptions,
    catalog: &EditorCatalog,
) -> Result<EditorTarget, Diagnostic> {
    let host = options.owner.as_deref().unwrap();
    let equipment_host = find(document, &EditorKind::Equipment, host)
        .and_then(|e| e["template"].as_str())
        .is_some_and(|id| {
            catalog
                .equipment
                .iter()
                .any(|t| t.id == id && s223_model::class_is_a(&t.s223_class, "Equipment"))
        });
    if !equipment_host && find(document, &EditorKind::System, host).is_none() {
        return Err(error(
            "EditorMissingHost",
            "Choose actual Equipment (prefer a Controller) or a logical System; a DomainSpace or Junction cannot execute a Function.",
            vec![host.into()],
        ));
    }
    let implementation = required(
        options.implementation.as_deref(),
        "a supported control implementation",
    )?;
    let spec = catalog
        .controls
        .iter()
        .find(|entry| entry.class_iri == implementation)
        .ok_or_else(|| {
            error(
                "EditorUnknownControl",
                "Choose an executable registry implementation.",
                vec![implementation.into()],
            )
        })?;
    if !spec.executable {
        return Err(error(
            "EditorUnavailableControl",
            "This registry class has no executable implementation in the pinned runtime.",
            vec![implementation.into()],
        ));
    }
    if implementation != s223_model::SUPPLY_AIR_CONTROL {
        // A registry block begins unwired. Do not invent quantitative properties for
        // Boolean, integer, enumeration, array or unconstrained connectors.
        rows_mut(document,"functionBlocks").push(json!({"id":key,"equipment":host,"classIri":implementation,"bindings":[],"layout":options.point}));
        return Ok(target(EditorKind::Control, key));
    }
    let mut bindings = Vec::new();
    let mut used_properties = std::collections::BTreeSet::new();
    for port in &spec.ports {
        if !port.required && port.direction == s223_model::ControlDirection::Input {
            continue;
        }
        let owner = if let Some(template) = &port.actuation_target_template {
            if let Some(node) = rows(document, "equipment")
                .iter()
                .find(|node| node["template"].as_str() == Some(template))
            {
                id(node).to_owned()
            } else {
                equipment(
                    document,
                    &CreateOptions {
                        template: Some(template.clone()),
                        ..CreateOptions::default()
                    },
                    catalog,
                )?
                .id
            }
        } else {
            host.into()
        };
        let existing = rows(document, "properties")
            .iter()
            .find(|property| {
                property["owner"].as_str() == Some(&owner)
                    && property["quantityKind"].as_str() == Some(&port.quantity_kind)
                    && property["unit"].as_str() == Some(&port.unit)
                    && !used_properties.contains(id(property))
            })
            .map(|property| id(property).to_owned());
        let property_id = if let Some(existing) = existing {
            existing
        } else {
            let property_id = requested_id(document, None, &format!("{owner}-{}", port.name))?;
            rows_mut(document, "properties").push(property(
                &property_id,
                &owner,
                &port.name,
                &port.quantity_kind,
                &port.unit,
            ));
            property_id
        };
        used_properties.insert(property_id.clone());
        bindings.push(json!({"port":port.name,"property":property_id}));
    }
    rows_mut(document, "functionBlocks")
        .push(json!({"id":key,"equipment":host,"classIri":implementation,"bindings":bindings}));
    Ok(target(EditorKind::Control, key))
}
