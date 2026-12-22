use super::{
    equipment_catalog, Connection, ConnectionPoint, Equipment, FunctionBlock, Medium, Property,
    Sensor, System, S223_NS, TS,
};
use s223_rdf::{Graph, QueryResults, RdfError, RdfTerm};

/// Typed snapshot of supported semantic resources read from an RDF graph.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelView {
    /// Supported equipment and their graph-defined ports/media.
    pub equipment: Vec<Equipment>,
    /// Junction and `DomainSpace` nodes, which are Connectables but are not Equipment.
    pub other_connectables: Vec<ConnectableView>,
    /// Physical connections and endpoint resource IRIs.
    pub connections: Vec<Connection>,
    /// Properties and physical quantity metadata.
    pub properties: Vec<Property>,
    /// Sensors and observed properties.
    pub sensors: Vec<Sensor>,
    /// Official Functions with optional application implementation metadata.
    pub functions: Vec<FunctionBlock>,
    /// Systems and their equipment members.
    pub systems: Vec<System>,
}
/// Supported non-equipment Connectable with its actual ontology class and ports.
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectableView {
    /// Resource IRI.
    pub id: String,
    /// Official class IRI, such as Junction or `DomainSpace`.
    pub class_iri: String,
    /// Human-readable label.
    pub name: Option<String>,
    /// Graph-defined connection points and media.
    pub connection_points: Vec<ConnectionPoint>,
}
fn rows(graph: &Graph, body: &str) -> Result<Vec<Vec<Option<RdfTerm>>>, RdfError> {
    let result=graph.query(&format!("PREFIX s223: <{S223_NS}> PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#> PREFIX qudt: <http://qudt.org/schema/qudt/> {body}"))?;
    let QueryResults::Solutions(rows) = result else {
        return Err(RdfError::Operation("Expected SELECT rows".into()));
    };
    rows.map(|row| {
        row.map(|row| row.values().to_vec())
            .map_err(|e| RdfError::Operation(e.to_string()))
    })
    .collect()
}
fn iri(value: &Option<RdfTerm>) -> String {
    match value {
        Some(RdfTerm::NamedNode(node)) => node.as_str().into(),
        _ => String::new(),
    }
}
fn literal(value: &Option<RdfTerm>) -> Option<String> {
    match value {
        Some(RdfTerm::Literal(value)) => Some(value.value().into()),
        _ => None,
    }
}
fn objects(graph: &Graph, subject: &str, predicate: &str) -> Result<Vec<String>, RdfError> {
    let mut values = rows(
        graph,
        &format!("SELECT ?o WHERE {{ <{subject}> <{predicate}> ?o }}"),
    )?
    .iter()
    .map(|row| iri(&row[0]))
    .collect::<Vec<_>>();
    values.sort();
    values.dedup();
    Ok(values)
}

/// Read supported typed concepts, preserving graph resource identifiers and relationships.
///
/// The supported equipment catalog is explicit; this function does not infer undocumented
/// subclasses when the caller has not loaded their ontology or completed inference.
pub fn read_model(graph: &Graph) -> Result<ModelView, RdfError> {
    let catalog = equipment_catalog();
    let classes = catalog
        .iter()
        .map(|class| format!("s223:{}", class.s223_class))
        .collect::<Vec<_>>()
        .join(" ");
    let mut model = ModelView::default();
    for row in rows(graph,&format!("SELECT DISTINCT ?s ?type ?label WHERE {{ VALUES ?type {{ {classes} }} ?s a ?type. OPTIONAL {{ ?s rdfs:label ?label }} }}"))?{
        let id=iri(&row[0]);let mut ports=Vec::new();
        for port in objects(graph,&id,&format!("{S223_NS}hasConnectionPoint"))?{
            let medium=objects(graph,&port,&format!("{S223_NS}hasMedium"))?.into_iter().next().map(Medium);
            ports.push(ConnectionPoint{id:port,medium});
        }
        let class_iri=iri(&row[1]);
        if [format!("{S223_NS}Junction"),format!("{S223_NS}DomainSpace")].contains(&class_iri) {
            model.other_connectables.push(ConnectableView{id,class_iri,name:literal(&row[2]),connection_points:ports});
        } else {model.equipment.push(Equipment{id,class_iri,name:literal(&row[2]),connection_points:ports});}
    }
    model.equipment.sort_by(|a, b| a.id.cmp(&b.id));
    model.equipment.dedup_by(|a, b| a.id == b.id);
    for row in rows(graph,"SELECT DISTINCT ?s WHERE { ?s a ?type. VALUES ?type { s223:Connection s223:Duct s223:Pipe } }")? {
        let id=iri(&row[0]);model.connections.push(Connection{endpoints:objects(graph,&id,&format!("{S223_NS}connectsAt"))?,id});
    }
    for row in rows(graph,"SELECT DISTINCT ?s ?quantity ?unit WHERE { ?s a ?type. VALUES ?type { s223:Property s223:QuantifiableProperty s223:QuantifiableObservableProperty s223:QuantifiableActuatableProperty } OPTIONAL { ?s qudt:hasQuantityKind ?quantity } OPTIONAL { ?s qudt:hasUnit ?unit } }")?{
        model.properties.push(Property{id:iri(&row[0]),quantity_kind:row[1].as_ref().map(|_|iri(&row[1])),unit:row[2].as_ref().map(|_|iri(&row[2]))});
    }
    for row in rows(graph,"SELECT DISTINCT ?s WHERE { ?s a ?type. VALUES ?type { s223:Sensor s223:TemperatureSensor } }")?{
        let id=iri(&row[0]);model.sensors.push(Sensor{observes:objects(graph,&id,&format!("{S223_NS}observes"))?,id});
    }
    for row in rows(graph,"SELECT DISTINCT ?s ?implementation WHERE { ?s a s223:Function. OPTIONAL { ?s <urn:ace:s223-portal:implementationClass> ?implementation } }")?{
        model.functions.push(FunctionBlock{id:iri(&row[0]),implementation:row[1].as_ref().map(|_|iri(&row[1]))});
    }
    for row in rows(graph, "SELECT DISTINCT ?s WHERE { ?s a s223:System }")? {
        let id = iri(&row[0]);
        let members = objects(graph, &id, &format!("{S223_NS}hasMember"))?;
        model.systems.push(System {
            id,
            equipment: model
                .equipment
                .iter()
                .filter(|equipment| members.contains(&equipment.id))
                .cloned()
                .collect(),
        });
    }
    model.other_connectables.sort_by(|a, b| a.id.cmp(&b.id));
    model.connections.sort_by(|a, b| a.id.cmp(&b.id));
    model.properties.sort_by(|a, b| a.id.cmp(&b.id));
    model.sensors.sort_by(|a, b| a.id.cmp(&b.id));
    model.functions.sort_by(|a, b| a.id.cmp(&b.id));
    model.systems.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(model)
}

/// Write a supported typed equipment resource and its explicit connection-point media.
/// The full record is validated before mutation to prevent partially written invalid IRIs.
pub fn write_equipment(graph: &Graph, equipment: &Equipment) -> Result<(), RdfError> {
    if !equipment_catalog().iter().any(|entry| {
        !["Junction", "DomainSpace"].contains(&entry.s223_class.as_str())
            && equipment.class_iri == format!("{S223_NS}{}", entry.s223_class)
    }) {
        return Err(RdfError::Operation("Unsupported equipment class".into()));
    }
    s223_rdf::validate_iri(&equipment.id)?;
    s223_rdf::validate_iri(&equipment.class_iri)?;
    for port in &equipment.connection_points {
        s223_rdf::validate_iri(&port.id)?;
        if let Some(medium) = &port.medium {
            s223_rdf::validate_iri(&medium.0)?;
        }
    }
    graph.add_iri(
        &equipment.id,
        "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
        &equipment.class_iri,
    )?;
    if let Some(name) = &equipment.name {
        graph.add_literal(
            &equipment.id,
            "http://www.w3.org/2000/01/rdf-schema#label",
            name,
        )?;
    }
    for port in &equipment.connection_points {
        graph.add_iri(
            &equipment.id,
            &format!("{S223_NS}hasConnectionPoint"),
            &port.id,
        )?;
        graph.add_iri(
            &port.id,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
            &format!("{S223_NS}ConnectionPoint"),
        )?;
        if let Some(medium) = &port.medium {
            graph.add_iri(&port.id, &format!("{S223_NS}hasMedium"), &medium.0)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_equipment_roundtrips_graph_media_and_escaped_labels() {
        let graph = Graph::new().unwrap();
        let equipment = Equipment {
            id: "urn:test:fan".into(),
            class_iri: format!("{S223_NS}Fan"),
            name: Some("Fan \"A\"".into()),
            connection_points: vec![ConnectionPoint {
                id: "urn:test:fan:out".into(),
                medium: Some(Medium(format!("{S223_NS}Fluid-Air"))),
            }],
        };
        write_equipment(&graph, &equipment).unwrap();
        let model = read_model(&graph).unwrap();
        assert_eq!(model.equipment, vec![equipment]);
    }
}
