//! Native live callouts: bounded labels, separate values, and reserved text space.
use super::{escape_svg, OperatorReading, Point, Scene};
use pid_model::editor::routing::Rect;
use std::collections::BTreeMap;
fn overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.width + 8.
        && b.x < a.x + a.width + 8.
        && a.y < b.y + b.height + 8.
        && b.y < a.y + a.height + 8.
}
fn block(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}
fn value(scene: &Scene, r: &OperatorReading) -> String {
    format!(
        "{}{}",
        r.formatted_value,
        r.unit_label
            .as_deref()
            .filter(|_| !super::operator_equipment::unitless(scene, r))
            .map(|u| format!(" {u}"))
            .unwrap_or_default()
    )
}
fn visible(scene: &Scene, readings: &[OperatorReading]) -> BTreeMap<String, Vec<OperatorReading>> {
    let mut unique = BTreeMap::<String, OperatorReading>::new();
    for r in readings {
        if r.quality == "model-value"
            || scene
                .bindings
                .iter()
                .any(|b| b.property_id == r.property_id && b.static_value.is_some())
        {
            continue;
        }
        let observed = scene
            .bindings
            .iter()
            .any(|b| b.property_id == r.property_id && b.symbol_id == r.symbol_id && b.observation);
        if observed || !unique.contains_key(&r.property_id) {
            unique.insert(r.property_id.clone(), r.clone());
        }
    }
    let mut rows = BTreeMap::<String, Vec<OperatorReading>>::new();
    for r in unique.into_values() {
        rows.entry(r.symbol_id.clone()).or_default().push(r);
    }
    rows
}
fn place(anchor: &Rect, width: f64, height: f64, obstacles: &[Rect]) -> Rect {
    let cx = anchor.x + anchor.width / 2.;
    let cy = anchor.y + anchor.height / 2.;
    for ring in 0..48 {
        let gap = 20. + f64::from(ring) * 20.;
        let candidates = [
            block(
                anchor.x + anchor.width + gap,
                cy - height / 2.,
                width,
                height,
            ),
            block(
                cx - width / 2.,
                anchor.y + anchor.height + gap,
                width,
                height,
            ),
            block(cx - width / 2., anchor.y - gap - height, width, height),
            block(anchor.x - gap - width, cy - height / 2., width, height),
        ];
        for r in candidates {
            if !obstacles.iter().any(|o| overlap(&r, o)) {
                return r;
            }
        }
    }
    // Dense graphs always have a deterministic free annotation lane below them.
    block(
        cx - width / 2.,
        obstacles
            .iter()
            .map(|r| r.y + r.height)
            .fold(anchor.y, f64::max)
            + 24.,
        width,
        height,
    )
}
thread_local! {
    static TEMPLATE: std::cell::RefCell<Option<(Vec<u8>,String,Vec<Rect>)>> = const {std::cell::RefCell::new(None)};
}
fn template(scene: &Scene) -> (String, Vec<Rect>) {
    let key = serde_json::to_vec(scene).expect("native scene serializes");
    if let Some(found) = TEMPLATE.with(|cache| {
        cache
            .borrow()
            .as_ref()
            .filter(|(old, _, _)| old == &key)
            .map(|(_, svg, rects)| (svg.clone(), rects.clone()))
    }) {
        return found;
    }
    let svg = crate::to_svg(scene);
    let mut obstacles = Vec::new();
    for symbol in &scene.symbols {
        obstacles.push(block(
            symbol.x - 6.,
            symbol.y - 6.,
            48_f64.max(super::operator_text::width(&symbol.label, 14.)) + 12.,
            (super::glyphs::caption(symbol).y - symbol.y + 36.).max(76.),
        ));
    }
    for frame in &scene.groups {
        obstacles.push(block(frame.x, frame.y, frame.width, 32.));
        for edge in [
            block(frame.x, frame.y, 1., frame.height),
            block(frame.x + frame.width, frame.y, 1., frame.height),
            block(frame.x, frame.y + frame.height, frame.width, 1.),
        ] {
            obstacles.push(edge);
        }
        for anchor in &frame.boundary_anchors {
            for path in &anchor.member_paths {
                reserve(path, &mut obstacles);
            }
        }
    }
    for line in &scene.lines {
        reserve(&line.path, &mut obstacles);
    }
    let (leaders, _) = super::measurement::leaders(scene);
    for leader in &leaders {
        reserve(&leader.points, &mut obstacles);
    }
    TEMPLATE.with(|cache| *cache.borrow_mut() = Some((key, svg.clone(), obstacles.clone())));
    (svg, obstacles)
}
pub(super) fn render(scene: &Scene, readings: &[OperatorReading]) -> (String, f64, f64) {
    let (mut svg, mut obstacles) = template(scene);
    let original = svg
        .split("viewBox=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_owned();
    let bounds: Vec<f64> = original
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    let (mut left, mut top, mut right, mut bottom) = (
        bounds[0],
        bounds[1],
        bounds[0] + bounds[2],
        bounds[1] + bounds[3],
    );
    let mut annotations=String::from("<g class=\"spatial-callouts\"><style>.spatial-callout-box{fill:var(--ace-card-bg,#FFFFFF);stroke:var(--ace-border,#8993A4);stroke-width:1}.spatial-callout-label{font-size:12px;fill:var(--ace-text-muted,#4D5668)}.spatial-callout-value{font-size:15px;font-weight:600;fill:var(--ace-text,#2A2E3C);font-variant-numeric:tabular-nums}.spatial-callout-quality{font-size:11px;fill:var(--ace-text-subtle,#596174)}.quality-fault-injected .spatial-callout-value,.quality-fault-injected .spatial-callout-quality{fill:var(--ace-danger-text,#AA3210)}.spatial-reading:focus .spatial-callout-box{stroke:var(--ace-focus-ring,#1446A0);stroke-width:2}</style>");
    let mut annotation_leaders = String::new();
    for (id, values) in visible(scene, readings) {
        let anchor = if let Some(s) = scene.symbols.iter().find(|s| s.id == id) {
            block(s.x, s.y, 48., 32.)
        } else if let Some(g) = scene.groups.iter().find(|g| g.id == id) {
            block(g.x, g.y + 32., 48., 16.)
        } else {
            continue;
        };
        let width = 224_f64.max(
            values
                .iter()
                .map(|r| super::operator_text::width(&value(scene, r), 15.) + 24.)
                .fold(0., f64::max)
                .min(320.),
        );
        let height = values
            .iter()
            .map(|r| row_height(scene, r, width))
            .sum::<f64>();
        let rect = place(&anchor, width, height, &obstacles);
        obstacles.push(rect.clone());
        left = left.min(rect.x - 12.);
        top = top.min(rect.y - 12.);
        right = right.max(rect.x + rect.width + 12.);
        bottom = bottom.max(rect.y + rect.height + 12.);
        let sx = anchor.x + anchor.width / 2.;
        let sy = anchor.y + anchor.height / 2.;
        let tx = sx.clamp(rect.x, rect.x + width);
        let ty = sy.clamp(rect.y, rect.y + height);
        annotation_leaders.push_str(&format!("<path class=\"spatial-callout-leader\" d=\"M{sx} {sy}L{tx} {ty}\" fill=\"none\" stroke=\"var(--ace-text-subtle,#596174)\" stroke-width=\"1\" stroke-dasharray=\"2 3\" pointer-events=\"none\"/>"));
        let mut y = rect.y;
        for r in values {
            let h = row_height(scene, &r, width);
            annotations.push_str(&format!("<g class=\"spatial-reading quality-{}\" data-property-id=\"{}\" data-symbol-id=\"{}\" data-quality=\"{}\" role=\"button\" tabindex=\"0\" aria-label=\"{}: {}\"><title>{} · {}</title><rect class=\"spatial-callout-box\" x=\"{}\" y=\"{y}\" width=\"{width}\" height=\"{h}\" rx=\"4\"/>",escape_svg(&r.quality),escape_svg(&r.property_id),escape_svg(&id),escape_svg(&r.quality),escape_svg(&r.label),escape_svg(&value(scene,&r)),escape_svg(&r.label),escape_svg(&r.quality),rect.x));
            let mut yy = y + 17.;
            for line in super::operator_text::wrap(&r.label, width - 24., 12.) {
                text(
                    &mut annotations,
                    rect.x + 12.,
                    yy,
                    &line,
                    "spatial-callout-label",
                );
                yy += 16.;
            }
            yy += 3.;
            for line in super::operator_text::wrap(&value(scene, &r), width - 24., 15.) {
                text(
                    &mut annotations,
                    rect.x + 12.,
                    yy,
                    &line,
                    "spatial-callout-value",
                );
                yy += 20.;
            }
            if r.quality != "good" {
                text(
                    &mut annotations,
                    rect.x + 12.,
                    yy,
                    &r.quality.replace('-', " "),
                    "spatial-callout-quality",
                );
            }
            annotations.push_str("</g>");
            y += h;
        }
    }
    annotations.push_str("</g>");
    svg = svg.replacen(
        &format!("viewBox=\"{original}\""),
        &format!("viewBox=\"{left} {top} {} {}\"", right - left, bottom - top),
        1,
    );
    svg.truncate(svg.len() - 6);
    svg.push_str(&annotation_leaders);
    svg.push_str(&annotations);
    svg.push_str("</svg>");
    (svg, right - left, bottom - top)
}
fn text(out: &mut String, x: f64, y: f64, value: &str, class: &str) {
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{y}\" class=\"{class}\">{}</text>",
        escape_svg(value)
    ));
}
fn row_height(scene: &Scene, r: &OperatorReading, width: f64) -> f64 {
    16. + super::operator_text::wrap(&r.label, width - 24., 12.).len() as f64 * 16.
        + super::operator_text::wrap(&value(scene, r), width - 24., 15.).len() as f64 * 20.
        + 12.
}
fn reserve(points: &[Point], obstacles: &mut Vec<Rect>) {
    for p in points.windows(2) {
        obstacles.push(block(
            p[0].x.min(p[1].x) - 3.,
            p[0].y.min(p[1].y) - 3.,
            (p[0].x - p[1].x).abs() + 6.,
            (p[0].y - p[1].y).abs() + 6.,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dense_callouts_reserve_space_and_always_find_a_free_lane() {
        let anchor = block(0., 0., 48., 32.);
        let mut occupied = vec![block(-500., -500., 1000., 1000.)];
        for _ in 0..12 {
            let next = place(&anchor, 224., 100., &occupied);
            assert!(!occupied.iter().any(|old| overlap(old, &next)));
            occupied.push(next);
        }
    }
    #[test]
    fn wrapping_preserves_long_labels_without_ellipsis_or_overflow() {
        for label in [
            "Fan Enable Command and Supply fan speed",
            "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM",
            "供給空気温度設定値",
        ] {
            let lines = super::super::operator_text::wrap(label, 120., 12.);
            assert!(lines
                .iter()
                .all(|line| super::super::operator_text::width(line, 12.) <= 120.));
            assert_eq!(lines.join("").replace(' ', ""), label.replace(' ', ""));
        }
    }
}
