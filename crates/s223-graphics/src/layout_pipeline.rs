//! Compare independently generated, fully routed candidate drawings.
use super::{
    d, generate_scene, layout, measurement, origin, ports, quality, routes, Diagnostic, Graph,
    ProjectDocument, Scene,
};
use std::collections::BTreeSet;

pub(super) fn origin_with_leaders(scene: &Scene, leaders: &[measurement::Leader]) -> (f64, f64) {
    let (mut x, mut y) = origin(&scene.symbols, &scene.lines, &scene.groups);
    for p in leaders.iter().flat_map(|l| &l.points) {
        x = x.min(p.x - 24.);
        y = y.min(p.y - 24.);
    }
    (x, y)
}

pub(super) fn generate(
    graph: &Graph,
    document: &ProjectDocument,
) -> Result<Scene, Vec<Diagnostic>> {
    let application = graph
        .application_union()
        .map_err(|e| vec![d("GraphicsLayoutInput", e.to_string(), vec![])])?;
    application
        .memoize_queries()
        .map_err(|e| vec![d("GraphicsQueryCache", e.to_string(), vec![])])?;
    let graph = &application;
    let mut best: Option<(quality::Metrics, Scene)> = None;
    let mut seen = BTreeSet::new();
    for variant in [1, 0, 2] {
        if variant != 1 && document.equipment.len() > 128 {
            continue;
        }
        let mut document = document.clone();
        layout::arrange(graph, &mut document, variant);
        let key: Vec<_> = document
            .equipment
            .iter()
            .map(|e| (e.id.clone(), e.layout.x.to_bits(), e.layout.y.to_bits()))
            .collect();
        if !seen.insert(key) {
            continue;
        }
        let mut candidate = generate_scene(graph, &document, true)?;
        ports::apply(graph, &mut candidate)?;
        routes::apply(&mut candidate);
        let (leaders, diagnostics) = measurement::leaders(&candidate);
        let score = quality::measure(&candidate, &leaders, &diagnostics);
        let (old_x, old_y) = origin(&candidate.symbols, &candidate.lines, &candidate.groups);
        let (x, y) = origin_with_leaders(&candidate, &leaders);
        candidate.width += old_x - x;
        candidate.height += old_y - y;
        for p in leaders.iter().flat_map(|l| &l.points) {
            candidate.width = candidate.width.max(p.x - x + 32.);
            candidate.height = candidate.height.max(p.y - y + 32.);
        }
        candidate.diagnostics.extend(diagnostics);
        if best
            .as_ref()
            .is_none_or(|(previous, _)| score.better(previous))
        {
            best = Some((score, candidate));
        }
    }
    Ok(best.unwrap().1)
}
