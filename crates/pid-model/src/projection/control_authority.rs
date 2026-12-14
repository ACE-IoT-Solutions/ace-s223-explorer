//! Retained editor descriptors cannot override contradictory standard control facts.
use super::*;
type Parameters = Option<BTreeMap<String, s223_model::ControlValue>>;
fn conflict(message: &str, subject: &str) -> Vec<Diagnostic> {
    vec![diag(
        "ConflictingControlFacts",
        Severity::Error,
        message.into(),
        vec![subject.into()],
    )]
}
impl Reader<'_> {
    pub(super) fn authoritative_control(
        &self,
        subject: &str,
    ) -> Result<(Option<String>, Parameters), Vec<Diagnostic>> {
        let app_classes = self
            .index
            .values(subject, &format!("{APP_NS}implementationClass"))?;
        let app_values = self.index.values(subject, &format!("{APP_NS}parameters"))?;
        if app_classes.len() > 1 || app_values.len() > 1 {
            return Err(conflict(
                "Function editor metadata has multiple implementations or parameter records",
                subject,
            ));
        }
        let app = app_classes.first().cloned();
        let app_parameters: Parameters = app_values
            .first()
            .map(|text| {
                serde_json::from_str(text)
                    .map_err(|_| conflict("Function parameter metadata is not typed JSON", subject))
            })
            .transpose()?;
        let standard = self.standard_implementation(subject)?;
        let standard_parameters = self.standard_parameters(subject)?;
        let Some(class) = standard else {
            if app.is_none() {
                return Ok((None, standard_parameters));
            }
            if standard_parameters.is_some() {
                return Err(conflict(
                    "Structured control parameters require an executable S231 class",
                    subject,
                ));
            }
            // Historical graph exchange predates the structured S231 profile.
            return Ok((app, app_parameters));
        };
        if app.as_deref() == Some(s223_model::SUPPLY_AIR_CONTROL) {
            if class != "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.PID"
                || standard_parameters.as_ref()
                    != Some(&s223_model::legacy_supply_control_parameters())
                || app_parameters.as_ref().is_some_and(|p| !p.is_empty())
            {
                return Err(conflict("Legacy alias does not equal the actual standard PID implementation and compatibility assignments", subject));
            }
            return Ok((app, app_parameters));
        }
        if app.as_ref().is_some_and(|value| value != &class)
            || app_values.first().is_some()
                && app_parameters.as_ref().filter(|p| !p.is_empty()) != standard_parameters.as_ref()
        {
            return Err(conflict(
                "Retained editor implementation or parameters contradict structured S231 facts",
                subject,
            ));
        }
        Ok((
            Some(class),
            if app_values.is_empty() {
                standard_parameters
            } else {
                app_parameters
            },
        ))
    }

    pub(super) fn check_standard_bindings(
        &self,
        subject: &str,
        app: &[Binding],
    ) -> Result<(), Vec<Diagnostic>> {
        let stale = if self.index.has_legacy_bindings {
            rows(self.graph,&format!("SELECT ?binding WHERE {{ ?binding a <http://www.w3.org/1999/02/22-rdf-syntax-ns#Statement>; <http://www.w3.org/1999/02/22-rdf-syntax-ns#subject> <{subject}>; <http://www.w3.org/1999/02/22-rdf-syntax-ns#predicate> ?predicate; <http://www.w3.org/1999/02/22-rdf-syntax-ns#object> ?property; <http://www.w3.org/1999/02/22-rdf-syntax-ns#value> ?port. FILTER(?predicate IN (<{NS}hasInput>,<{NS}hasOutput>)) FILTER NOT EXISTS {{ <{subject}> ?predicate ?property. ?port <http://www.w3.org/1999/02/22-rdf-syntax-ns#value> ?property }} }}"))?
        } else {
            vec![]
        };
        if !stale.is_empty() {
            return Err(conflict("Legacy binding statement contradicts its authoritative Function and connector Property",subject));
        }
        if app.is_empty() || self.standard_implementation(subject)?.is_none() {
            return Ok(());
        }
        let standard = self.standard_bindings(subject)?;
        let pairs = |bindings: &[Binding]| {
            bindings
                .iter()
                .map(|binding| (binding.port.clone(), binding.property.clone()))
                .collect::<BTreeSet<_>>()
        };
        if pairs(app) != pairs(&standard) {
            return Err(conflict(
                "Retained editor bindings contradict structured S231 connector/Property identities",
                subject,
            ));
        }
        Ok(())
    }

    pub(super) fn check_standard_wire_metadata(&self) -> Result<(), Vec<Diagnostic>> {
        let application = rows(self.graph, &format!("SELECT DISTINCT ?from ?output ?to ?input ?signal WHERE {{ ?wire a <{APP_NS}ControlWire>; <{APP_NS}fromFunction> ?from; <{APP_NS}fromPort> ?output; <{APP_NS}toFunction> ?to; <{APP_NS}toPort> ?input; <{APP_NS}boundProperty> ?signal }}"))?;
        if application.is_empty() {
            return Ok(());
        }
        let mut structured = false;
        for row in &application {
            if let Some(from) = row.first().and_then(Option::as_ref) {
                structured |= self.standard_implementation(&term(from))?.is_some();
            }
        }
        if !structured {
            return Ok(());
        } // Historical graph compatibility only.
        let standard = rows(self.graph, "SELECT DISTINCT ?from ?output ?to ?input ?signal WHERE { ?from <http://data.ashrae.org/S231#hasOutput> ?out. ?out <http://data.ashrae.org/S231#label> ?output; <http://data.ashrae.org/S231#isConnectedTo> ?in; <http://www.w3.org/1999/02/22-rdf-syntax-ns#value> ?signal. ?to <http://data.ashrae.org/S231#hasInput> ?in. ?in <http://data.ashrae.org/S231#label> ?input; <http://www.w3.org/1999/02/22-rdf-syntax-ns#value> ?signal }")?;
        let signatures = |data: Vec<Vec<Option<RdfTerm>>>| {
            data.into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|value| value.as_ref().map(term))
                        .collect::<Vec<_>>()
                })
                .collect::<BTreeSet<_>>()
        };
        if signatures(application) != signatures(standard) {
            return Err(conflict("Retained wire metadata contradicts standard connector connections or Property identities", "control graph"));
        }
        Ok(())
    }
}
