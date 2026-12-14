//! Evaluate only source parameter expressions; executable sequence logic stays CDL.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
pub(super) struct Parameters<'a> {
    definitions: &'a Value,
    values: BTreeMap<String, Value>,
    active: BTreeSet<String>,
    original_root: &'a str,
}
impl<'a> Parameters<'a> {
    pub fn new(
        definitions: &'a Value,
        root: &'a str,
        overrides: &BTreeMap<String, f64>,
    ) -> Result<Self, String> {
        let mut result = Self {
            definitions,
            values: BTreeMap::new(),
            active: BTreeSet::new(),
            original_root: root,
        };
        for (key, value) in overrides {
            let name = format!("root.{key}");
            if definitions.get(&name).is_none() || !value.is_finite() {
                return Err(format!("Unknown or nonfinite sequence design value {key}"));
            }
            if !matches!(
                definitions[&name]["type"].as_str(),
                Some("Real" | "Integer")
            ) {
                return Err(format!("Structural/non-numeric source parameter {key} requires a matching imported configuration"));
            }
            result.values.insert(name, json!(value));
        }
        Ok(result)
    }
    pub fn value(&mut self, key: &str) -> Result<Value, String> {
        if let Some(value) = self.values.get(key) {
            return Ok(value.clone());
        }
        if !self.active.insert(key.into()) {
            return Err(format!("Cyclic source parameter {key}"));
        }
        let definition = self
            .definitions
            .get(key)
            .ok_or_else(|| format!("Unknown source parameter {key}"))?;
        let raw = &definition["value"];
        let result = if let Some(binding) = raw.get("binding") {
            let path = key.rsplit_once('.').map(|v| v.0).unwrap_or("");
            self.evaluate(binding, path)
        } else {
            Err(format!("Unbound source parameter {key}"))
        };
        self.active.remove(key);
        if let Ok(value) = &result {
            self.values.insert(key.into(), value.clone());
        }
        result
    }
    fn lookup(&mut self, name: &str, path: &str) -> Result<Value, String> {
        if name == "Modelica.Constants.eps" {
            return Ok(json!(1e-15));
        }
        if name == "Modelica.Constants.inf" {
            return Ok(json!(1e60));
        }
        let name = name
            .strip_prefix(&format!("{}.", self.original_root))
            .map(|v| format!("root.{v}"))
            .unwrap_or_else(|| name.into());
        if self.definitions.get(&name).is_some() {
            return self.value(&name);
        }
        let mut current = path;
        loop {
            let key = format!("{current}.{name}");
            if self.definitions.get(&key).is_some() && !self.active.contains(&key) {
                return self.value(&key);
            }
            let Some((parent, _)) = current.rsplit_once('.') else {
                break;
            };
            current = parent;
        }
        let suffix = format!(".{name}");
        let keys: Vec<_> = self
            .definitions
            .as_object()
            .unwrap()
            .keys()
            .filter(|k| k.ends_with(&suffix))
            .cloned()
            .collect();
        if keys.len() == 1 {
            return self.value(&keys[0]);
        }
        Err(format!("Unresolved source parameter {name} at {path}"))
    }
    fn evaluate(&mut self, node: &Value, path: &str) -> Result<Value, String> {
        if let Some(nodes) = node.as_array() {
            return nodes
                .iter()
                .map(|v| self.evaluate(v, path))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Array);
        }
        if !node.is_object() {
            return Ok(node.clone());
        }
        let number = |v: &Value| {
            v.as_f64()
                .ok_or_else(|| format!("Expected source numeric parameter, found {v}"))
        };
        let boolean = |v: &Value| {
            v.as_bool()
                .ok_or_else(|| format!("Expected source Boolean parameter, found {v}"))
        };
        match node["$kind"].as_str().unwrap_or("") {
            "cref" => {
                let name = node["parts"]
                    .as_array()
                    .ok_or("Source cref has no parts")?
                    .iter()
                    .map(|p| p["name"].as_str().unwrap_or(""))
                    .collect::<Vec<_>>()
                    .join(".");
                self.lookup(&name, path)
            }
            "enum" => Ok(node["name"].clone()),
            "binary_op" => {
                let a = self.evaluate(&node["lhs"], path)?;
                let b = self.evaluate(&node["rhs"], path)?;
                Ok(match node["op"].as_str().unwrap_or("") {
                    "+" => json!(number(&a)? + number(&b)?),
                    "-" => json!(number(&a)? - number(&b)?),
                    "*" => json!(number(&a)? * number(&b)?),
                    "/" => json!(number(&a)? / number(&b)?),
                    "^" => json!(number(&a)?.powf(number(&b)?)),
                    ">" => json!(number(&a)? > number(&b)?),
                    ">=" => json!(number(&a)? >= number(&b)?),
                    "<" => json!(number(&a)? < number(&b)?),
                    "<=" => json!(number(&a)? <= number(&b)?),
                    "==" => json!(
                        a == b || (a.is_number() && b.is_number() && number(&a)? == number(&b)?)
                    ),
                    "<>" => json!(a != b),
                    "and" => json!(boolean(&a)? && boolean(&b)?),
                    "or" => json!(boolean(&a)? || boolean(&b)?),
                    op => return Err(format!("Unsupported source parameter operator {op}")),
                })
            }
            "unary_op" => {
                let value = self.evaluate(&node["operand"], path)?;
                Ok(match node["op"].as_str().unwrap_or("") {
                    "not" => json!(!boolean(&value)?),
                    "-" => json!(-number(&value)?),
                    "+" => value,
                    op => return Err(format!("Unsupported unary source operator {op}")),
                })
            }
            "if" => {
                let condition = self.evaluate(&node["condition"], path)?;
                self.evaluate(
                    &node[if boolean(&condition)? {
                        "true"
                    } else {
                        "false"
                    }],
                    path,
                )
            }
            "call" => {
                let args = node["arguments"]
                    .as_array()
                    .ok_or("Source call has no arguments")?
                    .iter()
                    .map(|v| self.evaluate(v, path).and_then(|v| number(&v)))
                    .collect::<Result<Vec<_>, _>>()?;
                let first = *args.first().ok_or("Source call has no arguments")?;
                Ok(json!(match node["name"].as_str().unwrap_or("") {
                    "min" => args.into_iter().fold(f64::INFINITY, f64::min),
                    "max" => args.into_iter().fold(f64::NEG_INFINITY, f64::max),
                    "abs" => first.abs(),
                    "integer" => first.trunc(),
                    "ceil" => first.ceil(),
                    "floor" => first.floor(),
                    name => return Err(format!("Unsupported source parameter function {name}")),
                }))
            }
            kind => Err(format!("Unsupported source parameter AST {kind}")),
        }
    }
}
