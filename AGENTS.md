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
