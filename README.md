# ACE S223 Explorer

An ASHRAE Standard 223 learning portal with ten lessons, a glossary, guided labs,
revisioned practice questions, and a P&ID editor. The Vue frontend uses the same
Rust engine as the native CLI for RDF, SHACL validation and inference, Brick
presentation, graphics, fault detection, CDL/Modelica exports, and plant simulation.

[Open the learning portal](https://ace-iot-solutions.github.io/ace-s223-explorer/).
[Release verification](verification/release.md) records the deployed source,
CI checks, live browser flows, and receiver confirmation.

The editor document compiles to S223 RDF. Brick is a derived presentation layer.
The default AHU is physical `s223:AirHandlingUnit` Equipment, rendered as a
container around its `s223:contains` components. Child ports map to its physical
boundary ports. Logical Systems remain supported separately.
Editor function blocks use the official `s223:Function` class with documented
application metadata; the pinned ontology defines no `s223:FunctionBlock` class.
The portal is educational software, with explicit equipment, equation, and source
coverage. Its corpus checks do not establish universal standards conformance.

See the [roadmap](docs/plans/README.md), [API contract](contracts/api.md),
[semantic profile](contracts/semantic-validation.md), and
[verification evidence](verification/README.md).
The [public-preview checklist](docs/public-preview-release.md) records the current
candidate's scope, release gates and remaining review work.

## Run locally

Install Rust 1.85 with `wasm32-unknown-unknown` and `rustfmt`, Node 22, and
`wasm-pack` 0.15.1. The packaging tool may use a current host compiler; the engine
is built and tested with Rust 1.85.

```sh
rustup toolchain install 1.85.0 --component rustfmt --target wasm32-unknown-unknown
cargo +stable install wasm-pack --version 0.15.1 --locked
RUSTUP_TOOLCHAIN=1.85.0 scripts/build-wasm.sh
npm ci --prefix web
npm run dev --prefix web
```

Use **http://127.0.0.1:4191/** for the current local app. Vite uses this fixed port and fails if it is already occupied; update or restart that server rather than launching another app preview. Before using a production preview, build the current source. Historical comparison builds are retained on disk, with no separate app servers. In Workspace, choose a model example
and use the Model pane to edit or compile it. The layer switcher opens HMI, Brick,
Analytics, Simulation, Control and RDF. Learning pages load without the semantic
engine.

## Verify

```sh
RUSTUP_TOOLCHAIN=1.85.0 scripts/check-rust.sh
node scripts/check-wasm.mjs
node scripts/check-published-models.mjs
node scripts/check-branched-wasm.mjs
python3 -m pip install rdflib==7.6.0 pyoxigraph==0.5.13
python3 scripts/check-reference-equivalence.py
npm test --prefix web
npm run quiz:review:check --prefix web
npm run build --prefix web
cd web
npx playwright install chromium
npx playwright test
npx playwright test --config playwright.production.config.ts
```

The independent TopBraid/Jena reference can be reproduced with a JDK 17 and
`scripts/reference_topbraid.py`; its archive and all ontology inputs are pinned.
[Reference notes](verification/topbraid-reference.md) explain scope and historical
comparison differences. Authored code follows the 500-line file limit; third-party
sources and generated/data artifacts retain their upstream forms.

## Hosting and quiz results

The `deploy` branch workflow builds and verifies the static portal before GitHub
Pages publication. Production deployment evidence is recorded separately from
local test results. Run the same browser acceptance checks against a deployed
portal with `PORTAL_URL=https://HOST/PATH/ npx playwright test --config
playwright.live.config.ts` from `web/`.

Quiz results remain in browser storage by default. Optional Google Sheets
collection uses a separately deployed Apps Script receiver; follow its
[setup instructions](integrations/google-apps-script/README.md) and configure the
`QUIZ_RESULTS_ENDPOINT` repository secret and set the `QUIZ_RESULTS_MODE`
repository variable to `remote` before building. Builds default to browser-local
storage. A readable response
with the matching session ID is required before the portal confirms storage.
The configured receiver uses version 1.2.0, the bound workbook, and only
`spreadsheets.currentonly`; [actual delivery evidence](verification/receiver-live-delivery.json)
records a readable acknowledgement and deduplicated retry.

CDL/CXF inspection uses the published ACE CDL Explorer inspector, diagram engine and Vue viewer. See [shared CDL visualization](docs/shared-cdl-diagrams.md) for package versions and the boundary with S223 authoring and physical-system graphics.
