//! Reproducible native fourth-review evidence; never reads sourceProject as semantics.
use pid_model::editor::*;
use pid_model::*;
use std::{fs, path::PathBuf};
fn save(folder: &std::path::Path, name: &str, doc: &ProjectDocument) {
    fs::write(
        folder.join(format!("{name}.json")),
        stable_json(doc).unwrap(),
    )
    .unwrap();
    fs::write(
        folder.join(format!("{name}.trig")),
        compile(doc).unwrap().to_trig().unwrap(),
    )
    .unwrap();
    fs::write(
        folder.join(format!("{name}.ttl")),
        compile(doc).unwrap().to_turtle().unwrap(),
    )
    .unwrap();
}
fn import(input: &str) -> ProjectDocument {
    let result = import_turtle(input);
    result
        .project
        .unwrap_or_else(|| panic!("{:?}", result.diagnostics))
}
fn edit(doc: &ProjectDocument, operation: EditorOperation) -> ProjectDocument {
    let result = apply_operation(&EditorRequest {
        document: doc.clone(),
        operation,
    });
    assert!(result.applied, "{:?}", result.diagnostics);
    result.document
}
fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("evidence output directory"));
    fs::create_dir_all(&out).unwrap();
    let input = fs::read_to_string("verification/corpus/open223-g36-A-1.ttl").unwrap();
    let original = import(&input);
    let deleted = edit(
        &original,
        EditorOperation::Delete {
            target: EditorTarget {
                kind: EditorKind::Connection,
                id: "connection-3".into(),
                owner: None,
            },
            cascade: false,
        },
    );
    save(&out, "a1-delete-connection", &deleted);
    let old = original
        .equipment
        .iter()
        .find(|e| !e.ports.is_empty())
        .unwrap();
    let cascade = edit(
        &original,
        EditorOperation::Delete {
            target: EditorTarget {
                kind: EditorKind::Equipment,
                id: old.id.clone(),
                owner: None,
            },
            cascade: true,
        },
    );
    save(&out, "a1-cascade", &cascade);
    let mut added = edit(
        &original,
        EditorOperation::Create {
            kind: EditorKind::Equipment,
            options: CreateOptions {
                template: Some("fan".into()),
                ..Default::default()
            },
        },
    );
    let fan = added.equipment.iter_mut().find(|e| e.id == "fan").unwrap();
    for port in &mut fan.ports {
        port.is_boundary = Some(true);
    }
    save(&out, "a1-add-fan-authored-boundaries", &added);
    let source = parse(&fs::read_to_string("examples/single-duct-vav.json").unwrap()).unwrap();
    let graph = compile(&source).unwrap();
    let mut reconstructed = import(&graph.to_turtle().unwrap());
    let stripped = reconstructed.rdf_source.take().is_some();
    save(&out, "reconstructed-without-rdf-source", &reconstructed);
    fs::write(
        out.join("reconstruction-reference.ttl"),
        graph.to_turtle().unwrap(),
    )
    .unwrap();
    let mut concentration = source.clone();
    for (id, name, kind, unit, substance, class) in [
        (
            "co2",
            "Air carbon dioxide molar concentration",
            "Concentration",
            "MOL-PER-M3",
            "Constituent-CO2",
            "ConcentrationSensor",
        ),
        (
            "pm25",
            "Air PM2.5 mass concentration",
            "MassConcentration",
            "MicroGM-PER-M3",
            "Particulate-PM2.5",
            "ParticulateSensor",
        ),
    ] {
        let mut property = source.properties[0].clone();
        property.id = id.into();
        property.name = name.into();
        property.owner = "zone-air-space".into();
        property.quantity_kind = format!("http://qudt.org/vocab/quantitykind/{kind}");
        property.unit = format!("http://qudt.org/vocab/unit/{unit}");
        property.value = None;
        property.setpoint = None;
        property.deadband = None;
        property.of_medium = Some("air".into());
        property.of_substance = Some(substance.into());
        concentration.properties.push(property);
        let template = s223_model::equipment_catalog()
            .iter()
            .find(|t| t.s223_class == class)
            .unwrap();
        let sensor_id = format!("{id}-sensor");
        let mut sensor = source
            .equipment
            .iter()
            .find(|e| e.id == "sensor")
            .unwrap()
            .clone();
        sensor.id = sensor_id.clone();
        sensor.name = format!("{name} sensor");
        sensor.template = template.id.clone();
        sensor.contained_in = None;
        sensor.physical_location = Some("zone-1".into());
        sensor.layout = Point {
            x: 2200.0,
            y: if id == "co2" { 100.0 } else { 400.0 },
        };
        sensor.ports.clear();
        concentration.equipment.push(sensor);
        concentration.sensors.push(Sensor {
            id: format!("{id}-observation"),
            equipment: sensor_id,
            observes: id.into(),
            property: id.into(),
            observation_location: Some("zone-air-space".into()),
            reference_location: None,
        });
    }
    let mut deadband = source.properties[1].clone();
    deadband.id = "temperature-deadband".into();
    deadband.name = "Temperature difference deadband".into();
    deadband.value = Some("1".into());
    deadband.setpoint = None;
    concentration.properties[0].deadband = Some(deadband.id.clone());
    concentration.properties.push(deadband);
    save(&out, "concentration-particulate-delta", &concentration);
    let mut water = source.clone();
    for e in &mut water.equipment {
        for p in &mut e.ports {
            if s223_model::medium_family(&p.medium) == "water" {
                p.medium = if e.id == "coil" { "hot-water" } else { "water" }.into();
            }
        }
    }
    save(&out, "hot-water-propagation", &water);
    let native = catalog().unwrap();
    fs::write(
        out.join("catalog.json"),
        serde_json::to_string_pretty(&native).unwrap(),
    )
    .unwrap();
    let mut imports = vec![];
    for name in ["open223-g36-A-1", "open223-g36-A-2", "open223-g36-A-11"] {
        let input = fs::read_to_string(format!("verification/corpus/{name}.ttl")).unwrap();
        let imported = import_turtle(&input);
        let doc = imported.project.unwrap();
        let view = state(&doc, None);
        imports.push(serde_json::json!({"source":name,"equipment":doc.equipment.len(),"connections":doc.connections.len(),"routeSegments":view.lines.len(),"routesClear":view.lines.iter().all(|l|l.points.len()>=2),"diagnostics":imported.diagnostics}));
    }
    fs::write(
        out.join("import-layouts.json"),
        serde_json::to_string_pretty(&imports).unwrap(),
    )
    .unwrap();
    fs::write(out.join("scope.json"),serde_json::json!({"rdfSourceStrippedForReconstruction":stripped,"substances":["Constituent-CO2","Particulate-PM2.5"],"newFanBoundaries":"explicitly authored in this evidence fixture, not automatically set by ordinary creation"}).to_string()).unwrap();
}
