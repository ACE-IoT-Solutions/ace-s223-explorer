//! Emit compiler assertions for independent semantic-oracle audits.
//! This does not run SHACL; production callers use the validated CLI/WASM pipeline.
fn main() {
    let result = (|| -> Result<String, String> {
        let path = std::env::args()
            .nth(1)
            .ok_or("expected project JSON path")?;
        let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let project = pid_model::parse(&source)?;
        let graph = pid_model::compile(&project)
            .map_err(|diagnostics| serde_json::to_string(&diagnostics).unwrap())?;
        graph.to_turtle().map_err(|error| error.to_string())
    })();
    match result {
        Ok(turtle) => print!("{turtle}"),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
