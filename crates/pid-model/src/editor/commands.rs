//! Atomic semantic commands shared by preview and commit; no SHACL work occurs here.
use super::{catalog::catalog_ref, records::*, types::*};
use crate::{Diagnostic, Point, ProjectDocument};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use ts_rs::TS;

/// Native edit outcome before optional presentation snapshot generation.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditorChange {
    /// Accepted document, or unchanged original after rejection.
    pub document: ProjectDocument,
    /// Command-specific rejection or current structural diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Whether the command was accepted.
    pub applied: bool,
    /// Newly created target, suitable for focus without browser identity allocation.
    pub created: Option<EditorTarget>,
    /// Every exact root allocated by a multi-target paste, or the singleton created target.
    #[serde(default)]
    pub created_targets: Vec<EditorTarget>,
}

/// Execute one validated operation atomically, without graph compilation or inference.
pub fn apply_operation(request: &EditorRequest) -> EditorChange {
    match apply(&request.document, &request.operation) {
        Ok((document, created, created_targets)) => EditorChange {
            diagnostics: crate::validate(&document),
            document,
            applied: true,
            created,
            created_targets,
        },
        Err(diagnostics) => EditorChange {
            document: request.document.clone(),
            diagnostics,
            applied: false,
            created: None,
            created_targets: vec![],
        },
    }
}
fn apply(
    document: &ProjectDocument,
    operation: &EditorOperation,
) -> Result<(ProjectDocument, Option<EditorTarget>, Vec<EditorTarget>), Vec<Diagnostic>> {
    crate::generated_controls::guard(document, operation).map_err(|d| vec![d])?;
    let catalog = catalog_ref()
        .map_err(|message| vec![error("EditorCatalogUnavailable", message, vec![])])?;
    let mut value = serde_json::to_value(document).expect("typed document serializes");
    let mut created = None;
    let mut created_targets = Vec::new();
    let result: Result<(), Diagnostic> = (|| {
        match operation {
            EditorOperation::Observe { recipe } => {
                let (next, target) = super::observe::create(document, recipe, catalog)?;
                value = serde_json::to_value(next).expect("typed observation repair");
                created = Some(target);
            }
            EditorOperation::Actuator {
                target: owner,
                signal,
                point,
            } => {
                let (next, key) = super::actuator::create(document, owner, signal, point.clone())?;
                value = serde_json::to_value(next).expect("typed actuator creation");
                created = Some(target(EditorKind::Equipment, key));
            }
            EditorOperation::New => {
                value =
                    serde_json::to_value(super::session::empty()).expect("empty typed document");
            }
            EditorOperation::Wire { from, to, property } => {
                let (next, id) =
                    super::control_edit::wire(document, from, to, property.as_deref())?;
                value = serde_json::to_value(next).expect("typed control edit serializes");
                created = Some(target(EditorKind::ControlWire, id));
            }
            EditorOperation::CreateBoundProperty { endpoint, name } => {
                let (next, target) =
                    super::create_bound_property::create(document, endpoint, name.as_deref())?;
                value = serde_json::to_value(next).expect("typed bound property");
                created = Some(target);
            }
            EditorOperation::Bind { endpoint, property } => {
                value = serde_json::to_value(super::control_edit::bind(
                    document,
                    endpoint,
                    property.as_deref(),
                )?)
                .expect("typed control binding serializes");
            }
            EditorOperation::Parameter {
                function_id,
                name,
                value: parameter,
            } => {
                value = serde_json::to_value(super::control_edit::parameter(
                    document,
                    function_id,
                    name,
                    parameter.as_ref(),
                )?)
                .expect("typed control parameter serializes");
            }
            EditorOperation::Waypoint { id, index, point } => {
                super::session::waypoint(&mut value, id, *index, point.as_ref())?
            }
            EditorOperation::Create { kind, options } => {
                created = Some(super::create::create(&mut value, kind, options, catalog)?);
            }
            EditorOperation::Set {
                target,
                field,
                value: next,
            } => super::fields::set(&mut value, target, field, next, catalog)?,
            EditorOperation::Delete { target, cascade } => {
                super::deletion::delete(&mut value, target, *cascade)?
            }
            EditorOperation::Translate { ids, delta, snap } => {
                super::movement::translate(&mut value, ids, delta, *snap)?
            }
            EditorOperation::MoveTo { id, point, snap } => {
                if document.function_blocks.iter().any(|f| f.id == *id) {
                    value = serde_json::to_value(super::control_edit::move_to(
                        document, id, point, *snap,
                    )?)
                    .expect("control layout serializes");
                    return Ok(());
                }
                let nodes = super::geometry::nodes(document);
                let frames = super::frames::frames(document, &nodes)?;
                let origin = frames
                    .iter()
                    .find(|frame| frame.target.id == *id)
                    .map(|frame| &frame.bounds)
                    .or_else(|| {
                        nodes
                            .iter()
                            .find(|node| node.target.id == *id)
                            .map(|node| &node.bounds)
                    })
                    .ok_or_else(|| {
                        error(
                            "EditorMissingTarget",
                            "The movement target no longer exists.",
                            vec![id.clone()],
                        )
                    })?;
                super::movement::translate(
                    &mut value,
                    &[id.clone()],
                    &Point {
                        x: point.x - origin.x,
                        y: point.y - origin.y,
                    },
                    *snap,
                )?;
            }
            EditorOperation::RepairRoute { id } => {
                value = serde_json::to_value(super::repair_route::repair(document, id)?)
                    .expect("typed route repair");
            }
            EditorOperation::Route { id, points } => {
                if points
                    .iter()
                    .any(|point| !point.x.is_finite() || !point.y.is_finite())
                {
                    return Err(error(
                        "EditorInvalidPosition",
                        "Route hints must use finite world coordinates.",
                        vec![id.clone()],
                    ));
                }
                record_mut(&mut value, &target(EditorKind::Connection, id))?["route"] =
                    json!(points);
            }
            EditorOperation::Contain {
                parent,
                child,
                included,
            } => {
                if find(&value, &EditorKind::Equipment, parent).is_none() {
                    return Err(error(
                        "EditorMissingTarget",
                        "Choose an existing physical container.",
                        vec![parent.clone()],
                    ));
                }
                let current = find(&value, &EditorKind::Equipment, child).ok_or_else(|| {
                    error(
                        "EditorMissingTarget",
                        "Choose an existing component.",
                        vec![child.clone()],
                    )
                })?;
                let next = if *included {
                    json!(parent)
                } else if current["containedIn"].as_str() == Some(parent) {
                    Value::Null
                } else {
                    return Ok(());
                };
                super::fields::set(
                    &mut value,
                    &target(EditorKind::Equipment, child),
                    &EditorField::ContainedIn,
                    &next,
                    catalog,
                )?;
            }
            EditorOperation::WrapBrick {
                class,
                members,
                name,
            } => {
                let (next, target) =
                    crate::brick_groups::wrap(document, class, members, name.as_deref())?;
                value = serde_json::to_value(next).expect("typed presentation group");
                created = Some(target);
            }
            EditorOperation::Preset {
                class,
                point,
                thermal_mode,
            } => {
                let recipe = catalog
                    .brick_presets
                    .iter()
                    .find(|recipe| recipe.class_iri == *class)
                    .ok_or_else(|| {
                        error(
                            "EditorUnknownPreset",
                            "Choose a supported Brick/REC authoring recipe.",
                            vec![class.clone()],
                        )
                    })?;
                let key = requested_id(&value, None, &recipe.id)?;
                let point = if let Some(point) = point {
                    point.clone()
                } else {
                    let prototype = crate::brick_authoring::instantiate_with_mode(
                        document,
                        class,
                        &key,
                        &recipe.label,
                        Point { x: 0.0, y: 0.0 },
                        thermal_mode.as_deref(),
                    )
                    .map_err(|errors| errors.into_iter().next().expect("preset diagnostic"))?;
                    let nodes = super::geometry::nodes(&prototype);
                    let frames = super::frames::frames(&prototype, &nodes)?;
                    let footprint = frames
                        .iter()
                        .find(|f| f.target.id == key)
                        .map(|f| &f.bounds)
                        .or_else(|| nodes.iter().find(|n| n.target.id == key).map(|n| &n.bounds))
                        .ok_or_else(|| {
                            error(
                                "EditorMissingPresetGeometry",
                                "Preset has no native footprint.",
                                vec![key.clone()],
                            )
                        })?;
                    let free =
                        super::placement::point_for_size(&value, footprint.width, footprint.height);
                    Point {
                        x: free.x - footprint.x,
                        y: free.y - footprint.y,
                    }
                };
                let next = crate::brick_authoring::instantiate_with_mode(
                    document,
                    class,
                    &key,
                    &recipe.label,
                    point,
                    thermal_mode.as_deref(),
                )
                .map_err(|errors| {
                    errors.into_iter().next().unwrap_or_else(|| {
                        error(
                            "EditorInvalidPreset",
                            "The recipe could not be instantiated.",
                            vec![],
                        )
                    })
                })?;
                created = Some(target(
                    match recipe.kind.as_str() {
                        "equipment" => EditorKind::Equipment,
                        "system" => EditorKind::System,
                        _ => EditorKind::SemanticZone,
                    },
                    key,
                ));
                value = serde_json::to_value(next).expect("preset document serializes");
            }
            EditorOperation::Paste {
                clipboard,
                point,
                snap,
            } => {
                let (next, roots) = super::clipboard::editor_paste(
                    document, clipboard, point, *snap,
                )
                .map_err(|diagnostics| {
                    diagnostics.into_iter().next().unwrap_or_else(|| {
                        error(
                            "EditorClipboardPaste",
                            "The clipboard could not be pasted.",
                            vec![],
                        )
                    })
                })?;
                value = serde_json::to_value(next).expect("clipboard paste serializes");
                created = roots.first().cloned();
                created_targets = roots;
            }
        }
        Ok(())
    })();
    result.map_err(|diagnostic| vec![diagnostic])?;
    let mut next: ProjectDocument = serde_json::from_value(value).map_err(|cause| {
        vec![error(
            "EditorInvalidValue",
            format!("The field value does not match the Rust document contract: {cause}"),
            vec![],
        )]
    })?;
    if next.rdf_source.is_some() {
        crate::compile(&next)?;
    }
    // Geometry detects mixed membership/containment cycles without expensive inference.
    super::fragment::reconcile(&mut next, operation);
    let nodes = super::geometry::nodes(&next);
    super::frames::frames(&next, &nodes).map_err(|diagnostic| vec![diagnostic])?;
    if created_targets.is_empty() {
        created_targets.extend(created.iter().cloned());
    }
    Ok((next, created, created_targets))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn document() -> ProjectDocument {
        serde_json::from_str(include_str!("../../../../examples/single-duct-vav.json")).unwrap()
    }
    #[test]
    fn invalid_port_media_cannot_modify_the_document() {
        let document = document();
        let result = apply_operation(&EditorRequest {
            document: document.clone(),
            operation: EditorOperation::Set {
                target: EditorTarget {
                    kind: EditorKind::Port,
                    id: "air-in".into(),
                    owner: Some("fan".into()),
                },
                field: EditorField::Medium,
                value: json!("control"),
            },
        });
        assert!(!result.applied);
        assert_eq!(result.document, document);
        assert_eq!(result.diagnostics[0].code, "EditorInvalidChoice");
    }
    #[test]
    fn header_and_absolute_layout_movement_share_one_subtree_delta() {
        let document = document();
        let nodes = super::super::geometry::nodes(&document);
        let frame = super::super::frames::frames(&document, &nodes)
            .unwrap()
            .into_iter()
            .find(|frame| frame.target.id == "ahu")
            .unwrap();
        let result = apply_operation(&EditorRequest {
            document: document.clone(),
            operation: EditorOperation::MoveTo {
                id: "ahu".into(),
                point: Point {
                    x: frame.bounds.x + 30.0,
                    y: frame.bounds.y - 20.0,
                },
                snap: false,
            },
        });
        assert!(result.applied);
        for before in document
            .equipment
            .iter()
            .filter(|node| node.contained_in.as_deref() == Some("ahu"))
        {
            let after = result
                .document
                .equipment
                .iter()
                .find(|node| node.id == before.id)
                .unwrap();
            assert_eq!(after.layout.x, before.layout.x + 30.0);
            assert_eq!(after.layout.y, before.layout.y - 20.0);
        }
        assert_eq!(
            result
                .document
                .equipment
                .iter()
                .find(|node| node.id == "chw-pump")
                .map(|node| &node.layout),
            document
                .equipment
                .iter()
                .find(|node| node.id == "chw-pump")
                .map(|node| &node.layout)
        );
    }
    #[test]
    fn deleting_an_observed_boundary_requires_explicit_rebinding() {
        let document = document();
        let result = apply_operation(&EditorRequest {
            document: document.clone(),
            operation: EditorOperation::Delete {
                target: EditorTarget {
                    kind: EditorKind::Port,
                    id: "supply-air-out".into(),
                    owner: Some("ahu".into()),
                },
                cascade: true,
            },
        });
        assert!(!result.applied);
        assert_eq!(result.document, document);
        assert_eq!(result.diagnostics[0].code, "EditorObservedPort");
    }
}
