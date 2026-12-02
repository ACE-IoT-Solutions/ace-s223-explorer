# Portal development

The Vue application consumes the actual Rust/WASM module generated under `pkg/`.
Domain compilation and validation are not reimplemented in the frontend.

From the repository root:

```sh
sh scripts/build-wasm.sh
npm ci --prefix web
npm run dev --prefix web
```

Build and verify:

```sh
npm run build --prefix web
npm test --prefix web
cd web
npx playwright test
npx playwright test --config playwright.production.config.ts
```

The Playwright configuration starts the local server on port 4173 when needed.
It also starts a separate mock-receiver build on port 4174 for acknowledgement tests.
The production configuration tests the built `dist/` through a preview on port 4183,
including emitted worker/WASM asset paths. All test-owned servers stop afterward.
Install the matching browser once with `npx playwright install chromium` if it is
not available. The production build uses relative asset URLs for GitHub Pages.

Project persistence is local to the browser. Export JSON to transfer or back up a
project. Import and compile pass through the Rust migration/compiler boundary.
Structural validation must not be confused with complete SHACL conformance.

Content authors use [the content contract](../contracts/content.md). Empty content
arrays are an authoring placeholder and do not satisfy the launch requirements.
The current status of each package is recorded in
[the workstream plan](../docs/plans/02-web-app.md) and `verification/`.

The Pages workflow triggers on the `deploy` branch or manual dispatch. A workflow
file and a successful local build do not prove a production deployment. Root
coordination verifies the publishing identity, required gates and deployed URL.
