# Quiz receiver: current-sheet-only scope

Receiver **1.2.0** restores the user's required family pattern:
`@OnlyCurrentDoc`, exactly `spreadsheets.currentonly`, and
`SpreadsheetApp.getActiveSpreadsheet()` for the bound destination workbook.
No file-ID/URL opening, Drive scope or external-request scope is present.

The earlier 1.1 proposal broadened permissions to use a stored workbook ID.
That tradeoff conflicted with the user's requirement and has been removed.
The HMI, CDL and BACnet example receivers use bound-workbook access with the
narrow scope; this receiver now follows that pattern. If the binding is missing,
GET/POST fail with a setup diagnostic and write nothing; permissions never expand.

All 15 web unit/client/content/receiver checks pass, including exact manifest
scope, annotation, no broader access methods, normal bound-workbook writes,
missing-binding failure, ignored visitor workbook IDs, real client payloads,
locking and deduplication. See `receiver-currentonly-tests.log` and `AGENTS.md`.
These are local mock checks. Live Google Sheets verification awaits the user's
newly deployed `/exec` URL; no live write is claimed.
