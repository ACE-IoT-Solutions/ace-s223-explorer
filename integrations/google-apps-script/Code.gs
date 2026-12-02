/** ACE S223 Explorer quiz receiver; setup fixes the server-side workbook destination. */
const RECEIVER_VERSION = '1.1.0';
const WORKBOOK_PROPERTY = 'S223_RESULTS_SPREADSHEET_ID';
const SHEET_NAME = 'S223 Quiz Results';
const HEADERS = Object.freeze(['Received At', 'Session ID', 'Email', 'Score', 'Total', 'Percentage', 'Started At', 'Completed At', 'Source URL', 'Bank Version', 'Question IDs', 'Answers', 'Incorrect Question IDs', 'Consent At', 'Privacy Notice URL', 'App ID', 'Question Revisions']);

function setupQuizResults() {
  const ss = SpreadsheetApp.getActiveSpreadsheet();
  if (!ss) throw new Error('Open Apps Script from the destination Sheet and run setupQuizResults.');
  ensureSheet_(ss);
  PropertiesService.getScriptProperties().setProperty(WORKBOOK_PROPERTY, ss.getId());
  return 'Results tab ready: ' + SHEET_NAME;
}

function configuredWorkbook_() {
  const id = PropertiesService.getScriptProperties().getProperty(WORKBOOK_PROPERTY);
  if (!id) throw new Error('Results destination is not configured. Run setupQuizResults from the destination Sheet.');
  return SpreadsheetApp.openById(id);
}

function doGet() {
  try {
    const sheet = configuredWorkbook_().getSheetByName(SHEET_NAME);
    if (!sheet) throw new Error('Results tab is missing. Run setupQuizResults.');
    checkHeaders_(sheet);
    return json_({ ok: true, service: 'ACE S223 Explorer quiz results', receiverVersion: RECEIVER_VERSION, storage: 'configured_workbook', resultSchemaVersion: 1 });
  } catch (error) {
    return json_({ ok: false, service: 'ACE S223 Explorer quiz results', error: String(error.message || error), receiverVersion: RECEIVER_VERSION });
  }
}

function doPost(event) {
  let sessionId = '';
  try {
    const raw = event && event.parameter && event.parameter.payload;
    if (typeof raw !== 'string' || !raw.length || raw.length > 50000) throw new Error('Missing or oversized quiz payload.');
    const payload = JSON.parse(raw);
    validate_(payload);
    sessionId = payload.sessionId;
    const result = appendOnce_(payload);
    return json_({ ok: true, duplicate: result.duplicate, sessionId: sessionId, message: result.duplicate ? 'This quiz result was already received.' : 'Your quiz result was recorded.' });
  } catch (error) {
    console.log(JSON.stringify({ event: 'rejected', sessionId: sessionId, receiverVersion: RECEIVER_VERSION }));
    return json_({ ok: false, error: String(error.message || error) });
  }
}

function validate_(p) {
  if (!p || p.version !== 1 || p.appId !== 'ace-s223-explorer') throw new Error('Unsupported quiz result.');
  if (p.website) throw new Error('Spam check failed.');
  if (typeof p.email !== 'string' || p.email.length > 254 || !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(p.email)) throw new Error('Enter a valid email address.');
  if (typeof p.sessionId !== 'string' || !/^[A-Za-z0-9-]{8,100}$/.test(p.sessionId)) throw new Error('Invalid session ID.');
  if (!Number.isInteger(p.total) || p.total < 1 || p.total > 100) throw new Error('Invalid quiz total.');
  const idPattern = /^[A-Za-z0-9][A-Za-z0-9_.:-]{0,99}$/;
  if (!Array.isArray(p.questionIds) || p.questionIds.length !== p.total || new Set(p.questionIds).size !== p.total || !p.questionIds.every(id => typeof id === 'string' && idPattern.test(id))) throw new Error('Invalid question IDs.');
  if (!p.answers || typeof p.answers !== 'object' || Array.isArray(p.answers) || Object.keys(p.answers).length !== p.total || !p.questionIds.every(id => Object.prototype.hasOwnProperty.call(p.answers, id) && Number.isInteger(p.answers[id]) && p.answers[id] >= 0 && p.answers[id] < 4)) throw new Error('Invalid answers.');
  if (!Number.isInteger(p.score) || p.score < 0 || p.score > p.total || !Number.isFinite(p.percentage) || Math.abs(p.percentage - p.score / p.total * 100) > 0.11) throw new Error('Invalid score.');
  if (!Number.isSafeInteger(p.bankVersion) || p.bankVersion < 1 || !Array.isArray(p.questionRevisions) || p.questionRevisions.length !== p.total || !p.questionRevisions.every(n => Number.isSafeInteger(n) && n > 0)) throw new Error('Invalid bank revision metadata.');
  if (!Array.isArray(p.incorrectQuestionIds) || new Set(p.incorrectQuestionIds).size !== p.incorrectQuestionIds.length || p.incorrectQuestionIds.length !== p.total - p.score || !p.incorrectQuestionIds.every(id => p.questionIds.includes(id))) throw new Error('Invalid missed-question list.');
  const isoTimestamp = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,3})?(?:Z|[+-]\d{2}:\d{2})$/;
  ['consentAt', 'startedAt', 'completedAt'].forEach(key => { if (typeof p[key] !== 'string' || p[key].length > 35 || !isoTimestamp.test(p[key]) || !Number.isFinite(Date.parse(p[key]))) throw new Error('Invalid ' + key + '.'); });
  if (Date.parse(p.consentAt) > Date.parse(p.startedAt) || Date.parse(p.startedAt) > Date.parse(p.completedAt)) throw new Error('Invalid event order.');
  if (typeof p.privacyNoticeUrl !== 'string' || p.privacyNoticeUrl.length > 2000 || !/^https?:\/\/[^\s]+$/.test(p.privacyNoticeUrl)) throw new Error('Privacy notice consent is required.');
  if (typeof p.sourceUrl !== 'string' || p.sourceUrl.length > 2000 || !/^https?:\/\/[^\s]+$/.test(p.sourceUrl)) throw new Error('Invalid source URL.');
}

function appendOnce_(p) {
  const lock = LockService.getScriptLock();
  lock.waitLock(10000);
  try {
    const sheet = ensureSheet_(configuredWorkbook_());
    const last = sheet.getLastRow();
    if (last > 1) {
      const found = sheet.getRange(2, 2, last - 1, 1).createTextFinder(p.sessionId).matchEntireCell(true).findNext();
      if (found) return { duplicate: true };
    }
    sheet.appendRow([new Date(), p.sessionId, sheetText_(p.email.toLowerCase()), p.score, p.total, p.percentage, p.startedAt, p.completedAt, p.sourceUrl, p.bankVersion, JSON.stringify(p.questionIds), JSON.stringify(p.answers), JSON.stringify(p.incorrectQuestionIds), p.consentAt, p.privacyNoticeUrl, p.appId, JSON.stringify(p.questionRevisions)]);
    SpreadsheetApp.flush();
    return { duplicate: false };
  } finally { lock.releaseLock(); }
}

function ensureSheet_(ss) {
  if (!ss) throw new Error('Configured workbook is unavailable. Run setupQuizResults from the destination Sheet.');
  const sheet = ss.getSheetByName(SHEET_NAME) || ss.insertSheet(SHEET_NAME);
  if (sheet.getLastRow() === 0) {
    sheet.getRange(1, 1, 1, HEADERS.length).setValues([HEADERS]);
    sheet.setFrozenRows(1);
    sheet.getRange(1, 1, 1, HEADERS.length).setFontWeight('bold');
  }
  checkHeaders_(sheet);
  return sheet;
}
function checkHeaders_(sheet) {
  const actual = sheet.getRange(1, 1, 1, HEADERS.length).getValues()[0];
  if (HEADERS.some((name, index) => actual[index] !== name)) throw new Error('Results tab headers do not match this receiver.');
}
function sheetText_(value) { const s = String(value); return /^\s*[=+\-@]/.test(s) ? "'" + s : s; }
function json_(value) { return ContentService.createTextOutput(JSON.stringify(value)).setMimeType(ContentService.MimeType.JSON); }
