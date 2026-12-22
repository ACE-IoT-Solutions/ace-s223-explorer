//! Source-derived QUDT metadata and explicit affine unit conversion.
//!
//! `scripts/generate-editor-qudt.py --check` witnesses the exact pinned RDF source.
//! Conversion checks dimensions; callers must separately bind the intended quantity
//! kind. Absolute temperatures use offsets; differences use `convert_delta`.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// A pinned quantitative concept with explicitly applicable units.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantityKind {
    /// Actual resource IRI.
    pub value: String,
    /// Pinned human-readable label.
    pub label: String,
    /// Actual applicable unit IRIs.
    pub units: Vec<String>,
    /// Pinned quantity-kind dimension vector, only when uniquely declared.
    #[serde(default)]
    pub dimension_vector: Option<String>,
}

/// Unit metadata read from pinned QUDT statements, not browser IRI-tail rules.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitDefinition {
    /// Actual unit IRI.
    pub value: String,
    /// Pinned label, optionally followed by its symbol.
    pub label: String,
    /// Traceable source IRI.
    pub source_id: String,
    /// Pinned human-readable symbol, when declared.
    pub symbol: Option<String>,
    /// QUDT dimension-vector IRI, when declared.
    pub dimension_vector: Option<String>,
    /// Multiplicative conversion factor to canonical units, when declared.
    pub conversion_multiplier: Option<f64>,
    /// Offset added before multiplying into the canonical scale; absent means zero.
    pub conversion_offset: Option<f64>,
    /// False for unknown factors, logarithmic units and currencies.
    pub linear: bool,
}

/// Compact source-derived catalog shared by model tools and editing.
#[derive(Clone, Debug, Deserialize)]
pub struct QudtCatalog {
    /// Quantity kinds with at least one nondeprecated applicable unit.
    pub quantities: Vec<QuantityKind>,
    /// Deduplicated unit definitions.
    pub units: Vec<UnitDefinition>,
}

static CATALOG: OnceLock<QudtCatalog> = OnceLock::new();
static QUANTITY_INDEX: OnceLock<BTreeMap<&'static str, usize>> = OnceLock::new();
static INDEX: OnceLock<BTreeMap<&'static str, usize>> = OnceLock::new();

/// Return the compact pinned catalog without parsing the full ontology at runtime.
pub fn catalog() -> &'static QudtCatalog {
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!("../../../ontology/editor-qudt.json"))
            .expect("source-checked compact QUDT catalog")
    })
}

/// Find the actual pinned quantity-kind definition without parsing RDF at runtime.
pub fn quantity_kind_definition(iri: &str) -> Option<&'static QuantityKind> {
    let index = QUANTITY_INDEX.get_or_init(|| {
        catalog()
            .quantities
            .iter()
            .enumerate()
            .map(|(i, q)| (q.value.as_str(), i))
            .collect()
    });
    index.get(iri).map(|index| &catalog().quantities[*index])
}
/// Quantity semantics are commensurate only for identical resources or equal known vectors.
/// This does not authorize implicit conversion at a CDL connector.
#[must_use]
pub fn quantity_kinds_compatible(left: &str, right: &str) -> bool {
    if left == right {
        return true;
    }
    match (
        quantity_kind_definition(left),
        quantity_kind_definition(right),
    ) {
        (Some(a), Some(b)) => {
            a.dimension_vector.is_some() && a.dimension_vector == b.dimension_vector
        }
        _ => false,
    }
}

/// Find a unit definition by its actual IRI; unknown IRIs have no guessed metadata.
pub fn unit_definition(iri: &str) -> Option<&'static UnitDefinition> {
    let index = INDEX.get_or_init(|| {
        catalog()
            .units
            .iter()
            .enumerate()
            .map(|(index, unit)| (unit.value.as_str(), index))
            .collect()
    });
    index.get(iri).map(|index| &catalog().units[*index])
}

/// Human-readable unit symbol or pinned label, never a raw IRI tail.
#[must_use]
pub fn unit_label(iri: &str) -> Option<&'static str> {
    unit_definition(iri).map(|unit| {
        // QUDT's unitless symbol is 一. In this English UI its pinned label
        // communicates the dimensionless meaning without an ambiguous dash.
        if unit.value == "http://qudt.org/vocab/unit/UNITLESS" {
            return unit.label.as_str();
        }
        unit.symbol
            .as_deref()
            .filter(|symbol| !symbol.is_empty())
            .unwrap_or(&unit.label)
    })
}

/// Affine mapping between dimensionally compatible, source-defined linear units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitConversion {
    /// Multiplicative factor applied to the source numeric value.
    pub multiplier: f64,
    /// Additive offset for absolute quantities.
    pub offset: f64,
}
impl UnitConversion {
    /// Convert an absolute value and reject nonfinite input/output.
    pub fn apply(self, value: f64) -> Result<f64, String> {
        let result = value * self.multiplier + self.offset;
        if value.is_finite() && result.is_finite() {
            Ok(result)
        } else {
            Err("Unit conversion requires finite input and output".into())
        }
    }
    /// Convert an interval/rate difference without applying an absolute offset.
    pub fn apply_delta(self, value: f64) -> Result<f64, String> {
        Self {
            offset: 0.0,
            ..self
        }
        .apply(value)
    }
}

/// Build a reusable affine conversion; unsupported nonlinear scales return errors.
pub fn conversion(from_iri: &str, to_iri: &str) -> Result<UnitConversion, String> {
    let from =
        unit_definition(from_iri).ok_or_else(|| format!("Unknown pinned unit: {from_iri}"))?;
    let to = unit_definition(to_iri).ok_or_else(|| format!("Unknown pinned unit: {to_iri}"))?;
    if from_iri == to_iri {
        return Ok(UnitConversion {
            multiplier: 1.0,
            offset: 0.0,
        });
    }
    if from.dimension_vector.is_none() || from.dimension_vector != to.dimension_vector {
        return Err("Units have incompatible or undeclared dimension vectors".into());
    }
    if !from.linear || !to.linear {
        return Err("Unit conversion is not a supported source-defined linear scale".into());
    }
    let (Some(a), Some(b)) = (from.conversion_multiplier, to.conversion_multiplier) else {
        return Err("Pinned unit conversion factors are missing".into());
    };
    if !a.is_finite() || !b.is_finite() || a <= 0.0 || b <= 0.0 {
        return Err("Pinned unit conversion factors must be positive and finite".into());
    }
    Ok(UnitConversion {
        multiplier: a / b,
        offset: from.conversion_offset.unwrap_or(0.0) * a / b - to.conversion_offset.unwrap_or(0.0),
    })
}

/// Whether the pinned quantity explicitly represents an interval rather than absolute temperature.
#[must_use]
pub fn is_temperature_difference(kind: &str) -> bool {
    crate::control_qudt_iri(kind) == "http://qudt.org/vocab/quantitykind/TemperatureDifference"
}
/// Convert a declared quantitative value without inventing an absolute-temperature offset.
/// This is a value-edit policy, not implicit conversion for a control connector.
pub fn convert_quantity(value: f64, kind: &str, from: &str, to: &str) -> Result<f64, String> {
    let kind = crate::control_qudt_iri(kind);
    let conversion = conversion(from, to)?;
    if let Some(vector) = quantity_kind_definition(&kind).and_then(|q| q.dimension_vector.as_ref())
    {
        if [from, to].iter().any(|unit| {
            unit_definition(unit).and_then(|u| u.dimension_vector.as_ref()) != Some(vector)
        }) {
            return Err("Unit dimensions do not match the declared quantity kind".into());
        }
    }
    if is_temperature_difference(&kind) {
        return conversion.apply_delta(value);
    }
    if conversion.offset != 0.
        && ![
            "http://qudt.org/vocab/quantitykind/Temperature",
            "http://qudt.org/vocab/quantitykind/ThermodynamicTemperature",
        ]
        .contains(&kind.as_str())
    {
        return Err(
            "Quantity kind does not establish whether an absolute offset is appropriate".into(),
        );
    }
    conversion.apply(value)
}

/// Convert an absolute quantity with actual pinned multipliers and offsets.
pub fn convert_unit(value: f64, from_iri: &str, to_iri: &str) -> Result<f64, String> {
    conversion(from_iri, to_iri)?.apply(value)
}
/// Convert a quantity difference without applying an absolute temperature offset.
pub fn convert_delta(value: f64, from_iri: &str, to_iri: &str) -> Result<f64, String> {
    conversion(from_iri, to_iri)?.apply_delta(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    const C: &str = "http://qudt.org/vocab/unit/DEG_C";
    const F: &str = "http://qudt.org/vocab/unit/DEG_F";
    const K: &str = "http://qudt.org/vocab/unit/K";
    #[test]
    fn source_temperatures_convert_with_offsets_and_roundtrip() {
        assert!((convert_unit(293.15, K, C).unwrap() - 20.0).abs() < 1e-7);
        assert!((convert_unit(68.0, F, C).unwrap() - 20.0).abs() < 1e-7);
        assert!((convert_unit(20.0, C, F).unwrap() - 68.0).abs() < 1e-7);
        assert!((convert_delta(18.0, F, C).unwrap() - 10.0).abs() < 1e-7);
        assert_eq!(unit_label(C), Some("°C"));
        assert_eq!(
            unit_label("http://qudt.org/vocab/unit/UNITLESS"),
            Some("Unitless (一)")
        );
    }
    #[test]
    fn value_editing_distinguishes_temperature_intervals_and_rejects_guessed_offsets() {
        assert!(
            (convert_quantity(20., "http://qudt.org/vocab/quantitykind/Temperature", C, K)
                .unwrap()
                - 293.15)
                .abs()
                < 1e-8
        );
        assert_eq!(
            convert_quantity(
                0.5,
                "http://qudt.org/vocab/quantitykind/TemperatureDifference",
                C,
                K
            )
            .unwrap(),
            0.5
        );
        assert!(convert_quantity(20., "urn:unknown", C, K).is_err());
        assert!(
            convert_quantity(20., "http://qudt.org/vocab/quantitykind/Pressure", C, K).is_err()
        );
    }
    #[test]
    fn quantity_relations_use_actual_dimension_vectors_without_changing_control_units() {
        const Q: &str = "http://qudt.org/vocab/quantitykind/";
        assert!(quantity_kinds_compatible(
            &format!("{Q}Temperature"),
            &format!("{Q}ThermodynamicTemperature")
        ));
        assert!(quantity_kinds_compatible(
            &format!("{Q}Temperature"),
            &format!("{Q}TemperatureDifference")
        ));
        assert!(!quantity_kinds_compatible(
            &format!("{Q}Temperature"),
            &format!("{Q}Pressure")
        ));
        assert!(!quantity_kinds_compatible(
            &format!("{Q}Temperature"),
            "urn:unknown"
        ));
    }
    #[test]
    fn unknown_incompatible_and_nonlinear_units_are_not_guessed() {
        assert!(convert_unit(1.0, C, "urn:unknown").is_err());
        assert!(convert_unit(1.0, C, "http://qudt.org/vocab/unit/M").is_err());
        assert!(convert_unit(f64::NAN, C, C).is_err());
        assert!(convert_unit(
            3.0,
            "http://qudt.org/vocab/unit/DeciB",
            "http://qudt.org/vocab/unit/UNITLESS"
        )
        .is_err());
    }
}
