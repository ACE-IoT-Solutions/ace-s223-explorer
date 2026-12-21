# Supplying building thermal properties

Start with the existing S223 model. Keep its space identifiers and add a thermal
context file; adding thermal inputs does not replace the HVAC graph or redefine
its equipment classes.

## Where to get the data

1. **Construction-derived:** checked as-built geometry or BIM, construction
   specifications, product declarations and material data. Obtain room volumes,
   surface areas, layer order and thickness, conductivity, density, specific heat,
   and the relevant surface/solar properties. IFC and gbXML can carry source data.
   Check what the actual exported file contains; a model may omit material values.
2. **Measured/calibrated:** fit an explicitly stated thermal model to observations
   and inputs. Retain the measurement period, weather/HVAC inputs, calibration
   method, uncertainty and held-out validation. Effective fitted capacities are
   not necessarily physical material masses.
3. **Published benchmark:** retain its exact model, version, parameter values,
   boundary conditions and assumptions. The portal's VDI 6007 cases use this path.
4. **Illustrative:** state the assumed values explicitly. The downloads here use
   this path. They are not calibrated building parameters or material defaults.

Standards describe the data; they do not supply your building's values:

- IFC `Pset_MaterialThermal` defines thermal conductivity and specific heat;
  `Pset_MaterialCommon` includes density. Geometry and material layers provide
  dimensions and assembly structure.
- gbXML represents spaces, surfaces, constructions, layers and materials, with
  thickness, conductivity, density, specific heat and other energy inputs.
- REC identifies rooms and building elements; Brick entity properties support
  static values and units. Use documented extension terms where needed, rather
  than inventing thermal properties in the published Brick/REC namespaces.
- Units and parameter provenance must survive conversion into the numerical
  network. Retain original source files and element identifiers.

Primary documentation:

- [IFC thermal material properties](https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/HTML/lexical/Pset_MaterialThermal.htm)
- [IFC material common properties](https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/HTML/lexical/Pset_MaterialCommon.htm)
- [gbXML 7.03 schema](https://www.gbxml.org/schema_doc/7.03/GreenBuildingXML_Ver7.03.html)
- [Brick entity properties](https://docs.brickschema.org/metadata/entity-properties.html)
- [Brick extensions](https://docs.brickschema.org/extra/extending.html)
- [REC Wall](https://dev.realestatecore.io/ontology/BuildingElement/Wall/Wall)

## Derive a thermal network

For a homogeneous layer, `R = d/(k*A)` in K/W and `C = rho*cp*A*d` in J/K.
Conductance `G = 1/R` is W/K. Layers, bridges, boundary films and exchanges between
surfaces require a documented assembly/reduction method. A U-value alone cannot
determine thermal storage or its dynamic distribution. Do not automatically apply
the full wall mass to every RC node.

Convection and linearized radiation coefficients are explicit modeling choices,
not implied by layer conductivity. Their conductances include the applicable
areas. Nonlinear radiation, view-factor calculation, automatic weather/solar
loads, moisture and infiltration are not implemented by this input contract.

## Accepted format today

The portal accepts **ACE thermal-context JSON**. This is our simulation input
contract, not an IFC/gbXML/REC/Brick exchange standard. Automatic IFC or gbXML
conversion is not implemented. Prepare the numerical network from those sources
first and retain the conversion method and source references.

The JSON sidecar has three top-level fields:

```json
{
  "dynamicZoneIds": ["your-existing-air-DomainSpace-IRI"],
  "nodeVolumesM3": {"your-existing-air-DomainSpace-IRI": 100},
  "thermalEnvelope": {
    "airNodeBindings": {"room-air": "your-existing-air-DomainSpace-IRI"},
    "network": {
      "parameterSource": "Source URI/revision, element IDs, derivation or calibration method and assumptions",
      "durationSeconds": 7200,
      "timestepSeconds": 15,
      "outputIntervalSeconds": 60,
      "nodes": [],
      "links": []
    }
  }
}
```

The empty arrays above explain the structure; they are not a runnable network.
Download [the complete worked context](thermal-context.json) for actual node and
link objects. Each node has `id`, `spaceId`, `capacityJPerK` and
`initialTemperatureC`; optional `heatInputW` and `prescribedTemperatureC` use
`points` (`timeSeconds`, `value`), `interpolation` (`step` or `linear`) and optional
`periodSeconds`. Links use `id`, `from`, `to`, `conductanceWPerK` and `kind`
(`conduction`, `convection` or `linearizedRadiation`).

Room air and envelope share **one** capacity: `rho_air * cp_air * roomVolume`.
The current sensible solver declares `rho_air=1.2 kg/m3` and
`cp_air=1006 J/(kg K)`. A bound air node must use that capacity and the run's
initial room temperature. Wall/internal mass nodes have their own capacities;
massless surface nodes may use zero. A prescribed temperature is an external
reservoir. Radiant gains go to receiving surfaces, with an explicitly documented
distribution; convective gains go to air.

`durationSeconds` and `outputIntervalSeconds` must match the run duration and output
interval. The thermal maximum integration step can be smaller; schedules split
steps at their exact events. Room and wall states persist throughout the run.

## Apply it in the portal

1. Import your S223 project into the editor, or start with the matching worked
   model below. Identify the actual air DomainSpace IRIs.
2. Prepare the context using those IRIs and explicit data in the units above.
   Put the source document/model revision, element IDs, derivation method,
   uncertainty and assumptions in `parameterSource`, or link a retained provenance
   document there. This is a descriptive reference; the portal does not fetch or
   authenticate the cited source automatically.
3. In **Simulation**, open **Where do building thermal properties come from?**
   and select the JSON file. Review the listed room volumes and the envelope source.
4. Choose **Apply thermal context**. This adds the listed dynamic rooms, updates
   their listed volumes and replaces the thermal envelope in simulation settings.
   It preserves other network settings and the authored S223 graph. Adjust the run
   duration, output interval and initial room temperature to match the context.
5. Run simulation. Rust checks semantic prerequisites, source space identities,
   shared air capacity, initial conditions, schedules and coupled conservation.
   Read diagnostics and check against independent evidence. Save the sidecar and
   source records with the model; merely applying a file does not validate its
   physical parameters.

For the CLI, put the sidecar fields under `network` in a full SimulationRequest
and call `s223-cli simulate-project model.json simulation-request.json` or use
`simulate-graph` with the equivalent RDF graph. The downloads include a complete
[simulation request](simulation-request.json).

## Worked example: every value is illustrative

In the portal, choose **Open worked thermal example** in the sourcing guide (or
**Room thermal mass · illustrative** in the example selector) to load the matching
model and full simulation settings together. Then choose **Run simulation**.

You can also use [the matching S223 model](model.json). It has an inlet, fan, two room-air
DomainSpaces in series and an outlet. Set duration 7200 s, output interval 60 s,
initial room temperature 24 °C, inlet temperature 16 °C and explicit signed inlet/
outlet flows +0.1/-0.1 kg/s for the same comparison as the full request above.

| Parameter | Value | Source / interpretation |
|---|---:|---|
| Room A/B air volume | 100 / 200 m³ | Assumed illustrative room sizes |
| Room A air capacity | 120720 J/K | Derived only from the declared solver air constants and 100 m³ |
| Internal mass capacity | 1000000 J/K | Assumed aggregate storage; not attributed to a particular construction |
| Mass-to-air conductance | 50 W/K | Assumed lumped convective exchange |
| Initial room / mass temperature | 24 / 30 °C | Declared teaching initial condition |
| Internal mass heat input | 100 W | Declared constant input; no occupancy calculation implied |
| Thermal maximum step | 15 s | Numerical integration setting, not a physical property |

The independent VDI 6007 validation uses separate published benchmark values and
a massless room-air approximation. Do not substitute its zero air capacity into
this coupled finite-volume example, or use either example as a surveyed building.
