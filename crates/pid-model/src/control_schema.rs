use super::*;
/// Named connector on an authored Function block.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ControlEndpoint {
    /// Authored Function id.
    pub function_id: String,
    /// Registry connector name.
    pub port: String,
}
/// Directed informational signal wire; never a physical S223 Connection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FunctionWire {
    /// Stable editor edge id.
    pub id: String,
    /// Source output connector.
    pub from: ControlEndpoint,
    /// Destination input connector.
    pub to: ControlEndpoint,
    /// Optional explicit Property; otherwise source-output Property identity is generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional=nullable)]
    pub property: Option<String>,
}
