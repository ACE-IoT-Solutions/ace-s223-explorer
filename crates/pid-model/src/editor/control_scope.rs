//! Large generated programs expose exact selected primitive detail rather than routing a misleading partial global graph.
use super::{control_geometry, control_types::*, routing::Rect, state_types::*, types::*};
use crate::{Diagnostic, ProjectDocument, Severity};
pub(super) fn diagram(
    doc: &ProjectDocument,
    nodes: &[EditorNode],
    frames: &[EditorFrame],
    lines: &[EditorLine],
    bounds: &Rect,
    selection: Option<&EditorTarget>,
) -> (EditorControlDiagram, Rect) {
    if doc.function_blocks.len() <= 128 {
        return control_geometry::diagram(doc, nodes, frames, lines, bounds);
    }
    let selected = selection.and_then(|s| match s.kind {
        EditorKind::Control => Some(s.id.as_str()),
        EditorKind::ControlWire => doc
            .function_wires
            .iter()
            .flatten()
            .find(|w| w.id == s.id)
            .map(|w| w.to.function_id.as_str()),
        _ => None,
    });
    let function = selected.and_then(|id| doc.function_blocks.iter().find(|f| f.id == id));
    let mut diagnostics = Vec::new();
    let mut diagram = EditorControlDiagram::default();
    let explanation="Primitive function detail · other connections are available in the inspector. The complete program remains unchanged.";
    let mut fit = Rect {
        x: 0.,
        y: 0.,
        width: 400.,
        height: 260.,
    };
    if let Some(function) = function {
        let (ports, large) = control_geometry::endpoints(doc, function);
        if let Some(node) = control_geometry::make_node(
            doc,
            function,
            function.layout.as_ref().map(|p| p.x).unwrap_or(40.),
            function.layout.as_ref().map(|p| p.y).unwrap_or(40.),
            &ports,
            large,
            &mut diagnostics,
        ) {
            fit.x = node.bounds.x - 40.;
            fit.y = node.bounds.y - 40.;
            fit.width = node.bounds.width + 80.;
            fit.height = node.bounds.height + 80.;
            diagram.nodes.push(node);
        }
    } else {
        diagnostics.push(Diagnostic{layer: Some("control".into()),code:"ControlFunctionSelectionRequired".into(),severity:Severity::Info,message:"This large program is shown one primitive at a time. Select a Function in the entity index to inspect or edit its detail; no partial global graph is shown.".into(),targets:vec![]});
    }
    diagram.scope = Some(EditorControlScope {
        mode: if function.is_some() {
            "primitive-detail"
        } else {
            "choose-function"
        }
        .into(),
        selected_function_id: function.map(|f| f.id.clone()),
        total_functions: doc.function_blocks.len(),
        visible_functions: diagram.nodes.len(),
        connection_ids: function
            .map(|f| {
                doc.function_wires
                    .iter()
                    .flatten()
                    .filter(|w| w.from.function_id == f.id || w.to.function_id == f.id)
                    .map(|w| w.id.clone())
                    .collect()
            })
            .unwrap_or_default(),
        explanation: explanation.into(),
    });
    diagram.diagnostics = diagnostics;
    (diagram, fit)
}
