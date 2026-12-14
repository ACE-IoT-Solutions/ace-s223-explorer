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
