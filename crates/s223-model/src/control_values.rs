use serde::{Deserialize, Serialize};
use ts_rs::TS;
/// Typed authored CDL parameter binding; unsupported expressions/arrays remain explicit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum ControlValue {
    /// Finite real scalar.
    Real(f64),
    /// Signed integer scalar.
    Integer(#[ts(type = "number")] i64),
    /// Logical scalar.
    Boolean(bool),
    /// Literal text.
    String(String),
    /// Declared enumeration member.
    Enumeration(String),
    /// Ordered parameter array; execution support is separately diagnosed.
    Array(Vec<ControlValue>),
    /// Preserved expression, never evaluated by string substitution.
    Expression(String),
}
impl ControlValue {
    /// Translate the typed value without changing its kind or order.
    pub fn to_cdl(&self) -> cdl_model::Value {
        use cdl_model::Value;
        match self {
            Self::Real(v) => Value::Real(*v),
            Self::Integer(v) => Value::Integer(*v),
            Self::Boolean(v) => Value::Boolean(*v),
            Self::String(v) => Value::String(v.clone()),
            Self::Enumeration(v) => Value::Enum(v.clone()),
            Self::Array(v) => Value::Array(v.iter().map(Self::to_cdl).collect()),
            Self::Expression(v) => Value::Expr(v.clone()),
        }
    }
    /// Preserve authoritative defaults from the published class library.
    pub fn from_cdl(value: &cdl_model::Value) -> Self {
        use cdl_model::Value;
        match value {
            Value::Real(v) => Self::Real(*v),
            Value::Integer(v) => Self::Integer(*v),
            Value::Boolean(v) => Self::Boolean(*v),
            Value::String(v) => Self::String(v.clone()),
            Value::Enum(v) => Self::Enumeration(v.clone()),
            Value::Array(v) => Self::Array(v.iter().map(Self::from_cdl).collect()),
            Value::Expr(v) => Self::Expression(v.clone()),
        }
    }
}
/// Parameter declaration from the pinned CDL registry, not a handwritten control list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ControlParameter {
    /// Parameter name.
    pub name: String,
    /// Real, integer, boolean, string or enumeration.
    pub data_type: String,
    /// Declared enumeration type IRI, when applicable.
    pub enumeration_type: Option<String>,
    /// Allowed members from that exact declared enumeration.
    pub enumeration_members: Vec<String>,
    /// Authoritative default, including an explicitly preserved expression.
    pub default_value: Option<ControlValue>,
    /// Declared dimensions, preserving unresolved expressions.
    pub dimensions: Vec<String>,
    /// Declared QUDT unit.
    pub unit: Option<String>,
    /// Declared quantity kind.
    pub quantity_kind: Option<String>,
}
/// Registry data type name used consistently by catalog and validation.
#[must_use]
pub fn control_data_type(value: &cdl_model::DataType) -> &'static str {
    use cdl_model::DataType;
    match value {
        DataType::Real => "real",
        DataType::Integer => "integer",
        DataType::Boolean => "boolean",
        DataType::String => "string",
        DataType::Enumeration(_) => "enumeration",
    }
}
/// Dimensions are losslessly described even when the current executor rejects vectors.
#[must_use]
pub fn control_dimensions(values: &[cdl_model::Dimension]) -> Vec<String> {
    values
        .iter()
        .map(|d| match d {
            cdl_model::Dimension::Size(n) => n.to_string(),
            cdl_model::Dimension::Expr(s) => s.clone(),
        })
        .collect()
}

/// Bridge the bundled CXF core's historical QUDT hash IRIs to actual pinned QUDT resources.
/// Unknown aliases are preserved for an explicit unsupported-vocabulary diagnostic.
#[must_use]
pub fn control_qudt_iri(iri: &str) -> String {
    let candidate = if let Some(tail) = iri.strip_prefix("http://qudt.org/vocab/unit#") {
        format!("http://qudt.org/vocab/unit/{tail}")
    } else if let Some(tail) = iri.strip_prefix("http://qudt.org/vocab/quantitykind#") {
        format!("http://qudt.org/vocab/quantitykind/{tail}")
    } else {
        return iri.into();
    };
    let catalog = crate::qudt::catalog();
    if catalog.units.iter().any(|u| u.value == candidate)
        || catalog.quantities.iter().any(|q| q.value == candidate)
    {
        candidate
    } else {
        iri.into()
    }
}
