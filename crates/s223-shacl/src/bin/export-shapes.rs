//! Export the actual compiled ontology source for independent graph comparison.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("{}", s223_shacl::official_shapes_turtle()?);
    Ok(())
}
