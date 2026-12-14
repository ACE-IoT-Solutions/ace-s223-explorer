use super::*;
use s223_model::ControlValue;
const S: &str = "http://data.ashrae.org/S231#";
const R: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
fn invalid(message: impl Into<String>, subject: &str) -> Vec<Diagnostic> {
    vec![diag(
        "InvalidStandardControl",
        Severity::Error,
        message.into(),
        vec![subject.into()],
    )]
}
fn unique(
    index: &index::Index,
    subject: &str,
    predicate: &str,
) -> Result<Option<String>, Vec<Diagnostic>> {
    let found = index.values(subject, predicate)?;
    if found.len() > 1 {
        return Err(invalid(
            "Structured control fields must have a unique value",
            subject,
        ));
    }
    Ok(found.into_iter().next())
}
fn read_value(
    index: &index::Index,
    subject: &str,
    predicate: &str,
    seen: &mut BTreeSet<String>,
    depth: usize,
) -> Result<ControlValue, Vec<Diagnostic>> {
    if depth > 64 {
        return Err(invalid("Control value nesting exceeds64 levels", subject));
    }
    let data = index.terms(subject, predicate);
    if data.len() != 1 {
        return Err(invalid(
            "Control value must have exactly one RDF value",
            subject,
        ));
    }
    match data.first() {
        Some(RdfTerm::Literal(v)) => {
            let text = v.value();
            let kind = v.datatype().as_str();
            Ok(
                if kind.ends_with("#double")
                    || kind.ends_with("#decimal")
                    || kind.ends_with("#float")
                {
                    ControlValue::Real(
                        text.parse()
                            .map_err(|_| invalid("Invalid Real value", subject))?,
                    )
                } else if kind.ends_with("#integer") {
                    ControlValue::Integer(
                        text.parse()
                            .map_err(|_| invalid("Invalid Integer value", subject))?,
                    )
                } else if kind.ends_with("#boolean") {
                    ControlValue::Boolean(match text {
                        "true" | "1" => true,
                        "false" | "0" => false,
                        _ => return Err(invalid("Invalid Boolean value", subject)),
                    })
                } else if kind == format!("{S}EnumerationType") {
                    ControlValue::Enumeration(text.into())
                } else {
                    ControlValue::String(text.into())
                },
            )
        }
        Some(value) => {
            let mut cursor = term(value);
            let mut items = vec![];
            while cursor != format!("{R}nil") {
                if !seen.insert(cursor.clone()) {
                    return Err(invalid(
                        "Cyclic or multiply referenced RDF control list",
                        &cursor,
                    ));
                }
                items.push(read_value(
                    index,
                    &cursor,
                    &format!("{R}first"),
                    seen,
                    depth + 1,
                )?);
                cursor = unique(index, &cursor, &format!("{R}rest"))?.ok_or_else(|| {
                    invalid("Control RDF list needs exactly one rest link", &cursor)
                })?;
                if items.len() > 20000 {
                    return Err(invalid("Control array exceeds20000 elements", subject));
                }
            }
            Ok(ControlValue::Array(items))
        }
        _ => Err(invalid("Missing typed control value", subject)),
    }
}
impl Reader<'_> {
    pub(super) fn standard_implementation(
        &self,
        subject: &str,
    ) -> Result<Option<String>, Vec<Diagnostic>> {
        let classes = self
            .index
            .values(subject, TYPE)?
            .into_iter()
            .filter(|class| {
                s223_model::control_library()
                    .classes
                    .contains_key(class.as_str())
            })
            .collect::<Vec<_>>();
        if classes.len() > 1 {
            return Err(invalid(
                "Function has multiple executable S231 class identities",
                subject,
            ));
        }
        Ok(classes.into_iter().next())
    }
    pub(super) fn standard_parameters(
        &self,
        subject: &str,
    ) -> Result<Option<BTreeMap<String, ControlValue>>, Vec<Diagnostic>> {
        let mut parameters = BTreeMap::new();
        for resource in self.index.values(subject, &format!("{S}hasParameter"))? {
            let name = unique(&self.index, &resource, &format!("{S}label"))?
                .ok_or_else(|| invalid("S231 Parameter has no unique label", &resource))?;
            let value = read_value(
                &self.index,
                &resource,
                &format!("{S}value"),
                &mut BTreeSet::new(),
                0,
            )?;
            if parameters.insert(name, value).is_some() {
                return Err(invalid("Duplicate S231 parameter label", subject));
            }
        }
        Ok(if parameters.is_empty() {
            None
        } else {
            Some(parameters)
        })
    }
    pub(super) fn standard_bindings(&self, subject: &str) -> Result<Vec<Binding>, Vec<Diagnostic>> {
        let mut result = vec![];
        for direction in ["Input", "Output"] {
            for port in self.index.values(subject, &format!("{S}has{direction}"))? {
                // An unconnected S231 connector with an RDF Property value is an
                // external binding. Retain the legacy marker only as an input profile.
                let internal = !self
                    .index
                    .values(&port, &format!("{S}isConnectedTo"))?
                    .is_empty()
                    || !self
                        .index
                        .inverse_iri(&format!("{S}isConnectedTo"), &port)
                        .is_empty();
                let explicitly_bound=!self.index.values(&port,&format!("{APP_NS}externalBinding"))?.is_empty()
                    || self.index.values(&port,TYPE)?.contains(&format!("{R}Statement"))
                    || self.index.has_legacy_bindings && matches!(self.graph.query(&format!("ASK {{ ?binding a <{R}Statement>; <{R}subject> <{subject}>; <{R}predicate> <{NS}has{direction}>; <{R}value> <{port}>; <{R}object> ?property. <{port}> <{R}value> ?property }}")),Ok(QueryResults::Boolean(true)));
                // Standard Property identity on an output preserves a real
                // externally owned output even when its signal fans out. Inputs
                // already driven by wires must not acquire a second driver.
                let known_output = direction == "Output"
                    && unique(&self.index, &port, &format!("{R}value"))?
                        .and_then(|p| self.key(&p))
                        .is_some();
                if internal && !explicitly_bound && !known_output {
                    continue;
                }
                let name = unique(&self.index, &port, &format!("{S}label"))?
                    .ok_or_else(|| invalid("S231 connector has no unique label", &port))?;
                let property = unique(&self.index, &port, &format!("{R}value"))?
                    .and_then(|p| self.key(&p))
                    .ok_or_else(|| {
                        invalid(
                            "Connector RDF value does not identify an S223 Property",
                            &port,
                        )
                    })?;
                result.push(Binding {
                    port: name,
                    property,
                });
            }
        }
        Ok(result)
    }
    pub(super) fn standard_wires(&mut self) -> Result<(), Vec<Diagnostic>> {
        if self.project.function_wires.is_some() {
            return Ok(());
        }
        let rows = index_wires::read(&self.index, self.graph)?;
        let mut wires = vec![];
        for (index, row) in rows.into_iter().enumerate() {
            let wire_id = row.get(5).and_then(Option::as_ref).map(term);
            let values = row
                .into_iter()
                .take(5)
                .map(|v| v.map(|t| term(&t)))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| invalid("Incomplete S231 wire", "graph"))?;
            let from = self
                .key(&values[0])
                .ok_or_else(|| invalid("Missing source Function", &values[0]))?;
            let to = self
                .key(&values[2])
                .ok_or_else(|| invalid("Missing destination Function", &values[2]))?;
            if !self.project.function_blocks.iter().any(|f| f.id == from)
                || !self.project.function_blocks.iter().any(|f| f.id == to)
            {
                continue;
            }
            let signal = self.key(&values[4]);
            let wire = FunctionWire {
                id: wire_id.unwrap_or_else(|| format!("standard-wire-{}", index + 1)),
                from: ControlEndpoint {
                    function_id: from,
                    port: values[1].clone(),
                },
                to: ControlEndpoint {
                    function_id: to,
                    port: values[3].clone(),
                },
                property: signal,
            };
            self.mapping
                .insert(values[4].clone(), control_signal_iri(&self.project, &wire));
            wires.push(wire);
        }
        if !wires.is_empty() {
            self.project.function_wires = Some(wires);
        }
        Ok(())
    }
}
