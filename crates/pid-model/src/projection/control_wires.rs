use super::*;
impl Reader<'_> {
    pub(super) fn control_wires(&mut self) -> Result<(), Vec<Diagnostic>> {
        let edges = rows(
            self.graph,
            &format!("SELECT DISTINCT ?wire WHERE {{ ?wire a <{APP_NS}ControlWire> }}"),
        )?;
        let mut wires = vec![];
        for (index, row) in edges.into_iter().enumerate() {
            let Some(subject) = row.first().and_then(Option::as_ref).map(term) else {
                continue;
            };
            let get = |name: &str| self.index.one(&subject, &format!("{APP_NS}{name}"));
            let Some(from) = get("fromFunction").and_then(|s| self.key(&s)) else {
                return Err(vec![diag(
                    "InvalidControlWireMetadata",
                    Severity::Error,
                    "Wire source Function is absent".into(),
                    vec![subject],
                )]);
            };
            let Some(to) = get("toFunction").and_then(|s| self.key(&s)) else {
                return Err(vec![diag(
                    "InvalidControlWireMetadata",
                    Severity::Error,
                    "Wire destination Function is absent".into(),
                    vec![subject],
                )]);
            };
            if !self.project.function_blocks.iter().any(|f| f.id == from)
                || !self.project.function_blocks.iter().any(|f| f.id == to)
            {
                self.issue(
                    "UnrepresentedControlWire",
                    "Unsupported Function wire remains retained in RDF",
                    &subject,
                );
                continue;
            }
            let (Some(from_port), Some(to_port), Some(signal)) =
                (get("fromPort"), get("toPort"), get("boundProperty"))
            else {
                return Err(vec![diag(
                    "InvalidControlWireMetadata",
                    Severity::Error,
                    "Wire requires exact connector and Property identities".into(),
                    vec![subject],
                )]);
            };
            let generated = self
                .index
                .one(&signal, &format!("{APP_NS}generatedControlSignal"))
                .as_deref()
                == Some("true");
            let wire = FunctionWire {
                id: get("wireId").unwrap_or_else(|| format!("wire-{}", index + 1)),
                from: ControlEndpoint {
                    function_id: from,
                    port: from_port,
                },
                to: ControlEndpoint {
                    function_id: to,
                    port: to_port,
                },
                property: if generated {
                    None
                } else {
                    Some(self.key(&signal).ok_or_else(|| {
                        vec![diag(
                            "MissingControlWireProperty",
                            Severity::Error,
                            "Explicit wire Property is not modeled".into(),
                            vec![signal.clone()],
                        )]
                    })?)
                },
            };
            self.mapping
                .insert(signal, control_signal_iri(&self.project, &wire));
            self.mapping.insert(
                subject,
                format!(
                    "urn:pid:{}:control-wire:{}",
                    self.project.project.id, wire.id
                ),
            );
            wires.push(wire);
        }
        if !wires.is_empty() {
            self.project.function_wires = Some(wires);
        }
        Ok(())
    }
}
