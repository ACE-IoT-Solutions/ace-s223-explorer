import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const bankPath = path.join(root, "web/src/data/questions.json");
const bank = JSON.parse(fs.readFileSync(bankPath, "utf8"));
const bankVersion = Number(fs.readFileSync(path.join(root, "web/src/data/content.ts"), "utf8").match(/questionBankVersion = (\d+)/)[1]);
const escape = (value) => String(value).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const csvCell = (value) => `"${String(value ?? "").replaceAll('"', '""')}"`;
const columns = ["bankVersion", "id", "revision", "topic", "difficulty", "sectionIds", "prompt", "turtle", "choiceA", "choiceB", "choiceC", "choiceD", "correctAnswer", "explanation", "sourceIds", "lessonIds", "reviewNotes"];
const csv = [columns, ...bank.map((q) => [bankVersion, q.id, q.revision, q.topic, q.difficulty, q.sectionIds.join("; "), q.prompt, q.turtle ?? "", ...q.choices, String.fromCharCode(65 + q.correctIndex), q.explanation, q.sourceIds.join("; "), q.lessonIds.join("; "), ""])].map((r) => r.map(csvCell).join(",")).join("\r\n") + "\r\n";
const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>ACE S223 Explorer question review</title><style>body{font:16px/1.5 system-ui,sans-serif;margin:2rem;color:#18212b}table{border-collapse:collapse;width:100%}th,td{border:1px solid #aab4bf;padding:.7rem;vertical-align:top;text-align:left}th{background:#edf1f5}li{margin:.25rem 0}small{display:block;color:#52606d;overflow-wrap:anywhere}h1{font-size:2rem}.answer{background:#e8f5e9;padding:.5rem}</style></head><body><h1>ACE S223 Explorer · question review</h1><p>Bank ${bankVersion}: ${bank.length} revisioned questions. Review source identifiers against the source catalog and confirm lesson mappings. No licensed standard clause references are asserted here. Open223 descriptions are explanatory resources and do not replace the complete standard. Review artifacts include answer keys and must not be deployed as learner content.</p><p>Edit <code>questions-foundations.json</code> and <code>questions-applications.json</code> in <code>web/src/data</code>, then assemble <code>questions.json</code> with <code>node scripts/quiz-assemble.mjs</code>. Increment a question's revision when its meaning or correct answer changes. Run <code>node scripts/quiz-review.mjs</code> to regenerate this HTML and CSV; <code>--check</code> verifies deterministic drift.</p><table><thead><tr><th>ID / lesson</th><th>Prompt and choices</th><th>Key and rationale</th><th>Sources</th></tr></thead><tbody>${bank.map((q) => `<tr><td><strong>${escape(q.id)}</strong><small>Revision ${q.revision}; lessons ${escape(q.lessonIds.join(", "))}; topic ${escape(q.topic)}; difficulty ${escape(q.difficulty)}</small><small>Teaching: ${q.sectionIds.map(id => `<a href="curriculum-review.html#${escape(id)}">${escape(id)}</a>`).join(", ")}</small></td><td>${escape(q.prompt)}${q.turtle ? `<pre><code>${escape(q.turtle)}</code></pre>` : ""}<ol type="A">${q.choices.map((choice) => `<li>${escape(choice)}</li>`).join("")}</ol></td><td class="answer"><strong>${String.fromCharCode(65 + q.correctIndex)}. ${escape(q.choices[q.correctIndex])}</strong><p>${escape(q.explanation)}</p></td><td>${q.sourceIds.map(escape).join("<br>")}</td></tr>`).join("")}</tbody></table></body></html>\n`;
const outputs = [["docs/question-review.html", html], ["docs/question-review.csv", csv]];
const check = process.argv.includes("--check");
for (const [name, content] of outputs) {
  const file = path.join(root, name);
  if (check) {
    if (!fs.existsSync(file) || fs.readFileSync(file, "utf8") !== content) throw new Error(`Review output is stale: ${name}. Run node scripts/quiz-review.mjs.`);
  } else fs.writeFileSync(file, content);
}
console.log(`${check ? "Checked" : "Generated"} review files for ${bank.length} questions.`);
