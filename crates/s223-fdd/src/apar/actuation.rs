use super::{BTreeSet, Diagnostic};
use s223_rdf::Graph;
/// Bind actual water-valve commands through directed S223 air/water topology,
/// independent of any app-local implementation class or sourceProject document.
pub(super) fn coil_commands(
    graph: &Graph,
    handler: &str,
    fan: &str,
    class: &str,
) -> Result<BTreeSet<String>, Vec<Diagnostic>> {
    if fan.is_empty() {
        return Ok(BTreeSet::new());
    }
    let water = s223_model::accepted_media()
        .into_iter()
        .filter(|key| s223_model::medium_family(key) == "water")
        .filter_map(s223_model::medium_class)
        .map(|name| format!("s223:{name}"))
        .collect::<Vec<_>>()
        .join(" ");
    let coils = super::binding::candidates(
        graph,
        &format!("<{handler}> (s223:contains|s223:hasMember)+ ?p. ?p a s223:{class}."),
    )?;
    let mut commands = BTreeSet::new();
    for coil in coils {
        if !super::airflow::reaches(graph, &coil, fan)? {
            continue;
        }
        commands.extend(super::binding::candidates(
        graph,
        &format!(
            r"{{SELECT DISTINCT ?p WHERE {{
      BIND(<{coil}> AS ?coil)
      <{handler}> (s223:contains|s223:hasMember)+ ?valve.
      ?coil a s223:{class}; s223:hasConnectionPoint ?coilIn.
      ?coilIn a s223:InletConnectionPoint; s223:hasMedium ?waterIn.
      VALUES ?waterIn {{ {water} }}
      ?valve a s223:Valve; s223:hasConnectionPoint ?valveOut.
      ?valveOut a s223:OutletConnectionPoint; s223:hasMedium ?waterOut.
      VALUES ?waterOut {{ {water} }}
      ?valveOut (s223:mapsTo|^s223:mapsTo)* ?from.
      ?coilIn (s223:mapsTo|^s223:mapsTo)* ?to.
      ?connection s223:connectsAt ?from,?to. FILTER(?from != ?to)
      {{ ?valve s223:actuatedByProperty ?p }} UNION
      {{ ?actuator a s223:Actuator; s223:actuates ?valve; s223:hasProperty ?p }}
      ?p a s223:QuantifiableActuatableProperty; qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/DimensionlessRatio>.
    }} }}"
        ),
    )?);
    }
    Ok(commands)
}
pub(super) fn damper_commands(
    graph: &Graph,
    handler: &str,
) -> Result<BTreeSet<String>, Vec<Diagnostic>> {
    super::binding::candidates(
        graph,
        &format!(
            r"{{SELECT DISTINCT ?p WHERE {{
      <{handler}> (s223:contains|s223:hasMember)+ ?damper.
      ?damper a s223:Damper; s223:hasConnectionPoint ?port.
      ?port (s223:mapsTo|^s223:mapsTo)* ?classified.
      ?classified s223:hasRole s223:Role-OutdoorAirIntake.
      {{ ?damper s223:actuatedByProperty ?p }} UNION
      {{ ?actuator a s223:Actuator; s223:actuates ?damper; s223:hasProperty ?p }}
      ?p a s223:QuantifiableActuatableProperty; qudt:hasQuantityKind <http://qudt.org/vocab/quantitykind/DimensionlessRatio>.
    }} }}"
        ),
    )
}
