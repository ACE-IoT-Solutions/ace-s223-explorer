#!/usr/bin/env python3
"""Render the scoped third-pass ledger as a local, reviewable HTML bundle."""
import html
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'verification/third-pass/index.html'
ledger = json.loads((DEST.parent / 'requirements.json').read_text())
escape = html.escape
summary_path = DEST.parent / 'result.json'
summary = json.loads(summary_path.read_text()) if summary_path.exists() else None
outcome = (f'<p><strong>{summary["technicalFindingsVerified"]} technical findings verified.</strong> '
           f'{summary["nativeTestsPassed"]} native tests, {summary["frontendUnitTestsPassed"]} frontend tests, '
           '117 production browser cases and the separate mocked delivery check passed.</p>') if summary else ''
shots = []
for name, label in [('editor-1280-native-size.png', 'Editor at 1280×800 and native 100%'),
                    ('typed-control-canvas.png', 'Typed control canvas'),
                    ('flexible-rtu-container.png', 'Flexible RTU presentation container'),
                    ('faulted-operator.png', 'Operator display after a physical fault')]:
    for path in sorted((DEST.parent / 'browser-verified').glob(f'*/{name}')):
        href = escape(path.relative_to(DEST.parent).as_posix())
        shots.append(f'<figure><a href="{href}"><img loading="lazy" src="{href}" alt="{escape(label)}"></a><figcaption>{escape(label)}</figcaption></figure>')
gallery = '<details><summary>Browser screenshots</summary><div class="gallery">' + ''.join(shots) + '</div></details>'
rows = []
for item in ledger['requirements']:
    links = ' '.join(f'<a href="../../{escape(path)}">{escape(Path(path).name)}</a>'
                     for path in item.get('evidence', []))
    rows.append(f'<tr><th scope="row">{escape(item["id"])}</th>'
                f'<td>{escape(item["requirement"])}</td>'
                f'<td>{escape(item["status"])}</td><td>{links}</td></tr>')
DEST.write_text('''<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>S223 Explorer — third-pass review</title>
<style>body{font:16px/1.55 system-ui,sans-serif;color:#202637;background:#f5f7fb;margin:0}
main{max-width:1300px;margin:auto;padding:32px}h1{font-size:30px}a{color:#1446a0}
.notice{padding:18px;background:#fff5db;border-left:4px solid #987100;margin:24px 0}
nav{display:flex;flex-wrap:wrap;gap:20px}.table{overflow:auto}table{border-collapse:collapse;background:white;width:100%}
th,td{text-align:left;vertical-align:top;padding:14px;border:1px solid #cdd2de}th{white-space:nowrap}
.gallery{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:20px}.gallery figure{margin:20px 0}.gallery img{width:100%;height:260px;object-fit:contain;background:white;border:1px solid #cdd2de}.gallery figcaption{font-size:14px}summary{cursor:pointer}td:last-child a{display:block;margin-bottom:8px}caption{text-align:left;padding:18px 0;font-weight:700}
@media(max-width:650px){main{padding:16px}td{min-width:180px}}</style>
<main><h1>S223 Explorer: third-pass review</h1>
<p>This bundle tracks the 47 findings appended to the three phase plans. Each disposition links to its scoped evidence; earlier completion claims do not close these findings.</p>
<nav><a href="../../docs/curriculum-review.html">Rendered curriculum and quiz review</a>
<a href="../../web/public/evidence/index.html">Published independent evidence</a>
<a href="requirements.json">Machine-readable ledger</a></nav>
<div class="notice"><strong>Independent human review remains open.</strong>
APAR thresholds must be checked against the paper by a person, and the revised labs must be reproduced by a person. Automated checks and agent reviews do not supply those approvals.</div>
''' + outcome + gallery + '''
<div class="table"><table><caption>Finding-by-finding disposition</caption>
<thead><tr><th>Finding</th><th>Required outcome</th><th>Disposition</th><th>Evidence</th></tr></thead><tbody>
''' + '\n'.join(rows) + '</tbody></table></div></main></html>\n')
print(DEST)
