//! Typed aggregation of actual served-terminal outputs and observed primary airflow.
use crate::*;
use pid_model::{Binding, FunctionBlock, GeneratedControlSource, ProjectDocument, Property};
use std::collections::BTreeMap;
const S231: &str = "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.";
pub(super) fn aggregated(port: &str) -> bool {
    matches!(
        port,
        "uZonTemResReq"
            | "uZonPreResReq"
            | "VSumAdjPopBreZon_flow"
            | "VSumAdjAreBreZon_flow"
            | "VSumZonPri_flow"
            | "uOutAirFra_max"
    )
}
struct Builder<'a> {
    document: &'a mut ProjectDocument,
    record: &'a mut GeneratedControlSource,
    namespace: &'a str,
    host: &'a str,
    owner: &'a str,
}
impl Builder<'_> {
    fn operation(
        &mut self,
        name: &str,
        class: &str,
        inputs: &[(&str, String)],
        parameters: BTreeMap<String, s223_model::ControlValue>,
        unit: &str,
    ) -> Result<String, String> {
        let id = format!("{}.{}", self.namespace, name);
        let property = format!("{id}.value");
        let point:Property=serde_json::from_value(serde_json::json!({"id":property,"owner":self.owner,"name":name.replace('.'," "),"quantityKind":format!("http://qudt.org/vocab/quantitykind/{}",if unit=="M3-PER-SEC"{"VolumeFlowRate"}else{"DimensionlessRatio"}),"unit":format!("http://qudt.org/vocab/unit/{unit}"),"behavior":"value"})).map_err(|e|e.to_string())?;
        self.document.properties.push(point);
        let mut bindings = inputs
            .iter()
            .map(|(port, p)| Binding {
                port: (*port).into(),
                property: p.clone(),
            })
            .collect::<Vec<_>>();
        bindings.push(Binding {
            port: "y".into(),
            property: property.clone(),
        });
        self.document.function_blocks.push(FunctionBlock {
            id: id.clone(),
            equipment: self.host.into(),
            class_iri: format!("{S231}{class}"),
            bindings,
            parameters: Some(parameters),
            layout: None,
        });
        self.record.function_ids.push(id);
        self.record.property_ids.push(property.clone());
        Ok(property)
    }
    fn flow_si(&mut self, input: &str, tag: &str) -> Result<String, String> {
        let point = self
            .document
            .properties
            .iter()
            .find(|p| p.id == input)
            .ok_or("Flow source Property absent")?;
        let source_unit = point.unit.clone();
        if source_unit == "http://qudt.org/vocab/unit/M3-PER-SEC" {
            return Ok(input.into());
        }
        let conversion =
            s223_model::qudt::conversion(&source_unit, "http://qudt.org/vocab/unit/M3-PER-SEC")?;
        if conversion.offset.abs() > 1e-12 {
            return Err("Volume-flow conversion must not have an offset".into());
        }
        self.operation(
            tag,
            "Reals.MultiplyByParameter",
            &[("u", input.into())],
            BTreeMap::from([(
                "k".into(),
                s223_model::ControlValue::Real(conversion.multiplier),
            )]),
            "M3-PER-SEC",
        )
    }
}
pub(super) fn aggregate(
    document: &mut ProjectDocument,
    c: &G36Configuration,
    port: &str,
    namespace: &str,
    host: &str,
    owner: &str,
    record: &mut GeneratedControlSource,
) -> Result<String, String> {
    let output = match port {
        "uZonTemResReq" => "yZonTemResReq",
        "uZonPreResReq" => "yZonPreResReq",
        "VSumAdjPopBreZon_flow" => "VAdjPopBreZon_flow",
        "VSumAdjAreBreZon_flow" => "VAdjAreBreZon_flow",
        "uOutAirFra_max" => "VMinOA_flow",
        "VSumZonPri_flow" => "",
        _ => return Err(format!("Unsupported aggregation {port}")),
    };
    let integer = port.starts_with("uZon");
    let mut builder = Builder {
        document,
        record,
        namespace,
        host,
        owner,
    };
    let mut inputs = Vec::new();
    for (index, zone) in c.served_zones.iter().enumerate() {
        let source = builder
            .document
            .generated_controls
            .iter()
            .flatten()
            .find(|r| r.owner == zone.terminal_iri)
            .cloned();
        if source.as_ref().is_some_and(|r| r.suspended == Some(true)) {
            continue;
        }
        let source = source.ok_or_else(|| {
            format!(
                "{port}: generate served terminal {} first",
                zone.terminal_iri
            )
        })?;
        let point = if output.is_empty() {
            source.input_properties.get("vav-reheat.VDis_flow")
        } else {
            source
                .output_properties
                .get(&format!("vav-reheat.{output}"))
        };
        let iri = point
            .ok_or_else(|| {
                format!(
                    "{port}: served terminal {} has no actual {output} producer",
                    zone.terminal_iri
                )
            })?
            .clone();
        let id = builder
            .document
            .properties
            .iter()
            .find(|p| pid_model::resource_iri(builder.document, &p.id) == iri)
            .map(|p| p.id.clone())
            .ok_or_else(|| format!("Request source {iri} absent"))?;
        let value = if integer {
            id
        } else {
            builder.flow_si(&id, &format!("requests.{port}.{index}.flow-si"))?
        };
        let value = if port == "uOutAirFra_max" {
            let flow_iri = source
                .input_properties
                .get("vav-reheat.VDis_flow")
                .ok_or("Terminal primary flow binding absent")?
                .clone();
            let flow = builder
                .document
                .properties
                .iter()
                .find(|p| pid_model::resource_iri(builder.document, &p.id) == flow_iri)
                .map(|p| p.id.clone())
                .ok_or("Terminal primary flow Property absent")?;
            let flow = builder.flow_si(&flow, &format!("requests.{port}.{index}.primary-si"))?;
            // The explicit denominator floor is an application adapter for zero airflow,
            // not a replacement sensor reading or imported source design value.
            let floor = builder.operation(
                &format!("requests.{port}.{index}.zero-flow-floor"),
                "Reals.Sources.Constant",
                &[],
                BTreeMap::from([("k".into(), s223_model::ControlValue::Real(1e-6))]),
                "M3-PER-SEC",
            )?;
            let safe = builder.operation(
                &format!("requests.{port}.{index}.safe-primary"),
                "Reals.Max",
                &[("u1", flow), ("u2", floor)],
                BTreeMap::new(),
                "M3-PER-SEC",
            )?;
            builder.operation(
                &format!("requests.{port}.{index}.fraction"),
                "Reals.Divide",
                &[("u1", value), ("u2", safe)],
                BTreeMap::new(),
                "UNITLESS",
            )?
        } else {
            value
        };
        inputs.push(value);
    }
    let mut inputs = inputs.into_iter();
    let mut previous = inputs
        .next()
        .ok_or("No complete served-terminal sources remain for this aggregate")?;
    for (index, input) in inputs.enumerate() {
        previous = builder.operation(
            &format!("requests.{port}.{index}.aggregate"),
            if integer {
                "Integers.Add"
            } else if port == "uOutAirFra_max" {
                "Reals.Max"
            } else {
                "Reals.Add"
            },
            &[("u1", previous), ("u2", input)],
            BTreeMap::new(),
            if integer || port == "uOutAirFra_max" {
                "UNITLESS"
            } else {
                "M3-PER-SEC"
            },
        )?;
    }
    Ok(previous)
}
