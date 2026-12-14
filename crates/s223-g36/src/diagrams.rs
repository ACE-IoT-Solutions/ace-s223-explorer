//! Compact reusable composite graph descriptors from the exact imported source library.
use crate::*;
use cdl_model::{Annotation, Endpoint};
use std::collections::BTreeMap;
fn annotation(class: &cdl_model::BlockClass, key: &str) -> String {
    match class.meta.annotations.get(key) {
        Some(Annotation::String(v)) => v.clone(),
        _ => String::new(),
    }
}
fn endpoint(value: &Endpoint) -> String {
    value
        .instance
        .as_ref()
        .map(|i| format!("{i}.{}", value.connector))
        .unwrap_or_else(|| value.connector.clone())
}
pub(super) fn source_diagrams(sequence: &str) -> Result<Vec<G36SourceComposite>, String> {
    let document = source_document(sequence, &BTreeMap::new())?;
    let mut diagrams = Vec::new();
    for class in document.library.classes.values() {
        let Some(body) = &class.body else { continue };
        let path = annotation(class, "urn:ace:g36:sourcePath");
        if path.is_empty() {
            continue;
        }
        diagrams.push(G36SourceComposite {
            sequence_id: sequence.into(),
            class_iri: class.id.0.clone(),
            source_class: annotation(class, "urn:ace:g36:sourceClass"),
            label: class.meta.label.clone().unwrap_or_default(),
            source_path: path.clone(),
            root: class.id == document.root.class,
            inputs: class.inputs.iter().map(|p| p.name.clone()).collect(),
            outputs: class.outputs.iter().map(|p| p.name.clone()).collect(),
            children: body
                .instances
                .iter()
                .map(|child| {
                    let declaration = &document.library.classes[&child.class];
                    G36SourceChild {
                        name: child.name.clone(),
                        class_iri: child.class.0.clone(),
                        label: declaration.meta.label.clone().unwrap_or_default(),
                        source_path: format!("{path}.{}", child.name),
                        composite: declaration.body.is_some(),
                    }
                })
                .collect(),
            wires: body
                .connections
                .iter()
                .map(|wire| G36SourceWire {
                    from: endpoint(&wire.a),
                    to: endpoint(&wire.b),
                })
                .collect(),
        });
    }
    diagrams.sort_by_key(|d| (!d.root, d.source_path.clone()));
    Ok(diagrams)
}
