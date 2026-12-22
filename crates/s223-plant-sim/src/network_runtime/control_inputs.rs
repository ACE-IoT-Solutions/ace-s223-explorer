use super::*;
use s223_model::ControlValue;
pub(super) fn values(
    session: &control::ControlSession,
    _project: &ProjectDocument,
    _graph: &Graph,
    _network: &Network,
    temperatures: &BTreeMap<String, f64>,
    faults: &faults::Faults,
    physical: &BTreeMap<String, ControlValue>,
) -> Result<BTreeMap<String, ControlValue>, Vec<Diagnostic>> {
    let mut values = session.static_inputs().clone();
    for input in session.inputs() {
        if let Some(value) = physical.get(&input.property_id) {
            values.insert(input.property_id.clone(), value.clone());
            continue;
        }
        match input.source {
            control::InputSource::Static => {},
            control::InputSource::Missing => return Err(vec![error("MissingControlInput", "Physical simulation needs a static value or an actual supported Sensor observation", vec![input.function_id.clone(),input.property_id.clone()])]),
            control::InputSource::Observed => {
                if !input.dimensions.is_empty() || !matches!(input.data_type, cdl_model::DataType::Real) || input.quantity_kind != "http://qudt.org/vocab/quantitykind/Temperature" {
                    return Err(vec![error("UnsupportedPhysicalObservation", "Thermal simulation supplies scalar Temperature observations only; use explicit input series for other controller quantities", vec![input.property_id.clone()])]);
                }
                let key=input.observation_node.as_ref().ok_or_else(||vec![error("UnresolvedMeasurementLocation","Prepared Temperature input has no physical observation node",vec![input.property_id.clone()])])?;
                let temperature=temperatures.get(key).ok_or_else(||vec![error("UnresolvedMeasurementLocation","Actual observation point has no finite-volume temperature",vec![input.property_id.clone(),key.clone()])])?;
                let converted=s223_model::qudt::convert_unit(faults.observed_c(&input.property_id, *temperature),"http://qudt.org/vocab/unit/DEG_C",&input.unit).map_err(|e|vec![error("ControlUnitConversion",e,vec![input.property_id.clone()])])?;
                values.insert(input.property_id.clone(),ControlValue::Real(converted));
            }
        }
    }
    Ok(values)
}
