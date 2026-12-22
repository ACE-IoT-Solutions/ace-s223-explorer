//! Exact property matching and quantity-aware telemetry conversion.
use super::{Diagnostic, OperatorOptions, OperatorReading, OperatorSeries, PointBinding, Severity};
pub(super) fn diag(code: &str, message: String, id: &str) -> Diagnostic {
    Diagnostic {
        layer: Some("hmi".into()),
        code: code.into(),
        severity: Severity::Warning,
        message,
        targets: vec![id.into()],
    }
}
pub(super) fn make_reading(
    binding: &PointBinding,
    series: &[OperatorSeries],
    options: &OperatorOptions,
) -> (OperatorReading, Option<Diagnostic>) {
    // APAR describes handler performance; it does not make an input sensor faulty.
    let alarm = None;
    let mut exact = series
        .iter()
        .filter(|s| s.property_id == binding.property_id);
    let source = exact.next();
    let duplicate = exact.next().is_some();
    if duplicate {
        return (
            OperatorReading {
                property_id: binding.property_id.clone(),
                symbol_id: binding.symbol_id.clone(),
                label: binding.label.clone(),
                unit_label: (binding.unit_iri != "http://qudt.org/vocab/unit/UNITLESS")
                    .then(|| s223_model::qudt::unit_label(&binding.unit_iri))
                    .flatten()
                    .map(str::to_owned),
                value: None,
                formatted_value: "—".into(),
                timestamp: None,
                quality: "invalid".into(),
                fault_state: None,
            },
            Some(diag(
                "AmbiguousOperatorSeries",
                "More than one series has this exact Property id".into(),
                &binding.property_id,
            )),
        );
    }
    let chosen = source.and_then(|s| {
        let sample = options
            .sample_index
            .and_then(|i| s.samples.get(i))
            .or_else(|| {
                options
                    .sample_index
                    .is_none()
                    .then(|| s.samples.last())
                    .flatten()
            });
        sample.map(|sample| (s, sample))
    });
    let mut reading = OperatorReading {
        property_id: binding.property_id.clone(),
        symbol_id: binding.symbol_id.clone(),
        label: binding.label.clone(),
        unit_label: (binding.unit_iri != "http://qudt.org/vocab/unit/UNITLESS")
            .then(|| s223_model::qudt::unit_label(&binding.unit_iri))
            .flatten()
            .map(str::to_owned),
        value: None,
        formatted_value: "—".into(),
        timestamp: None,
        quality: "missing".into(),
        fault_state: alarm,
    };
    if let Some(source) = source {
        let problem = if source
            .samples
            .windows(2)
            .any(|pair| pair[0].timestamp >= pair[1].timestamp)
        {
            Some((
                "InvalidOperatorTimeline",
                "Sample timestamps must increase strictly",
            ))
        } else if options
            .sample_index
            .is_some_and(|index| !source.samples.is_empty() && index >= source.samples.len())
        {
            Some((
                "OperatorSampleIndex",
                "Selected sample index is outside this series",
            ))
        } else if options.stale_after_seconds.is_some_and(|limit| limit < 0) {
            Some(("InvalidOperatorAge", "Staleness limit cannot be negative"))
        } else {
            None
        };
        if let Some((code, message)) = problem {
            reading.quality = "invalid".into();
            return (
                reading,
                Some(diag(code, message.into(), &binding.property_id)),
            );
        }
    }
    let Some((source, sample)) = chosen else {
        if let Some(value) = binding.static_value.filter(|v| v.is_finite()) {
            reading.value = Some(value);
            reading.formatted_value = format!("{value:.1}");
            reading.quality = "model-value".into();
        }
        return (reading, None);
    };
    if options
        .current_time_seconds
        .is_some_and(|now| sample.timestamp > now)
    {
        reading.quality = "invalid".into();
        return (
            reading,
            Some(diag(
                "FutureOperatorSample",
                "Sample is later than the declared sample clock".into(),
                &binding.property_id,
            )),
        );
    }
    reading.timestamp = Some(sample.timestamp);
    let is_boolean = binding
        .enumeration_kind
        .as_deref()
        .is_some_and(s223_model::is_boolean_enumeration_kind);
    let converted = if is_boolean {
        if (source.unit_iri.is_empty() || source.unit_iri == "http://qudt.org/vocab/unit/UNITLESS")
            && (sample.value == 0.0 || sample.value == 1.0)
        {
            Ok(sample.value)
        } else {
            Err("Declared Boolean telemetry requires a dimensionless zero or one".into())
        }
    } else if let Some(kind) = binding.quantity_kind.as_deref() {
        s223_model::qudt::convert_quantity(sample.value, kind, &source.unit_iri, &binding.unit_iri)
    } else if source.unit_iri == binding.unit_iri {
        Ok(sample.value)
    } else {
        Err("Quantity kind is required to choose an affine unit conversion".into())
    };
    let value = match converted {
        Ok(value) if value.is_finite() => value,
        Ok(_) => {
            reading.quality = "invalid".into();
            return (
                reading,
                Some(diag(
                    "InvalidOperatorValue",
                    "Sample is not finite".into(),
                    &binding.property_id,
                )),
            );
        }
        Err(message) => {
            reading.quality = "invalid".into();
            return (
                reading,
                Some(diag(
                    "OperatorUnitConversion",
                    message,
                    &binding.property_id,
                )),
            );
        }
    };
    reading.value = Some(value);
    reading.formatted_value = if is_boolean {
        (if value == 1.0 { "true" } else { "false" }).into()
    } else {
        format!("{value:.1}")
    };
    reading.quality = "good".into();
    if let (Some(now), Some(limit)) = (options.current_time_seconds, options.stale_after_seconds) {
        if now.saturating_sub(sample.timestamp) > limit.max(0) {
            reading.quality = "stale".into();
        }
    }
    (reading, None)
}
