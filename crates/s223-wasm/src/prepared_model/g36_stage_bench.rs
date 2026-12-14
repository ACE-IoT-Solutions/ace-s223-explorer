use super::*;
#[test]
#[ignore = "manual exact source default stage benchmark"]
fn profile_exact_source_default_semantic_stages() {
    let stage = |name: &str, start: std::time::Instant| {
        eprintln!("G36_STAGE {name} {}ms", start.elapsed().as_millis())
    };
    let start = std::time::Instant::now();
    let document = pid_model::parse(
        &std::env::var("ACE_PROFILE_DOCUMENT")
            .ok()
            .map(|path| std::fs::read_to_string(path).unwrap())
            .unwrap_or_else(|| {
                include_str!("../../../../examples/guideline36-two-zone.json").into()
            }),
    )
    .unwrap();
    stage("parse", start);
    let start = std::time::Instant::now();
    let (document, diagnostics) = if std::env::var("ACE_PROFILE_DOCUMENT").is_ok() {
        (document, vec![])
    } else {
        crate::project_refresh::refresh(document)
    };
    stage("refresh", start);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let start = std::time::Instant::now();
    let errors = pid_model::validate(&document);
    stage("pid_validate", start);
    assert!(
        !errors.iter().any(|e| e.severity == Severity::Error),
        "{errors:?}"
    );
    let start = std::time::Instant::now();
    let graph = pid_model::compile_layers(&document).unwrap();
    stage("compile_layers", start);
    let mut quadlines = graph
        .store()
        .iter()
        .map(|q| q.unwrap().to_string())
        .collect::<Vec<_>>();
    quadlines.sort();
    std::fs::write(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
            if std::env::var("ACE_PROFILE_DOCUMENT").is_ok() {
                "../../target/g36-import/emitted-default-quads-optimized-baseline.nq"
            } else {
                "../../target/g36-import/emitted-default-quads.nq"
            },
        ),
        quadlines.join("\n"),
    )
    .unwrap();
    eprintln!("G36_QUADS full {}", graph.store().iter().count());
    let start = std::time::Instant::now();
    let pure = pure(&graph).unwrap();
    stage("pure_extract", start);
    eprintln!("G36_QUADS pure {}", pure.store().iter().count());
    let start = std::time::Instant::now();
    let engine = s223_shacl::Engine::official().unwrap();
    stage("official_compile", start);
    let start = std::time::Instant::now();
    let report = engine.validate_infer(&pure).unwrap();
    stage("official_infer_validate", start);
    eprintln!(
        "G36_REPORT conforms={} complete={} issues={}",
        report.conforms,
        report.complete,
        report.issues.len()
    );
    let start = std::time::Instant::now();
    let inferred = graph.clone();
    inferred
        .load_trig_snapshot(&report.inferred_turtle)
        .unwrap();
    stage("reattach_inference", start);
}
