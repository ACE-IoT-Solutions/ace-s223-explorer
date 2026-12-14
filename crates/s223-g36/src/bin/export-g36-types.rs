//! Export the native Guideline36 workspace JSON contract.
use ts_rs::TS;
fn main() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts/g36-generated.ts");
    let declarations = [
        s223_g36::ModelFact::decl(),
        s223_g36::RequiredPoint::decl(),
        s223_g36::DesignValue::decl(),
        s223_g36::StructuralOptions::decl(),
        s223_g36::ServedZone::decl(),
        s223_g36::G36Configuration::decl(),
        s223_g36::G36Inspection::decl(),
        s223_g36::G36AnalyticsChannel::decl(),
        s223_g36::G36SourceComposite::decl(),
        s223_g36::G36SourceChild::decl(),
        s223_g36::G36SourceWire::decl(),
        s223_g36::G36SourceBinding::decl(),
        s223_g36::G36SourceCanvas::decl(),
        s223_g36::G36GenerationResult::decl(),
    ];
    let text=format!("// Generated from s223-g36 Rust types. Do not edit.\nimport type {{ProjectDocument, Diagnostic, ControlValue}} from './generated';\n{}\n",declarations.iter().map(|d|format!("export {d}")).collect::<Vec<_>>().join("\n"));
    if std::env::args().any(|a| a == "--check") {
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            text,
            "G36 TypeScript contract is stale"
        );
    } else {
        std::fs::write(path, text).unwrap();
    }
}
