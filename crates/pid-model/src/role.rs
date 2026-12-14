use super::*;
impl Port {
    /// Canonical S223 role, accepting legacy air-boundary labels on old v1 files.
    pub fn semantic_role_name(&self) -> Option<&str> {
        self.semantic_role
            .as_deref()
            .or(self.boundary_role.as_deref())
            .map(|role| match role {
                "outdoor-air" => "Role-OutdoorAirIntake",
                "supply-air" => "Role-Supply",
                "return-air" => "Role-Return",
                "exhaust-air" => "Role-Exhaust",
                "relief-air" => "Role-Relief",
                other => other,
            })
    }
    /// Thermal adapter key, derived from the authored standard role.
    pub fn air_role(&self) -> Option<&'static str> {
        if self.medium != "air" {
            return None;
        }
        match self
            .semantic_role_name()?
            .trim_start_matches(s223_rdf::S223_NS)
        {
            "Role-OutdoorAirIntake" => Some("outdoor-air"),
            "Role-Supply" => Some("supply-air"),
            "Role-Return" => Some("return-air"),
            "Role-Exhaust" => Some("exhaust-air"),
            "Role-Relief" => Some("relief-air"),
            _ => None,
        }
    }
}
/// Whether an endpoint has a physical Connection in the authored model.
pub fn endpoint_connected(doc: &ProjectDocument, equipment: &str, port: &str) -> bool {
    doc.connections.iter().any(|c| {
        [&c.from, &c.to]
            .into_iter()
            .chain(c.branches.iter().flatten())
            .any(|e| e.equipment == equipment && e.port == port)
    })
}
