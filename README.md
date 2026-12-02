# ACE S223 Explorer

A learning portal and P&ID authoring environment for ASHRAE Standard 223.
Implementation is in progress. The full scope and completion gates are in the
[roadmap](docs/plans/README.md), derived from the [source plan](docs/plans/source-plan.md).

The intended architecture is a Rust workspace for semantic modeling, validation,
generation and simulation, with a Vue/TypeScript frontend under `web/`. The editor
document compiles to S223 RDF; Brick provides a derived presentation view. CDL
implementations connect through the official `s223:Function` class and documented
application metadata for implementation and property bindings. The source plan's
FunctionBlock name is an editor concept; it is not a class in the pinned ontology.

The [browser contract](contracts/api.md) documents the project format and JSON
boundary. Native and WASM execution must share the same Rust domain logic.

This repository currently has no verified production deployment. Workstream
completion requires recorded acceptance evidence, including official ontology
validation and inference, browser learning/editor flows, exports and simulation.
Refer to `verification/` as checks become available; do not interpret a crate or
page existing as evidence of complete support for the standard.
