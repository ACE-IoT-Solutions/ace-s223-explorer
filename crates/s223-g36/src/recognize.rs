//! Recognise actual connected equipment, with graph facts rather than template names.
use crate::{query::*, G36Configuration, G36Inspection, ModelFact, ServedZone, StructuralOptions};
use s223_rdf::Graph;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
fn reach(
    edges: &BTreeMap<String, BTreeSet<String>>,
    start: &str,
    stops: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut pending = VecDeque::from([start.to_owned()]);
    while let Some(node) = pending.pop_front() {
        if seen.insert(node.clone()) && !stops.contains(&node) {
            pending.extend(edges.get(&node).into_iter().flatten().cloned());
        }
    }
    seen
}
fn topology(graph: &Graph) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let pattern="?from s223:hasConnectionPoint ?out. ?out a s223:OutletConnectionPoint; s223:hasMedium s223:Fluid-Air; s223:mapsTo* ?source. ?to s223:hasConnectionPoint ?in. ?in a s223:InletConnectionPoint; s223:hasMedium s223:Fluid-Air; s223:mapsTo* ?destination. ?connection s223:connectsAt ?source,?destination. FILTER(?from!=?to)";
    let mut edges = BTreeMap::<String, BTreeSet<String>>::new();
    for row in rows(graph, "?from ?to", pattern)? {
        if row.len() == 2 {
            edges
                .entry(row[0].clone())
                .or_default()
                .insert(row[1].clone());
        }
    }
    Ok(edges)
}
fn fact(graph: &Graph, iri: &str, reason: &str) -> ModelFact {
    ModelFact {
        iri: iri.into(),
        label: label(graph, iri),
        reason: reason.into(),
    }
}
fn fan_role(graph: &Graph, owner: &str, role: &str) -> Result<bool, String> {
    Ok(!ids(graph,&format!("<{owner}> (s223:contains|s223:hasMember)+ ?item. ?item a s223:Fan; s223:hasConnectionPoint ?cp. ?cp s223:hasRole s223:{role}"))?.is_empty())
}
/// Identify supported source configurations and their actual semantic prerequisites.
/// Missing or ambiguous points remain explicit; no class is selected by an editor template or a label.
pub fn recognize_graph(graph: &Graph) -> Result<G36Inspection, String> {
    let graph = graph.application_union().map_err(|e| e.to_string())?;
    // Use only the pinned class closure when inspecting asserted project RDF as well as inferred RDF.
    for row in rows(&graph, "?subject ?class", "?subject a ?class")? {
        if row.len() == 2 {
            if let Some(class) = row[1].strip_prefix(s223_rdf::S223_NS) {
                for ancestor in s223_model::class_ancestors(class) {
                    graph
                        .add_iri(
                            &row[0],
                            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                            &format!("{}{}", s223_rdf::S223_NS, ancestor),
                        )
                        .map_err(|e| e.to_string())?;
                }
            }
        }
    }
    let graph = &graph;
    let edges = topology(graph)?;
    let terminals = ids(graph, "?item a s223:SingleDuctTerminal")?;
    let spaces = ids(graph, "?item a s223:DomainSpace")?
        .into_iter()
        .collect::<BTreeSet<_>>();
    let owners=ids(graph,"{?item a s223:AirHandlingUnit} UNION {?item a s223:System. FILTER NOT EXISTS {?item <urn:ace:s223-portal:projectRoot> true} FILTER NOT EXISTS {?item s223:hasMember+ ?ahu. ?ahu a s223:AirHandlingUnit}}")?;
    let mut routes = Vec::new();
    let mut handler_routes = BTreeMap::<String, Vec<ServedZone>>::new();
    for owner in &owners {
        let mut served = reach(&edges, owner, &spaces);
        for fan in descendants(graph, owner, "Fan")? {
            served.extend(reach(&edges, &fan, &spaces));
        }
        for terminal in terminals.iter().filter(|t| served.contains(*t)) {
            for zone in reach(&edges, terminal, &spaces).intersection(&spaces) {
                let route = ServedZone {
                    connection_iris: crate::request_paths::connections(
                        graph, owner, terminal, zone, &spaces,
                    )?,
                    zone_iri: zone.clone(),
                    terminal_iri: terminal.clone(),
                    handler_iri: owner.clone(),
                    request_properties: request_properties(graph, terminal)?,
                };
                routes.push(route.clone());
                handler_routes.entry(owner.clone()).or_default().push(route);
            }
        }
    }
    let mut configurations = Vec::new();
    for terminal in &terminals {
        let coils = descendants(graph, terminal, "HeatingCoil")?;
        let fans = descendants(graph, terminal, "Fan")?;
        let dampers = descendants(graph, terminal, "Damper")?;
        let mut reasons = Vec::new();
        if coils.is_empty() {
            reasons.push("Needs a contained reheat coil for the imported VAV reheat sequence; authored control remains available for cooling-only terminals".into());
        }
        if dampers.len() != 1 {
            reasons.push(format!(
                "Needs one contained air damper; found {}",
                dampers.len()
            ));
        }
        if !fans.is_empty() {
            reasons.push("Fan-powered terminal needs its corresponding source sequence; plain VAV reheat is not substituted".into());
        }
        let mut facts = vec![fact(graph, terminal, "Actual SingleDuctTerminal equipment")];
        facts.extend(coils.iter().map(|id| {
            fact(
                graph,
                id,
                "Contained heating coil selects reheat configuration",
            )
        }));
        facts.extend(
            dampers
                .iter()
                .map(|id| fact(graph, id, "Contained air damper controls terminal airflow")),
        );
        let served_zones: Vec<_> = routes
            .iter()
            .filter(|r| r.terminal_iri == *terminal)
            .cloned()
            .collect();
        if served_zones.len() != 1 {
            reasons.push(format!("The imported terminal controller requires one uniquely served DomainSpace and AHU path; found {}. Supply an explicit zone aggregation sequence for multi-space terminals.",served_zones.len()));
        }
        facts.extend(served_zones.iter().map(|r| {
            fact(
                graph,
                &r.zone_iri,
                "DomainSpace served through the terminal's air connections",
            )
        }));
        let kind = if coils.is_empty() {
            "vav-cooling-only"
        } else if !fans.is_empty() {
            "fan-powered-reheat"
        } else {
            "vav-reheat"
        };
        configurations.push(G36Configuration {
            id: terminal.clone(),
            label: label(graph, terminal),
            kind: kind.into(),
            facts,
            options: StructuralOptions {
                heating_coil: !coils.is_empty(),
                fan_powered: !fans.is_empty(),
                ..Default::default()
            },
            required_points: Vec::new(),
            design_values: Vec::new(),
            sequence_ids: if kind == "vav-reheat" {
                vec!["vav-reheat".into()]
            } else {
                vec![]
            },
            served_zones,
            reasons,
        });
    }
    for owner in owners {
        let fans = descendants(graph, &owner, "Fan")?;
        let heating = descendants(graph, &owner, "HeatingCoil")?;
        let cooling = descendants(graph, &owner, "CoolingCoil")?;
        let served_zones = handler_routes.remove(&owner).unwrap_or_default();
        let mut reasons = Vec::new();
        if fans.is_empty() {
            reasons.push("Needs a supply fan in the equipment or logical System".into());
        }
        let zone_count = served_zones
            .iter()
            .map(|r| &r.zone_iri)
            .collect::<BTreeSet<_>>()
            .len();
        let single_zone = zone_count == 1;
        if single_zone {
            reasons.push("Single-zone VAV AHU recognised from one served DomainSpace. The imported MultiZone.VAV.Controller is not substituted; this configuration needs the corresponding SingleZone.VAV source sequence.".into());
        } else if zone_count == 0 {
            reasons.push("Multi-zone VAV AHU sequence needs at least two served DomainSpaces connected through VAV terminals".into());
        }
        let mut facts = vec![fact(
            graph,
            &owner,
            "Actual air-handling Equipment or logical System",
        )];
        facts.extend(
            fans.iter()
                .map(|id| fact(graph, id, "Contained/member fan on the air path")),
        );
        facts.extend(
            heating
                .iter()
                .map(|id| fact(graph, id, "Heating coil present in the air handler")),
        );
        facts.extend(
            cooling
                .iter()
                .map(|id| fact(graph, id, "Cooling coil present in the air handler")),
        );
        let options=StructuralOptions{heating_coil:!heating.is_empty(),return_fan:fan_role(graph,&owner,"Role-Return")?,relief_fan:fan_role(graph,&owner,"Role-Relief")?,separate_minimum_outdoor_damper:ids(graph,&format!("<{owner}> (s223:contains|s223:hasMember)+ ?item. ?item a s223:Damper; s223:hasConnectionPoint ?cp. ?cp s223:mapsTo* ?boundary. ?boundary s223:hasRole s223:Role-OutdoorAirIntake")).unwrap_or_default().len()>1,fan_powered:false};
        if options.return_fan || options.relief_fan || options.separate_minimum_outdoor_damper {
            reasons.push("This imported AHU configuration uses a shared outdoor damper and passive relief. Return/relief fan or dedicated minimum-air variants need their corresponding source specialization.".into());
        }
        configurations.push(G36Configuration {
            id: owner.clone(),
            label: label(graph, &owner),
            kind: if single_zone {
                "single-zone-vav-ahu"
            } else {
                "multi-zone-vav-ahu"
            }
            .into(),
            facts,
            options,
            required_points: Vec::new(),
            design_values: Vec::new(),
            sequence_ids: if single_zone {
                vec![]
            } else {
                vec!["ahu-controller".into()]
            },
            served_zones,
            reasons,
        });
    }
    for configuration in &mut configurations {
        crate::requirements::populate(graph, configuration)?;
    }
    let mut inspection = G36Inspection {
        sequence_diagrams: configurations
            .iter()
            .flat_map(|c| c.sequence_ids.iter().cloned())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|s| crate::diagrams::source_diagrams(&s))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect(),
        analytics_channels: Vec::new(),
        source: serde_json::from_str(include_str!("../../../data/g36/source-pin.json"))
            .map_err(|e| e.to_string())?,
        configurations,
    };
    let records = ids(
        graph,
        "?record <urn:ace:s223-portal:generatedControlRecord> ?item",
    )?
    .into_iter()
    .filter_map(|record| serde_json::from_str::<pid_model::GeneratedControlSource>(&record).ok())
    .collect::<Vec<_>>();
    crate::requests::expose_records(&records, &mut inspection);
    Ok(inspection)
}

fn request_properties(graph: &Graph, terminal: &str) -> Result<BTreeMap<String, String>, String> {
    let mut output = BTreeMap::new();
    for record in ids(graph,&format!("?record <urn:ace:s223-portal:generatedControlFor> <{terminal}>; <urn:ace:s223-portal:generatedControlRecord> ?item"))?{
        if let Ok(source)=serde_json::from_str::<pid_model::GeneratedControlSource>(&record){
            for (key,value) in source.output_properties{if key.ends_with(".yZonTemResReq"){output.insert("temperature".into(),value);}else if key.ends_with(".yZonPreResReq"){output.insert("pressure".into(),value);}}
        }
    }
    Ok(output)
}
