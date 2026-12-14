//! Manual stage profiling; never changes the emitted facts or conformance policy.
#[test]
#[ignore = "manual source-generated default emission benchmark"]
fn source_default_emission_profile() {
    let document =
        crate::parse(include_str!("../../../examples/guideline36-two-zone.json")).unwrap();
    let graph = s223_rdf::Graph::new().unwrap();
    let start = std::time::Instant::now();
    crate::semantic::emit_semantics(&document, &graph).unwrap();
    eprintln!(
        "G36_EMIT semantic {}ms quads={}",
        start.elapsed().as_millis(),
        graph.store().iter().count()
    );
    let start = std::time::Instant::now();
    crate::standard_controls::emit(&document, &graph).unwrap();
    eprintln!(
        "G36_EMIT standard_controls {}ms quads={}",
        start.elapsed().as_millis(),
        graph.store().iter().count()
    );
}
