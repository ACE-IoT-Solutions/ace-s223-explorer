//! CI adapter for the published CXF reader and its bundled S231 core authority.
use cdl_model::{BlockKind, Document};

fn verify(input: &str) -> Result<Document, String> {
    let core = cxf::core_library();
    let document = cxf::from_json(input, &core).map_err(|d| format!("CXF import: {d:?}"))?;
    let diagnostics = cdl_model::validate(&document);
    if !diagnostics.is_empty() {
        return Err(format!(
            "Published CDL structural validator: {diagnostics:?}"
        ));
    }
    for class in document.library.classes.values() {
        if class.kind == BlockKind::Composite {
            if core.classes.contains_key(&class.id) {
                return Err(format!(
                    "Authored composite shadows standard class {}",
                    class.id
                ));
            }
            continue;
        }
        let expected = core
            .classes
            .get(&class.id)
            .ok_or_else(|| format!("Nonstandard elementary/extension declaration: {}", class.id))?;
        if class != expected {
            return Err(format!(
                "Elementary declaration differs from bundled S231 core: {}",
                class.id
            ));
        }
    }
    Ok(document)
}

fn main() -> Result<(), String> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: verify-cxf <generated-cxf.jsonld>")?;
    let document = verify(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    println!("CXF passes published cdl-cxf 0.2.0 import and cdl-model 0.2.0 validation against its bundled modelica-json f75058d25bafb8c503e894dd193d3fa8037aef23 core ({} document classes; {} core elementary declarations).", document.library.classes.len(), cxf::core_library().classes.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn constant() -> Document {
        let mut root = cdl_model::Instance::new(
            "root",
            "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.Sources.Constant",
        );
        root.assignments.push(cdl_model::Assignment {
            name: "k".into(),
            value: cdl_model::Value::Real(2.0),
            meta: cdl_model::Meta::default(),
        });
        Document {
            library: cxf::core_library(),
            root,
        }
    }
    #[test]
    fn unchanged_standard_declarations_round_trip() {
        let input = cxf::to_json(&constant()).unwrap();
        verify(&input).unwrap();
    }
    #[test]
    fn executable_looking_private_extension_is_not_standard_cxf() {
        let mut document = constant();
        let id = "https://example.test/private.Constant";
        let mut class = document.library.classes[&document.root.class].clone();
        class.id = id.into();
        class.kind = BlockKind::Extension;
        document.library.classes.insert(id.into(), class);
        document.root.class = id.into();
        let input = cxf::to_json(&document).unwrap();
        assert!(verify(&input)
            .unwrap_err()
            .contains("Nonstandard elementary/extension"));
    }
    #[test]
    fn standard_interface_cannot_be_redeclared_as_another_type() {
        let mut document = constant();
        document
            .library
            .classes
            .get_mut(&document.root.class)
            .unwrap()
            .outputs[0]
            .data_type = cdl_model::DataType::Boolean;
        let input = cxf::to_json(&document).unwrap();
        assert!(verify(&input).is_err());
    }
}
