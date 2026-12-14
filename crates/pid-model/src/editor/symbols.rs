//! Shared S223 equipment visual vocabulary for editor, palette and generated P&ID.
//! These marks describe model classes; they are not certified engineering drawings.
use s223_model::glyphs::{equipment_mark, escape, fit_text};

/// Shared portal-theme SVG styling, with standalone export fallbacks.
pub fn symbol_styles() -> &'static str {
    ".s223-symbol .symbol-body{fill:var(--ace-bg-elevated,#1b1e29);stroke:var(--ace-border,#42495b);stroke-width:1.5}.s223-symbol .symbol-divider{stroke:var(--ace-border,#42495b);stroke-width:1}.s223-symbol .symbol-name{fill:var(--ace-text,#e4e8f4);font:600 14px var(--ace-font-body,Montserrat,sans-serif)}.s223-symbol .symbol-class{fill:var(--ace-text-subtle,#a6aec3);font:14px var(--ace-font-body,Montserrat,sans-serif)}.s223-symbol .symbol-mark{stroke:var(--ace-secondary,#80c4ce);stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}.s223-symbol .instrument-letter{fill:var(--ace-secondary,#80c4ce);stroke:none;font:600 14px var(--ace-font-body,Montserrat,sans-serif)}"
}

/// Return safe local SVG markup within the shared154×94 equipment footprint.
/// The caller translates this group to the native node bounds and renders native ports.
pub fn symbol_svg(class: &str, label: &str) -> String {
    symbol_svg_with_instrument(class, label, None)
}

/// Palette previews show a neutral sensing pictogram until a Property is chosen.
/// An unknown measurement's actual instrument code remains X on the model canvas.
pub fn palette_symbol_svg(class: &str) -> String {
    let svg = symbol_svg(class, class);
    if s223_model::class_is_a(class, "Sensor") {
        svg.replace(
            &equipment_mark(class, None),
            "<circle cx='24' cy='16' r='14'/><path d='M4 16h9l4-8 8 16 5-8h14'/>",
        )
    } else {
        svg
    }
}

/// Render an actual measurement mark and its presentation loop label in the card.
pub fn symbol_svg_with_instrument(
    class: &str,
    label: &str,
    instrument: Option<&(String, String)>,
) -> String {
    symbol_svg_with_annotations(class, label, instrument, &[])
}
/// Render actual measurement or Controller-host annotations using the same neutral marks.
pub fn symbol_svg_with_annotations(
    class: &str,
    label: &str,
    instrument: Option<&(String, String)>,
    controllers: &[crate::ControllerLoop],
) -> String {
    let mark = if !controllers.is_empty() {
        s223_model::glyphs::controller_bubble(
            &controllers
                .iter()
                .map(|p| p.tag.clone())
                .collect::<Vec<_>>(),
            &controllers
                .iter()
                .map(|p| p.function_iri.clone())
                .collect::<Vec<_>>(),
        )
    } else {
        instrument
            .map(|i| s223_model::glyphs::instrument_bubble(&i.0, &i.1))
            .unwrap_or_else(|| equipment_mark(class, None))
    };
    format!("<g class='s223-symbol'><title>{} · {}</title><rect class='symbol-body' x='0' y='0' width='154' height='94' rx='9'/><path class='symbol-divider' d='M0 41h154'/><text class='symbol-name' x='10' y='19'>{}</text><text class='symbol-class' x='10' y='35'>{}</text><g class='symbol-mark' fill='none' transform='translate(99 49)'>{mark}</g></g>",escape(label),escape(class),escape(&fit_text(label,14.0,134.0)),escape(&fit_text(class,14.0,134.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_cannot_inject_svg_and_classes_have_distinct_marks() {
        let value = symbol_svg("Fan", "<script>bad()</script>");
        assert!(!value.contains("<script>"));
        assert!(value.contains("&lt;script&gt;"));
        assert_ne!(symbol_svg("Fan", "Same"), symbol_svg("Valve", "Same"));
        assert!(symbol_svg("TemperatureSensor", "SAT").contains("instrument-letter"));
    }
}
