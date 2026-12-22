# Project instructions

The Google Sheets quiz receiver must remain bound to its destination workbook.
Preserve the user's current-sheet-only pattern:

- Keep `@OnlyCurrentDoc` and only the
  `https://www.googleapis.com/auth/spreadsheets.currentonly` OAuth scope.
- Use the bound workbook; do not add `openById`, `openByUrl`, full-spreadsheet,
  Drive, or external-request access as a workaround.
- If the bound workbook is unavailable, fail with a binding/setup diagnostic.
  Never broaden permissions to make that path succeed.
- Keep regression checks for the exact manifest scope and absence of broader
  access methods. Live receiver verification requires the user's deployed URL.

## Local preview

- Use `http://127.0.0.1:4191/` as the single current app preview address.
- Update or restart that preview in place. Do not leave older app builds running
  on additional ports unless the user explicitly requests a comparison server.
- Keep historical comparison artifacts on disk, rather than as live app servers.
- Port 4184 may serve rendered review/evidence documents; it is not another app build.

## Validation page — required for every feature release

- Keep the final portal page, **Validation** (`#validation`,
  `web/src/components/ValidationPage.vue`), accurate with **every feature release**.
  Review it as part of release completion, including features that leave the
  existing validation scope unchanged.
- Update checked behavior, limits, failures, blocked cases and pending checks for
  every added or changed feature. Run the checks appropriate to that change and
  link the actual evidence. A feature without executed evidence must remain
  explicitly pending or unvalidated; do not infer a pass from implementation,
  catalog coverage, a configured CI job or a test count.
- Keep independent physical/control reference execution separate from native/WASM
  parity, semantic conformance, browser checks and external-reference-only runs.
  A passing external building reference does not validate our native building
  solver. Preserve documented detection limits and accuracy assumptions.
- Identify the captured inputs, source/tool/binary versions and dates. Distinguish
  local evidence from published-release/hosted verification. Do not recertify a
  newer build or update a validation date merely because code was released.
- Maintain `data/validation-review.json` and the explicitly selected receipt paths
  in `scripts/package-validation-status.py`. Preserve historical captures; add new
  evidence rather than overwriting old receipts. Update the page's claims and the
  packager's scope guards together when validation status changes.
- Run `python3 scripts/package-validation-status.py` after reviewed updates, then
  `python3 scripts/package-validation-status.py --check`. Verify the final navigation
  position and evidence links with the current browser acceptance check, including
  production base paths. Keep CI's packaging check enabled. Never publish secrets,
  participant data or an unreviewed directory of files as validation evidence.
