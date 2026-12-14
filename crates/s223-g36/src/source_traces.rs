//! Semantic observability at an existing imported source wire; no new control computation.
use crate::ExpandedSequence;
use pid_model::{Binding, Property};
pub(super) fn pressure_setpoint(
    expansion: &mut ExpandedSequence,
    namespace: &str,
    owner: &str,
    source_path: &str,
) -> Result<String, String> {
    // Buildings15 SupplyFan.mo: firOrdHol.y connects directly to norPSet.u1.
    // This is the interpolated pressure setpoint before normalization by maxSet.
    let id = format!("{namespace}.ductStaticPressureSetpoint");
    let source = format!("{namespace}.{source_path}firOrdHol");
    let function = expansion
        .functions
        .iter_mut()
        .find(|f| f.id == source)
        .ok_or("Pinned supply-fan setpoint source changed")?;
    if !expansion.wires.iter().any(|w| {
        w.from.function_id == source
            && w.from.port == "y"
            && w.to.function_id == format!("{namespace}.{source_path}norPSet")
            && w.to.port == "u1"
    }) {
        return Err("Pinned source setpoint normalization connection changed".into());
    }
    function.bindings.push(Binding {
        port: "y".into(),
        property: id.clone(),
    });
    for wire in &mut expansion.wires {
        if wire.from.function_id == source && wire.from.port == "y" {
            wire.property = Some(id.clone());
        }
    }
    let property:Property=serde_json::from_value(serde_json::json!({"id":id,"owner":owner,"name":"Source-generated duct static pressure setpoint","quantityKind":"http://qudt.org/vocab/quantitykind/Pressure","unit":"http://qudt.org/vocab/unit/PA","behavior":"value"})).map_err(|e|e.to_string())?;
    expansion.properties.push(property);
    Ok(id)
}

/// Observe an exact original source connector through its mechanically resolved aliases.
/// No child/function spelling is guessed from labels or graph layout.
pub(super) fn observe_connector(
    source: &cdl_model::Document,
    expansion: &mut ExpandedSequence,
    connector: &str,
    property_id: &str,
    owner: &str,
) -> Result<String, String> {
    let endpoint = expansion
        .source_signals
        .get(connector)
        .ok_or_else(|| format!("Source connector has no unique elementary producer: {connector}"))?
        .clone();
    let function = expansion
        .functions
        .iter_mut()
        .find(|f| f.id == endpoint.function_id)
        .ok_or("Source connector producer absent")?;
    if let Some(binding) = function.bindings.iter().find(|b| b.port == endpoint.port) {
        return Ok(binding.property.clone());
    }
    let (path, name) = connector
        .rsplit_once('.')
        .ok_or("Source connector path absent")?;
    let flat = source
        .instances()
        .map_err(|e| format!("Source connector traversal: {e:?}"))?;
    let port = flat
        .iter()
        .find(|item| item.path.to_string() == path)
        .and_then(|item| item.class.outputs.iter().find(|p| p.name == name))
        .ok_or("Source output connector declaration absent")?;
    let mut property = crate::expand::output_property(property_id, owner, port)?;
    property.name = port.meta.label.clone().unwrap_or_else(|| connector.into());
    expansion.properties.push(property);
    function.bindings.push(Binding {
        port: endpoint.port.clone(),
        property: property_id.into(),
    });
    for wire in &mut expansion.wires {
        if wire.from == endpoint {
            wire.property = Some(property_id.into());
        }
    }
    Ok(property_id.into())
}

pub(super) fn ventilation_targets(
    project: &mut pid_model::ProjectDocument,
    source: &cdl_model::Document,
    expansion: &mut ExpandedSequence,
    namespace: &str,
    owner: &str,
    record: &mut pid_model::GeneratedControlSource,
) -> Result<(), String> {
    let minimum = observe_connector(
        source,
        expansion,
        &format!("{}.ecoCon.yOutDam_min", source.root.name),
        &format!("{namespace}.minimumOutdoorDamperPosition"),
        owner,
    )?;
    let required = expansion
        .boundary_properties
        .get("VEffAirOut_flow_min")
        .ok_or("Source minimum outdoor-airflow output absent")?
        .clone();
    let supply = expansion
        .boundary_properties
        .get("VSumZonPri_flow")
        .ok_or("Actual summed primary-airflow input absent")?
        .clone();
    for (port, property, label) in [
        (
            "minimumOutdoorDamperPosition",
            minimum,
            "Minimum outdoor damper position",
        ),
        (
            "minimumOutdoorAirflow",
            required,
            "Minimum outdoor airflow target",
        ),
        ("supplyAirflow", supply, "Total supply airflow"),
    ] {
        if let Some(point) = expansion
            .properties
            .iter_mut()
            .find(|point| point.id == property)
        {
            point.name = label.into();
        } else if let Some(point) = project
            .properties
            .iter_mut()
            .find(|point| point.id == property)
        {
            point.name = label.into();
        }
        record.output_properties.insert(
            format!("ahu-controller.{port}"),
            pid_model::resource_iri(project, &property),
        );
    }
    Ok(())
}
