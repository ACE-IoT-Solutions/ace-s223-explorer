//! Structural compatibility handshake for cached browser engines.
use ts_rs::TS;
/// Browser worker protocol revision. Project shape changes are also fingerprinted.
pub const WORKER_PROTOCOL_REVISION: u32 = 9;
/// Deterministic noncryptographic fingerprint of every project serialization type.
/// This detects accidental stale assets; it is not a security authenticity check.
pub fn contract_fingerprint() -> String {
    let declarations = [
        crate::ProjectDocument::decl(),
        crate::ProjectMeta::decl(),
        crate::RdfSource::decl(),
        crate::BrickGroup::decl(),
        crate::Equipment::decl(),
        crate::Port::decl(),
        crate::Endpoint::decl(),
        crate::Connection::decl(),
        crate::Zone::decl(),
        crate::Point::decl(),
        crate::Property::decl(),
        crate::Sensor::decl(),
        crate::FunctionBlock::decl(),
        crate::Binding::decl(),
        crate::BrickContainer::decl(),
        crate::System::decl(),
        crate::SemanticZone::decl(),
        crate::ExternalReference::decl(),
        crate::ControlEndpoint::decl(),
        crate::FunctionWire::decl(),
        s223_model::ControlValue::decl(),
    ];
    let mut hash = 0xcbf29ce484222325_u64;
    for declaration in declarations {
        for byte in declaration.bytes().chain(std::iter::once(0)) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    format!("{hash:016x}")
}
