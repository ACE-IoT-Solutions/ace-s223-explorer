//! Exact observation placement from sensor facts, Property ownership, and fluid boundaries.
use crate::{query::ids, G36Configuration};
use s223_rdf::Graph;
pub(super) fn resolve(
    graph: &Graph,
    c: &G36Configuration,
    port: &str,
    property: Option<&str>,
    fallback: String,
) -> Result<(String, Option<String>), String> {
    let handler = c
        .served_zones
        .first()
        .map(|z| z.handler_iri.as_str())
        .unwrap_or(&c.id);
    if port == "TAirMix" {
        let candidates = ids(graph, &format!("<{owner}> (s223:contains|s223:hasMember)+ ?junction. ?junction a s223:Junction; s223:hasConnectionPoint ?a,?b,?item. ?a a s223:InletConnectionPoint. ?b a s223:InletConnectionPoint. FILTER(?a!=?b) ?item a s223:OutletConnectionPoint.",owner=c.id))?;
        return Ok(if candidates.len() == 1 {
            (candidates[0].clone(), None)
        } else {
            (
                String::new(),
                Some(
                    "Mixed-air observation needs one uniquely identified mixing-junction outlet"
                        .into(),
                ),
            )
        });
    }
    let (owner, kind, outlet, role) = match port {
        "TDis" => (c.id.as_str(), "Temperature", true, None),
        "VDis_flow" => (c.id.as_str(), "VolumeFlowRate", true, None),
        "TSup" | "TAirSup" | "TSupSet" | "TAirSupSet" => {
            (handler, "Temperature", true, Some("Role-Supply"))
        }
        "TAirRet" => (c.id.as_str(), "Temperature", false, Some("Role-Return")),
        "VAirOut_flow" => (
            c.id.as_str(),
            "VolumeFlowRate",
            false,
            Some("Role-OutdoorAirIntake"),
        ),
        "TOut" => (
            c.id.as_str(),
            "Temperature",
            false,
            Some("Role-OutdoorAirIntake"),
        ),
        "dpDuc" => (c.id.as_str(), "Pressure", true, Some("Role-Supply")),
        _ => return Ok((fallback, None)),
    };
    // For an already bound observation use its actual Sensor location, not a generic Equipment.
    if let Some(property) = property {
        let locations = ids(
            graph,
            &format!("?sensor s223:observes <{property}>; s223:hasObservationLocation ?item"),
        )?;
        if locations.len() == 1 {
            return Ok((locations[0].clone(), None));
        }
        if locations.len() > 1 {
            return Ok((String::new(), Some("Ambiguous observation location: the bound Property has multiple Sensor locations".into())));
        }
    }
    let direction = if outlet {
        "?boundary a s223:OutletConnectionPoint."
    } else {
        ""
    };
    let role = role
        .map(|r| format!("?boundary s223:hasRole s223:{r}."))
        .unwrap_or_default();
    let boundary = format!("<{owner}> s223:hasConnectionPoint ?boundary. ?boundary s223:hasMedium s223:Fluid-Air. {direction} {role}");
    // A deleted Sensor can leave its observed Property on an exact physical CP.
    let owners = ids(graph, &format!("{boundary} ?item s223:mapsTo* ?boundary; s223:hasProperty ?property. ?property qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/{kind}>"))?;
    if owners.len() == 1 {
        return Ok((owners[0].clone(), None));
    }
    if owners.len() > 1 {
        return Ok((String::new(), Some("Ambiguous observation location: multiple connection points own matching measurement Properties".into())));
    }
    // With no retained Property, one actual typed boundary is sufficient placement evidence.
    let boundaries = ids(graph, &format!("{boundary} BIND(?boundary AS ?item)"))?;
    if boundaries.len() == 1 {
        return Ok((boundaries[0].clone(), None));
    }
    Ok((
        String::new(),
        Some(if boundaries.is_empty() {
            "Missing observation location: no matching air connection point".into()
        } else {
            "Ambiguous observation location: multiple matching air connection points".into()
        }),
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn competing_model_owned_measurement_points_return_named_ambiguity_not_equipment_guess() {
        let mut project =
            pid_model::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
        project.sensors.retain(|s| s.observes != "supply-temp");
        let inspection = crate::inspect_project(&project).unwrap();
        let configuration = inspection
            .configurations
            .iter()
            .find(|c| c.id.ends_with(":ahu"))
            .unwrap();
        let graph = pid_model::compile(&project).unwrap();
        graph.load_turtle(&format!("@prefix s223:<http://data.ashrae.org/standard223#>. @prefix qudt:<http://qudt.org/schema/qudt/>. <{}> s223:hasConnectionPoint <urn:test:second-supply>. <urn:test:second-supply> a s223:OutletConnectionPoint; s223:hasMedium s223:Fluid-Air; s223:hasRole s223:Role-Supply; s223:hasProperty <urn:test:second-temperature>. <urn:test:second-temperature> qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.", configuration.id)).unwrap();
        let (location, reason) = super::resolve(
            &graph,
            configuration,
            "TSup",
            None,
            configuration.id.clone(),
        )
        .unwrap();
        assert!(location.is_empty());
        assert!(reason.unwrap().contains("Ambiguous observation location"));
        let mut terminal = inspection
            .configurations
            .iter()
            .find(|c| c.sequence_ids.iter().any(|s| s == "vav-reheat"))
            .unwrap()
            .clone();
        crate::requirements::populate(&graph, &mut terminal).unwrap();
        let missing = terminal
            .required_points
            .iter()
            .find(|p| p.port == "TSup")
            .unwrap();
        assert!(missing.can_add_observation);
        assert!(missing.location_iri.is_empty());
        assert!(missing
            .missing_reason
            .as_ref()
            .unwrap()
            .contains("Ambiguous observation location"));
    }
}
