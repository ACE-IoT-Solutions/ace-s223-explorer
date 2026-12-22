use super::{glyphs, groups, measurement, Scene};

/// Escape text for a safe SVG text node or attribute.
#[must_use]
pub fn escape_svg(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
pub(super) fn line_class(medium: Option<&str>) -> &'static str {
    pid_model::editor::line_conventions::line_class(medium)
}

/// Render graph-derived engineering marks with semantic portal theme tokens.
/// Standalone SVG viewers use the light-surface fallbacks in these declarations.
#[must_use]
pub fn to_svg(scene: &Scene) -> String {
    to_svg_height(scene, scene.height)
}

pub(super) fn to_svg_height(scene: &Scene, height: f64) -> String {
    let (leaders, _) = measurement::leaders(scene);
    let (mut left, mut top) = super::layout_pipeline::origin_with_leaders(scene, &leaders);
    for group in &scene.groups {
        left = left.min(group.x - 24.0);
        top = top.min(group.y - 24.0);
    }
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{left} {top} {} {}\" style=\"color:var(--ace-text,#2A2E3C);font-family:var(--ace-font-body,Montserrat,sans-serif)\">",
        scene.width, height
    );
    out.push_str(r#"<style>
.engineering-line{stroke:var(--ace-text-muted,#4D5668);stroke-width:1.6;fill:none;stroke-linejoin:round}
.boundary-continuation{stroke:var(--ace-text-muted,#4D5668);stroke-width:1.6;fill:none;stroke-linejoin:round}
.duct-air{stroke:var(--ace-graph-teal,#0B766E);stroke-width:2.6}
.pipe-chilled-water{stroke:var(--ace-secondary,#1446A0)}
.pipe-condenser-water{stroke:var(--ace-graph-green,#157347);stroke-dasharray:12 4 4 4}
.pipe-hot-water{stroke:var(--ace-warning-text,#815000);stroke-dasharray:10 3 2 3}
.pipe-water{stroke:var(--ace-text-muted,#4D5668);stroke-dasharray:8 3}
.signal,.measurement-leader{stroke:var(--ace-text-subtle,#596174);stroke-dasharray:4 3}
.electrical{stroke-dasharray:12 3 2 3;stroke-width:2}
</style><defs><marker id="s223-flow-arrow" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M0 1L7 4L0 7" fill="none" stroke="context-stroke" stroke-width="1.2"/></marker></defs>"#);
    for group in &scene.groups {
        out.push_str(&groups::frame_svg(group, &scene.lines));
    }
    for (index, line) in scene.lines.iter().enumerate() {
        let points = line
            .path
            .iter()
            .map(|p| format!("{},{}", p.x, p.y))
            .collect::<Vec<_>>()
            .join(" ");
        let class = escape_svg(&line.line_class);
        let arrow = if line.directed {
            " marker-end=\"url(#s223-flow-arrow)\""
        } else {
            ""
        };
        let id = if scene.lines.iter().filter(|l| l.id == line.id).count() > 1 {
            format!("{}:segment:{index}", line.id)
        } else {
            line.id.clone()
        };
        out.push_str(&format!(
            "<polyline data-source-id=\"{}\" id=\"{}\" class=\"engineering-line {}\" data-medium-iri=\"{}\" points=\"{}\"{}><title>{}</title></polyline>",
            escape_svg(&line.id),escape_svg(&id), class, escape_svg(line.medium_iri.as_deref().unwrap_or("")), points, arrow, class
        ));
    }
    out.push_str(&super::medium_cues::render(scene));
    out.push_str(&super::measurement_svg::render(&leaders));
    for symbol in &scene.symbols {
        if scene
            .groups
            .iter()
            .any(|g| g.assembly_symbol_id.as_deref() == Some(symbol.id.as_str()))
        {
            continue;
        }
        let label_y = super::glyphs::caption(symbol).y + 16.;
        out.push_str(&format!("<g id=\"{}\" class=\"{}\" fill=\"none\" stroke=\"var(--ace-text-muted,#4D5668)\">{}<text x=\"{}\" y=\"{}\" fill=\"var(--ace-text,#2A2E3C)\" stroke=\"none\" font-size=\"14\">{}</text></g>", escape_svg(&symbol.id),escape_svg(&symbol.kind),glyphs::glyph(symbol),symbol.x,label_y,escape_svg(&symbol.label)));
    }
    out.push_str("</svg>");
    out
}
