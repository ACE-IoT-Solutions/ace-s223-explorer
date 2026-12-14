//! Bind actual source connector requirements by role, aspect and observation location.
use crate::{query::*, DesignValue, G36Configuration, RequiredPoint};
use s223_rdf::Graph;
use std::collections::BTreeMap;
const APP: &str = "urn:ace:s223-portal:";
fn at(
    graph: &Graph,
    owner: &str,
    kind: &str,
    outlet: bool,
    role: Option<&str>,
) -> Result<Vec<String>, String> {
    let direction = if outlet {
        "?boundary a s223:OutletConnectionPoint."
    } else {
        ""
    };
    let role = role
        .map(|role| format!("?boundary s223:hasRole s223:{role}."))
        .unwrap_or_default();
    ids(graph,&format!("<{owner}> s223:hasConnectionPoint ?boundary. {direction} {role} ?sensor s223:observes ?item; s223:hasObservationLocation ?location. ?location s223:mapsTo* ?boundary. ?item qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/{kind}>"))
}
fn located(graph: &Graph, location: &str, kind: &str) -> Result<Vec<String>, String> {
    ids(graph,&format!("?sensor s223:observes ?item; s223:hasObservationLocation <{location}>. ?item qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/{kind}>"))
}
fn aspect(graph: &Graph, owner: &str, name: &str) -> Result<Vec<String>, String> {
    ids(
        graph,
        &format!("<{owner}> s223:hasProperty ?item. ?item s223:hasAspect s223:{name}"),
    )
}
fn actuated(
    graph: &Graph,
    owner: &str,
    class: &str,
    quantity: Option<&str>,
) -> Result<Vec<String>, String> {
    let q = quantity
        .map(|q| format!("?item qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/{q}>."))
        .unwrap_or_default();
    ids(graph,&format!("<{owner}> s223:contains* ?equipment. ?equipment a s223:{class}; s223:hasProperty ?item. ?item a ?propertyClass. VALUES ?propertyClass {{ s223:ActuatableProperty s223:QuantifiableActuatableProperty s223:EnumeratedActuatableProperty }} {q}"))
}
// Keep this aligned with binding() cases that actually query Sensor observations.
// Fan operating proof and generic parameterFor associations are Property repairs.
pub(super) fn observation_requirement(port: &str) -> bool {
    matches!(
        port,
        "TZon"
            | "TDis"
            | "VDis_flow"
            | "TSup"
            | "TAirSup"
            | "TAirRet"
            | "TAirMix"
            | "TOut"
            | "dpDuc"
            | "VAirOut_flow"
            | "u1Occ"
            | "ppmCO2"
    )
}
fn serving_handler<'a>(c: &'a G36Configuration) -> &'a str {
    c.served_zones
        .first()
        .map(|r| r.handler_iri.as_str())
        .unwrap_or(&c.id)
}
fn binding(
    graph: &Graph,
    c: &G36Configuration,
    port: &str,
) -> Result<(Vec<String>, String, String), String> {
    let owner = c.id.as_str();
    let handler = serving_handler(c);
    let zone = c
        .served_zones
        .first()
        .map(|r| r.zone_iri.as_str())
        .unwrap_or(owner);
    let (values,location,need)=match port{
        "TZon"=>(located(graph,zone,"Temperature")?,zone,"zone air temperature sensor in the served DomainSpace"),
        "TCooSet"|"THeaSet"=>{
            let measured=located(graph,zone,"Temperature")?;
            let role=if port=="TCooSet"{"Role-Cooling"}else{"Role-Heating"};
            let mut values=Vec::new();for m in measured{values.extend(ids(graph,&format!("<{m}> s223:hasSetpoint ?item. ?item s223:hasAspect s223:{role}"))?);}
            (values,zone,if port=="TCooSet"{"cooling zone temperature setpoint linked to the measured temperature"}else{"heating zone temperature setpoint linked to the measured temperature"})
        }
        "TDis"=>(at(graph,owner,"Temperature",true,None)?,owner,"discharge air temperature sensor at the terminal outlet"),
        "VDis_flow"=>(at(graph,owner,"VolumeFlowRate",true,None)?,owner,"airflow sensor at the terminal discharge outlet"),
        "TSup"|"TAirSup"=>(at(graph,handler,"Temperature",true,Some("Role-Supply"))?,handler,"supply air temperature sensor at the serving AHU supply outlet"),
        "TSupSet"|"TAirSupSet"=>{let mut values=Vec::new();for m in at(graph,handler,"Temperature",true,Some("Role-Supply"))?{values.extend(ids(graph,&format!("<{m}> s223:hasSetpoint ?item"))?);} (values,handler,"supply air temperature setpoint linked to the serving AHU measurement")},
        "TAirRet"=>(at(graph,owner,"Temperature",false,Some("Role-Return"))?,owner,"return air temperature observation"),
        "TAirMix"=>(crate::bindings_ahu::mixed_temperature(graph,owner)?,owner,"mixed air temperature observation at the actual mixing junction"),
        "VAirOut_flow"=>(at(graph,owner,"VolumeFlowRate",false,Some("Role-OutdoorAirIntake"))?,owner,"outdoor intake airflow observation"),
        "yCooCoi"=>(crate::bindings_ahu::coil_command(graph,owner,"CoolingCoil")?,owner,"cooling coil valve command on its actual water connection"),
        "yHeaCoi"=>(crate::bindings_ahu::coil_command(graph,owner,"HeatingCoil")?,owner,"heating coil valve command on its actual water connection"),
        "yOutDam"=>(crate::bindings_ahu::damper_command(graph,owner,"Role-OutdoorAirIntake")?,owner,"outdoor air damper command"),
        "yRetDam"=>(crate::bindings_ahu::damper_command(graph,owner,"Role-Return")?,owner,"return air damper command"),
        "TOut"=>(at(graph,owner,"Temperature",false,Some("Role-OutdoorAirIntake"))?,owner,"outdoor air temperature sensor at the AHU outdoor intake"),
        "dpDuc"=>(at(graph,owner,"Pressure",true,Some("Role-Supply"))?,owner,"duct static pressure sensor at the supply fan outlet"),
        "u1SupFan"|"u1Fan"=>{
            let values=ids(graph,&format!("<{handler}> (s223:contains|s223:hasMember)+ ?fan. ?fan a s223:Fan; s223:hasProperty ?item; s223:hasConnectionPoint ?cp. ?cp a s223:OutletConnectionPoint; s223:mapsTo* ?boundary. ?boundary s223:hasRole s223:Role-Supply. ?item a ?propertyClass; s223:hasAspect s223:Aspect-OperatingStatus. VALUES ?propertyClass {{ s223:ObservableProperty s223:QuantifiableObservableProperty s223:EnumeratedObservableProperty }}"))?;
            (values,handler,"supply fan operating-status proof")
        }
        "uOpeMod"|"uAhuOpeMod"=>{
            let mut values=aspect(graph,owner,"Aspect-OperatingMode")?;
            if values.is_empty() { values=aspect(graph,handler,"Aspect-OperatingMode")?; }
            (values,handler,"shared operating-mode Property produced by the serving system's schedule or mode sequence")
        },
        "u1HotPla"=>(crate::bindings_ahu::hot_plant_status(graph,owner)?,owner,"operating-status proof on the connected hot-water plant pump"),
        "u1Win"=>{let key=sequence_parameter_key("vav-reheat","u1Win")?;let values=ids(graph,&format!("?sensor s223:hasObservationLocation <{zone}>; s223:observes ?item. ?item <{APP}parameterFor> {key:?}"))?;(values,zone,"actual window-status observation in the served DomainSpace")},
        "u1Occ"=>{let values=ids(graph,&format!("?sensor a s223:OccupancySensor; s223:hasObservationLocation <{zone}>; s223:observes ?item"))?;(values,zone,"occupancy observation in the served DomainSpace")},
        "ppmCO2"=>(located(graph,zone,"MoleFraction")?,zone,"CO2 concentration sensor in the served DomainSpace"),
        "ppmCO2Set"=>{let mut values=Vec::new();for p in located(graph,zone,"MoleFraction")?{values.extend(ids(graph,&format!("<{p}> s223:hasSetpoint ?item"))?);} (values,zone,"CO2 concentration setpoint linked to its measurement")},
        "yDam"=>(actuated(graph,owner,"Damper",None)?,owner,"terminal damper position command"),
        "yVal"=>(actuated(graph,owner,"Valve",None)?,owner,"reheat valve position command"),
        "ySupFan"=>(actuated(graph,owner,"Fan",Some("DimensionlessRatio"))?,owner,"supply fan speed command"),
        "y1SupFan"=>{let values=ids(graph,&format!("<{owner}> (s223:contains|s223:hasMember)+ ?fan. ?fan a s223:Fan; s223:hasProperty ?item. ?item a s223:EnumeratedActuatableProperty; s223:hasEnumerationKind s223:Binary-OnOff"))?;(values,owner,"supply fan start/stop command")},
        "uZonTemResReq"|"uZonPreResReq"=>(Vec::new(),owner,"requests generated by the served VAV terminal sequences and aggregated through the actual air connections"),
        _=>(Vec::new(),owner,"model Property explicitly associated with this source sequence connector"),
    };
    Ok((values, location.into(), need.into()))
}
/// Canonical association key for a parameter of a source sequence.
pub fn sequence_parameter_key(sequence: &str, parameter: &str) -> Result<String, String> {
    let source = crate::source::source_class(sequence)?;
    Ok(format!("http://data.ashrae.org/S231#{source}#{parameter}"))
}
pub(super) fn populate(graph: &Graph, c: &mut G36Configuration) -> Result<(), String> {
    let mut points = Vec::new();
    let mut design = Vec::new();
    for sequence in &c.sequence_ids {
        let doc = crate::configurations::document(graph, c, sequence, &BTreeMap::new())?;
        let class = &doc.library.classes[&doc.root.class];
        for port in class.inputs.iter().chain(class.outputs.iter().filter(|p| {
            matches!(
                p.name.as_str(),
                "yDam"
                    | "yVal"
                    | "y1SupFan"
                    | "ySupFan"
                    | "TAirSupSet"
                    | "yCooCoi"
                    | "yHeaCoi"
                    | "yOutDam"
                    | "yRetDam"
            )
        })) {
            let (mut values, location, need) = binding(graph, c, &port.name)?;
            let key = sequence_parameter_key(sequence, &port.name)?;
            values.extend(ids(
                graph,
                &format!(
                    "<{owner}> s223:hasProperty ?item. ?item <{APP}parameterFor> {key:?}",
                    owner = c.id
                ),
            )?);
            values.sort();
            values.dedup();
            let mut property_iri = (values.len() == 1).then(|| values[0].clone());
            let (location, location_reason) = crate::required_location::resolve(
                graph,
                c,
                &port.name,
                property_iri.as_deref(),
                location,
            )?;
            let mut missing_reason = if property_iri.is_some() {
                None
            } else if values.is_empty() {
                Some(format!("Needs {need}"))
            } else {
                Some(format!(
                    "Ambiguous {need}: {} matching Properties",
                    values.len()
                ))
            };
            if let Some(reason) = location_reason {
                missing_reason = Some(match missing_reason {
                    Some(need) => format!("{need}; {reason}"),
                    None => reason,
                });
            }
            // A deleted Sensor may leave its exact observed Property and setpoint
            // relationships intact. Preserve that identity for atomic repair while
            // keeping the observation prerequisite missing until a Sensor exists.
            if property_iri.is_none() && observation_requirement(&port.name) && !location.is_empty()
            {
                if let Some(quantity) = port.units.quantity_kind.as_ref() {
                    let candidates = ids(graph, &format!("<{location}> s223:hasProperty ?item. ?item qudt:hasQuantityKind <{quantity}>"))?;
                    if candidates.len() == 1 {
                        property_iri = Some(candidates[0].clone());
                    }
                }
            }
            let label = property_iri
                .as_ref()
                .map(|id| label(graph, id))
                .unwrap_or_else(|| port.meta.label.clone().unwrap_or_else(|| need.clone()));
            points.push(RequiredPoint {
                sequence_id: sequence.clone(),
                direction: if port.direction == cdl_model::Direction::Input {
                    "input"
                } else {
                    "output"
                }
                .into(),
                port: port.name.clone(),
                label,
                property_iri,
                location_iri: location,
                can_add_observation: observation_requirement(&port.name),
                sensor_template: observation_requirement(&port.name).then(|| {
                    match port.name.as_str() {
                        "dpDuc" => "pressure-sensor",
                        "VDis_flow" | "VAirOut_flow" => "flow-sensor",
                        "u1Occ" => "occupancy-sensor",
                        "ppmCO2" => "concentration-sensor",
                        _ => "temperature-sensor",
                    }
                    .into()
                }),
                quantity_kind: observation_requirement(&port.name)
                    .then(|| port.units.quantity_kind.clone())
                    .flatten(),
                unit: observation_requirement(&port.name)
                    .then(|| port.units.unit.clone())
                    .flatten(),
                enumeration_kind: (port.name == "u1Occ").then(|| "Occupancy-Occupied".into()),
                missing_reason,
            });
        }
        let parameters = crate::source_parameters(sequence)?;
        let keys: &[&str] = match sequence.as_str() {
            "vav-reheat" => &[
                "VAreBreZon_flow",
                "VPopBreZon_flow",
                "VMin_flow",
                "VCooMax_flow",
                "VHeaMin_flow",
                "VHeaMax_flow",
                "TiCooCon",
                "TiHeaCon",
                "TiDam",
                "TiVal",
            ],
            "supply-temperature" => &["TSupCoo_min", "TSupCoo_max", "TOut_min", "TOut_max"],
            "supply-fan" => &["maxSet", "k", "Ti", "numIgnReq", "triAmo", "resAmo"],
            "ahu-controller" => &[
                "pMaxSet",
                "kFanSpe",
                "TiFanSpe",
                "pNumIgnReq",
                "pTriAmo",
                "pResAmo",
                "ignReqSupTem",
                "triAmoSupTem",
                "resAmoSupTem",
                "TSupCoo_min",
                "TSupCoo_max",
                "VUncDesOutAir_flow",
                "VDesTotOutAir_flow",
            ],
            _ => &[],
        };
        for key in keys {
            let declaration = &parameters[*key];
            let association = sequence_parameter_key(sequence, key)?;
            let resolved = crate::model_parameter(graph, &c.id, sequence, key)?;
            let (source_iri, value) = resolved
                .map(|(iri, v)| (Some(iri), Some(v)))
                .unwrap_or((None, None));
            let unit = crate::parameter_unit(sequence, key)?;
            design.push(DesignValue {
                key: association,
                label: declaration["comment"].as_str().unwrap_or(key).into(),
                value,
                unit,
                source_iri,
            });
        }
    }
    c.required_points = points;
    c.design_values = design;
    Ok(())
}
