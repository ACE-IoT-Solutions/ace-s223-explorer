//! Re-run contextual Sensor creation through the native editor operation API.
use pid_model::editor::{
    apply_operation, catalog, CreateOptions, EditorKind, EditorOperation, EditorRequest,
};
use pid_model::{ProjectDocument, Severity};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const BUILD_COMMAND: &str =
    "cargo build -p pid-model --bin export-contextual-sensor-creates --release --locked";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CaseReceipt {
    template: String,
    class_iri: String,
    source_path: String,
    source_sha256: String,
    removed_equipment_id: String,
    removed_sensor_descriptor_id: String,
    removed_reading_property_id: String,
    observed_property_id: String,
    observation_location: String,
    reference_location: Option<String>,
    context_path: String,
    context_sha256: String,
    operation_path: String,
    operation_sha256: String,
    project_path: String,
    project_sha256: String,
    created_target_id: String,
    exact_seed_recreated: bool,
}

fn sha256(bytes: &[u8]) -> Result<String, String> {
    for (program, args) in [("sha256sum", vec![]), ("shasum", vec!["-a", "256"])] {
        let child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(child) = child else { continue };
        child
            .stdin
            .as_ref()
            .ok_or_else(|| format!("{program} did not accept stdin"))?
            .write_all(bytes)
            .map_err(|error| error.to_string())?;
        let output = child
            .wait_with_output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            let text = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
            let value = text.split_whitespace().next().unwrap_or_default();
            if value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Ok(value.to_ascii_lowercase());
            }
        }
    }
    Err("Could not run sha256sum or shasum to verify exporter inputs".into())
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    fs::write(path, bytes).map_err(|error| error.to_string())
}

fn required<'a>(value: &'a Value, field: &str, template: &str) -> Result<&'a str, String> {
    value[field]
        .as_str()
        .ok_or_else(|| format!("{template}: source Sensor is missing {field}"))
}

fn export_case(
    root: &Path,
    output: &Path,
    case: &Value,
    templates: &[s223_model::EquipmentTemplate],
) -> Result<CaseReceipt, String> {
    let template_id = required(case, "template", "case")?.to_owned();
    let source_path = required(case, "path", &template_id)?.to_owned();
    let expected_sha = required(case, "sha256", &template_id)?;
    let full_source_path = root.join(&source_path);
    let source_bytes = fs::read(&full_source_path).map_err(|error| error.to_string())?;
    let actual_sha = sha256(&source_bytes)?;
    if actual_sha != expected_sha {
        return Err(format!(
            "{template_id}: source SHA256 differs from native-matrix.json"
        ));
    }
    let source_text = String::from_utf8(source_bytes).map_err(|error| error.to_string())?;
    let original: ProjectDocument = pid_model::parse(&source_text)?;
    let action_candidates = original
        .sensors
        .iter()
        .filter_map(|sensor| {
            let equipment = original
                .equipment
                .iter()
                .find(|item| item.id == sensor.equipment && item.template == template_id)?;
            let reading = original.properties.iter().find(|property| {
                property.id == sensor.property && property.owner == equipment.id
            })?;
            Some((equipment, sensor, reading))
        })
        .collect::<Vec<_>>();
    if action_candidates.len() != 1 {
        return Err(format!(
            "{template_id}: expected one action-created equipment/descriptor/reading triple, found {}",
            action_candidates.len()
        ));
    }
    let (equipment_ref, descriptor_ref, _) = action_candidates[0];
    let equipment = equipment_ref.clone();
    let descriptor = descriptor_ref.clone();
    let descriptor_count = original
        .sensors
        .iter()
        .filter(|sensor| sensor.equipment == equipment.id)
        .count();
    if descriptor_count != 1 {
        return Err(format!(
            "{template_id}: expected one captured Sensor descriptor, found {descriptor_count}"
        ));
    }
    let observation_location = descriptor
        .observation_location
        .clone()
        .ok_or_else(|| format!("{template_id}: captured Sensor has no observation location"))?;
    if descriptor.property == descriptor.observes {
        return Err(format!(
            "{template_id}: captured reading and observed Property must be distinct"
        ));
    }
    if !original
        .properties
        .iter()
        .any(|property| property.id == descriptor.observes)
    {
        return Err(format!("{template_id}: observed Property is absent"));
    }
    let reading_matches = original
        .properties
        .iter()
        .filter(|property| property.id == descriptor.property && property.owner == equipment.id)
        .count();
    if reading_matches != 1 {
        return Err(format!(
            "{template_id}: expected exactly one action-created reading Property owned by the Sensor"
        ));
    }
    let recipe = templates
        .iter()
        .find(|item| item.id == template_id && item.sensor)
        .ok_or_else(|| format!("{template_id}: template is not a native Sensor recipe"))?;

    // Remove only the artifacts produced by contextual Sensor creation. Keep the
    // observed Property and all other captured physical/control context intact.
    let mut context = original.clone();
    context.equipment.retain(|item| item.id != equipment.id);
    context.sensors.retain(|sensor| sensor.id != descriptor.id);
    context
        .properties
        .retain(|property| property.id != descriptor.property);
    if context.properties.iter().any(|property| {
        property.setpoint.as_deref() == Some(&descriptor.property)
            || property.deadband.as_deref() == Some(&descriptor.property)
    }) || context.function_blocks.iter().any(|function| {
        function
            .bindings
            .iter()
            .any(|binding| binding.property == descriptor.property)
    }) || context
        .function_wires
        .iter()
        .flatten()
        .any(|wire| wire.property.as_deref() == Some(&descriptor.property))
    {
        return Err(format!(
            "{template_id}: action-created reading Property has external context references"
        ));
    }
    if !context
        .properties
        .iter()
        .any(|property| property.id == descriptor.observes)
    {
        return Err(format!(
            "{template_id}: observed Property was removed from context"
        ));
    }

    let operation = EditorOperation::Create {
        kind: EditorKind::Sensor,
        options: CreateOptions {
            template: Some(template_id.clone()),
            name: Some(equipment.name.clone()),
            point: Some(equipment.layout.clone()),
            observes: Some(descriptor.observes.clone()),
            location: Some(observation_location.clone()),
            reference: descriptor.reference_location.clone(),
            ..CreateOptions::default()
        },
    };
    let change = apply_operation(&EditorRequest {
        document: context.clone(),
        operation: operation.clone(),
    });
    if !change.applied
        || change
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return Err(format!(
            "{template_id}: actual native Create Sensor failed: {}",
            serde_json::to_string(&change.diagnostics).unwrap_or_default()
        ));
    }
    let created = change
        .created
        .as_ref()
        .filter(|target| target.kind == EditorKind::Sensor)
        .ok_or_else(|| format!("{template_id}: native operation did not return a Sensor target"))?;
    if created.id != descriptor.id {
        return Err(format!(
            "{template_id}: native target id {} differs from captured id {}",
            created.id, descriptor.id
        ));
    }
    if change.document != original {
        return Err(format!(
            "{template_id}: current native Create did not exactly reconstruct its captured project"
        ));
    }
    let operation_path = format!("{template_id}/operation.json");
    let context_path = format!("{template_id}/context.json");
    let project_path = format!("{template_id}/project.json");
    let case_dir = output.join(&template_id);
    fs::create_dir_all(&case_dir).map_err(|error| error.to_string())?;
    write_json(&case_dir.join("context.json"), &context)?;
    write_json(&case_dir.join("project.json"), &change.document)?;
    write_json(
        &case_dir.join("operation.json"),
        &json!({
            "request": { "operation": operation },
            "applied": change.applied,
            "created": change.created,
            "createdTargets": change.created_targets,
            "diagnostics": change.diagnostics,
            "observedPropertyPreserved": descriptor.observes,
            "removedActionArtifacts": {
                "equipment": equipment.id,
                "sensorDescriptor": descriptor.id,
                "readingProperty": descriptor.property
            },
            "exactSeedRecreated": true
        }),
    )?;
    let read_hash = |path: &str| -> Result<String, String> {
        sha256(&fs::read(output.join(path)).map_err(|error| error.to_string())?)
    };
    let context_sha256 = read_hash(&context_path)?;
    let operation_sha256 = read_hash(&operation_path)?;
    let project_sha256 = read_hash(&project_path)?;
    Ok(CaseReceipt {
        template: template_id,
        class_iri: format!("{}{}", s223_model::S223_NS, recipe.s223_class),
        source_path,
        source_sha256: actual_sha,
        removed_equipment_id: equipment.id,
        removed_sensor_descriptor_id: descriptor.id,
        removed_reading_property_id: descriptor.property,
        observed_property_id: descriptor.observes,
        observation_location,
        reference_location: descriptor.reference_location,
        context_path,
        context_sha256,
        operation_path,
        operation_sha256,
        project_path,
        project_sha256,
        created_target_id: created.id.clone(),
        exact_seed_recreated: true,
    })
}

fn export(matrix_path: &Path, output: &Path) -> Result<(), String> {
    let matrix_bytes = fs::read(matrix_path).map_err(|error| error.to_string())?;
    let matrix_sha = sha256(&matrix_bytes)?;
    let matrix: Value = serde_json::from_slice(&matrix_bytes).map_err(|error| error.to_string())?;
    let cases = matrix["cases"]
        .as_array()
        .ok_or_else(|| "native matrix has no cases array".to_string())?;
    if cases.len() != 19 {
        return Err(format!("Expected 19 Sensor cases, found {}", cases.len()));
    }
    let root = env::current_dir().map_err(|error| error.to_string())?;
    let matrix_path = if matrix_path.is_absolute() {
        matrix_path.to_path_buf()
    } else {
        root.join(matrix_path)
    };
    let output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        root.join(output)
    };
    fs::create_dir_all(&output).map_err(|error| error.to_string())?;
    let catalog = catalog()?;
    let sensor_templates = catalog
        .equipment
        .into_iter()
        .filter(|item| item.sensor)
        .collect::<Vec<_>>();
    let expected = sensor_templates
        .iter()
        .map(|item| item.id.as_str())
        .collect::<BTreeSet<_>>();
    let actual = cases
        .iter()
        .map(|case| case["template"].as_str().unwrap_or_default())
        .collect::<BTreeSet<_>>();
    if actual != expected
        || actual.len() != 19
        || sensor_templates
            .iter()
            .map(|item| &item.s223_class)
            .collect::<BTreeSet<_>>()
            .len()
            != 18
    {
        return Err(
            "Native Sensor catalog no longer matches the captured 19 recipes/18 classes".into(),
        );
    }
    let mut receipts = Vec::new();
    for case in cases {
        receipts.push(export_case(&root, &output, case, &sensor_templates)?);
    }
    let executable = env::current_exe().map_err(|error| error.to_string())?;
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/bin/export-contextual-sensor-creates.rs");
    write_json(
        &output.join("manifest.json"),
        &json!({
            "purpose": "Re-execute contextual Sensor Create operations from hash-pinned captured contexts",
            "buildCommand": BUILD_COMMAND,
            "binaryPath": executable,
            "binarySha256": sha256(&fs::read(&executable).map_err(|error| error.to_string())?)?,
            "sourcePath": "crates/pid-model/src/bin/export-contextual-sensor-creates.rs",
            "sourceSha256": sha256(&fs::read(source).map_err(|error| error.to_string())?)?,
            "sourceMatrixPath": matrix_path,
            "sourceMatrixSha256": matrix_sha,
            "capturedMatrixCliSha256": matrix["cliSha256"],
            "recipeCount": receipts.len(),
            "sensorClassCount": 18,
            "exactSeedRecreations": receipts.iter().all(|receipt| receipt.exact_seed_recreated),
            "cases": receipts
        }),
    )?;
    Ok(())
}

fn main() {
    let mut args = env::args_os().skip(1);
    let matrix = args.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from("verification/followups/a20-contextual-sensors/native-matrix.json")
    });
    let output = args.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from("verification/followups/a20-contextual-sensor-native-creates")
    });
    if args.next().is_some() {
        eprintln!(
            "usage: export-contextual-sensor-creates [native-matrix.json] [output-directory]"
        );
        std::process::exit(2);
    }
    if let Err(error) = export(&matrix, &output) {
        eprintln!("contextual Sensor export failed: {error}");
        std::process::exit(1);
    }
    println!(
        "contextual Sensor Create receipts exported to {}",
        output.display()
    );
}
