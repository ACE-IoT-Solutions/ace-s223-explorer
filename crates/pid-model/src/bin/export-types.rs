//! Generate the browser project types from the Rust serialization contract.
use std::{env, fs, path::PathBuf, process};
use ts_rs::TS;

fn main() {
    let check = env::args().skip(1).any(|argument| argument == "--check");
    let destination =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/generated.ts");
    let declarations = [
        pid_model::Severity::decl(),
        pid_model::ImportResult::decl(),
        pid_model::Diagnostic::decl(),
        pid_model::ProjectDocument::decl(),
        pid_model::DesignValueBinding::decl(),
        pid_model::GeneratedControlSource::decl(),
        pid_model::NumericDesignValue::decl(),
        pid_model::ProjectMeta::decl(),
        pid_model::RdfSource::decl(),
        pid_model::BrickGroup::decl(),
        pid_model::Equipment::decl(),
        pid_model::Port::decl(),
        pid_model::Endpoint::decl(),
        pid_model::Connection::decl(),
        pid_model::Zone::decl(),
        pid_model::Point::decl(),
        pid_model::Property::decl(),
        pid_model::Sensor::decl(),
        pid_model::FunctionBlock::decl(),
        pid_model::Binding::decl(),
        pid_model::ControlEndpoint::decl(),
        pid_model::FunctionWire::decl(),
        s223_model::ControlValue::decl(),
        s223_model::ControlParameter::decl(),
        pid_model::BrickContainer::decl(),
        pid_model::System::decl(),
        pid_model::SemanticZone::decl(),
        pid_model::ExternalReference::decl(),
        pid_model::brick_authoring::BrickPreset::decl(),
        s223_model::EquipmentTemplate::decl(),
        s223_model::PortTemplate::decl(),
        s223_model::ControlDirection::decl(),
        s223_model::ControlPortSpec::decl(),
        s223_model::ControlImplementation::decl(),
    ];
    let mut output = String::from(
        "// Generated from Rust by cargo run -p pid-model --bin export-types.\n\
         // Do not edit; run with -- --check to detect contract drift.\n\n",
    );
    for declaration in declarations {
        output.push_str("export ");
        output.push_str(
            &declaration
                .lines()
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n"),
        );
        output.push_str("\n\n");
    }
    let protocol_path = destination.with_file_name("engine-protocol.json");
    let protocol = serde_json::to_string_pretty(&serde_json::json!({"schema":pid_model::SCHEMA,"workerProtocolRevision":pid_model::editor::WORKER_PROTOCOL_REVISION,"projectContractFingerprint":pid_model::editor::contract_fingerprint()})).unwrap() + "\n";
    if check {
        if fs::read_to_string(&protocol_path).ok().as_deref() != Some(protocol.as_str()) {
            eprintln!("Generated engine protocol differs");
            process::exit(1);
        }
        if fs::read_to_string(&destination).ok().as_deref() != Some(output.as_str()) {
            eprintln!(
                "Generated TypeScript contract differs: {}",
                destination.display()
            );
            process::exit(1);
        }
        println!("Generated TypeScript contract is current");
    } else if let Err(error) =
        fs::write(&protocol_path, protocol).and_then(|()| fs::write(&destination, output))
    {
        eprintln!("Cannot write {}: {error}", destination.display());
        process::exit(1);
    }
}
