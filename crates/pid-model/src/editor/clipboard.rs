//! Typed copy/paste of authored semantic subgraphs.
use super::types::EditorTarget;
use crate::{Diagnostic, Point, ProjectDocument};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

mod copy;
mod paste;
#[cfg(test)]
mod tests;

/// Opaque editor clipboard fragment; callers should pass it back unchanged to native paste.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EditorClipboard {
    /// Typed source-project semantic fragment.
    pub document: ProjectDocument,
    /// Exact authored targets selected as fragment roots.
    pub roots: Vec<EditorTarget>,
}

/// Resolve exact native targets to one typed semantic clipboard fragment.
pub fn editor_copy(
    document: &ProjectDocument,
    targets: &[EditorTarget],
) -> Result<EditorClipboard, Vec<Diagnostic>> {
    copy::copy(document, targets)
}

/// Clone an opaque native fragment into a document at one requested world anchor.
pub fn editor_paste(
    document: &ProjectDocument,
    clipboard: &EditorClipboard,
    anchor: &Point,
    snap: bool,
) -> Result<(ProjectDocument, Vec<EditorTarget>), Vec<Diagnostic>> {
    paste::paste(document, clipboard, anchor, snap)
}
