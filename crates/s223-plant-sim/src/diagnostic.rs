use pid_model::{Diagnostic, Severity};

/// Construct a simulation failure diagnostic.
pub(super) fn error(code: &str, text: impl Into<String>, targets: Vec<String>) -> Diagnostic {
    Diagnostic {
        layer: Some("simulation".into()),
        code: code.into(),
        severity: Severity::Error,
        message: text.into(),
        targets,
    }
}
