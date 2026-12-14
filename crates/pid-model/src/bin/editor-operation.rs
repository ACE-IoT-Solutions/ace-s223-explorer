//! JSON stdin/file bridge to the exact native edit interpreter used by WebAssembly.
use std::{
    env, fs,
    io::{self, Read},
    process,
};
fn run() -> Result<bool, String> {
    let input = if let Some(path) = env::args().nth(1) {
        fs::read_to_string(path).map_err(|error| error.to_string())?
    } else {
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .map_err(|error| error.to_string())?;
        input
    };
    let request: pid_model::editor::EditorRequest =
        serde_json::from_str(&input).map_err(|error| error.to_string())?;
    let change = pid_model::editor::apply_operation(&request);
    println!(
        "{}",
        serde_json::to_string_pretty(&change).map_err(|error| error.to_string())?
    );
    Ok(change.applied)
}
fn main() {
    match run() {
        Ok(true) => {}
        Ok(false) => process::exit(1),
        Err(message) => {
            eprintln!("{message}");
            process::exit(2)
        }
    }
}
