# ACE S223 Explorer quiz results receiver

This optional Google Apps Script endpoint records a completed quiz round in a dedicated tab of its bound spreadsheet. It validates the record envelope, requires an email and consent timestamp, stores one row per unique session, and returns a readable JSON acknowledgement. It has no CRM integration and makes no outbound requests.

The portal has a consent-bound delivery adapter. With no configured endpoint,
practice remains in the browser. Client and receiver behavior are verified with
mocked requests and a real 1.2.0 deployment. The real browser probe received a
matching acknowledgement and a duplicate retry without adding a second record;
see `verification/receiver-live-delivery.json`. The user supplied the endpoint,
which is stored as the repository Actions secret.

## Configure and deploy

1. Create or select the destination Google Sheet, then open **Extensions → Apps Script** from that Sheet.
2. Replace `Code.gs` and `appsscript.json` with the files in this directory. If the manifest is hidden, open **Project Settings** and enable its display in the editor; see [Google's manifest instructions](https://developers.google.com/apps-script/concepts/manifests).
3. Save, select `setupQuizResults`, and run it from the Sheet's script editor. Authorize access to the current spreadsheet only. This creates the **S223 Quiz Results** tab and its header row in the bound workbook.
4. Deploy as a **Web app**. For this public portal's unauthenticated form POST, execute as the owner and grant access to the intended learners without an interactive Google sign-in. Copy the deployment URL into the app's quiz-result endpoint setting.
5. Open the `/exec` URL with GET and confirm the health response has `ok: true`. Submit a test only to a Sheet you control.

Set `VITE_QUIZ_RESULTS_ENDPOINT` in `web/.env.local` for a local build, using
`web/.env.example` as the template. Use an HTTPS
`https://script.google.com/macros/s/DEPLOYMENT_ID/exec` URL or its Workspace form
`https://script.google.com/a/macros/DOMAIN/s/DEPLOYMENT_ID/exec`; editor `/dev` URLs,
credentials, query parameters and other hosts are rejected. Restart Vite or rebuild
after changing the URL. The URL is public collection configuration, not a secret.
The Pages build uses the repository Actions secret `QUIZ_RESULTS_ENDPOINT` only
when the repository variable `QUIZ_RESULTS_MODE` is explicitly set to `remote`.
Otherwise it builds browser-local practice, including when an organization has
an endpoint secret. Set both values after deploying and verifying this receiver.
A static deployment cannot read a later environment change without rebuilding.

The browser posts a form field containing the completed result. It reports
**Results storage confirmed** only after a readable `ok: true` response containing
the matching session ID. Network failures, HTML login pages, opaque responses,
and mismatched acknowledgements remain unconfirmed and offer a retry with the
same session ID. The receiver's lock and deduplication make that retry idempotent.

The consent form explains browser storage and, when configured, completed-round
submission. Email and consent are remembered separately from practice progress;
resetting quiz progress retains the participant, while **Change email** clears the
participant and active round. Enabling or changing collection invalidates prior
local-only consent and rounds instead of uploading old results. History summaries
contain scores and bank versions without email. Progress and history are per
browser, not an authenticated cross-device transcript.

Receiver 1.2.0 follows the family examples: `@OnlyCurrentDoc`, the single
`spreadsheets.currentonly` scope, and the workbook bound to this script. It never
opens another file by ID or URL, and request data cannot select a workbook. If
that binding is unavailable, it returns a setup/binding error; it does not fall
back to broader permissions. Save both updated files before creating a new
web-app version; the health response identifies `receiverVersion: "1.2.0"` and
`storage: "bound_workbook"`.

## POST protocol

Send a form field named `payload` containing JSON. Version 1 requires `appId: "ace-s223-explorer"`, a unique 8–100 character alphanumeric/hyphen `sessionId`, syntactically valid `email`, ISO 8601 timestamps with an explicit UTC offset for `consentAt`, `startedAt`, and `completedAt` in that order, `privacyNoticeUrl` and `sourceUrl` HTTPS/HTTP URLs, positive `bankVersion`, distinct `questionIds`, matching `questionRevisions`, an answer index from 0 through 3 per question, and consistent score/percentage/missed-question fields. The validated `sourceUrl` is retained in its own Sheet column. Maximum payload size is 50 KB; one round is capped at 100 items. An optional `website` honeypot field must be empty.

The receiver stores the submitted answers and score as provided after validating their structure and internal consistency. It does not have the question bank or answer key and does not independently rescore. It serializes writes under a script lock and deduplicates by session ID. A retry receives `{ok:true, duplicate:true, ...}` and does not add a second row. Successful first receipt returns a readable confirmation. Rejections return `{ok:false,error:string}`.

The email and consent fields make this a personal-data collection endpoint. Add a privacy notice suitable for the deployment and configure its URL in the client. Set spreadsheet sharing and web-app access deliberately. The user owns deployment and access settings. The verified deployment retains current-sheet-only access.
