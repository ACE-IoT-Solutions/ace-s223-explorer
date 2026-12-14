//! Serialize the same native measurement geometry used by layout scoring.
use super::{escape_svg, measurement::Leader};
pub(super) fn render(leaders: &[Leader]) -> String {
    let mut output = String::new();
    for leader in leaders {
        let points: Vec<_> = leader
            .points
            .iter()
            .map(|p| format!("{},{}", p.x, p.y))
            .collect();
        output.push_str(&format!("<g class=\"measurement-leader\" data-sensor-id=\"{}\" data-property-id=\"{}\" data-observation-location=\"{}\"><polyline points=\"{}\" fill=\"none\" stroke=\"var(--ace-text-subtle,#596174)\" stroke-width=\"1.2\" stroke-dasharray=\"4 3\" stroke-linejoin=\"round\"/><circle cx=\"{}\" cy=\"{}\" r=\"3\" fill=\"var(--ace-text-subtle,#596174)\"/></g>",
            escape_svg(&leader.sensor),escape_svg(&leader.property),escape_svg(&leader.location),points.join(" "),leader.target.x,leader.target.y));
    }
    output
}
