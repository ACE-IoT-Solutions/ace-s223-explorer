//! Rust-owned editor commands, choices, and shared presentation geometry.
//!
//! Pointer/camera handling, rendering and undo history remain browser concerns.
//! This boundary does not run SHACL or recover semantics from application JSON.
mod catalog;
mod clipboard;
pub mod routing;
mod types;
pub use catalog::catalog;
pub use clipboard::{editor_copy, editor_paste, EditorClipboard};
pub use types::*;

mod commands;
mod impact;
pub use impact::same_execution_model;
mod control_context;
mod control_edit;
mod control_geometry;
mod control_owner;
mod control_routes;
mod control_types;
mod create_bound_property;
mod observe;
#[cfg(test)]
mod observe_tests;
pub use observe::ObservationRecipe;
mod repair_route;
pub use control_types::*;
#[cfg(test)]
mod control_edit_tests;
#[cfg(test)]
mod control_geometry_tests;
mod create;
mod deletion;
mod fields;
mod frames;
mod geometry;
mod lines;
mod movement;
mod records;
mod state_types;
pub use commands::{apply_operation, EditorChange};
pub use geometry::{NODE_HEIGHT, NODE_WIDTH};
pub use state_types::*;

mod symbols;
pub use symbols::symbol_svg;

mod continuations;
mod inspector;
mod inspector_candidates;
mod inspector_containers;
mod inspector_properties;
mod leaders;
mod state;
pub use state::{operation, operation_without_controls, state, state_without_controls};

mod protocol;
pub use protocol::{contract_fingerprint, WORKER_PROTOCOL_REVISION};

mod legacy_routes;
pub(crate) use legacy_routes::normalize_legacy_demo_routes;

mod actions;
mod fragment;
mod frame_padding;
mod inspector_ports;
mod membership;
mod placement;
mod sensor_recipes;
mod session;
pub use sensor_recipes::{sensor_recipes, EditorSensorRecipe};
#[cfg(test)]
mod authoring_tests;
mod property_units;

#[cfg(test)]
mod port_rename_tests;

pub mod line_conventions;

mod control_categories;

mod create_equipment;
mod equipment_categories;
mod equipment_recipes;
pub use equipment_categories::EditorEquipmentCategory;
pub use equipment_recipes::EditorEquipmentRecipe;
mod actuator;
#[cfg(test)]
mod equipment_recipes_tests;

mod control_hosts;

#[cfg(test)]
mod binding_context_tests;

#[cfg(test)]
mod lazy_geometry_tests;

#[cfg(test)]
mod full_profile_tests;

mod control_scope;

#[cfg(test)]
mod large_control_scope_tests;
