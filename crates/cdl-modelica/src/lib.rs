//! Safe Modelica writer for scalar, declarative CDL composites.
//!
//! Unsupported expressions, arrays and declarations are errors, never silent omissions.
#![deny(missing_docs)]

use cdl_model::{BlockKind, DataType, Document, Endpoint, Value};
use std::collections::BTreeSet;

/// A model cannot be represented by this deliberately bounded writer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

fn identifier(s: &str) -> Result<&str, Error> {
    let mut chars = s.chars();
    if !chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        || [
            "model",
            "block",
            "end",
            "equation",
            "connect",
            "input",
            "output",
            "parameter",
            "Real",
            "Integer",
            "Boolean",
            "String",
            "if",
            "then",
            "else",
            "when",
            "for",
            "while",
            "true",
            "false",
        ]
        .contains(&s)
    {
        return Err(Error(format!("invalid Modelica identifier: {s}")));
    }
    Ok(s)
}
fn class_name(iri: &str) -> Result<String, Error> {
    if iri == "urn:ace:s223-cdl:GeneratedControl" {
        return Ok("GeneratedControl".into());
    }
    if iri == "urn:ace:s223-cdl:SupplyAirTemperatureControl" {
        return Ok("SupplyAirTemperatureControl".into());
    }
    if iri == "https://ace-iot-solutions.github.io/ace-cdl-explorer/cxf#editor.LimPID" {
        return Ok("Buildings.Controls.OBC.CDL.Reals.PID".into());
    }
    // CDL standard classes use an absolute IRI whose final fragment/path is qualified Modelica.
    let tail = iri.rsplit(['#', '/']).next().unwrap_or(iri);
    for part in tail.split('.') {
        identifier(part)?;
    }
    if tail.is_empty() {
        return Err(Error("empty class name".into()));
    }
    Ok(tail.into())
}
fn dtype(t: &DataType) -> Result<&'static str, Error> {
    match t {
        DataType::Real => Ok("Real"),
        DataType::Integer => Ok("Integer"),
        DataType::Boolean => Ok("Boolean"),
        DataType::String => Ok("String"),
        _ => Err(Error(
            "enumerations require an explicit Modelica type mapping".into(),
        )),
    }
}
fn literal(v: &Value) -> Result<String, Error> {
    match v {
        Value::Real(v) if v.is_finite() => Ok(format!("{v:?}")),
        Value::Integer(v) => Ok(v.to_string()),
        Value::Boolean(v) => Ok(v.to_string()),
        Value::String(v) => Ok(format!(
            "\"{}\"",
            v.replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t")
        )),
        _ => Err(Error(
            "non-finite numbers, expressions, arrays and enum values require explicit lowering"
                .into(),
        )),
    }
}
fn endpoint(e: &Endpoint) -> Result<String, Error> {
    identifier(&e.connector)?;
    match &e.instance {
        Some(i) => Ok(format!("{}.{}", identifier(i)?, e.connector)),
        None => Ok(e.connector.clone()),
    }
}

/// Write the root composite and reachable local composite dependencies as Modelica blocks.
///
/// Standard elementary class IRIs must end in the qualified Modelica class name. This function
/// rejects unsupported constructs and validates the input document before emitting any text.
pub fn to_modelica(document: &Document) -> Result<String, Error> {
    let errors = cdl_model::validate(document);
    if !errors.is_empty() {
        return Err(Error(format!("invalid CDL document: {errors:?}")));
    }
    let root = document
        .library
        .classes
        .get(&document.root.class)
        .ok_or_else(|| Error("missing root class".into()))?;
    if root.kind != BlockKind::Composite {
        return Err(Error("root must be a composite".into()));
    }
    if !document.root.assignments.is_empty() {
        return Err(Error("root assignments require an enclosing model".into()));
    }
    let mut needed = BTreeSet::new();
    let mut queue = vec![document.root.class.0.clone()];
    while let Some(id) = queue.pop() {
        if !needed.insert(id.clone()) {
            continue;
        }
        let class = document
            .library
            .classes
            .get(id.as_str())
            .ok_or_else(|| Error(format!("missing class {id}")))?;
        if let Some(body) = &class.body {
            queue.extend(body.instances.iter().map(|i| i.class.0.clone()));
        }
    }
    let mut names = BTreeSet::new();
    let mut output = String::from("within;\n");
    for id in needed {
        let class = &document.library.classes[id.as_str()];
        if class.kind == BlockKind::Elementary {
            continue;
        }
        if class.kind == BlockKind::Extension
            && id == "https://ace-iot-solutions.github.io/ace-cdl-explorer/cxf#editor.LimPID"
        {
            // This known editor alias lowers to the published Buildings CDL class in Modelica.
            continue;
        }
        if class.kind != BlockKind::Composite {
            return Err(Error(
                "extension classes require a lowering implementation".into(),
            ));
        }
        let name = class_name(&id)?;
        if name.contains('.') {
            return Err(Error(
                "local composites must have unqualified class names".into(),
            ));
        }
        if !names.insert(name.clone()) {
            return Err(Error("duplicate lowered class name".into()));
        }
        output.push_str(&format!("block {name}\n"));
        for p in &class.parameters {
            if !p.dimensions.is_empty() {
                return Err(Error("array parameters unsupported".into()));
            }
            output.push_str(&format!(
                "  parameter {} {}",
                dtype(&p.data_type)?,
                identifier(&p.name)?
            ));
            if let Some(v) = &p.default {
                output.push_str(&format!(" = {}", literal(v)?));
            }
            output.push_str(";\n");
        }
        if !class.constants.is_empty() {
            return Err(Error(
                "constant declarations require explicit lowering".into(),
            ));
        }
        for p in class.inputs.iter().chain(&class.outputs) {
            if !p.dimensions.is_empty() {
                return Err(Error("array connectors unsupported".into()));
            }
            let direction = match p.direction {
                cdl_model::Direction::Input => "Input",
                cdl_model::Direction::Output => "Output",
            };
            let scalar_type = dtype(&p.data_type)?;
            if scalar_type == "String" {
                return Err(Error(
                    "String connectors require an explicit connector class".into(),
                ));
            }
            output.push_str(&format!(
                "  Modelica.Blocks.Interfaces.{scalar_type}{direction} {};\n",
                identifier(&p.name)?
            ));
        }
        let body = class
            .body
            .as_ref()
            .ok_or_else(|| Error("missing composite body".into()))?;
        for i in &body.instances {
            if !i.connectors.is_empty() || !i.parameters.is_empty() {
                return Err(Error("instance interface overrides unsupported".into()));
            }
            let bindings: Result<Vec<_>, Error> = i
                .assignments
                .iter()
                .map(|a| Ok(format!("{} = {}", identifier(&a.name)?, literal(&a.value)?)))
                .collect();
            let bindings = bindings?;
            output.push_str(&format!(
                "  {} {}{};\n",
                class_name(&i.class.0)?,
                identifier(&i.name)?,
                if bindings.is_empty() {
                    String::new()
                } else {
                    format!("({})", bindings.join(", "))
                }
            ));
        }
        output.push_str("equation\n");
        for wire in &body.connections {
            output.push_str(&format!(
                "  connect({}, {});\n",
                endpoint(&wire.a)?,
                endpoint(&wire.b)?
            ));
        }
        output.push_str(&format!("end {name};\n\n"));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdl_model::*;
    fn document() -> Document {
        let mut class = BlockClass::new("https://example.org/Test", BlockKind::Composite);
        class
            .inputs
            .push(Connector::new("u", Direction::Input, DataType::Real));
        class
            .outputs
            .push(Connector::new("y", Direction::Output, DataType::Real));
        class.body.as_mut().unwrap().connections.push(Connection {
            a: Endpoint::boundary("u"),
            b: Endpoint::boundary("y"),
            meta: Meta::default(),
        });
        let mut library = Library::default();
        library.classes.insert(class.id.clone(), class);
        Document {
            library,
            root: Instance::new("root", "https://example.org/Test"),
        }
    }
    #[test]
    fn emits_connected_composite() {
        let result = to_modelica(&document()).unwrap();
        assert!(result.contains("connect(u, y);"));
        assert!(result.contains("end Test;"));
    }
    #[test]
    fn rejects_injection_and_unsupported_literals() {
        assert!(identifier("x); end Test;").is_err());
        assert!(literal(&Value::Expr("1+2".into())).is_err());
        assert!(literal(&Value::Real(f64::NAN)).is_err());
        assert_eq!(
            literal(&Value::String("a\"\nb".into())).unwrap(),
            "\"a\\\"\\nb\""
        );
    }
}
