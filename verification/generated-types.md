# Browser type contract

Project, diagnostic and equipment-template TypeScript types are generated from
Rust serialization types with `ts-rs`, in `contracts/generated.ts`.

```sh
cargo run -p pid-model --bin export-types
cargo run --locked -p pid-model --bin export-types -- --check
```

The second command performs a byte-for-byte drift check and exits nonzero on
differences or a missing file. The web app re-exports these definitions from
`web/src/types/project.ts`. WASM-specific response and capability envelopes are
still locally declared there and require further generation/contract coverage.

Verified after adding derives: all 11 native tests pass; the generated-file check
passes; the native workspace still checks with Rust 1.85.0. The GitHub workflow
defines those gates, but no hosted CI run has occurred yet.
