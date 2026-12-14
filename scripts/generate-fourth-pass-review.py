#!/usr/bin/env python3
"""Render the fourth-pass requirement ledger and its scoped verification results."""
import html
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'verification/fourth-pass'
escape = html.escape
ledger = json.loads((DEST / 'requirements.json').read_text())
result = json.loads((DEST / 'result.json').read_text())
rows = []
for item in ledger['requirements']:
    links = []
    for name in item.get('evidence', []):
        assert (ROOT / name).exists(), name
        links.append(f'<a href="../../{escape(name)}">{escape(Path(name).name)}</a>')
    rows.append(f'<tr><th scope="row">{escape(item["id"])}</th>'
                f'<td>{escape(item["requirement"])}<p>{escape(item.get("notes", ""))}</p></td>'
                f'<td>{escape(item["status"])}</td><td>{" · ".join(links)}</td></tr>')
shots = []
for path in sorted((DEST / 'browser-verified').glob('*/*.png')):
    name = path.relative_to(DEST).as_posix()
    shots.append(f'<figure><a href="{escape(name)}"><img loading="lazy" '
                 f'src="{escape(name)}" alt="{escape(path.stem)}"></a>'
                 f'<figcaption>{escape(path.stem)}</figcaption></figure>')
page = '''<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>S223 Explorer — fourth-pass review</title><style>
body{font:16px/1.55 system-ui,sans-serif;color:#202637;background:#f5f7fb;margin:0}
main{max-width:1440px;margin:auto;padding:1.5rem}h1{line-height:1.2}
a{color:#045a8d}code{overflow-wrap:anywhere}table{border-collapse:collapse;width:100%;background:white}
th,td{padding:.8rem;text-align:left;vertical-align:top;border:1px solid #c9d1da}
th:first-child{white-space:nowrap}td p{font-size:.9rem;color:#455163}
.table{overflow:auto}.pending{border-left:4px solid #9b6500;padding:1rem;background:#fff6db}
.gallery{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:1rem}
figure{margin:0}img{width:100%;height:auto}summary{cursor:pointer;padding:1rem 0}
</style></head><body><main><h1>Fourth-pass review follow-ups</h1>
'''
page += (f'<p><strong>{result["technicalFindingsVerified"]} of {len(ledger["requirements"])} findings verified; '
         'one finding has a remaining human review.</strong> The original review findings remain '
         'visible below, followed by implementation notes and terminal evidence.</p>'
         f'<p>{result["nativeTestsPassed"]} native tests, {result["frontendUnitTestsPassed"]} frontend tests, '
         f'{result["productionBrowserTestsPassed"]} production browser tests and the separate mocked '
         'receiver test passed. No live quiz submission, deployment or publication was performed.</p>')
page += '''<p class="pending"><strong>A28.8 remains partial:</strong> the physical fan fault and false
fan-proof behavior are implemented and verified. A person still needs to compare the APAR thresholds
against the paper. No practitioner or human paper approval is inferred from automated tests.</p>
<p>ANSI/ASHRAE Standard 223-2026 publication is confirmed by the owner and the
<a href="publication-status.json">primary publisher notice</a>. Lesson 1 now states the published
designation. The portal's ontology validation still uses its separately pinned public model.</p>
<p><a href="../../docs/curriculum-review.html">Rendered curriculum review</a> ·
<a href="../../docs/question-review.html">Rendered quiz review</a> ·
<a href="requirements.json">Requirement ledger</a> · <a href="result.json">Gate results</a> ·
<a href="generated-conformance-terminal/result.json">14-model conformance attribution</a> ·
<a href="artifact-replay-terminal/result.json">Terminal WASM artifact equality</a> ·
<a href="simulation/final-proof-chain.json">Physical verification chain</a></p>
<p>TopBraid executes SHACL-AF. Jena independently checks constraints using that inferred closure;
Jena is not a second independent AF engine. Terminal captures preserve original external receipts
for identical validated payloads and explicitly prove the only later addition: RDF-derived display
status metadata. Published source models may retain their original Warning and Info findings.</p>
<p>Documented APAR limits include the −3 K supply sensor bias, lost minimum ventilation and
a fully open cooling valve within the deadband. The 50% stuck cooling valve is detected.
The physical model is an educational model, without installed-building calibration.</p>
'''
page += '<details><summary>Browser screenshots</summary><div class="gallery">' + ''.join(shots) + '</div></details>'
page += '<div class="table"><table><thead><tr><th>Finding</th><th>Requirement and disposition</th><th>Status</th><th>Evidence</th></tr></thead><tbody>'
page += ''.join(rows) + '</tbody></table></div></main></body></html>\n'
(DEST / 'review.html').write_text(page)
print(f'Rendered {len(rows)} fourth-pass findings and {len(shots)} browser screenshots.')
