use super::*;
impl Reader<'_> {
    pub(super) fn design_values(&mut self) -> Result<(), Vec<Diagnostic>> {
        let mut bindings = BTreeMap::<String, Vec<String>>::new();
        for row in rows(
            self.graph,
            &format!("SELECT ?property ?key WHERE {{ ?property <{APP_NS}parameterFor> ?key }}"),
        )? {
            if let (Some(property), Some(key)) = (&row[0], &row[1]) {
                if let Some(id) = self.key(&term(property)) {
                    bindings.entry(id).or_default().push(term(key));
                }
            }
        }
        if !bindings.is_empty() {
            self.project.design_values = Some(
                bindings
                    .into_iter()
                    .map(|(property, keys)| DesignValueBinding { property, keys })
                    .collect(),
            );
        }
        Ok(())
    }

    pub(super) fn property_values(&mut self) -> Result<(), Vec<Diagnostic>> {
        let functions = subjects(self.graph, "Function")?
            .into_iter()
            .collect::<BTreeSet<_>>();
        let properties = subjects(self.graph, "Property")?
            .into_iter()
            .filter(|subject| {
                let internal_signal = self
                    .index
                    .inverse_iri("http://www.w3.org/1999/02/22-rdf-syntax-ns#value", subject)
                    .iter()
                    .any(|port| {
                        !self
                            .index
                            .terms(port, "http://data.ashrae.org/S231#isConnectedTo")
                            .is_empty()
                    });
                let function_owned = self
                    .index
                    .inverse_iri(&format!("{NS}hasProperty"), subject)
                    .iter()
                    .any(|owner| functions.contains(owner));
                (!internal_signal
                    || (!function_owned
                        && (is_a(self.graph, subject, "QuantifiableProperty")
                            || is_a(self.graph, subject, "EnumerableProperty"))))
                    && self
                        .index
                        .one(subject, &format!("{APP_NS}generatedControlSignal"))
                        .as_deref()
                        != Some("true")
            })
            .collect::<Vec<_>>();
        for (index, subject) in properties.iter().enumerate() {
            self.assign(subject, format!("property-{}", index + 1));
        }
        for subject in properties {
            let id = self.key(&subject).unwrap();
            let owners = self
                .index
                .inverse_iri(&format!("{NS}hasProperty"), &subject)
                .iter()
                .filter_map(|owner| self.key(owner))
                .collect::<Vec<_>>();
            if owners.len() != 1 {
                self.issue("AmbiguousPropertyOwner","Property ownership is absent or multiple; unsupported bindings remain diagnostics",&subject);
            }
            if owners.len() != 1 {
                continue;
            }
            let types = self.index.values(&subject, TYPE)?;
            let observable = types.iter().any(|t| t.ends_with("ObservableProperty"));
            let actuatable = types.iter().any(|t| t.ends_with("ActuatableProperty"));
            let enumeration_kind = self
                .index
                .one(&subject, &format!("{NS}hasEnumerationKind"))
                .map(|v| v.trim_start_matches(NS).to_owned());
            let value = self.index.one(&subject, &format!("{NS}hasValue"));
            let medium = self
                .index
                .one(&subject, &format!("{NS}ofMedium"))
                .and_then(|m| medium_key(&m));
            if enumeration_kind.is_none()
                && (self
                    .index
                    .one(&subject, "http://qudt.org/schema/qudt/hasQuantityKind")
                    .is_none()
                    || self
                        .index
                        .one(&subject, "http://qudt.org/schema/qudt/hasUnit")
                        .or_else(|| self.index.one(&subject, "http://qudt.org/schema/qudt/unit"))
                        .is_none())
            {
                self.issue("UnrepresentedPropertyMetadata","Property lacks quantitative metadata; its assertions remain retained without inventing quantity or unit",&subject);
                continue;
            }
            self.project.properties.push(Property {
                id,
                name: self
                    .index
                    .one(&subject, LABEL)
                    .unwrap_or_else(|| subject.clone()),
                owner: owners
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "unowned-property".into()),
                quantity_kind: self
                    .index
                    .one(&subject, "http://qudt.org/schema/qudt/hasQuantityKind")
                    .unwrap_or_default(),
                unit: self
                    .index
                    .one(&subject, "http://qudt.org/schema/qudt/hasUnit")
                    .or_else(|| self.index.one(&subject, "http://qudt.org/schema/qudt/unit"))
                    .unwrap_or_default(),
                value: if enumeration_kind.is_some() {
                    None
                } else {
                    value.clone()
                },
                enumeration_value: if enumeration_kind.is_some() {
                    value.map(|v| v.trim_start_matches(NS).to_owned())
                } else {
                    None
                },
                enumeration_kind,
                behavior: match (observable, actuatable) {
                    (true, true) => Some("observable-actuatable".into()),
                    (true, false) => Some("observable".into()),
                    (false, true) => Some("actuatable".into()),
                    _ => None,
                },
                aspects: Some(self.index.values(&subject, &format!("{NS}hasAspect"))?),
                of_medium: medium,
                of_substance: self.index.one(&subject, &format!("{NS}ofSubstance")),
                external_references: None,
                setpoint: self
                    .index
                    .one(&subject, &format!("{NS}hasSetpoint"))
                    .and_then(|s| self.key(&s)),
                deadband: self
                    .index
                    .one(&subject, &format!("{NS}hasDeadband"))
                    .and_then(|s| self.key(&s)),
            });
        }
        let sensors = rows(
            self.graph,
            &format!(
                "SELECT DISTINCT ?sensor ?property WHERE {{ ?sensor <{NS}observes> ?property }}"
            ),
        )?;
        for (index, row) in sensors.into_iter().enumerate() {
            let (Some(sensor), Some(property)) = (&row[0], &row[1]) else {
                continue;
            };
            let sensor = term(sensor);
            let property = term(property);
            let (Some(equipment), Some(observes)) = (self.key(&sensor), self.key(&property)) else {
                self.issue(
                    "UnsupportedObservation",
                    "Sensor/property class is not represented by the catalog",
                    &sensor,
                );
                continue;
            };
            let descriptor=rows(self.graph,&format!("SELECT ?binding WHERE {{ ?binding <{APP_NS}sensorEquipment> {} ; <{APP_NS}observedProperty> {} }}",node(&sensor),node(&property)))?.into_iter().find_map(|r|r[0].as_ref().map(term));
            let id = descriptor
                .as_ref()
                .map(|s| self.assign(s, format!("observation-{}", index + 1)))
                .unwrap_or_else(|| format!("observation-{}", index + 1));
            let alias_query = format!(
                "SELECT DISTINCT ?reading WHERE {{ ?reading <{NS}hasInternalReference> {} }}",
                node(&property)
            );
            let aliases = rows(self.graph, &alias_query)?
                .into_iter()
                .filter_map(|row| row[0].as_ref().and_then(|value| self.key(&term(value))))
                .collect::<BTreeSet<_>>();
            if aliases.len() > 1 {
                return Err(vec![diag(
                    "AmbiguousObservationReading",
                    Severity::Error,
                    "Observed Property has multiple reading references".into(),
                    vec![sensor.clone(), property.clone()],
                )]);
            }
            let declared_output = descriptor
                .as_ref()
                .and_then(|s| self.index.one(s, &format!("{APP_NS}outputProperty")))
                .and_then(|s| self.key(&s));
            let standard_output = aliases.into_iter().next();
            if declared_output
                .as_ref()
                .zip(standard_output.as_ref())
                .is_some_and(|(app, standard)| app != standard)
            {
                return Err(vec![diag(
                    "ConflictingObservationFacts",
                    Severity::Error,
                    "Retained reading metadata conflicts with the standard internal reference"
                        .into(),
                    vec![sensor.clone(), property.clone()],
                )]);
            }
            let output = standard_output
                .or(declared_output)
                .unwrap_or_else(|| observes.clone());
            let location = self
                .index
                .one(&sensor, &format!("{NS}hasObservationLocation"))
                .and_then(|s| self.key(&s));
            let reference = self
                .index
                .one(&sensor, &format!("{NS}hasReferenceLocation"))
                .and_then(|s| self.key(&s));
            self.project.sensors.push(Sensor {
                id,
                equipment,
                observes,
                property: output,
                observation_location: location,
                reference_location: reference,
            });
        }
        Ok(())
    }
    pub(super) fn controls(&mut self) -> Result<(), Vec<Diagnostic>> {
        let supported = s223_model::control_catalog()
            .into_iter()
            .map(|class| class.class_iri)
            .collect::<BTreeSet<_>>();
        for (index, subject) in subjects(self.graph, "Function")?.into_iter().enumerate() {
            let id = self.assign(&subject, format!("function-{}", index + 1));
            let (implementation, parameters) = self.authoritative_control(&subject)?;
            if implementation.is_none() {
                self.issue("MissingFunctionImplementation","Function has no executable implementation reference; all its assertions remain retained",&subject);
                continue;
            }
            if !implementation
                .as_ref()
                .is_some_and(|class| supported.contains(class))
            {
                self.issue("UnsupportedFunctionImplementation","Function implementation is not editable; supported equipment remains editable and the Function is retained",&subject);
                continue;
            }
            let mut hosts = self.index.inverse_iri(&format!("{NS}executes"), &subject);
            hosts.extend(self.index.values(&subject, &format!("{APP_NS}hostedBy"))?);
            let mut host = if hosts.len() <= 1 {
                hosts.first().and_then(|host| self.key(host))
            } else {
                // Preserve the existing query profile's tie handling for ambiguous
                // historical host declarations; valid unique hosts need no parser.
                rows(self.graph,&format!("SELECT ?host WHERE {{ {{ ?host <{NS}executes> {} }} UNION {{ {} <{APP_NS}hostedBy> ?host }} }}",node(&subject),node(&subject)))?.into_iter().find_map(|r|r[0].as_ref().and_then(|v|self.key(&term(v))))
            };
            let mut bindings = vec![];
            for binding in self
                .index
                .values(&subject, &format!("{APP_NS}hasBinding"))?
            {
                if let (Some(port), Some(property)) = (
                    self.index.one(&binding, &format!("{APP_NS}portName")),
                    self.index
                        .one(&binding, &format!("{APP_NS}boundProperty"))
                        .and_then(|s| self.key(&s)),
                ) {
                    let key = if port.contains('[') {
                        s223_model::control_instance_name(&port)
                    } else {
                        port.clone()
                    };
                    self.mapping.insert(
                        binding,
                        format!("urn:pid:{}:binding:{id}:{key}", self.project.project.id),
                    );
                    bindings.push(Binding { port, property });
                }
            }
            if bindings.is_empty() {
                bindings = self.standard_bindings(&subject)?;
                self.check_standard_bindings(&subject, &[])?;
            } else {
                self.check_standard_bindings(&subject, &bindings)?;
            }
            if host.is_none() {
                let hosts=rows(self.graph,&format!("SELECT DISTINCT ?host WHERE {{ ?host a <{NS}System>; <{NS}hasProperty> ?property. <{subject}> (<{NS}hasInput>|<{NS}hasOutput>) ?property }}"))?.into_iter().filter_map(|r|r[0].as_ref().and_then(|v|self.key(&term(v)))).collect::<BTreeSet<_>>();
                if hosts.len() == 1 {
                    host = hosts.into_iter().next();
                    self.issue("FunctionHostFromPropertyOwnership","No physical Equipment executes this Function; its unique explicit System-owned interface provides the control grouping",&subject);
                }
            }
            if host.is_none()
                || bindings
                    .iter()
                    .any(|b| !self.project.properties.iter().any(|p| p.id == b.property))
            {
                self.issue("UnrepresentedFunctionContext","Function has unsupported host or Property prerequisites; its RDF remains retained",&subject);
                continue;
            }
            self.project.function_blocks.push(FunctionBlock {
                id,
                equipment: host.unwrap_or_else(|| "unhosted".into()),
                class_iri: implementation
                    .unwrap_or_else(|| "urn:ace:s223-cdl:UnsupportedFunction".into()),
                bindings,
                layout: match (
                    self.index
                        .one(&subject, &format!("{APP_NS}layoutX"))
                        .and_then(|s| s.parse::<f64>().ok()),
                    self.index
                        .one(&subject, &format!("{APP_NS}layoutY"))
                        .and_then(|s| s.parse::<f64>().ok()),
                ) {
                    (Some(x), Some(y)) => Some(Point { x, y }),
                    _ => None,
                },
                parameters,
            });
        }
        Ok(())
    }
}
fn node(resource: &str) -> String {
    if resource.starts_with("_:") {
        resource.into()
    } else {
        format!("<{resource}>")
    }
}
fn medium_key(iri: &str) -> Option<String> {
    Some(
        match iri.strip_prefix(NS)? {
            "Fluid-Air" => "air",
            "Fluid-Water" => "water",
            "Water-ChilledWater" => "chilled-water",
            "Water-HotWater" => "hot-water",
            "Constituent-Electricity" => "electricity",
            "Mix-Fluid" => "mix-fluid",
            _ => return None,
        }
        .into(),
    )
}
