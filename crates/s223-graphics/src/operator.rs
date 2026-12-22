//! Native property-bound operator display.
use super::{
    operator_spatial, operator_svg, operator_values, OperatorOptions, OperatorOutput,
    OperatorSeries, Scene,
};
/// Render property values on the native Scene while preserving exact property identity.
#[must_use]
pub fn render_operator(
    scene: &Scene,
    series: &[OperatorSeries],
    options: &OperatorOptions,
) -> OperatorOutput {
    render_operator_with_faults(scene, series, options, &[])
}
/// Render known physical fault provenance independently of analytics detection.
#[must_use]
pub fn render_operator_with_faults(
    scene: &Scene,
    series: &[OperatorSeries],
    options: &OperatorOptions,
    affected_properties: &[String],
) -> OperatorOutput {
    let mut readings = Vec::new();
    let mut diagnostics = Vec::new();
    for binding in &scene.bindings {
        let (mut reading, diagnostic) = operator_values::make_reading(binding, series, options);
        if reading.quality == "good" && affected_properties.contains(&reading.property_id) {
            reading.quality = "fault-injected".into();
        }
        readings.push(reading);
        diagnostics.extend(diagnostic);
    }
    readings.sort_by(|a, b| (&a.symbol_id, &a.property_id).cmp(&(&b.symbol_id, &b.property_id)));
    let (svg, width, height) = operator_svg::render(scene, &readings, options, &mut diagnostics);
    let (spatial_svg, spatial_width, spatial_height) = operator_spatial::render(scene, &readings);
    OperatorOutput {
        spatial_svg,
        spatial_width,
        spatial_height,
        width,
        height,
        svg,
        readings,
        diagnostics,
    }
}

#[cfg(test)]
#[path = "operator_tests.rs"]
mod tests;
