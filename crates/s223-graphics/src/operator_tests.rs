use super::*;
mod tests {
    use super::*;
    use crate::{
        svg, to_svg, AlarmAnnotation, FrameKind, Line, OperatorSample, Point, PointBinding, Symbol,
        SystemFrame,
    };
    fn fixture(bindings: Vec<PointBinding>) -> Scene {
        Scene {
            groups: vec![],
            width: 180.0,
            height: 140.0,
            symbols: vec![Symbol {
                controller_loops: None,
                instrument_tag: None,
                measurement_code: None,
                id: "urn:eq".into(),
                kind: "Sensor".into(),
                label: "Supply <sensor>".into(),
                x: 20.0,
                y: 20.0,
            }],
            lines: vec![],
            bindings,
            diagnostics: vec![],
        }
    }
    fn binding(id: &str, label: &str, unit: &str) -> PointBinding {
        PointBinding {
            observation: false,
            static_value: None,
            operating_status: None,
            observable: false,
            enumeration_kind: None,
            quantity_kind: None,
            property_id: id.into(),
            symbol_id: "urn:eq".into(),
            location_id: None,
            label: label.into(),
            unit_iri: unit.into(),
        }
    }
    fn series(id: &str, unit: &str, value: f64, timestamp: i64) -> OperatorSeries {
        OperatorSeries {
            property_id: id.into(),
            unit_iri: unit.into(),
            samples: vec![OperatorSample { timestamp, value }],
        }
    }
    #[test]
    fn explicit_model_values_are_distinct_from_live_samples_and_injected_faults() {
        let mut point = binding(
            "urn:static",
            "Design temperature",
            "http://qudt.org/vocab/unit/DEG_C",
        );
        point.static_value = Some(21.);
        let scene = fixture(vec![point]);
        let output = render_operator(&scene, &[], &OperatorOptions::default());
        assert_eq!(output.readings[0].quality, "model-value");
        assert_eq!(output.readings[0].value, Some(21.));
        assert_eq!(output.readings[0].timestamp, None);
        assert!(
            !output
                .svg
                .contains("class=\"operator-reading quality-model-value\""),
            "Design settings remain in typed readings, not the live summary"
        );
        assert!(output.svg.contains("Design values only"));
        assert!(
            !output
                .svg
                .contains("class=\"operator-equipment state-running\""),
            "An explicit model value must not mark equipment as running"
        );
        let live = render_operator_with_faults(
            &scene,
            &[series(
                "urn:static",
                "http://qudt.org/vocab/unit/DEG_C",
                24.,
                10,
            )],
            &OperatorOptions::default(),
            &["urn:static".into()],
        );
        assert_eq!(live.readings[0].quality, "fault-injected");
        assert_eq!(live.readings[0].value, Some(24.));
        assert!(
            live.readings[0].fault_state.is_none(),
            "Known physical injection is not an analytics detection"
        );
    }
    #[test]
    fn exact_property_absolute_temperature_and_escape() {
        let mut scene = fixture(vec![binding(
            "urn:p",
            "SAT <&>",
            "http://qudt.org/vocab/unit/DEG_C",
        )]);
        scene.bindings[0].quantity_kind =
            Some("http://qudt.org/vocab/quantitykind/Temperature".into());
        let output = render_operator(
            &scene,
            &[
                series("urn:other", "http://qudt.org/vocab/unit/DEG_F", 100.0, 12),
                series("urn:p", "http://qudt.org/vocab/unit/DEG_F", 32.0, 12),
            ],
            &OperatorOptions::default(),
        );
        assert!(output.readings[0].value.unwrap().abs() < 1e-10);
        assert_eq!(output.readings[0].quality, "good");
        assert!(output.svg.contains("SAT &lt;&amp;&gt;"));
        assert!(output.svg.contains("Supply &lt;sensor&gt;"));
    }
    #[test]
    fn temperature_difference_uses_zero_offset_and_missing_stale_are_distinct() {
        let mut scene = fixture(vec![
            binding("urn:delta", "Delta", "http://qudt.org/vocab/unit/DEG_C"),
            binding("urn:missing", "Absent", "http://qudt.org/vocab/unit/DEG_C"),
        ]);
        scene.bindings[0].quantity_kind =
            Some("http://qudt.org/vocab/quantitykind/TemperatureDifference".into());
        let opts = OperatorOptions {
            current_time_seconds: Some(1000),
            stale_after_seconds: Some(10),
            ..Default::default()
        };
        let output = render_operator(
            &scene,
            &[series(
                "urn:delta",
                "http://qudt.org/vocab/unit/DEG_F",
                32.0,
                900,
            )],
            &opts,
        );
        assert!((output.readings[0].value.unwrap() - 17.7777777778).abs() < 1e-8);
        assert_eq!(output.readings[0].quality, "stale");
        assert_eq!(output.readings[1].quality, "missing");
    }
    #[test]
    fn only_fault_state_colors_matching_handler_and_values_stack() {
        let scene = fixture(vec![
            binding("urn:a", "One", "http://qudt.org/vocab/unit/UNITLESS"),
            binding("urn:b", "Two", "http://qudt.org/vocab/unit/UNITLESS"),
        ]);
        let series = [
            series("urn:a", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 1),
            series("urn:b", "http://qudt.org/vocab/unit/UNITLESS", 0.0, 1),
        ];
        let options = OperatorOptions {
            alarms: vec![AlarmAnnotation {
                handler_id: "urn:eq".into(),
                rule_number: Some(7),
                fault_state: "fault".into(),
            }],
            ..Default::default()
        };
        let output = render_operator(&scene, &series, &options);
        assert!(output.svg.contains("APAR rule 7 fault"));
        assert!(output.svg.contains("data-handler-id=\"urn:eq\""));
        assert_eq!(output.svg.matches("class=\"operator-reading ").count(), 2);
        assert!(output.svg.contains("class=\"operator-card\""));
        assert!(!output.svg.contains("UNITLESS"));
        let healthy = OperatorOptions {
            alarms: vec![AlarmAnnotation {
                handler_id: "urn:eq".into(),
                rule_number: Some(7),
                fault_state: "healthy".into(),
            }],
            ..Default::default()
        };
        let healthy = render_operator(&scene, &series, &healthy);
        assert!(!healthy.svg.contains("operator-apar-fault"));
    }

    #[test]
    fn operator_equipment_card_contains_readings_and_unknown_handler_is_diagnostic() {
        let mut scene = fixture(vec![
            binding("urn:a", "Mixed air", "http://qudt.org/vocab/unit/UNITLESS"),
            binding(
                "urn:b",
                "Outdoor air",
                "http://qudt.org/vocab/unit/UNITLESS",
            ),
        ]);
        scene
            .bindings
            .iter_mut()
            .for_each(|binding| binding.symbol_id = "urn:frame".into());
        scene.groups.push(SystemFrame {
            kind: FrameKind::LogicalSystem,
            class_iri: format!("{}System", s223_rdf::S223_NS),
            id: "urn:frame".into(),
            label: "AHU".into(),
            members: vec![],
            assembly_symbol_id: None,
            boundary_anchors: vec![],
            x: 5.0,
            y: 7.0,
            width: 160.0,
            height: 120.0,
        });
        let series = [
            series("urn:a", "http://qudt.org/vocab/unit/UNITLESS", 0.3, 1),
            series("urn:b", "http://qudt.org/vocab/unit/UNITLESS", 0.2, 1),
        ];
        let options = OperatorOptions {
            alarms: vec![AlarmAnnotation {
                handler_id: "urn:unknown".into(),
                rule_number: Some(2),
                fault_state: "fault".into(),
            }],
            ..Default::default()
        };
        let output = render_operator(&scene, &series, &options);
        let card = output.svg.split("class=\"operator-card\"").nth(1).unwrap();
        let card_y: f64 = card
            .split("data-y=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(card_y >= 0.0 && card_y < output.height);
        assert!(output.svg.contains("class=\"operator-display\""));
        assert!(!output.svg.contains("boundary-continuation"));
        assert_eq!(output.svg.matches("class=\"operator-reading ").count(), 2);
        assert!(output
            .diagnostics
            .iter()
            .any(|d| d.code == "AparHandlerNotInScene"));
    }

    #[test]
    fn rejects_ambiguous_series_clock_errors_and_out_of_range_selection() {
        let scene = fixture(vec![binding(
            "urn:p",
            "Reading",
            "http://qudt.org/vocab/unit/UNITLESS",
        )]);
        let source = series("urn:p", "http://qudt.org/vocab/unit/UNITLESS", 1.0, 10);
        let mut duplicate_time = source.clone();
        duplicate_time.samples.push(OperatorSample {
            timestamp: 10,
            value: 2.0,
        });
        let cases = [
            (
                vec![source.clone(), source.clone()],
                OperatorOptions::default(),
                "AmbiguousOperatorSeries",
            ),
            (
                vec![duplicate_time],
                OperatorOptions::default(),
                "InvalidOperatorTimeline",
            ),
            (
                vec![source.clone()],
                OperatorOptions {
                    sample_index: Some(2),
                    ..Default::default()
                },
                "OperatorSampleIndex",
            ),
            (
                vec![source.clone()],
                OperatorOptions {
                    current_time_seconds: Some(9),
                    ..Default::default()
                },
                "FutureOperatorSample",
            ),
            (
                vec![source],
                OperatorOptions {
                    stale_after_seconds: Some(-1),
                    ..Default::default()
                },
                "InvalidOperatorAge",
            ),
        ];
        for (series, options, code) in cases {
            let output = render_operator(&scene, &series, &options);
            assert_eq!(output.readings[0].quality, "invalid", "{code}");
            assert_eq!(output.readings[0].value, None, "{code}");
            assert!(output.diagnostics.iter().any(|d| d.code == code), "{code}");
        }
    }

    #[test]
    fn themed_services_preserve_medium_and_only_draw_proven_flow_arrows() {
        let mut scene = fixture(vec![]);
        for (index, medium) in ["Fluid-Air", "Water-ChilledWater", "Water-HotWater"]
            .iter()
            .enumerate()
        {
            scene.lines.push(Line {
                line_class: svg::line_class(Some(&format!("{}{medium}", s223_rdf::S223_NS))).into(),
                directed: index != 2,
                medium_iri: Some(format!("{}{medium}", s223_rdf::S223_NS)),
                id: format!("urn:line:{index}"),
                from: "urn:eq".into(),
                to: "urn:other".into(),
                from_connection_point_id: None,
                to_connection_point_id: None,
                path: vec![
                    Point {
                        x: 0.0,
                        y: index as f64 * 10.0,
                    },
                    Point {
                        x: 100.0,
                        y: index as f64 * 10.0,
                    },
                ],
            });
        }
        let svg = to_svg(&scene);
        assert!(svg.contains("engineering-line duct-air"));
        assert!(svg.contains("engineering-line pipe-chilled-water"));
        assert!(svg.contains("engineering-line pipe-hot-water"));
        assert_eq!(svg.matches("marker-end=").count(), 2);
        assert!(svg.contains("var(--ace-text"));
        assert!(!svg.contains("stroke=\"#555\""));
        assert!(svg
            .contains("data-medium-iri=\"http://data.ashrae.org/standard223#Water-ChilledWater\""));
    }

    #[test]
    fn declared_boolean_values_and_quantitative_dimensions_are_not_inferred_from_units() {
        let mut point = binding("urn:p", "Fan status", "");
        point.enumeration_kind = Some(format!("{}Binary-OnOff", s223_rdf::S223_NS));
        let mut scene = fixture(vec![point]);
        let good = render_operator(
            &scene,
            &[series(
                "urn:p",
                "http://qudt.org/vocab/unit/UNITLESS",
                1.0,
                10,
            )],
            &OperatorOptions::default(),
        );
        assert_eq!(good.readings[0].formatted_value, "true");
        assert_eq!(good.readings[0].quality, "good");
        let bad = render_operator(
            &scene,
            &[series(
                "urn:p",
                "http://qudt.org/vocab/unit/UNITLESS",
                0.5,
                10,
            )],
            &OperatorOptions::default(),
        );
        assert_eq!(bad.readings[0].quality, "invalid");
        scene.bindings[0] = binding("urn:p", "Pressure", "http://qudt.org/vocab/unit/DEG_C");
        scene.bindings[0].quantity_kind =
            Some("http://qudt.org/vocab/quantitykind/Pressure".into());
        let bad = render_operator(
            &scene,
            &[series(
                "urn:p",
                "http://qudt.org/vocab/unit/DEG_C",
                20.0,
                10,
            )],
            &OperatorOptions::default(),
        );
        assert_eq!(bad.readings[0].quality, "invalid");
    }
    #[test]
    fn fan_animation_requires_observed_proof_and_ignores_command() {
        let mut command = binding(
            "urn:command",
            "Fan command",
            "http://qudt.org/vocab/unit/UNITLESS",
        );
        command.enumeration_kind = Some(format!("{}Binary-OnOff", s223_rdf::S223_NS));
        let mut proof = command.clone();
        proof.property_id = "urn:proof".into();
        proof.label = "Fan proof".into();
        proof.observable = true;
        proof.operating_status = Some(true);
        let mut scene = fixture(vec![command, proof]);
        scene.symbols[0].kind = "Fan".into();
        let sample = |proof| {
            vec![
                series("urn:command", "http://qudt.org/vocab/unit/UNITLESS", 1., 10),
                series(
                    "urn:proof",
                    "http://qudt.org/vocab/unit/UNITLESS",
                    proof,
                    10,
                ),
            ]
        };
        let stopped = render_operator(&scene, &sample(0.), &OperatorOptions::default());
        assert!(stopped.svg.contains("operator-equipment state-stopped"));
        assert!(!stopped.svg.contains("operator-equipment state-running"));
        assert!(stopped.readings.iter().all(|r| r.unit_label.is_none()));
        let running = render_operator(&scene, &sample(1.), &OperatorOptions::default());
        assert!(running.svg.contains("operator-equipment state-running"));
        let missing = render_operator(&scene, &[], &OperatorOptions::default());
        assert!(missing.svg.contains("operator-equipment state-unknown"));
        let stale = render_operator(
            &scene,
            &sample(1.),
            &OperatorOptions {
                current_time_seconds: Some(100),
                stale_after_seconds: Some(5),
                ..Default::default()
            },
        );
        assert!(!stale.svg.contains("operator-equipment state-running"));
        assert!(running.svg.contains("prefers-reduced-motion"));
        scene.bindings[1].operating_status = None;
        let unrelated = render_operator(&scene, &sample(1.), &OperatorOptions::default());
        assert!(unrelated.svg.contains("operator-equipment state-unknown"));
        assert!(!unrelated.svg.contains("operator-equipment state-running"));
    }
}
