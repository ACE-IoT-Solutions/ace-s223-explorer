//! RDF property and actual Sensor-observation bindings; geometry-independent.
use super::{
    d, iri, Diagnostic, Graph, PointBinding, ProjectDocument, QueryResults, Symbol, SystemFrame, TS,
};
pub(super) fn generate(
    graph: &Graph,
    project: &ProjectDocument,
    symbols: &[Symbol],
    groups: &[SystemFrame],
) -> Result<Vec<PointBinding>, Vec<Diagnostic>> {
    let index = super::binding_metadata::Index::new(graph);
    let binding_query = format!(
        "SELECT ?owner ?p ?unit ?quantity ?enumeration WHERE {{ ?owner <{ns}hasProperty> ?p . OPTIONAL {{ ?p <http://qudt.org/schema/qudt/hasUnit> ?unit . }} OPTIONAL {{ ?p <http://qudt.org/schema/qudt/hasQuantityKind> ?quantity . }} OPTIONAL {{ ?p <{ns}hasEnumerationKind> ?enumeration . }} FILTER(BOUND(?quantity) || BOUND(?enumeration)) }}",
        ns = s223_rdf::S223_NS
    );
    let QueryResults::Solutions(properties) = graph
        .query(&binding_query)
        .map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![d(
            "GraphicsQueryFailed",
            "Expected property rows".into(),
            vec![],
        )]);
    };
    let mut bindings = Vec::new();
    for property in properties {
        let row = property.map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?;
        let location = iri(&row[0].to_string());
        let owner = index
            .owners
            .get(&location)
            .cloned()
            .unwrap_or_else(|| location.clone());
        let property_id = iri(&row[1].to_string());
        if index.implementation.contains(&property_id) && !index.observed.contains(&property_id) {
            continue;
        }
        if !symbols.iter().any(|symbol| symbol.id == owner)
            && !groups.iter().any(|group| group.id == owner)
        {
            continue;
        }
        let hint = project
            .properties
            .iter()
            .find(|p| property_id == format!("urn:pid:{}:entity:{}", project.project.id, p.id));
        let label = index
            .labels
            .get(&property_id)
            .cloned()
            .or_else(|| hint.map(|p| p.name.clone()))
            .unwrap_or_else(|| property_id.clone());
        let unit_iri = row
            .get(2)
            .map(|term| iri(&term.to_string()))
            .unwrap_or_default();
        bindings.push(PointBinding {
            observation: false,
            static_value: index.values.get(&property_id).copied(),
            operating_status: index
                .operating_status
                .contains(&property_id)
                .then_some(true),
            observable: index.observable.contains(&property_id),
            enumeration_kind: row.get("enumeration").map(|term| iri(&term.to_string())),
            quantity_kind: row.get("quantity").map(|term| iri(&term.to_string())),
            property_id,
            location_id: (owner != location).then_some(location),
            symbol_id: owner,
            label,
            unit_iri,
        });
    }
    let observation_query = format!("SELECT ?sensor ?property ?unit ?location ?quantity ?enumeration WHERE {{ ?sensor <{ns}observes> ?property . OPTIONAL {{ ?sensor <{ns}hasObservationLocation> ?location . }} OPTIONAL {{ ?property <http://qudt.org/schema/qudt/hasUnit> ?unit . }} OPTIONAL {{ ?property <http://qudt.org/schema/qudt/hasQuantityKind> ?quantity . }} OPTIONAL {{ ?property <{ns}hasEnumerationKind> ?enumeration . }} }}",ns=s223_rdf::S223_NS);
    let QueryResults::Solutions(observations) = graph
        .query(&observation_query)
        .map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?
    else {
        return Err(vec![d(
            "GraphicsQueryFailed",
            "Expected observation rows".into(),
            vec![],
        )]);
    };
    for observation in observations {
        let row = observation.map_err(|e| vec![d("GraphicsQueryFailed", e.to_string(), vec![])])?;
        let sensor_id = iri(&row[0].to_string());
        let property_id = iri(&row[1].to_string());
        let Some(symbol) = symbols.iter().find(|symbol| symbol.id == sensor_id) else {
            continue;
        };
        let label = index
            .labels
            .get(&property_id)
            .cloned()
            .or_else(|| {
                project
                    .properties
                    .iter()
                    .find(|p| {
                        property_id == format!("urn:pid:{}:entity:{}", project.project.id, p.id)
                    })
                    .map(|p| p.name.clone())
            })
            .unwrap_or_else(|| property_id.clone());
        bindings.push(PointBinding {
            observation: true,
            static_value: index.values.get(&property_id).copied(),
            operating_status: index
                .operating_status
                .contains(&property_id)
                .then_some(true),
            observable: index.observable.contains(&property_id),
            enumeration_kind: row.get("enumeration").map(|term| iri(&term.to_string())),
            quantity_kind: row.get("quantity").map(|term| iri(&term.to_string())),
            property_id,
            symbol_id: symbol.id.clone(),
            location_id: row.get(3).map(|term| iri(&term.to_string())),
            label,
            unit_iri: row
                .get(2)
                .map(|term| iri(&term.to_string()))
                .unwrap_or_default(),
        });
    }
    bindings.sort_by(|a, b| {
        a.property_id
            .cmp(&b.property_id)
            .then(a.symbol_id.cmp(&b.symbol_id))
    });
    Ok(bindings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate_graph;
    #[test]
    fn generated_implementation_property_stays_in_rdf_without_becoming_an_operator_reading() {
        let graph = Graph::new().unwrap();
        graph.load_trig(r"@prefix s:<http://data.ashrae.org/standard223#>. @prefix q:<http://qudt.org/schema/qudt/>.
   <urn:fan> a s:Fan; s:hasProperty <urn:bridge>.
   <urn:bridge> a s:QuantifiableProperty; q:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>; q:hasUnit <http://qudt.org/vocab/unit/K>; s:hasValue 286.15 .
  ").unwrap();
        // Use the actual application namespace rather than a source-identity/name convention.
        graph
            .load_trig(&format!(
                "<urn:app:metadata> {{ <urn:source> <{}generatedProperty> <urn:bridge> . }}",
                pid_model::APP_NS
            ))
            .unwrap();
        let scene = generate_graph(&graph, None).unwrap();
        assert!(scene.bindings.iter().all(|b| b.property_id != "urn:bridge"));
        assert!(matches!(
            graph.query("ASK { <urn:bridge> ?p ?o }"),
            Ok(QueryResults::Boolean(true))
        ));
        graph.load_turtle("<urn:sensor> a <http://data.ashrae.org/standard223#TemperatureSensor>; <http://data.ashrae.org/standard223#observes> <urn:bridge>; <http://data.ashrae.org/standard223#hasObservationLocation> <urn:fan>.").unwrap();
        let scene = generate_graph(&graph, None).unwrap();
        assert!(scene
            .bindings
            .iter()
            .any(|b| b.property_id == "urn:bridge" && b.observation));
        assert!(scene
            .bindings
            .iter()
            .any(|b| b.property_id == "urn:bridge" && b.symbol_id == "urn:fan"));
    }
}
