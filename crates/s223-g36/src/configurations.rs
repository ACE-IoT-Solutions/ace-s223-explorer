//! Model-derived conditional source selection and explicit neutral override adapters.
use crate::{query::ids, G36Configuration};
use cdl_model::{Document, Endpoint, Instance};
use s223_rdf::Graph;
use std::collections::BTreeMap;

macro_rules! imported {
    ($name:literal) => {
        (
            include_str!(concat!("../../../data/g36/", $name, "/document.json")),
            include_str!(concat!("../../../data/g36/", $name, "/import.json")),
        )
    };
}
fn terminal(flags: usize) -> (&'static str, &'static str) {
    match flags {
        0 => imported!("vav-reheat-c0"),
        1 => imported!("vav-reheat-c1"),
        2 => imported!("vav-reheat-c2"),
        3 => imported!("vav-reheat-c3"),
        4 => imported!("vav-reheat-c4"),
        5 => imported!("vav-reheat-c5"),
        6 => imported!("vav-reheat-c6"),
        _ => imported!("vav-reheat-c7"),
    }
}
fn flags(graph: &Graph, c: &G36Configuration) -> Result<usize, String> {
    let zone = c
        .served_zones
        .first()
        .map(|z| z.zone_iri.as_str())
        .unwrap_or(&c.id);
    let mut flags = 0;
    for (bit, pattern) in [
        format!("?item s223:hasObservationLocation <{zone}>; s223:observes ?p. ?p <urn:ace:s223-portal:parameterFor> ?key. FILTER(STRENDS(STR(?key),'#u1Win'))"),
        format!("?item a s223:OccupancySensor; s223:hasObservationLocation <{zone}>"),
        format!("?item s223:hasObservationLocation <{zone}>; s223:observes ?p. ?p qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/MoleFraction>"),
    ].iter().enumerate() {
        if !ids(graph, pattern)?.is_empty() { flags |= 1 << bit; }
    }
    Ok(flags)
}
pub(super) fn document(
    graph: &Graph,
    c: &G36Configuration,
    sequence: &str,
    values: &BTreeMap<String, f64>,
) -> Result<Document, String> {
    let mut source = match sequence {
        "vav-reheat" => {
            let (text, metadata) = terminal(flags(graph, c)?);
            crate::source::build(text, metadata, "", values)?
        }
        "ahu-controller" => {
            let (text, metadata) = if c.options.heating_coil {
                imported!("ahu-controller")
            } else {
                imported!("ahu-controller-no-heat")
            };
            crate::source::build(text, metadata, "", values)?
        }
        _ => return crate::source_document(sequence, values),
    };
    neutral_overrides(&mut source)?;
    Ok(source)
}
fn neutral_overrides(document: &mut Document) -> Result<(), String> {
    let root = document
        .library
        .classes
        .get_mut(&document.root.class)
        .ok_or("Source root absent")?;
    for (name, boolean) in [
        ("oveFloSet", false),
        ("oveDamPos", false),
        ("uHeaOff", true),
    ] {
        if !root.inputs.iter().any(|p| p.name == name) {
            continue;
        }
        root.inputs.retain(|p| p.name != name);
        let instance = format!("application_no_override_{name}");
        let child: Instance = serde_json::from_value(serde_json::json!({
            "name":instance,"class":format!("http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.{}.Sources.Constant",if boolean {"Logical"} else {"Integers"}),
            "assignments":[{"name":"k","value":if boolean {serde_json::json!({"type":"boolean","value":false})} else {serde_json::json!({"type":"integer","value":0})},"meta":{"annotations":{"urn:ace:g36:applicationAdapter":"No operator override is requested; imported sequence equations remain unchanged."}}}],
            "connectors":[],"parameters":[],"meta":{"label":"No operator override","annotations":{}}
        })).map_err(|e| e.to_string())?;
        let body = root.body.as_mut().ok_or("Source root body absent")?;
        body.instances.push(child);
        for edge in &mut body.connections {
            for end in [&mut edge.a, &mut edge.b] {
                if end.instance.is_none() && end.connector == name {
                    *end = Endpoint {
                        instance: Some(instance.clone()),
                        connector: "y".into(),
                    };
                }
            }
        }
    }
    Ok(())
}
