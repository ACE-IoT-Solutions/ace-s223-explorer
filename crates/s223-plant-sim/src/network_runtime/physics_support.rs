use super::*;
/// Equipment capability is separate from ontology/catalog availability.
/// These named primitives have explicit passive transport/reservoir/coil equations.
pub(crate) fn validate(
    project: &ProjectDocument,
    network: &Network,
) -> Result<(), Vec<Diagnostic>> {
    const SUPPORTED: &[&str] = &[
        "junction",
        "water-coil",
        "cooling-coil",
        "heating-coil",
        "pump",
        "fan",
        "filter",
        "air-filter",
        "damper",
        "control-valve",
        "valve",
        "zone-air-space",
        "single-duct-terminal",
    ];
    let mut missing = std::collections::BTreeSet::new();
    let mut diagnostics = vec![];
    for node in &network.nodes {
        if !SUPPORTED.contains(&node.template.as_str()) && missing.insert(node.id.clone()) {
            let name = project
                .equipment
                .iter()
                .find(|e| e.id == node.id)
                .map(|e| e.name.as_str())
                .unwrap_or(&node.id);
            diagnostics.push(error(
                "UnsupportedPhysicalEquipment",
                if project.equipment.iter().any(|e|e.contained_in.as_deref()==Some(node.id.as_str())) { format!("{name} has an unmapped physical boundary after a component change. Map each used boundary port to its internal component or remove the unused external connection.") } else {format!("No thermal/actuation model is implemented for {name} ({})",node.template)},
                vec![node.id.clone(), node.template.clone()],
            ));
        }
    }
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}
