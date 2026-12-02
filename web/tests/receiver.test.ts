import assert from "node:assert/strict";
import fs from "node:fs";
import test from "node:test";
import vm from "node:vm";
import { fileURLToPath } from "node:url";
import type { QuizQuestion } from '../src/data/content';
import { completeRound, emptyProgress, recordAnswer, resultPayload, roundQuestions, startRound } from '../src/lib/quiz';

const receiverFile = fileURLToPath(new URL("../../integrations/google-apps-script/Code.gs", import.meta.url));
const manifestFile = fileURLToPath(new URL("../../integrations/google-apps-script/appsscript.json", import.meta.url));

function receiver() {
  const rows: unknown[][] = [];
  const sheet = {
    getLastRow: () => rows.length,
    setFrozenRows: () => {},
    appendRow: (row: unknown[]) => rows.push(row),
    getRange: (r: number, c: number, n = 1, w = 1) => ({
      setValues: (values: unknown[][]) => values.forEach((line, i) => line.forEach((value, j) => { (rows[r - 1 + i] ??= [])[c - 1 + j] = value; })),
      getValues: () => Array.from({ length: n }, (_, i) => Array.from({ length: w }, (_, j) => rows[r - 1 + i]?.[c - 1 + j] ?? "")),
      setFontWeight: () => {},
      createTextFinder: (id: string) => ({ matchEntireCell: () => ({ findNext: () => { const i = rows.findIndex((line, row) => row > 0 && line[1] === id); return i < 0 ? null : { getRow: () => i + 1 }; } }) }),
    }),
  };
  const spreadsheet = { getId: () => 'fixed-results-workbook', getSheetByName: () => rows.length ? sheet : null, insertSheet: () => sheet };
  let active: typeof spreadsheet | null = spreadsheet;
  const properties = new Map<string, string>();
  const opened: string[] = [];
  let lockCount = 0;
  const context = vm.createContext({
    console: { log: () => {} },
    SpreadsheetApp: { getActiveSpreadsheet: () => active, openById: (id: string) => { assert.equal(id, 'fixed-results-workbook'); opened.push(id); return spreadsheet; }, flush: () => {} },
    PropertiesService: { getScriptProperties: () => ({ getProperty: (key: string) => properties.get(key) ?? null, setProperty: (key: string, value: string) => properties.set(key, value) }) },
    LockService: { getScriptLock: () => ({ waitLock: () => lockCount++, releaseLock: () => lockCount-- }) },
    ContentService: { MimeType: { JSON: "json" }, createTextOutput: (text: string) => ({ setMimeType: () => JSON.parse(text) }) },
  });
  vm.runInContext(fs.readFileSync(receiverFile, "utf8"), context);
  return { context, rows, opened, webAppMode: () => { active = null; }, get lockCount() { return lockCount; } };
}

const validPayload = () => ({
  version: 1, appId: "ace-s223-explorer", sessionId: "session-12345678", email: "learner@example.com",
  consentAt: "2026-01-01T00:00:00Z", privacyNoticeUrl: "https://example.com/privacy", sourceUrl: "https://example.com/quiz",
  startedAt: "2026-01-01T00:00:00Z", completedAt: "2026-01-01T00:05:00Z", bankVersion: 1,
  questionIds: ["q-one", "q-two"], questionRevisions: [1, 1], answers: { "q-one": 2, "q-two": 1 },
  score: 1, total: 2, percentage: 50, incorrectQuestionIds: ["q-one"],
});

test("receiver stores one consent-bearing result and deduplicates a retry", () => {
  const app = receiver();
  assert.match(app.context.setupQuizResults(), /S223 Quiz Results/);
  app.webAppMode();
  assert.equal(app.context.doGet().storage, 'configured_workbook');
  const event = { parameter: { payload: JSON.stringify({ ...validPayload(), spreadsheetId: 'visitor-cannot-choose-a-destination' }) } };
  const first = app.context.doPost(event);
  const second = app.context.doPost(event);
  assert.equal(first.ok, true);
  assert.match(first.message, /recorded/);
  assert.equal(second.duplicate, true);
  assert.match(second.message, /already received/);
  assert.equal(app.rows.length, 2);
  assert.equal(app.rows[1]![2], "learner@example.com");
  assert.equal(app.rows[1]![8], validPayload().sourceUrl);
  assert.equal(app.rows[1]![13], validPayload().consentAt);
  assert.equal(app.lockCount, 0);
  assert.deepEqual([...new Set(app.opened)], ['fixed-results-workbook']);
});

test("receiver rejects malformed or inconsistent data without writing", () => {
  const app = receiver();
  app.context.setupQuizResults();
  const p = validPayload();
  for (const edit of [{ appId: "other-app" }, { score: 0 }, { email: "bad" }, { answers: { ...p.answers, extra: 1 } }, { consentAt: "bad" }, { consentAt: "2026-01-01T00:06:00Z" }, { startedAt: "January 1, 2026" }]) {
    assert.equal(app.context.doPost({ parameter: { payload: JSON.stringify({ ...p, ...edit }) } }).ok, false);
  }
  assert.equal(app.context.doPost({ parameter: { payload: "x".repeat(50001) } }).ok, false);
  assert.equal(app.rows.length, 1);
  assert.equal(app.lockCount, 0);
});

test("receiver uses its configured workbook in web-app context and has no outbound integration", () => {
  const manifest = JSON.parse(fs.readFileSync(manifestFile, "utf8"));
  assert.deepEqual(manifest.oauthScopes, ["https://www.googleapis.com/auth/spreadsheets"]);
  const code = fs.readFileSync(receiverFile, "utf8");
  assert.doesNotMatch(code, /@OnlyCurrentDoc|openByUrl|UrlFetchApp|Pipedrive|CRM/);
  const app = receiver(); app.webAppMode();
  assert.equal(app.context.doGet().ok, false);
  assert.equal(app.context.doPost({ parameter: { payload: JSON.stringify(validPayload()) } }).ok, false);
  assert.equal(app.rows.length, 0);
});

test('real client payload with fourteen correct answers is accepted and retry stays idempotent', () => {
  const bank: QuizQuestion[] = JSON.parse(fs.readFileSync(new URL('../src/data/questions.json', import.meta.url), 'utf8'));
  const progress = emptyProgress();
  const participant = { email: 'learner@example.invalid', consentAt: '2026-12-02T12:00:00.000Z', privacyNoticeUrl: 'https://example.test/privacy', endpoint: null };
  progress.round = startRound(bank, progress, participant, 1, 'session-client-contract', '2026-12-02T12:00:01.000Z');
  roundQuestions(progress.round, bank).forEach((question, index) => {
    progress.round!.index = index;
    recordAnswer(progress, bank, index === 0 ? (question.correctIndex + 1) % 4 : question.correctIndex, '2026-12-02T12:00:02.000Z');
  });
  completeRound(progress, bank, '2026-12-02T12:01:00.000Z');
  const payload = resultPayload(progress.round, bank, 'https://example.test/#quiz');
  const app = receiver(); app.context.setupQuizResults(); app.webAppMode();
  const event = { parameter: { payload: JSON.stringify(payload) } };
  assert.equal(app.context.doPost(event).ok, true);
  assert.equal(app.context.doPost(event).duplicate, true);
  assert.equal(app.rows.length, 2);
  assert.equal(app.rows[1]![3], 14);
  assert.equal(app.rows[1]![5], 93.33);
});
