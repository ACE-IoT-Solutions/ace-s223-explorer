//! Inspect exact parsed candidate shape terms independently of inventory counts.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let text = std::fs::read(&args[1])?;
    let loaded = shifty_parse::load_turtle(text.as_slice(), None)?;
    println!("parsedTriples={}", loaded.graph.len());
    let compiled = shifty_engine::CompiledShapes::compile(loaded)?;
    println!("compiledSourceTriples={}", compiled.source().graph.len());
    if let Some(output) = args.get(2) {
        let mut triples: Vec<_> = compiled.source().graph.iter().map(|triple| format!("{triple} .\n")).collect();
        triples.sort();
        std::fs::write(output, triples.concat())?;
    }
    Ok(())
}
