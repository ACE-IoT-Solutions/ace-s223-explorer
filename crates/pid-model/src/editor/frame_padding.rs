//! Room for actual interface markers and full headers without moving authored equipment.
use super::{geometry, routing::Rect, EditorNode};
use crate::Point;

fn text_width(text: &str) -> f64 {
    text.chars()
        .map(|ch| match ch {
            'i' | 'l' | 'I' | '.' | ' ' | ':' | '·' => 5.0,
            'm' | 'w' | 'M' | 'W' => 14.0,
            _ if ch.is_ascii() => 9.0,
            _ => 15.0,
        })
        .sum()
}
fn wrap(text: &str, width: f64) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && text_width(&format!("{current} {word}")) > width {
            result.push(std::mem::take(&mut current));
        }
        for ch in word.chars() {
            if !current.is_empty() && text_width(&format!("{current}{ch}")) > width {
                result.push(std::mem::take(&mut current));
            }
            current.push(ch);
        }
        current.push(' ');
    }
    if !current.trim().is_empty() {
        result.push(current.trim_end().into());
    }
    for line in &mut result {
        *line = line.trim_end().into();
    }
    if result.is_empty() {
        result.push(String::new())
    }
    result
}
pub(super) fn header_lines(text: &str, width: f64) -> Vec<String> {
    wrap(text, (width - 24.0).max(60.0))
}
/// Preferred 48-unit margins give port markers and their continuation a distinct inner run.
/// A neighboring external body limits growth; authored positions are never silently changed.
pub(super) fn enclosure(
    children: Vec<Rect>,
    header: &str,
    fallback: &Point,
    nodes: &[EditorNode],
    inside: &[String],
    id: &str,
) -> (Rect, Vec<String>) {
    if children.is_empty() {
        let width = (text_width(header) + 28.0).max(240.0);
        let lines = header_lines(header, width);
        return (
            Rect {
                x: fallback.x,
                y: fallback.y,
                width,
                height: 180.0,
            },
            lines,
        );
    }
    let base = geometry::bounds(children.into_iter(), 20.0, 96.0, fallback, "");
    let body_left = base.x + 20.0;
    let body_right = base.x + base.width - 20.0;
    let body_bottom = base.y + base.height - 20.0;
    let mut left = base.x - 28.0;
    let mut right = base.x + base.width + 28.0;
    let mut bottom = base.y + base.height + 28.0;
    // A long name may need more width, bounded below by the actual member footprint.
    right = right.max(left + text_width(header) + 28.0);
    for node in nodes
        .iter()
        .filter(|node| !node.hidden && node.target.id != id && !inside.contains(&node.target.id))
    {
        let other = &node.bounds;
        if other.y < body_bottom + 48.0 && other.y + other.height > base.y {
            if other.x >= body_right {
                right = right.min((other.x - 32.0).max(base.x + base.width));
            }
            if other.x + other.width <= body_left {
                left = left.max((other.x + other.width + 32.0).min(base.x));
            }
        }
        if other.x < right && other.x + other.width > left && other.y >= body_bottom {
            bottom = bottom.min((other.y - 32.0).max(base.y + base.height));
        }
    }
    let lines = wrap(header, (right - left - 24.0).max(60.0));
    let extra = (lines.len() as f64 * 21.0 + 44.0 - 96.0).max(0.0);
    (
        Rect {
            x: left,
            y: base.y - extra,
            width: right - left,
            height: bottom - base.y + extra,
        },
        lines,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unbroken_names_wrap_without_losing_text() {
        let name = "VeryLongUnbrokenAirHandlingUnitDisplayName";
        let lines = wrap(name, 100.0);
        assert!(lines.len() > 1);
        assert_eq!(lines.concat(), name);
        assert!(lines.iter().all(|line| text_width(line) <= 100.0));
    }
    #[test]
    fn real_reference_has_interface_room_without_expanding_into_saved_neighbor() {
        let mut doc: crate::ProjectDocument =
            serde_json::from_str(include_str!("../../../../examples/single-duct-vav.json"))
                .unwrap();
        doc.equipment
            .iter_mut()
            .find(|node| node.id == "zone-air-space")
            .unwrap()
            .layout
            .x = 1630.0;
        let state = super::super::state(&doc, None);
        let ahu = state
            .frames
            .iter()
            .find(|frame| frame.target.id == "ahu")
            .unwrap();
        let fan = state
            .nodes
            .iter()
            .find(|node| node.target.id == "fan")
            .unwrap();
        assert!(ahu.bounds.x + ahu.bounds.width - (fan.bounds.x + fan.bounds.width) >= 48.0);
        let vav = state
            .frames
            .iter()
            .find(|frame| frame.target.id == "vav")
            .unwrap();
        assert!(vav.bounds.x + vav.bounds.width <= 1630.0 - 24.0);
        assert!(vav
            .header_lines
            .iter()
            .all(|line| text_width(line) <= vav.bounds.width - 24.0));
        assert!(
            state
                .diagnostics
                .iter()
                .all(|issue| !issue.code.starts_with("Route")),
            "{:?}",
            state.diagnostics
        );
    }
    #[test]
    fn header_estimate_accounts_for_type_and_marker_margin() {
        assert!(text_width("VAV box · SingleDuctTerminal") + 24.0 > 194.0);
    }
}
