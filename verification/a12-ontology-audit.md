# A12 ontology audit

Authority: pinned [`ontology/223p.ttl`](../ontology/223p.ttl), with compiler paths inspected in `crates/pid-model/{compiler,hierarchy,semantic,systems}.rs`. A12 plan: [`docs/plans/01-rust-crates.md`](../docs/plans/01-rust-crates.md) lines 104–113. This is a read-only audit; no Rust was run.

## Ontology constraints and short definitions

- **System boundary points** — ontology lines 5820–5823 define `hasBoundaryConnectionPoint` as a point representing the boundary of a modeler-defined System; a dangling point avoids an error in a non-integrated context and should error when integrated. System shape lines 6169–6191 says boundary points belong to members (`hasMember+`). ConnectionPoint shape lines 9085–9101 gives an Info finding when there is no connection/qualifier/map, while excluding contained equipment. Thus only actual exposed, unconnected interface ports should be designated; connected internal ports and interior child ports should not be designated just because they have air labels. System shape also permits `hasOptionalConnectionPoint` (lines 6173–6176); rule lines 2641–2651 infers boundary from optional points.
- **Roles** — `hasRole` definition at 8745–8748 permits role values for Equipment, Connection, ConnectionPoint, or System, drawn from `EnumerationKind-Role`. `Role-OutdoorAirIntake`, `Role-Relief`, `Role-Return`, and `Role-Supply` are declared as subclasses of that enumeration at lines 5393–5398, 5414–5419, 5421–5426, and 5435–5440. The requested role values are RDF resources (`s223:Role-*`), not string literals. `Role-Exhaust` also exists in the pinned file (confirm with `rg -n 's223:Role-Exhaust' ontology/223p.ttl`); map the legacy `exhaust-air` literal to it. The SHACL range check on ConnectionPoint `hasRole` is lines 9103–9106.
- **Setpoint/deadband** — definitions at 5845–5848 and 5890–5893 bind the control setpoint/deadband to a `QuantifiableProperty`. QuantifiableProperty shape requires each linked object to be a `QuantifiableProperty` (setpoint lines 9421–9424; deadband lines 9307–9310). It also checks compatible quantity dimensions for setpoint and deadband (lines 9270–9287, 9403–9420); differing units of same dimension are informational (9288–9305) and deadband unit mismatch is checked by dimensions (9311 onward). Existing compiler emits typed quantitative properties, but `pid_model::Property` (lib.rs 170–185) has no link fields, and semantic emitter lines 153–197 emits no `hasSetpoint`/`hasDeadband`.
- **Function hosts** — `executes` definition lines 6256–6259 associates a `Controller` with `Function`. Controller is Equipment and its shape specifically permits `executes` to Function (1001–1009); generic Equipment shape also has `executes` to Function (9856–9867). Thus an Equipment host can structurally carry the relation, but the clearest intended host is equipment typed `Controller`. Current hierarchy emits app `hostedBy` for FunctionBlock (semantic.rs 198–212); current validation permits Equipment or System (validation.rs 94–158). Keep app hostedBy for System/non-Controller hosts; emit `executes` on a Controller (and, if using generic Equipment allowance, document that choice and test it). `executes` points host → Function.
- **Derived `cnx`** — it is a symmetric relation (7865–7868). Ontology has multiple inference rules deriving it from `hasConnectionPoint` / `isConnectionPointOf`, `connectsAt`, and `connectsThrough` (805–829, 869–871, 931–951); it also derives the inverse forms. Compiler currently asserts it directly for equipment → connection point and connection → point (compiler.rs 45–50, 87–94). Retain canonical `hasConnectionPoint` and `connectsAt` and drop direct `cnx`; ensure inference is enabled in the oracle/export validation path.
- **Water media and coils** — `Water-ChilledWater` and `Water-HotWater` are subclasses of `Fluid-Water` (5580–5600; hot-water superclass continues immediately after). They are distinct/incompatible; ontology notes that `Fluid-Water` is compatible with chilled water by subclass, while chilled and hot water are not (8097–8103). Current compiler maps all `water` ports/connections to generic `Fluid-Water` (compiler.rs 34–44, 66–75), and `water-coil` template maps to generic `Coil` (s223-model/lib.rs 155–163). `CoolingCoil` is a `Coil` specifically used to cool air and requires `Role-Cooling` (6348–6357); `HeatingCoil` is a `Coil` specifically used to heat air and requires `Role-Heating` (6520–6529). Ontology has G36 annotation rules that can add ChilledWaterCoil/HotWaterCoil classes from matching constraints (2952–2959, 3008–3015), but the requested S223 classes still need truthful source classification.

## Current emission and precise changes

1. `hierarchy.rs:132–154` turns every `boundaryRole` into `app:airBoundaryRole`; for non-zone equipment it unconditionally marks the point on the top project System, including connected AHU ports. `systems.rs:167–180` separately emits explicitly listed System boundary points. Make one authoritative boundary declaration path, and gate it on an exposed endpoint with no connection (and no internal `mapsTo`/container boundary); preserve explicit System declaration only when it actually denotes such an interface. `hasOptionalConnectionPoint` is more suitable for a DomainSpace's optional points, with the ontology rule supplying the System boundary relation.
2. Replace string `boundaryRole` with a validated enum mapping to `s223:hasRole` resources. Migrate legacy fixture literals (`outdoor-air`, `return-air`, `supply-air`, `exhaust-air`) to OutdoorAirIntake, Return, Supply, Exhaust respectively. Relief should map to Relief when authored; do not invent a value absent from source data.
3. Add optional setpoint/deadband property IDs to `pid_model::Property`; emit links from the measured property to the corresponding QuantifiableProperty object, not from labels. Existing examples have separate authored `supply-temp` and `supply-temp-setpoint` properties, both temperature/DEG_C; the link should be on `supply-temp`. Validate target presence and compatible dimension/unit. No deadband is currently evident in inspected fixture data; only emit when authored.
4. Remove direct `cnx` in compiler; leave `hasConnectionPoint` and `connectsAt`. The inference rules and SHACL queries must run over inferred graph, or regressions may falsely report missing connections.
5. Emit `executes` for eligible Controller hosts. Existing control hosts include AHU (not currently declared Controller) and System-only logical host; don't blindly convert every `hostedBy` relation. If modeling AHU as Controller is warranted, assert that class only when project semantics support it; otherwise preserve application hosting for the unsupported host class.
6. Add explicit catalog/source facts for coil subtype and water subtype, then emit matching RDF types and medium values on each relevant ConnectionPoint and Connection. Do not infer hot vs chilled just from generic `water`; the fixture name “Chilled water coil” is not a machine-readable semantic field. A chilled coil should be CoolingCoil + Role-Cooling and chilled-water medium where appropriate; a heating coil should be HeatingCoil + Role-Heating and hot-water medium.
7. A12 also requires moving app triples including embedded source JSON into a named application graph. Current compiler produces one default `Graph`; `semantic.rs:98–132` emits `app:sourceProject` there. This is a graph-model/API change beyond term substitution and should be included in acceptance review.

## SPARQL witnesses

Run against the emitted graph with the pinned ontology and its SHACL rules loaded. Prefixes used below:

```sparql
PREFIX s223: <http://data.ashrae.org/standard223#>
PREFIX rdf:  <http://www.w3.org/1999/02/22-rdf-syntax-ns#>
PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#>
PREFIX app:  <urn:ace:s223-portal:>
```

Find boundary points that are actually connected to a Connection (should be empty):

```sparql
SELECT ?system ?cp ?connection WHERE {
  ?system a s223:System; s223:hasBoundaryConnectionPoint ?cp .
  ?connection a s223:Connection; s223:cnx ?cp .
}
```

Find legacy air role literals (should be empty):

```sparql
SELECT ?cp ?role WHERE {
  ?cp app:airBoundaryRole ?role
}
```

Witness role terms as S223 resources, not literals:

```sparql
SELECT ?cp ?role WHERE {
  VALUES ?role { s223:Role-OutdoorAirIntake s223:Role-Supply s223:Role-Return
                 s223:Role-Exhaust s223:Role-Relief }
  ?cp s223:hasRole ?role .
  ?role a/rdfs:subClassOf* s223:EnumerationKind-Role .
}
```

Find property links whose target is not quantitative (should be empty; ontology SHACL also checks class):

```sparql
SELECT ?property ?predicate ?target WHERE {
  VALUES ?predicate { s223:hasSetpoint s223:hasDeadband }
  ?property ?predicate ?target .
  FILTER NOT EXISTS { ?target a/rdfs:subClassOf* s223:QuantifiableProperty }
}
```

Witness Controller execution and detect FunctionBlocks still only app-hosted (review these rows):

```sparql
SELECT ?host ?function WHERE {
  ?host a s223:Controller; s223:executes ?function .
  ?function a s223:Function .
}
```

Find source assertions of `cnx` that remain in compiler output before ontology inference (should be empty if querying raw, uninferred emitted graph):

```sparql
SELECT ?s ?o WHERE { ?s s223:cnx ?o }
```

Witness explicit water and coil semantics:

```sparql
SELECT ?resource ?type WHERE {
  VALUES ?type { s223:Water-ChilledWater s223:Water-HotWater
                 s223:CoolingCoil s223:HeatingCoil }
  ?resource rdf:type ?type .
}
```

Check that no chilled/hot media are both assigned to the same Connection or ConnectionPoint (should be empty):

```sparql
SELECT ?resource WHERE {
  ?resource s223:hasMedium s223:Water-ChilledWater, s223:Water-HotWater .
}
```

The ontology's expected SHACL effects are particularly direct: boundary points outside System membership report (SystemShape lines 6181–6191); unqualified/unmapped dangling points create ConnectionPoint Info findings (9085–9101); boundary points suppress the contained-child mapping suggestion (9170–9185); invalid role values fail the EnumerationKind-Role class constraint (9103–9106); setpoint/deadband target types and dimensional mismatches are checked on QuantifiableProperty (9270–9430); CoolingCoil/HeatingCoil require their respective Cooling/Heating roles (6348–6357, 6520–6529). Removing direct `cnx` is safe only when inference runs before these downstream SHACL checks and graph exports.
