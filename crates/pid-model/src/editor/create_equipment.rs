//! Typed template creation and atomic composition dispatch.
use super::{create::required, records::*, types::*};
use crate::{Diagnostic, Port};
use serde_json::{json, Value};
#[derive(Clone, Copy)]
pub(super) enum RecipeContext {
    Standalone,
    Sensor,
    PhysicalSpace,
}

pub(super) fn equipment(
    document: &mut Value,
    options: &CreateOptions,
    catalog: &EditorCatalog,
) -> Result<EditorTarget, Diagnostic> {
    equipment_recipe(document, options, catalog, RecipeContext::Standalone)
}
pub(super) fn equipment_recipe(
    document: &mut Value,
    options: &CreateOptions,
    catalog: &EditorCatalog,
    context: RecipeContext,
) -> Result<EditorTarget, Diagnostic> {
    let key = required(options.template.as_deref(), "an equipment template")?;
    let template = catalog
        .equipment
        .iter()
        .find(|entry| entry.id == key)
        .ok_or_else(|| {
            error(
                "EditorUnknownTemplate",
                "Choose an available equipment template.",
                vec![key.into()],
            )
        })?;
    if !template.authoring_available
        && !crate::equipment_composites::supported(&template.id)
        && !(matches!(context, RecipeContext::Sensor)
            && template.sensor
            && options.observes.is_some()
            && options.location.is_some())
        && template.s223_class != "DomainSpace"
    {
        return Err(error(
            "EditorUnavailableTemplate",
            template.availability_reason.as_deref().unwrap_or(
                "This template requires additional authoring inputs before it can be created.",
            ),
            vec![template.id.clone()],
        ));
    }
    let key = requested_id(document, options.id.as_deref(), &template.id)?;
    let point = options
        .point
        .clone()
        .unwrap_or_else(|| super::placement::point(document));
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err(error(
            "EditorInvalidPosition",
            "Choose finite layout coordinates.",
            vec![key],
        ));
    }
    let previous = document.clone();
    let ports: Vec<_> = template.ports.iter().map(|port| {
        let mut port: Port = serde_json::from_value(json!({"id":port.id,"medium":port.medium,"role":port.role,"boundaryRole":port.boundary_role})).expect("typed port defaults");
        port.semantic_role = port.semantic_role_name().map(str::to_owned);
        port.boundary_role = None;
        port.is_boundary = None;
        port.paired_with = template.paired_ports.iter().find_map(|pair|if pair[0]==port.id{Some(pair[1].clone())}else if pair[1]==port.id{Some(pair[0].clone())}else{None});
        serde_json::to_value(port).expect("port serializes")
    }).collect();
    rows_mut(document, "equipment").push(json!({"id":key,"template":template.id,"name":options.name.as_deref().unwrap_or(&template.s223_class),"layout":point,"brickContainer":null,"roles":template.equipment_roles,"ports":ports}));
    if template.s223_class == "DomainSpace" && matches!(context, RecipeContext::Standalone) {
        record_mut(document, &target(EditorKind::Equipment, &key))?["ports"] = json!([]);
        let typed = serde_json::from_value(document.clone()).expect("typed DomainSpace");
        *document = serde_json::to_value(crate::zone_recipe::attach(&typed, &key, true))
            .expect("completed DomainSpace");
        if options.point.is_none() {
            let completed = serde_json::from_value(document.clone()).expect("typed DomainSpace");
            let nodes = super::geometry::nodes(&completed);
            let frames = super::frames::frames(&completed, &nodes)?;
            if let Some(frame) = frames
                .iter()
                .find(|f| f.kind == "semanticZone" && f.descendants.contains(&key))
            {
                let free = super::placement::point_for_size(
                    &previous,
                    frame.bounds.width,
                    frame.bounds.height,
                );
                super::movement::translate(
                    document,
                    &[frame.target.id.clone()],
                    &crate::Point {
                        x: free.x - frame.bounds.x,
                        y: free.y - frame.bounds.y,
                    },
                    false,
                )?;
            }
        }
    }
    if crate::equipment_composites::supported(&template.id) {
        let typed = serde_json::from_value(document.clone()).expect("typed composite creation");
        let mut completed =
            crate::equipment_composites::complete(&typed, &key, options.thermal_mode.as_deref())
                .map_err(|d| d.into_iter().next().expect("recipe diagnostic"))?;
        if options.point.is_none() {
            let nodes = super::geometry::nodes(&completed);
            let frames = super::frames::frames(&completed, &nodes)?;
            if let Some(frame) = frames.iter().find(|f| f.target.id == key) {
                let free = super::placement::point_for_size(
                    &previous,
                    frame.bounds.width,
                    frame.bounds.height,
                );
                let dx = free.x - frame.bounds.x;
                let dy = free.y - frame.bounds.y;
                for node in completed
                    .equipment
                    .iter_mut()
                    .filter(|e| e.id == key || e.contained_in.as_deref() == Some(&key))
                {
                    node.layout.x += dx;
                    node.layout.y += dy;
                }
            }
        }
        *document = serde_json::to_value(completed).expect("composite serializes");
    }
    Ok(target(EditorKind::Equipment, key))
}
