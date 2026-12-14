//! Reproduce native model inspection and source generation without a browser.
use std::{collections::BTreeMap, fs};
fn main() -> Result<(), String> {
    let a: Vec<_> = std::env::args().collect();
    let input = fs::read_to_string(
        a.get(2)
            .ok_or("g36-project inspect|generate <project.json> [owner] [designer.json]")?,
    )
    .map_err(|e| e.to_string())?;
    let document = pid_model::parse(&input)?;
    if a[1] == "physical" {
        let start = std::time::Instant::now();
        let state = pid_model::editor::state_without_controls(&document, None);
        println!(
            "{}",
            serde_json::json!({"functions":document.function_blocks.len(),"nodes":state.nodes.len(),"entities":state.entities.len(),"controlPaths":state.controls.wires.len(),"elapsedMs":start.elapsed().as_millis()})
        );
        return Ok(());
    }
    if a[1] == "inspect" {
        println!(
            "{}",
            serde_json::to_string_pretty(&s223_g36::inspect_project(&document)?).unwrap()
        );
        return Ok(());
    }
    let values: BTreeMap<String, f64> = a
        .get(4)
        .map(|p| {
            fs::read_to_string(p)
                .map_err(|e| e.to_string())
                .and_then(|v| serde_json::from_str(&v).map_err(|e| e.to_string()))
        })
        .transpose()?
        .unwrap_or_default();
    let result = s223_g36::generate_owner_project(&document, a.get(3).ok_or("owner")?, &values);
    if let Some(document) = result.document {
        println!("{}", serde_json::to_string_pretty(&document).unwrap());
        Ok(())
    } else {
        Err(serde_json::to_string_pretty(&result).unwrap())
    }
}
