# Native operator display checkpoint

Production rendering and telemetry interpretation live in `s223-graphics`, exposed
through the public WASM `render_operator` function. The browser transports typed
records and renders the returned SVG/readings. `operator-generated.ts` is generated
from the actual Rust request and response types.

RDF-derived Scene bindings retain exact original Property/owner IRIs, quantity
kinds and enumeration kinds. QUDT converts absolute and delta quantities correctly;
declared Boolean channels require zero/one, and use true/false text. No unit IRI
tail or sensor-fault inference is substituted for missing metadata.

The native engineering SVG uses ACE semantic theme tokens and standalone light
fallbacks. Physical services have separate classes/styles; arrows require actual
inlet/outlet evidence. Each owner's telemetry occupies reserved space below the
independently routed diagram, clear of components, headers and routes. An actual
APAR fault outlines the exact handler once and retains every active rule number.

Evidence:

- `b14-native-operator.log`: 29/29 graphics tests, including exact-property binding,
  affine versus delta conversion, duplicate/timeline/index/future-data rejection,
  declared Boolean validation, quantitative dimension rejection, multi-reading
  layout, service classes and proven flow arrows.
- `b14-operator-physical-native.log`: 3/3 public API and physical end-to-end tests.
- `followups/native-operator-physical/`: healthy/fault SVG and JSON plus hashes.
  The actual native plant's mixed-air sensor bias reaches native APAR rule 27;
  one AHU is outlined, all 17 readings are good, Boolean values are readable, and
  energy remains conserved. The SVG was rendered and visually inspected.

Browser proof on the next coherent WASM module and the broader B13/B18 symbol,
interaction, and practitioner acceptance requirements remain separate gates.
