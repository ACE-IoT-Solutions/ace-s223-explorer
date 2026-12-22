//! Reuse the APAR physical point binding, extending it with pressure/fan/coil roles.
use super::{diag, BTreeMap, Instance};
use s223_rdf::{Graph, QueryResults, RdfTerm};
fn candidates(graph: &Graph, pattern: &str) -> Vec<String> {
    let query=format!("PREFIX s223:<{}> PREFIX qudt:<http://qudt.org/schema/qudt/> SELECT DISTINCT ?p WHERE {{ {pattern} }}",s223_rdf::S223_NS);
    let Ok(QueryResults::Solutions(rows)) = graph.query(&query) else {
        return vec![];
    };
    rows.filter_map(Result::ok)
        .filter_map(|row| match row.get(0) {
            Some(RdfTerm::NamedNode(n)) => Some(n.as_str().to_owned()),
            _ => None,
        })
        .collect()
}
fn bind(instance: &mut Instance, role: &str, values: Vec<String>) {
    let values: std::collections::BTreeSet<_> = values.into_iter().collect();
    if values.len() == 1 {
        instance
            .bindings
            .insert(role.into(), values.into_iter().next().unwrap());
    } else {
        instance.diagnostics.push(diag(
            "Guideline36PointBinding",
            format!(
                "{role}: {}",
                if values.is_empty() {
                    "required point absent"
                } else {
                    "ambiguous points; choose one observation location"
                }
            ),
            vec![instance.handler_id.clone()],
        ));
    }
}
pub(super) fn generate(graph: &Graph) -> Result<Vec<Instance>, Vec<pid_model::Diagnostic>> {
    let projection = pid_model::project_graph(graph, None)?;
    let instances = projected(&projection)?;
    let mut value = serde_json::to_value(instances).expect("typed instances serialize");
    projection.restore_json(&mut value);
    serde_json::from_value(value)
        .map_err(|e| vec![diag("Guideline36Binding", e.to_string(), vec![])])
}
pub(super) fn projected(
    projection: &pid_model::GraphProjection,
) -> Result<Vec<Instance>, Vec<pid_model::Diagnostic>> {
    let graph = projection
        .graph
        .application_union()
        .map_err(|e| vec![diag("Guideline36Graph", e.to_string(), vec![])])?;
    let apar = crate::generate_apar(&graph)?;
    let mut instances = vec![];
    for original in apar {
        let mut instance = Instance {
            id: format!("{}:guideline36-afdd", original.handler_id),
            handler_id: original.handler_id.clone(),
            bindings: BTreeMap::new(),
            model_values: BTreeMap::new(),
            configuration: "commonOutdoorDamper".into(),
            diagnostics: vec![],
        };
        for (signal, iri) in &original.bindings {
            let role = serde_json::to_value(signal)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned();
            instance.bindings.insert(role, iri.clone());
        }
        for (key, value) in original.model_values {
            instance.model_values.insert(key, value.value);
        }
        let scope = format!(
            "<{}> (s223:contains|s223:hasMember)* ?owner.",
            instance.handler_id
        );
        let observation="?sensor s223:observes ?p; s223:hasObservationLocation ?cp. ?p qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.";
        bind(&mut instance,"ductPressure",candidates(&graph,&format!("?sensor s223:observes ?p; s223:hasObservationLocation ?cp. ?p qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/Pressure>. ?cp (s223:mapsTo|^s223:mapsTo)* <{}>.",original.location_id)));
        bind(&mut instance,"fanSpeed",candidates(&graph,&format!("{scope} ?owner a s223:Fan. {{?owner s223:actuatedByProperty ?p}} UNION {{?actuator s223:actuates ?owner; s223:hasProperty ?p}} ?p a s223:QuantifiableActuatableProperty; qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/DimensionlessRatio>.")));
        let mut pressure_setpoints = if let Some(pressure) = instance.bindings.get("ductPressure") {
            candidates(&graph, &format!("<{pressure}> s223:hasSetpoint ?p."))
        } else {
            vec![]
        };
        if pressure_setpoints.is_empty() {
            let projected = &projection;
            for source in projected
                .document
                .generated_controls
                .iter()
                .flatten()
                .filter(|source| source.owner == projection.restore_text(&instance.handler_id))
            {
                if let Some(iri) = source
                    .output_properties
                    .get("ahu-controller.ductStaticPressureSetpoint")
                    .or_else(|| {
                        source
                            .output_properties
                            .get("supply-fan.ductStaticPressureSetpoint")
                    })
                {
                    pressure_setpoints.push(iri.clone());
                }
            }
        }
        bind(&mut instance, "ductPressureSetpoint", pressure_setpoints);
        // Runtime thresholds are explicit producer-backed associations. They
        // remain distinct from literal commissioned design values.
        for (role, key) in [
            (
                "minimumDamperPosition",
                "ahu-controller.minimumOutdoorDamperPosition",
            ),
            (
                "minimumOutdoorAirflow",
                "ahu-controller.minimumOutdoorAirflow",
            ),
            ("supplyAirflow", "ahu-controller.supplyAirflow"),
        ] {
            let values=candidates(&graph,&format!("?p <urn:ace:s223-portal:runtimeParameterOwner> <{}>; <urn:ace:s223-portal:runtimeParameterFor> {key:?}",instance.handler_id));
            if !values.is_empty() {
                bind(&mut instance, role, values);
            }
        }
        // G36 ModeDelay tracks served zone-group modes, independently of AHU
        // operating-state valve/damper changes. Source connector associations
        // identify actual model mode Properties; no display names are inspected.
        // Attached source inputs prove which actual schedule/mode signal drives
        // each served terminal group. A mode signal is not a designer constant:
        // its samples come from the ordinary executed model Function path.
        for source in projection.document.generated_controls.iter().flatten() {
            if source.suspended == Some(true) {
                continue;
            }
            let handler = projection.restore_text(&instance.handler_id);
            let source_owner = projection.model_id(&source.owner);
            let owner = pid_model::resource_iri(&projection.document, &source_owner);
            if source.owner != handler
                && !crate::apar::airflow::reaches(&graph, &instance.handler_id, &owner)
                    .unwrap_or(false)
            {
                continue;
            }
            for (port, iri) in &source.input_properties {
                if !port.ends_with(".uOpeMod") && !port.ends_with(".uAhuOpeMod") {
                    continue;
                }
                let id = projection.model_id(iri);
                if let Some(property) = projection.document.properties.iter().find(|p| p.id == id) {
                    let iri = projection.source_iri(&property.id);
                    instance
                        .bindings
                        .insert(format!("zoneGroupMode:{iri}"), iri);
                }
            }
        }
        for binding in projection
            .document
            .design_values
            .iter()
            .flatten()
            .filter(|binding| {
                binding.keys.iter().any(|key| {
                    key.starts_with(
                        "http://data.ashrae.org/S231#Buildings.Controls.OBC.ASHRAE.G36.",
                    ) && key.ends_with("#uOpeMod")
                })
            })
        {
            if let Some(property) = projection
                .document
                .properties
                .iter()
                .find(|property| property.id == binding.property)
            {
                let owner = pid_model::resource_iri(&projection.document, &property.owner);
                if owner != instance.handler_id
                    && !crate::apar::airflow::reaches(&graph, &instance.handler_id, &owner)
                        .unwrap_or(false)
                {
                    continue;
                }
                let role = format!("zoneGroupMode:{}", projection.source_iri(&property.id));
                instance
                    .bindings
                    .insert(role.clone(), projection.source_iri(&property.id));
                if let Some(number) = property
                    .value
                    .as_ref()
                    .and_then(|value| value.parse::<f64>().ok())
                    .filter(|value| value.is_finite() && value.fract() == 0.)
                {
                    instance.model_values.insert(role, number);
                }
            }
        }
        if !instance
            .bindings
            .keys()
            .any(|role| role.starts_with("zoneGroupMode:"))
        {
            instance.diagnostics.push(diag("Guideline36ZoneGroupMode","Bind the operating mode of each served zone group for ModeDelay; AHU valve/damper operating state is a different signal".into(),vec![instance.handler_id.clone()]));
        }
        for (class, entering, leaving, command) in [
            (
                "CoolingCoil",
                "coolingEntering",
                "coolingLeaving",
                "cooling",
            ),
            (
                "HeatingCoil",
                "heatingEntering",
                "heatingLeaving",
                "heating",
            ),
        ] {
            // Absence of a coil proves zero command; a present coil with missing
            // actuation data remains missing evidence.
            let coils = candidates(
                &graph,
                &format!("{scope} ?owner a s223:{class}. BIND(?owner AS ?p)"),
            );
            instance.model_values.insert(
                format!("{command}CoilPresent"),
                if coils.is_empty() { 0. } else { 1. },
            );
            if coils.is_empty() {
                instance.model_values.insert(command.into(), 0.);
                continue;
            }
            for (role, direction) in [
                (entering, "InletConnectionPoint"),
                (leaving, "OutletConnectionPoint"),
            ] {
                bind(&mut instance,role,candidates(&graph,&format!("{scope} ?owner a s223:{class}; s223:hasConnectionPoint ?port. ?port a s223:{direction}; s223:hasMedium s223:Fluid-Air. {observation} ?cp (s223:mapsTo|^s223:mapsTo)* ?port.")));
            }
        }
        // Returning fan and separate minimum-air configurations require their
        // own state table; do not apply the common-damper table to them.
        let return_fans=candidates(&graph,&format!("{scope} ?owner a s223:Fan; s223:hasConnectionPoint ?cp. ?cp (s223:mapsTo|^s223:mapsTo)* ?classified. ?classified s223:hasRole s223:Role-Return. BIND(?owner AS ?p)"));
        if !return_fans.is_empty() {
            instance.configuration = "returnFanRequiresReturnDamperBinding".into();
        }
        let outdoor_dampers=candidates(&graph,&format!("{scope} ?owner a s223:Damper; s223:hasConnectionPoint ?cp. ?cp (s223:mapsTo|^s223:mapsTo)* ?classified. ?classified s223:hasRole s223:Role-OutdoorAirIntake. BIND(?owner AS ?p)"));
        if outdoor_dampers.len() > 1 {
            instance.configuration = "separateMinimumDamperRequiresPrimaryBinding".into();
        }
        if instance.configuration != "commonOutdoorDamper" {
            instance.diagnostics.push(diag("Guideline36AfddConfiguration",format!("{}: identify the appropriate return/economizer damper command before applying its distinct operating-state table",instance.configuration),vec![instance.handler_id.clone()]));
        }
        instances.push(instance);
    }
    Ok(instances)
}
