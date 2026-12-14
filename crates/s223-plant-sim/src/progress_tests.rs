use crate::*;
fn fixture() -> (ProjectDocument, Graph, SimulationRequest) {
    let project =
        pid_model::parse(include_str!("../../../examples/apar-instrumented-ahu.json")).unwrap();
    let graph = pid_model::compile(&project).unwrap();
    let mut request: SimulationRequest = serde_json::from_str(include_str!(
        "../../../examples/apar-instrumented-ahu-request.json"
    ))
    .unwrap();
    request.duration_seconds = 60.;
    (project, graph, request)
}
#[test]
fn observing_native_samples_preserves_the_final_numerical_run_exactly() {
    let (project, graph, request) = fixture();
    let expected = simulate_validated(&project, &graph, request.clone()).unwrap();
    let mut actual = Vec::new();
    let result = simulate_validated_with_progress(&project, &graph, request, &mut |sample| {
        actual.push(sample.clone())
    })
    .unwrap();
    assert_eq!(expected, result);
    assert_eq!(actual, result.samples);
    assert!(actual.len() > 1);
    assert!(actual
        .windows(2)
        .all(|pair| pair[0].time_seconds < pair[1].time_seconds));
}
#[test]
fn rejected_run_emits_no_invented_progress() {
    let (project, graph, mut request) = fixture();
    request.timestep_seconds = 0.;
    let mut count = 0;
    assert!(
        simulate_validated_with_progress(&project, &graph, request, &mut |_| count += 1).is_err()
    );
    assert_eq!(count, 0);
}
#[test]
fn progress_and_final_samples_restore_identical_source_keys() {
    let (project, graph, request) = fixture();
    let projection = pid_model::project_graph(&graph, None).unwrap();
    let mut progress = Vec::new();
    let mut result = simulate_validated_with_progress(&project, &graph, request, &mut |sample| {
        let mut sample = sample.clone();
        sample.restore_source_ids(&projection);
        progress.push(sample)
    })
    .unwrap();
    result.restore_source_ids(&projection);
    assert_eq!(progress, result.samples);
    assert!(progress
        .iter()
        .flat_map(|sample| sample.property_values.keys())
        .all(|key| key.starts_with("urn:") || key.starts_with("http")));
}
