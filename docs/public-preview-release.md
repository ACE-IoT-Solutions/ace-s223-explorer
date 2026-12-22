# Public educational preview candidate

Prepared December 20, 2026. This is a release checklist, not a publication receipt.
The currently hosted release and its evidence remain identified separately in
[`verification/release.md`](../verification/release.md).

The release demonstrates additive S223 modeling, independently derived views,
shared ACE CDL inspection, selected control execution and bounded sensible
thermal simulation. It is an educational preview, not a commissioned controller,
building design tool or whole-building energy certification.

## Required before publication

- [x] Select source, fixtures and reviewed evidence explicitly. Keep historical
  scratch artifacts, generated executables, caches and participant data out.
- [x] Verify the selected candidate's oracle inputs and evidence packaging from
  an exported Git index, without relying on untracked working-directory files.
- [x] Require generated conformance, published OBC benchmarks and building-physics
  jobs before Pages deployment. A configured job is not an executed pass.
- [x] Enforce Validation receipt packaging and worked thermal-input asset checks
  in deployment as well as ordinary CI.
- [x] Complete current local native, generated-contract, WASM and browser
  acceptance: 599 Rust, 69 frontend and 44 Python guard tests; 51 development and
  51 production-path browser checks. One isolated receiver fixture is skipped
  in each local browser run. [Executed local receipt](../verification/public-preview-2026-12-20/result.json).
  The first Linux benchmark run exposed package-cache-dependent Modelica
  discovery. The harness now loads pinned dependencies explicitly; all 47 local
  Python guard tests pass. [Failure and follow-up evidence](../verification/public-preview-2026-12-20/linux-loader-followup/result.json)
  retains the original failure and pending Linux retry separately.
- [ ] Run the candidate's independent benchmark jobs on Linux and retain their
  actual outcomes. Existing December 14–15 local physical captures remain dated
  and scoped to their recorded inputs and binaries.
- [ ] Verify the exact deployed candidate, including production base paths,
  workers, imports/exports, final Validation navigation and receipt links.
- [ ] Record the published source commit, build identities, CI runs and hosted
  acceptance. Review Validation without turning older captures into new passes.

## Preview limits and remaining review work

The seventh-pass A34/A35/B29/C18 findings remain a follow-up ledger, rather than
a blanket claim of closure. Later checks supersede only the behavior they
actually exercise. The interactive speed target, complete layer-input accounting,
learning/example consistency and human curriculum/source review remain separate
from bounded automated workflow checks.

The generated full-AHU economizer direction finding needs an independent
behavioral resolution. Agreement with the same imported source does not close
it; the selected published reset, fan and terminal benchmarks do not establish
correctness of every generated AHU configuration. Generated control remains
experimental. Human APAR/Addendum p source comparison remains pending.

The shipped CDL runtime includes the exact local `cdl-blocks` and `cdl-exec`
patches declared in `Cargo.toml`, with the source retained under `vendor/`.
Do not describe it as an unmodified upstream release. Replacing these patches
requires a separate dependency update and regression verification.

The final [Validation page](../web/src/components/ValidationPage.vue) describes
the actual physical checks and omissions. Whole-building/annual performance,
BESTEST/BOPTEST, automatic IFC/gbXML conversion, weather/solar/moisture models,
nonlinear radiation and field calibration are future scope. Their absence does
not prevent this explicitly scoped educational preview.

## Local acceptance

Use the single current preview at `http://127.0.0.1:4191/`:

```sh
python3 scripts/check-release-inputs.py
RUSTUP_TOOLCHAIN=1.85.0 sh scripts/check-rust.sh
npm test --prefix web
npm run quiz:review:check --prefix web
npm run quiz:quality:check --prefix web
npm run build --prefix web
cd web
npx playwright test --config playwright.local.config.ts
```

The local config attaches to the existing preview and starts no extra servers.
Restart that preview in place to exercise built assets. The isolated mocked
remote-receiver case runs in CI's fixture configuration; local acceptance does
not prove live Google Sheets delivery. A hosted run must not submit real rows.
