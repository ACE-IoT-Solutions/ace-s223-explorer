//! Export actual native standalone, composite and contextual authoring operations.
use pid_model::editor::{
    apply_operation, catalog, CreateOptions, EditorChange, EditorKind, EditorOperation,
    EditorRequest,
};
use pid_model::{Diagnostic, ProjectDocument, Severity};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecipeStatus {
    id: String,
    class: String,
    authoring_available: bool,
    availability_reason: Option<String>,
    project: Option<String>,
    asserted_graph: Option<String>,
    create_diagnostics: Vec<Diagnostic>,
    operations: Vec<EditorOperation>,
}
fn seed() -> Result<ProjectDocument, String> {
    pid_model::parse(
        r#"{"schema":"pid-project-v1","project":{"id":"seed","name":"Seed"},"equipment":[],"connections":[],"zones":[],"properties":[],"sensors":[],"functionBlocks":[],"brickContainers":[]}"#,
    )
}
fn apply(document: ProjectDocument, operation: EditorOperation) -> EditorChange {
    apply_operation(&EditorRequest {
        document,
        operation,
    })
}
fn invoke(document: ProjectDocument, operation: EditorOperation) -> Result<EditorChange, String> {
    let result = apply(document, operation);
    if !result.applied
        || result
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    {
        return Err(serde_json::to_string(&result.diagnostics).unwrap());
    }
    Ok(result)
}
fn create(template: &str, id: &str, mode: Option<String>) -> EditorOperation {
    EditorOperation::Create {
        kind: EditorKind::Equipment,
        options: CreateOptions {
            id: Some(id.into()),
            template: Some(template.into()),
            thermal_mode: mode,
            ..Default::default()
        },
    }
}
fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    fs::write(path, bytes).map_err(|e| e.to_string())
}
fn save(
    output: &Path,
    id: String,
    class: String,
    available: bool,
    reason: Option<String>,
    change: EditorChange,
    operations: Vec<EditorOperation>,
) -> Result<RecipeStatus, String> {
    if change.applied != available {
        return Err(format!(
            "Native readiness/recipe mismatch for {id}: {:?}",
            change.diagnostics
        ));
    }
    if change.applied
        && change
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    {
        return Err(format!(
            "Accepted {id} has editor errors: {:?}",
            change.diagnostics
        ));
    }
    if !available
        && !change
            .diagnostics
            .iter()
            .any(|d| d.code == "EditorUnavailableTemplate")
    {
        return Err(format!(
            "Unavailable {id} lacks native rejection: {:?}",
            change.diagnostics
        ));
    }
    let project = format!("projects/{id}.json");
    write_json(&output.join(&project), &change.document)?;
    let asserted_graph = if available {
        let graph =
            pid_model::compile(&change.document).map_err(|d| serde_json::to_string(&d).unwrap())?;
        let path = format!("asserted/{id}.ttl");
        fs::write(
            output.join(&path),
            graph.to_turtle().map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        Some(path)
    } else {
        None
    };
    Ok(RecipeStatus {
        id,
        class,
        authoring_available: available,
        availability_reason: reason,
        project: Some(project),
        asserted_graph,
        create_diagnostics: change.diagnostics,
        operations,
    })
}
fn export(output: &Path) -> Result<(), String> {
    for dir in ["projects", "asserted"] {
        fs::create_dir_all(output.join(dir)).map_err(|e| e.to_string())?;
    }
    let catalog = catalog()?;
    let mut statuses = vec![];
    for template in &catalog.equipment {
        let modes: Vec<Option<String>> = catalog
            .equipment_recipes
            .iter()
            .find(|r| r.template == template.id)
            .filter(|r| !r.modes.is_empty())
            .map(|r| r.modes.iter().map(|m| Some(m.value.clone())).collect())
            .unwrap_or_else(|| vec![None]);
        for mode in modes {
            let slug = mode
                .as_ref()
                .map(|m| format!("{}-{m}", template.id))
                .unwrap_or_else(|| template.id.clone());
            let operation = create(&template.id, &format!("equipment-{slug}"), mode);
            let fresh = invoke(seed()?, EditorOperation::New)?.document;
            let result = apply(fresh, operation.clone());
            statuses.push(save(
                output,
                slug,
                template.s223_class.clone(),
                template.authoring_available,
                template.availability_reason.clone(),
                result,
                vec![EditorOperation::New, operation],
            )?);
        }
    }
    // Context-only Actuator retains its rejected bare Create row above.
    for signal in ["modulating", "binary"] {
        let target = create("control-valve", "physical-valve", None);
        let fresh = invoke(seed()?, EditorOperation::New)?.document;
        let valve = invoke(fresh, target.clone())?.document;
        let operation = EditorOperation::Actuator {
            target: "physical-valve".into(),
            signal: signal.into(),
            point: None,
        };
        let result = apply(valve, operation.clone());
        statuses.push(save(
            output,
            format!("context-actuator-{signal}"),
            "Actuator".into(),
            true,
            None,
            result,
            vec![EditorOperation::New, target, operation],
        )?);
    }
    // Verify the Brick entry point uses the same complete assembly helper.
    for preset in &catalog.brick_presets {
        let Some(recipe) = catalog
            .equipment_recipes
            .iter()
            .find(|r| Some(&r.template) == preset.template.as_ref())
        else {
            continue;
        };
        let modes: Vec<Option<String>> = if recipe.modes.is_empty() {
            vec![None]
        } else {
            recipe.modes.iter().map(|m| Some(m.value.clone())).collect()
        };
        for mode in modes {
            let slug = mode
                .as_ref()
                .map(|m| format!("preset-{}-{m}", preset.id))
                .unwrap_or_else(|| format!("preset-{}", preset.id));
            let operation = EditorOperation::Preset {
                class: preset.class_iri.clone(),
                point: None,
                thermal_mode: mode,
            };
            let result = apply(
                invoke(seed()?, EditorOperation::New)?.document,
                operation.clone(),
            );
            statuses.push(save(
                output,
                slug,
                preset.semantic_class_iri.clone(),
                true,
                None,
                result,
                vec![EditorOperation::New, operation],
            )?);
        }
    }
    write_json(&output.join("manifest.json"), &statuses)
}
fn main() {
    let mut args = std::env::args_os().skip(1);
    let output = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("verification/a20-catalog-native-recipes"));
    if args.next().is_some() {
        eprintln!("usage: export-authoring-recipes [output-directory]");
        std::process::exit(2);
    }
    if let Err(error) = export(&output) {
        eprintln!("native authoring export failed: {error}");
        std::process::exit(1);
    }
    println!("native authoring recipes exported to {}", output.display());
}
