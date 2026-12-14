//! Native control-canvas geometry derived from the pinned block registry.
use super::{
    control_edit, control_owner,
    control_types::{
        EditorControlDiagram, EditorControlNode, EditorControlParameter, EditorControlPort,
    },
    routing::Rect,
    state_types::{EditorFrame, EditorLine, EditorNode},
    types::{EditorKind, EditorTarget},
};
use crate::{ControlEndpoint, Diagnostic, Point, ProjectDocument, Severity};
use s223_model::{ControlDirection, ControlParameter, ControlValue};
use std::collections::{BTreeMap, BTreeSet};

const WIDTH: f64 = 232.0;
const LABEL_LINE: f64 = 14.0;

fn diagnostic(code: &str, message: impl Into<String>, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: Some("control".into()),
        code: code.into(),
        severity: Severity::Warning,
        message: message.into(),
        targets,
    }
}

fn overlap(a: &Rect, b: &Rect, margin: f64) -> bool {
    !(a.x + a.width + margin <= b.x
        || b.x + b.width + margin <= a.x
        || a.y + a.height + margin <= b.y
        || b.y + b.height + margin <= a.y)
}

fn dimensions_label(spec: &s223_model::ControlPortSpec) -> String {
    let mut labels = vec![spec.data_type.clone()];
    if !spec.dimensions.is_empty() {
        labels.push(format!("[{}]", spec.dimensions.join("×")));
    }
    if let Some(kind) = &spec.enumeration_type {
        labels.push(kind.rsplit(['#', '/']).next().unwrap_or(kind).into());
    }
    if !spec.unit.is_empty() {
        labels.push(
            spec.unit
                .rsplit(['#', '/'])
                .next()
                .unwrap_or(&spec.unit)
                .into(),
        );
    }
    labels.join(" · ")
}

fn parameter_view(
    declaration: &ControlParameter,
    authored: Option<&ControlValue>,
) -> EditorControlParameter {
    EditorControlParameter {
        name: declaration.name.clone(),
        declaration: declaration.clone(),
        value: authored.cloned(),
        effective: authored
            .cloned()
            .or_else(|| declaration.default_value.clone()),
    }
}

fn used_endpoints(doc: &ProjectDocument, function_id: &str) -> BTreeSet<String> {
    let mut ports = BTreeSet::new();
    for wire in doc.function_wires.iter().flatten() {
        if wire.from.function_id == function_id {
            ports.insert(wire.from.port.clone());
        }
        if wire.to.function_id == function_id {
            ports.insert(wire.to.port.clone());
        }
    }
    for function in &doc.function_blocks {
        if function.id == function_id {
            ports.extend(function.bindings.iter().map(|b| b.port.clone()));
        }
    }
    ports
}

pub(super) fn endpoints(
    doc: &ProjectDocument,
    function: &crate::FunctionBlock,
) -> (Vec<ControlEndpoint>, bool) {
    let mut output = BTreeMap::new();
    let mut large_array = false;
    let Some(class) = s223_model::control_implementation(&function.class_iri) else {
        return (vec![], false);
    };
    let used = used_endpoints(doc, &function.id);
    for declaration in &class.ports {
        let base = ControlEndpoint {
            function_id: function.id.clone(),
            port: declaration.name.clone(),
        };
        output.insert(base.port.clone(), base.clone());
        if let Ok(spec) = control_edit::port_spec(doc, &base) {
            if !spec.dimensions.is_empty() {
                for path in used.iter().filter(|path| {
                    path.split_once('[')
                        .is_some_and(|(head, _)| head == declaration.name)
                }) {
                    let endpoint = ControlEndpoint {
                        function_id: function.id.clone(),
                        port: path.clone(),
                    };
                    if control_edit::port_spec(doc, &endpoint).is_ok() {
                        output.insert(endpoint.port.clone(), endpoint);
                    }
                }
                let count = spec.dimensions.iter().try_fold(1usize, |n, value| {
                    value
                        .parse::<usize>()
                        .ok()
                        .and_then(|extent| n.checked_mul(extent))
                });
                large_array |= count.is_none_or(|count| count > 64);
            }
        }
    }
    for path in used {
        let endpoint = ControlEndpoint {
            function_id: function.id.clone(),
            port: path,
        };
        if control_edit::port_spec(doc, &endpoint).is_ok() {
            output.insert(endpoint.port.clone(), endpoint);
        }
    }
    (output.into_values().collect(), large_array)
}

fn rank_map(doc: &ProjectDocument) -> BTreeMap<String, usize> {
    let ids: BTreeSet<_> = doc.function_blocks.iter().map(|f| f.id.clone()).collect();
    let mut indegree: BTreeMap<_, usize> = ids.iter().map(|id| (id.clone(), 0)).collect();
    let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for wire in doc.function_wires.iter().flatten() {
        if ids.contains(&wire.from.function_id)
            && ids.contains(&wire.to.function_id)
            && wire.from.function_id != wire.to.function_id
            && edges
                .entry(wire.from.function_id.clone())
                .or_default()
                .insert(wire.to.function_id.clone())
        {
            *indegree.get_mut(&wire.to.function_id).unwrap() += 1;
        }
    }
    let mut ready: BTreeSet<_> = indegree
        .iter()
        .filter(|(_, degree)| **degree == 0)
        .map(|(id, _)| id.clone())
        .collect();
    let mut ranks: BTreeMap<_, usize> = ids.iter().map(|id| (id.clone(), 0)).collect();
    while let Some(id) = ready.pop_first() {
        for next in edges.get(&id).into_iter().flatten() {
            let rank = ranks[&id] + 1;
            ranks
                .entry(next.clone())
                .and_modify(|value| *value = (*value).max(rank));
            let degree = indegree.get_mut(next).unwrap();
            *degree -= 1;
            if *degree == 0 {
                ready.insert(next.clone());
            }
        }
    }
    ranks
}

pub(super) fn make_node(
    doc: &ProjectDocument,
    function: &crate::FunctionBlock,
    x: f64,
    y: f64,
    ports: &[ControlEndpoint],
    array_large: bool,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<EditorControlNode> {
    let implementation = s223_model::control_implementation(&function.class_iri)?;
    let mut resolved = Vec::new();
    for endpoint in ports {
        match control_edit::port_spec(doc, endpoint) {
            Ok(spec) => resolved.push((endpoint.clone(), spec)),
            Err(diagnostic) => diagnostics.push(diagnostic),
        }
    }
    let height = height_for(doc, function, &resolved);
    let input_count = resolved
        .iter()
        .filter(|(_, spec)| spec.direction == ControlDirection::Input)
        .count();
    let output_count = resolved.len() - input_count;
    let bounds = Rect {
        x,
        y,
        width: WIDTH,
        height,
    };
    let mut side_y: BTreeMap<bool, usize> = BTreeMap::new();
    let mut ports_out = Vec::new();
    for (endpoint, spec) in resolved {
        let output = spec.direction == ControlDirection::Output;
        let index = side_y.entry(output).or_default();
        let side_count = if output { output_count } else { input_count };
        let port_top = 42.0;
        let port_span = (height - port_top - 18.0).max(1.0);
        let local = Point {
            x: if output { WIDTH } else { 0.0 },
            y: port_top + port_span * (*index + 1) as f64 / (side_count + 1) as f64,
        };
        *index += 1;
        let point = Point {
            x: bounds.x + local.x,
            y: bounds.y + local.y,
        };
        let binding = function
            .bindings
            .iter()
            .find(|binding| binding.port == endpoint.port)
            .map(|binding| binding.property.clone());
        ports_out.push(EditorControlPort {
            label: port_label(doc, function, &endpoint),
            label_lines: label_lines(doc, function, &endpoint),
            type_label: dimensions_label(&spec),
            point,
            local,
            normal: Point {
                x: if output { 1.0 } else { -1.0 },
                y: 0.0,
            },
            binding_candidates: control_edit::binding_candidates(doc, &endpoint),
            bound_property: binding,
            endpoint,
            direction: spec.direction,
        });
    }
    ports_out.sort_by(|a, b| a.endpoint.port.cmp(&b.endpoint.port));
    if array_large {
        diagnostics.push(diagnostic("ControlArrayBundleOnly", "Large array connectors are shown as whole-array bundles; only authored indexed endpoints are expanded.", vec![function.id.clone()]));
    }
    let parameters = implementation
        .parameters
        .iter()
        .map(|decl| {
            parameter_view(
                decl,
                function
                    .parameters
                    .as_ref()
                    .and_then(|values| values.get(&decl.name)),
            )
        })
        .collect();
    Some(EditorControlNode {
        read_only: crate::generated_function_read_only(doc, &function.id),
        instrument_tag: crate::instrument_labels(doc)
            .functions
            .get(&function.id)
            .map(|i| i.1.clone()),
        target: EditorTarget {
            kind: EditorKind::Control,
            id: function.id.clone(),
            owner: None,
        },
        source_id: crate::resource_iri(doc, &function.id),
        label: function.id.clone(),
        block_type: implementation.label.clone(),
        class_iri: function.class_iri.clone(),
        cdl_id: implementation.cdl_class_iri.clone(),
        cdl_instance_id: s223_model::control_instance_name(&function.id),
        bounds,
        ports: ports_out,
        parameters,
    })
}

fn port_label(
    doc: &ProjectDocument,
    function: &crate::FunctionBlock,
    endpoint: &ControlEndpoint,
) -> String {
    function
        .bindings
        .iter()
        .find(|binding| binding.port == endpoint.port)
        .and_then(|binding| {
            doc.properties
                .iter()
                .find(|property| property.id == binding.property)
        })
        .map(|property| property.name.clone())
        .unwrap_or_else(|| endpoint.port.clone())
}
fn label_lines(
    doc: &ProjectDocument,
    function: &crate::FunctionBlock,
    endpoint: &ControlEndpoint,
) -> Vec<String> {
    super::frame_padding::header_lines(&port_label(doc, function, endpoint), WIDTH / 2.0)
}
fn height_for(
    doc: &ProjectDocument,
    function: &crate::FunctionBlock,
    resolved: &[(ControlEndpoint, s223_model::ControlPortSpec)],
) -> f64 {
    [ControlDirection::Input, ControlDirection::Output]
        .into_iter()
        .map(|direction| {
            let side = resolved
                .iter()
                .filter(|(_, spec)| spec.direction == direction)
                .collect::<Vec<_>>();
            let lines = side
                .iter()
                .map(|(endpoint, _)| label_lines(doc, function, endpoint).len())
                .max()
                .unwrap_or(1);
            // Port centers are distributed across height-60 in count+1 equal intervals.
            // Reserve the complete label block plus eight units between adjacent rows.
            60.0 + (side.len() + 1) as f64 * (lines as f64 * LABEL_LINE + 8.0)
        })
        .fold(126.0_f64, f64::max)
}

fn estimated_height(doc: &ProjectDocument, function: &crate::FunctionBlock) -> f64 {
    let ports = endpoints(doc, function)
        .0
        .into_iter()
        .filter_map(|endpoint| {
            control_edit::port_spec(doc, &endpoint)
                .ok()
                .map(|spec| (endpoint, spec))
        })
        .collect::<Vec<_>>();
    height_for(doc, function, &ports)
}

/// Build control block geometry and signal routes independently of physical fit.
pub(super) fn diagram(
    doc: &ProjectDocument,
    nodes: &[EditorNode],
    frames: &[EditorFrame],
    physical_lines: &[EditorLine],
    physical_bounds: &Rect,
) -> (EditorControlDiagram, Rect) {
    let ranks = rank_map(doc);
    let mut functions = doc.function_blocks.iter().collect::<Vec<_>>();
    functions.sort_by(|a, b| a.id.cmp(&b.id));
    let mut obstacles: Vec<Rect> = functions
        .iter()
        .filter_map(|f| {
            f.layout.as_ref().map(|p| Rect {
                x: p.x,
                y: p.y,
                width: WIDTH,
                height: estimated_height(doc, f),
            })
        })
        .collect();
    let max_rank = ranks.values().copied().max().unwrap_or(0);
    let mut lane_by_rank = BTreeMap::<usize, usize>::new();
    let mut built = Vec::new();
    let mut diagnostics = Vec::new();
    for function in functions {
        let (port_endpoints, array_large) = endpoints(doc, function);
        let rank = ranks.get(&function.id).copied().unwrap_or(max_rank);
        let (x, y) = if let Some(layout) = &function.layout {
            (layout.x, layout.y)
        } else {
            let mut lane = *lane_by_rank.entry(rank).or_default();
            let (x, y) = loop {
                let candidate = Rect {
                    x: physical_bounds.x + rank as f64 * (WIDTH + 72.0),
                    y: physical_bounds.y + physical_bounds.height + 72.0 + lane as f64 * 220.0,
                    width: WIDTH,
                    height: estimated_height(doc, function),
                };
                if obstacles
                    .iter()
                    .all(|other| !overlap(&candidate, other, 20.0))
                {
                    break (candidate.x, candidate.y);
                }
                lane += 1;
            };
            lane_by_rank.insert(rank, lane + 1);
            (x, y)
        };
        if let Some(node) = make_node(
            doc,
            function,
            x,
            y,
            &port_endpoints,
            array_large,
            &mut diagnostics,
        ) {
            if function.layout.is_some()
                && built
                    .iter()
                    .any(|other: &EditorControlNode| overlap(&node.bounds, &other.bounds, 8.0))
            {
                diagnostics.push(diagnostic(
                    "ControlNodeOverlap",
                    "Authored control block layouts overlap; native layout is preserved.",
                    vec![function.id.clone()],
                ));
            }
            obstacles.push(node.bounds.clone());
            built.push(node);
        } else {
            diagnostics.push(diagnostic(
                "UnknownControlImplementation",
                "No pinned registry definition exists for this Function class.",
                vec![function.id.clone()],
            ));
        }
    }
    let (wires, bindings, route_diagnostics) =
        super::control_routes::routes(doc, &built, nodes, frames, physical_lines);
    diagnostics.extend(route_diagnostics);
    let mut bounds = physical_bounds.clone();
    for rect in built.iter().map(|node| &node.bounds) {
        bounds.x = bounds.x.min(rect.x);
        bounds.y = bounds.y.min(rect.y);
        let right = (bounds.x + bounds.width).max(rect.x + rect.width);
        let bottom = (bounds.y + bounds.height).max(rect.y + rect.height);
        bounds.width = right - bounds.x;
        bounds.height = bottom - bounds.y;
    }
    for point in wires
        .iter()
        .flat_map(|wire| &wire.points)
        .chain(bindings.iter().flat_map(|binding| &binding.points))
    {
        let right = bounds.x + bounds.width;
        let bottom = bounds.y + bounds.height;
        bounds.x = bounds.x.min(point.x);
        bounds.y = bounds.y.min(point.y);
        bounds.width = right.max(point.x) - bounds.x;
        bounds.height = bottom.max(point.y) - bounds.y;
    }
    (
        EditorControlDiagram {
            scope: None,
            nodes: built,
            wires,
            bindings,
            diagnostics,
        },
        bounds,
    )
}
