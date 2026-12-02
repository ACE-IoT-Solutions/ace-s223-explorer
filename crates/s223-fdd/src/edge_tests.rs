use super::*;
#[test]
fn extreme_timestamps_do_not_overflow_window_calculation() {
    let rule = Rule {
        id: "edge".into(),
        property_id: "urn:point".into(),
        unit_iri: "K".into(),
        window_seconds: i64::MAX,
        minimum_samples: 1,
        comparison: Comparison::Above,
        threshold: 1.0,
        title: "Edge".into(),
    };
    let series = PointSeries {
        property_id: "urn:point".into(),
        unit_iri: "K".into(),
        samples: vec![Sample {
            timestamp: i64::MIN,
            value: 0.0,
        }],
    };
    assert_eq!(
        evaluate(&[rule], &[series]).results[0].state,
        State::Healthy
    );
}
