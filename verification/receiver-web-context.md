# Quiz receiver web-app execution context

Release 1.1 fixes the previous receiver's reliance on `getActiveSpreadsheet`
during HTTP requests. Google's [bound-script documentation](https://developers.google.com/apps-script/guides/bound#special_methods)
limits that convenience method to editor/menu/dialog/sidebar/trigger contexts;
it is unavailable in web apps. The old always-active mock could not detect this.

Setup now records its destination workbook ID in server-side Script Properties.
GET and POST open that exact configured ID using `SpreadsheetApp.openById`, with
the required Sheets OAuth scope. A visitor-supplied spreadsheet ID is ignored.
Payload validation, locking, session deduplication and acknowledgements are intact.

The receiver mock now makes the active spreadsheet null for real-client delivery
and retry tests, checks health/receipt under that context, verifies the fixed ID,
and proves missing setup returns an error without writing. All fifteen current
web unit/client/content/receiver checks pass. This is an execution-context
regression backed by platform documentation, not a claim of live Google execution.
No spreadsheet or production endpoint has been deployed or written.
