//! Label-independent portal medium/service cues on clear process-line spans.
//! These pictograms supplement the documented line convention, not ISO symbols.
use super::{escape_svg, Line, Point, Scene};

fn mark(class: &str) -> Option<(&'static str, String)> {
    let water = "<path d='M0-6C-2-3-5 0-5 3a5 5 0 0 0 10 0C5 0 2-3 0-6Z'/>";
    let snow = "<path d='M-3 2h6M-1.5-.6l3 5.2M-1.5 4.6l3-5.2'/>";
    let heat = "<path d='M-2 0q-2 2 0 4M2 0q-2 2 0 4'/>";
    Some(match class {
        "duct-air" => (
            "Air",
            "<path d='M-6-3H2q4 0 3-3M-6 1H6M-6 5H1q3 0 3 2'/>".into(),
        ),
        "pipe-water" => ("Water", water.into()),
        "pipe-chilled-water" => ("Water, chilled service", format!("{water}{snow}")),
        "pipe-hot-water" => ("Water, hot service", format!("{water}{heat}")),
        "pipe-condenser-water" => ("Water, condenser service", water.into()),
        "electrical" => ("Electricity", "<path d='M2-7-4 1H0L-2 7 5-2H1Z'/>".into()),
        "signal" => ("Signal", "<path d='M-7 2H-3V-3H2V2H7'/>".into()),
        _ => return None,
    })
}

fn distance(point: &Point, a: &Point, b: &Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        ((point.x - a.x) * dx + (point.y - a.y) * dy) / length
    }
    .clamp(0.0, 1.0);
    (point.x - a.x - t * dx).hypot(point.y - a.y - t * dy)
}

fn position(scene: &Scene, line: &Line) -> Option<Point> {
    let mut spans: Vec<_> = line.path.windows(2).collect();
    spans.sort_by(|a, b| {
        let length = |s: &[Point]| (s[1].x - s[0].x).hypot(s[1].y - s[0].y);
        length(b).total_cmp(&length(a))
    });
    for span in spans {
        if (span[1].x - span[0].x).hypot(span[1].y - span[0].y) < 48.0 {
            continue;
        }
        for fraction in [0.5, 0.25, 0.75] {
            let point = Point {
                x: span[0].x + fraction * (span[1].x - span[0].x),
                y: span[0].y + fraction * (span[1].y - span[0].y),
            };
            // Do not mask a crossing, another process path, or a symbol body.
            let clear = scene
                .lines
                .iter()
                .filter(|other| other.id != line.id)
                .flat_map(|other| other.path.windows(2))
                .all(|s| distance(&point, &s[0], &s[1]) >= 12.0)
                && scene
                    .groups
                    .iter()
                    .flat_map(|group| &group.boundary_anchors)
                    .flat_map(|anchor| &anchor.member_paths)
                    .flat_map(|path| path.windows(2))
                    .all(|s| distance(&point, &s[0], &s[1]) >= 12.0)
                && scene.symbols.iter().all(|symbol| {
                    point.x < symbol.x - 8.0
                        || point.x > symbol.x + 56.0
                        || point.y < symbol.y - 8.0
                        || point.y > symbol.y + 40.0
                });
            if clear {
                return Some(point);
            }
        }
    }
    None
}

pub(super) fn render(scene: &Scene) -> String {
    let mut out = String::new();
    for line in &scene.lines {
        let (Some((label, body)), Some(point)) = (mark(&line.line_class), position(scene, line))
        else {
            continue;
        };
        out.push_str(&format!(
            "<g class='medium-cue {}' data-medium-iri='{}' transform='translate({} {})' style='stroke-width:1.2;stroke-dasharray:none' stroke-linecap='round' stroke-linejoin='round' fill='none' aria-hidden='true'><title>{label}</title><circle r='8' fill='var(--ace-bg-panel,#F1F5FA)' stroke='none'/>{body}</g>",
            escape_svg(&line.line_class), escape_svg(line.medium_iri.as_deref().unwrap_or("")), point.x, point.y
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_reference_media_are_visible_without_display_names_or_invented_services() {
        let document =
            pid_model::parse(include_str!("../../../examples/single-duct-vav.json")).unwrap();
        let graph = pid_model::compile(&document).unwrap();
        let scene = crate::generate_graph(&graph, None).unwrap();
        let rendered = render(&scene);
        assert!(rendered.contains("medium-cue duct-air"));
        assert!(rendered.contains("medium-cue pipe-chilled-water"));
        assert!(rendered.contains("Water-ChilledWater"));
        assert!(!rendered.contains("condenser"));
        for line in &scene.lines {
            if let Some(point) = position(&scene, line) {
                for other in scene.lines.iter().filter(|other| other.id != line.id) {
                    assert!(other
                        .path
                        .windows(2)
                        .all(|s| distance(&point, &s[0], &s[1]) >= 12.0));
                }
            }
        }
    }
    #[test]
    fn unknown_medium_never_receives_a_water_or_air_symbol() {
        assert!(mark("unclassified").is_none());
    }
}
