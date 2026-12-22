use super::{diag, AparInstance, BTreeMap, BTreeSet, Diagnostic, Signal};
use s223_rdf::{Graph, QueryResults, RdfTerm};
pub(super) fn candidates(
    graph: &Graph,
    pattern: &str,
) -> Result<BTreeSet<String>, Vec<Diagnostic>> {
    let query=format!("PREFIX s223:<{}> PREFIX qudt:<http://qudt.org/schema/qudt/> PREFIX app:<{}> SELECT DISTINCT ?p WHERE {{ {pattern} }}",s223_rdf::S223_NS,pid_model::APP_NS);
    let QueryResults::Solutions(rows) = graph
        .query(&query)
        .map_err(|e| vec![diag("AparGraphQuery", e.to_string(), vec![])])?
    else {
        return Ok(BTreeSet::new());
    };
    let mut out = BTreeSet::new();
    for row in rows {
        let row = row.map_err(|e| vec![diag("AparGraphQuery", e.to_string(), vec![])])?;
        if let Some(RdfTerm::NamedNode(n)) = row.get(0) {
            out.insert(n.as_str().to_owned());
        }
    }
    Ok(out)
}
fn bind(instance: &mut AparInstance, signal: Signal, values: BTreeSet<String>) {
    if values.len() == 1 {
        instance
            .bindings
            .insert(signal, values.into_iter().next().unwrap());
    } else {
        instance.diagnostics.push(diag(
            if values.is_empty() {
                "AparMissingSignal"
            } else {
                "AparAmbiguousSignal"
            },
            format!(
                "{signal:?}: expected one semantic property; found {}",
                values.len()
            ),
            vec![instance.handler_id.clone(), instance.location_id.clone()],
        ));
    }
}
/// Discover each actual downstream fan supply measurement, with no sourceProject dependency.
/// Missing graph signals stay explicit rather than being inferred as zero commands.
pub fn generate_apar(graph: &Graph) -> Result<Vec<AparInstance>, Vec<Diagnostic>> {
    let graph = graph
        .application_union()
        .map_err(|e| vec![diag("AparGraph", e.to_string(), vec![])])?;
    // SELECT * variable order is not a semantic contract; use explicit projection here.
    let pattern = r"?coil a s223:Coil; s223:hasConnectionPoint ?coilOut.
      ?coilOut a s223:OutletConnectionPoint; s223:hasMedium s223:Fluid-Air.
      ?connection s223:connectsAt ?coilOut,?fanIn.
      ?fan a s223:Fan; s223:hasConnectionPoint ?fanIn,?fanOut.
      ?fanIn a s223:InletConnectionPoint. ?fanOut a s223:OutletConnectionPoint; s223:mapsTo* ?boundary.
      ?boundary s223:hasRole s223:Role-Supply.
      FILTER NOT EXISTS {?boundary s223:mapsTo+ ?outer. ?outer s223:hasRole s223:Role-Supply}
      OPTIONAL {?sensor s223:observes ?property; s223:hasObservationLocation ?observed.
        ?property qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>.
        ?fanOut s223:mapsTo* ?observed.}
      BIND(COALESCE(?observed,?boundary) AS ?location)
      { ?handler a s223:AirHandlingUnit; s223:contains+ ?fan,?coil } UNION
      { ?handler a s223:System; s223:hasMember+ ?fan,?coil.
        FILTER NOT EXISTS {?handler app:projectRoot true}
        FILTER NOT EXISTS {?handler s223:hasMember+ ?physical. ?physical a s223:AirHandlingUnit; s223:contains+ ?fan,?coil}
        FILTER NOT EXISTS {?handler s223:hasMember+ ?nested. ?nested a s223:System; s223:hasMember+ ?fan,?coil}
      }";
    let query=format!("PREFIX s223:<{}> PREFIX qudt:<http://qudt.org/schema/qudt/> PREFIX app:<{}> SELECT DISTINCT ?handler ?location ?property ?fan ?coil WHERE {{ {pattern} }} ORDER BY ?handler ?location ?property",s223_rdf::S223_NS,pid_model::APP_NS);
    let QueryResults::Solutions(rows) = graph
        .query(&query)
        .map_err(|e| vec![diag("AparGraphQuery", e.to_string(), vec![])])?
    else {
        return Ok(vec![]);
    };
    let mut instances = Vec::new();
    for row in rows {
        let row = row.map_err(|e| vec![diag("AparGraphQuery", e.to_string(), vec![])])?;
        let values = (0..5)
            .map(|i| match row.get(i) {
                Some(RdfTerm::NamedNode(n)) => n.as_str().to_owned(),
                _ => String::new(),
            })
            .collect::<Vec<_>>();
        if [0, 1, 3, 4].iter().any(|index| values[*index].is_empty()) {
            continue;
        }
        let (handler, location, supply, fan, coil) =
            (&values[0], &values[1], &values[2], &values[3], &values[4]);
        let mut instance = AparInstance {
            uses_runtime_parameters: false,
            parameter_bindings: BTreeMap::new(),
            model_values: BTreeMap::new(),
            id: format!("apar:{handler}:{location}:{supply}"),
            handler_id: handler.clone(),
            location_id: location.clone(),
            bindings: BTreeMap::new(),
            diagnostics: vec![],
        };
        bind(
            &mut instance,
            Signal::Supply,
            if supply.is_empty() {
                BTreeSet::new()
            } else {
                BTreeSet::from([supply.clone()])
            },
        );
        let member = format!("<{handler}> (s223:contains|s223:hasMember)+ ?owner.");
        let observation="?sensor s223:observes ?p; s223:hasObservationLocation ?cp. ?p qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/Temperature>. ?owner s223:hasConnectionPoint ?cp.";
        for (signal, role) in [
            (Signal::Outdoor, "Role-OutdoorAirIntake"),
            (Signal::Return, "Role-Return"),
        ] {
            bind(&mut instance,signal,candidates(&graph,&format!("{{SELECT DISTINCT ?p WHERE {{ {observation} {{ {member} }} UNION {{ BIND(<{handler}> AS ?owner) }} ?cp (s223:mapsTo|^s223:mapsTo)* ?classified. ?classified s223:hasRole s223:{role}. }} }}"))?);
        }
        bind(&mut instance,Signal::Mixed,candidates(&graph,&format!("{{SELECT DISTINCT ?p WHERE {{ {member} {observation} ?owner a s223:Junction. ?cp a s223:OutletConnectionPoint. ?owner s223:hasConnectionPoint ?oa,?ra. ?oa a s223:InletConnectionPoint. ?ra a s223:InletConnectionPoint. FILTER(?oa != ?ra) }} }}"))?);
        if supply.is_empty() {
            bind(&mut instance, Signal::Setpoint, BTreeSet::new());
        } else {
            bind(
                &mut instance,
                Signal::Setpoint,
                candidates(
                    &graph,
                    &format!("{{SELECT DISTINCT ?p WHERE {{ <{supply}> s223:hasSetpoint ?p }} }}"),
                )?,
            );
        }
        bind(&mut instance,Signal::Fan,candidates(&graph,&format!("{{SELECT DISTINCT ?p WHERE {{ <{fan}> s223:hasProperty ?p. ?p s223:hasAspect s223:Aspect-OperatingStatus }} }}"))?);
        bind(&mut instance,Signal::Occupied,candidates(&graph,&format!("{{SELECT DISTINCT ?p WHERE {{ <{handler}> s223:hasProperty ?p. ?p s223:hasEnumerationKind s223:Occupancy-Occupied }} }}"))?);
        let mut cooling = BTreeSet::new();
        cooling.extend(candidates(&graph,&format!("{{SELECT DISTINCT ?p WHERE {{ <{coil}> a s223:CoolingCoil. {{ <{coil}> s223:actuatedByProperty ?p }} UNION {{ ?actuator a s223:Actuator; s223:actuates <{coil}>; s223:hasProperty ?p }} ?p a s223:QuantifiableActuatableProperty; qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/DimensionlessRatio>. }} }}"))?);
        cooling.extend(super::actuation::coil_commands(
            &graph,
            handler,
            fan,
            "CoolingCoil",
        )?);
        bind(&mut instance, Signal::Cooling, cooling);

        for (signal, class) in [(Signal::Heating, "HeatingCoil"), (Signal::Damper, "Damper")] {
            let location = if signal == Signal::Damper {
                "?target s223:hasConnectionPoint ?port. ?port s223:hasRole s223:Role-OutdoorAirIntake."
            } else {
                ""
            };
            let mut commands=candidates(&graph,&format!("{{SELECT DISTINCT ?p WHERE {{ {member} ?owner a s223:Actuator; s223:actuates ?target; s223:hasProperty ?p. ?target a s223:{class}; s223:connectedTo+ <{fan}>. ?p a s223:QuantifiableActuatableProperty; qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/DimensionlessRatio>. {location} }} }}"))?;
            commands.extend(if signal == Signal::Heating {
                super::actuation::coil_commands(&graph, handler, fan, class)?
            } else {
                super::actuation::damper_commands(&graph, handler)?
            });
            bind(&mut instance, signal, commands);
        }
        for key in [
            "minimumOutdoorFraction",
            "minimumDamperPosition",
            "coolingChangeoverC",
        ] {
            match pid_model::model_design_value(
                &graph,
                Some(handler),
                &format!("urn:ace:s223-context:{key}"),
            ) {
                Ok(Some(value)) => {
                    instance.model_values.insert(key.into(), value);
                }
                Ok(None) => {}
                Err(mut errors) => instance.diagnostics.append(&mut errors),
            }
        }
        super::targets::bind(&graph, &mut instance)?;
        instances.push(instance);
    }
    Ok(instances)
}
