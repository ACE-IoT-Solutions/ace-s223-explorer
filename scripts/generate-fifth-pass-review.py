#!/usr/bin/env python3
"""Render the exact fifth-pass ledger without inferring acceptance from check counts."""
import html
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "verification/fifth-pass"
escape = html.escape


def read(name):
    return json.loads((DEST / name).read_text())


def evidence_link(entry):
    name = entry if isinstance(entry, str) else entry["path"]
    assert (ROOT / name).is_file(), name
    return f'<a href="../../{escape(name)}">{escape(name)}</a>'


ledger = read("requirements.json")
counts = Counter(item["status"] for item in ledger["requirements"])
native = read("rust-final.json")
plant = read("default-plant-wasm/result.json")
workspace = read("default-wasm-final/result.json")
rows = []
for item in ledger["requirements"]:
    evidence = list(dict.fromkeys(evidence_link(e) for e in item.get("evidence", [])))
    links = f'<details><summary>{len(evidence)} evidence files</summary>' + "<br>".join(evidence) + '</details>'
    rows.append(
        f'<tr><th scope="row">{escape(item["id"])}</th>'
        f'<td>{escape(item["requirement"])}'
        f'<p>{escape(item.get("verificationScope", ""))}</p></td>'
        f'<td>{escape(item["status"])}</td><td>{links}</td></tr>'
    )

status = "; ".join(f"{count} {name}" for name, count in sorted(counts.items()))
maximum_error = max(item["absoluteError"] for item in plant["compared"])
page = '''<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>S223 Explorer — fifth-pass acceptance review</title><style>
body{font:16px/1.55 system-ui,sans-serif;color:#202637;background:#f5f7fb;margin:0}
main{max-width:1440px;margin:auto;padding:1.5rem}h1{line-height:1.2}
a{color:#045a8d}code,td{overflow-wrap:anywhere}table{border-collapse:collapse;width:100%;background:white}
th,td{padding:.8rem;text-align:left;vertical-align:top;border:1px solid #c9d1da}
th:first-child{white-space:nowrap}td p{font-size:.9rem;color:#455163}
th:nth-child(3),td:nth-child(3){white-space:nowrap}td:last-child{min-width:140px}
.table{overflow:auto}.scope{border-left:4px solid #087e83;padding:1rem;background:#eaf7f6}
li{margin:.4rem 0}summary{cursor:pointer;padding:1rem 0}
</style></head><body><main><h1>Fifth-pass acceptance review</h1>
'''
page += f'<p class="scope">{escape(ledger["scope"])}</p>'
page += f'<p><strong>{len(rows)} requirements: {escape(status)}.</strong> '
page += 'Each status applies only to the evidence scope stated in that row.</p>'
if ledger.get("currentGate"):
    page += f'<p>{escape(str(ledger["currentGate"]))}</p>'
page += '<ul>'
page += f'<li>{escape(native["compiler"])}: {native["passed"]} tests passed, '
page += f'{native["failed"]} failed, {native["ignored"]} intentionally ignored. '
page += '<a href="rust-final.json">Native checks</a>.</li>'
page += f'<li>Production WASM: {plant["durationSeconds"] / 3600:g}-hour physical run, '
page += f'{plant["sampleCount"]} samples; {len(plant["compared"])} compared native values, '
page += f'maximum difference {maximum_error:.3g}, tolerance {plant["tolerance"]:g}. '
page += '<a href="default-plant-wasm/result.json">Physical witness</a>.</li>'
page += f'<li>Native workspace: {workspace["elementaryFunctions"]} Functions, '
page += f'{workspace["semanticIssues"]} semantic issues, all five artifacts generated. '
page += '<a href="default-wasm-final/result.json">Workspace witness</a>.</li></ul>'
page += '<p>This review covers local fifth-pass implementation and verification. '
page += 'Earlier human/practitioner reviews remain separately tracked.</p>'
page += '<p><a href="requirements.json">Exact requirement ledger</a> · '
page += '<a href="web/acceptance-audit.json">Web audit</a> · '
page += '<a href="learning/acceptance-audit.json">Learning audit</a> · '
page += '<a href="g36/acceptance-audit.json">Guideline 36 audit</a> · '
page += '<a href="../../docs/curriculum-review.html">Curriculum review</a> · '
page += '<a href="../../docs/question-review.html">Quiz review</a></p>'
page += '<div class="table"><table><thead><tr><th>Item</th><th>Requirement and scope</th>'
page += '<th>Status</th><th>Evidence</th></tr></thead><tbody>'
page += ''.join(rows) + '</tbody></table></div></main></body></html>\n'
(DEST / "review.html").write_text(page)
print(f"Rendered {len(rows)} fifth-pass requirements: {status}")
