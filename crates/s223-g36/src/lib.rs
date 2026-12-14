//! Source-imported Buildings Guideline 36 composites and graph-selected configurations.
#![deny(missing_docs)]

/// Read the exact published CDL elementary library used by the import adapter.
pub fn core() -> cdl_model::Library {
    cxf::core_library()
}

mod bindings_ahu;
mod configurations;
mod execution_document;
pub use execution_document::{execution_document, execution_trace};
mod parameters;
mod source;
pub use source::{source_document, source_parameters, SEQUENCES};

#[cfg(test)]
mod tests;

mod query;
mod types;
pub use types::*;

mod recognize;
mod required_location;
mod requirements;
pub use recognize::recognize_graph;
pub use requirements::sequence_parameter_key;

mod expand;
pub use expand::{expand_document, ExpandedSequence};

mod unit_bridges;
pub use unit_bridges::{source_unit_bridges, UnitBridges};

#[cfg(test)]
mod expansion_tests;

mod generation;
pub use generation::{
    detach_owner_project, generate_owner_project, inspect_project, G36GenerationResult,
};

mod designer;
pub use designer::{model_parameter, parameter_unit};

mod request_aggregation;
mod requests;

#[cfg(test)]
mod generation_tests;

mod source_traces;

mod diagrams;

mod request_paths;

mod source_canvas;
pub use source_canvas::{source_canvas, G36SourceBinding, G36SourceCanvas};

#[cfg(test)]
mod source_canvas_tests;

mod canvas_context;
pub use canvas_context::{source_instance_canvas, source_instance_canvas_at_path};

mod refresh;
pub use refresh::refresh_generated_controls;

#[cfg(test)]
mod recovery_tests;

#[cfg(test)]
mod sixth_review_tests;
