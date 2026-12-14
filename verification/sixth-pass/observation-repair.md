# B28.11 authored observation repair

`MissingLayerResource.observationRecipe` now carries the existing typed native
`ObservationRecipe` when its missing resource is an unobserved retained Property
with an actual observation-capable owner. The exact Property IRI, owner/CP IRI,
quantity kind, unit, enumeration and name come from the graph projection. No
diagnostic text is interpreted and no measurement location is guessed.

Sensor selection uses the pinned class observation constraints. A compatible
class with an explicitly matching quantity/enumeration is preferred; an
unrestricted quantitative class alone does not justify calling a Temperature
measurement a FlowSensor. The existing atomic `Observe` command validates and
creates the contextual Sensor. Standalone palette availability is not used,
since this operation supplies the required Property and measurement location.

The authored AHU regression performs the actual cascade deletion of its supply
Sensor, reads the recipe from its native Control coverage gap, and applies one
`Observe` operation. It verifies:

- the Sensor template is TemperatureSensor;
- the measurement returns to the exact AHU supply ConnectionPoint alias;
- the original Property object and its `hasSetpoint` link remain unchanged;
- the new Sensor owns one reading alias linked to the retained Property through
  `hasInternalReference`, following existing native authoring behavior;
- the repaired required-point coverage gap disappears;
- an already observed Property receives no duplicate-observation recipe.

`observation-repair-tests.log`: both targeted regressions pass. The generated
artifact contract includes the optional typed field (`observation-repair-contracts.log`).
B28 owns the real browser button and workflow acceptance.
