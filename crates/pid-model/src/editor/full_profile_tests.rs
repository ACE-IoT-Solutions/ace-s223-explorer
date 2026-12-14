//! Manual native timing for the complete generated elementary control canvas.
#[test]
#[ignore = "manual full 760-Function control geometry benchmark"]
fn full_generated_source_control_geometry_profile() {
    let mut document = crate::parse(include_str!(
        "../../../../examples/guideline36-two-zone.json"
    ))
    .unwrap();
    if std::env::var("ACE_SOURCE_AUTO_LAYOUT").is_ok() {
        let ids = document
            .generated_controls
            .iter()
            .flatten()
            .flat_map(|s| s.function_ids.iter().cloned())
            .collect::<std::collections::BTreeSet<_>>();
        for function in &mut document.function_blocks {
            if ids.contains(&function.id) {
                function.layout = None;
            }
        }
    }
    let started = std::time::Instant::now();
    eprintln!(
        "G36_FULL_EDITOR_START functions={}",
        document.function_blocks.len()
    );
    let mut state = super::state_without_controls(&document, None);
    if std::env::var("ACE_FORCE_GLOBAL_ROUTE").is_ok() {
        let (controls, bounds) = super::control_geometry::diagram(
            &document,
            &state.nodes,
            &state.frames,
            &state.lines,
            &state.bounds,
        );
        state.controls = controls;
        state.control_bounds = bounds;
    } else {
        state = super::state(&document, None);
    }

    eprintln!(
        "G36_FULL_EDITOR_DONE elapsed_ms={} controls={} wires={} bindings={} diagnostics={}",
        started.elapsed().as_millis(),
        state.controls.nodes.len(),
        state.controls.wires.len(),
        state.controls.bindings.len(),
        state.controls.diagnostics.len()
    );
}
