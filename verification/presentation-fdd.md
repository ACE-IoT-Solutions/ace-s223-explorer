# A5–A7 presentation and FDD evidence

- Brick source is the official v1.5.0 release `Brick-only.ttl`, pinned by SHA-256 in
  `ontology/brick/README.md`. `brick-view` maps only explicit supported equipment classes, retains
  each graph subject IRI, records ontology URL/version, and emits `UnsupportedBrickMapping` for
  unsupported equipment classes. Graph `contains` and `encloses` yield Brick `hasPart` containers;
  directed graph connections and child-port `mapsTo` paths yield Brick `feeds` relations with
  source connection/port IDs retained. Ports and connection resources are excluded. This is a presentation
  projection; it does not establish Brick or S223 conformance.
- `cargo test -p brick-view -p s223-graphics -p s223-fdd`: passed (8 unit tests; doc tests passed).
  Coverage: official Brick class checks, graph-derived containers/`hasPart`/mapped `feeds`; graph-derived
  symbols, mapped edges, graph QUDT bindings and SVG escape;
  generated topology-bound FDD rule and missing prerequisites; healthy/fault/missing series,
  insufficient samples and unit mismatch.
- Graphics consumes RDF types, `connectsAt`, `hasConnectionPoint`, and child-port `mapsTo` chains.
  A mutation test removes a graph connection and changes a graph unit with the project unchanged.
  Junction and DomainSpace use distinct SVG glyphs. Project data supplies labels, placement and route waypoints. The SVG renderer has
  distinct fan, damper, coil, valve, filter, pump, VAV, Junction, DomainSpace and temperature sensor glyphs. Sensor observed-property bindings attach to graph sensor symbols without fabricating `hasProperty`.
- FDD selects an educational low supply-air temperature rule when the graph has an AHU-contained coil connected to another AHU-contained component through graph connection and mapped-port paths,
  and a graph-bound temperature observation owned by that AHU in degrees Celsius. Its illustrative 8 °C threshold is
  not an operational alarm. Evaluation uses exact property identifiers and unit IRIs; it does no
  implicit conversion and reports Unknown with diagnostics for absent data, unit mismatch, invalid
  windows, or too few finite in-window samples.
- `RUSTC=/Users/acedrew/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc cargo check --target wasm32-unknown-unknown -p brick-view -p s223-graphics -p s223-fdd`: passed. The explicit rustup compiler path is required in this workspace because the default Homebrew `rustc` does not resolve the installed rustup WASM target.
