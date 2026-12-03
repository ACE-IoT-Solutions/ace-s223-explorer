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
The deployed 1.2.0 receiver also passed actual browser delivery and an identical
session retry: both acknowledgements were readable and matched the session, with
`duplicate:false` then `duplicate:true`. Exactly one intentional synthetic record
was submitted. See `receiver-live-health.json` and `receiver-live-delivery.json`.
The endpoint is stored as the GitHub repository secret `QUIZ_RESULTS_ENDPOINT`;
its value is not included in these evidence files.

The published portal also passed an actual hosted-origin retry of the existing
session. Its configured endpoint hash matches the supplied Workspace URL, and
the readable 200/CORS reply confirms `duplicate:true`. No new rows were created.
See [hosted-origin evidence](receiver-hosted-origin.json).
