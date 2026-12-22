//! Conservative SVG text fitting for the portal body and heading fonts.
/// Escape arbitrary text before inserting it into SVG markup.
#[must_use]
pub fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
/// Conservative estimated width in pixels for Montserrat/Source Sans fallbacks.
/// Wide Unicode characters receive a full em; this is deliberately not char-count fitting.
#[must_use]
pub fn text_width(value: &str, pixels: f64) -> f64 {
    value.chars().map(|c| match c {
        'W'|'M'|'@'|'%' => 1.05,
        'm'|'w' => 0.96,
        'i'|'l'|'I'|'!'|'.'|','|':'|';'|'\''|'|' => 0.38,
        ' ' => 0.36,
        c if c.is_ascii_uppercase() => 0.79,
        c if c.is_ascii() => 0.68,
        _ => 1.0,
    } * pixels).sum()
}
/// Fit plain text into a fixed pixel width; escaping remains a separate operation.
#[must_use]
pub fn fit_text(value: &str, pixels: f64, width: f64) -> String {
    if text_width(value, pixels) <= width {
        return value.to_owned();
    }
    let mut out = String::new();
    let budget = (width - text_width("…", pixels)).max(0.0);
    for c in value.chars() {
        if text_width(&out, pixels) + text_width(&c.to_string(), pixels) > budget {
            break;
        }
        out.push(c);
    }
    out.push('…');
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wide_labels_fit_and_narrow_labels_keep_more_characters() {
        let wide = fit_text(&"W".repeat(17), 14.0, 134.0);
        assert!(text_width(&wide, 14.0) <= 134.0);
        assert!(wide.ends_with('…'));
        assert_eq!(fit_text(&"i".repeat(17), 14.0, 134.0), "i".repeat(17));
        assert!(escape("<svg>").contains("&lt;svg&gt;"));
    }
}
