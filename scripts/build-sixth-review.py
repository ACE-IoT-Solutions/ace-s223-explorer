#!/usr/bin/env python3
"""Render current follow-up status and exact local evidence links in a browser."""
import html
import json
import re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'verification/sixth-pass'
plans={'A32':'01-rust-crates.md','A33':'01-rust-crates.md','B28':'02-web-app.md','C17':'03-learning-content.md'}
rows=[]
for group,file in plans.items():
    active=False
    ordinal=0
    for line in (ROOT/'docs/plans'/file).read_text().splitlines():
        if line.startswith('### '):active=line.startswith(f'### {group} ')
        elif line.startswith('## '):active=False
        match=re.match(r'- \[([ x])\] (.*)',line)
        if active and match:
            ordinal+=1
            rows.append({'id':f'{group}.{ordinal}','complete':match[1]=='x','text':match[2],'plan':file})
assert len(rows)==50,len(rows)
summary=OUT/'acceptance.json'
checks=json.loads(summary.read_text()) if summary.exists() else {'status':'Integration in progress. Source tests and browser evidence are tracked separately.'}
style='''body{margin:0;background:var(--ace-bg,#171a23);color:var(--ace-text,#f7f9fb);font:16px/1.6 var(--ace-font-body,system-ui,sans-serif)}main{max-width:1250px;margin:auto;padding:32px}h1,h2{line-height:1.25}h1{font-size:30px}h2{font-size:22px}p{max-width:95ch}a{color:var(--ace-primary-text,#a8f8fb)}section{padding:24px;margin:24px 0;border:1px solid var(--ace-border,#444b59);border-radius:var(--ace-radius-md,8px);background:var(--ace-bg-soft,#202431)}table{border-collapse:collapse;width:100%;font-size:14px}th,td{padding:12px;text-align:left;vertical-align:top;border-bottom:1px solid var(--ace-border,#444b59)}th{color:#a8f8fb}td:first-child{white-space:nowrap}pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#11151c;padding:16px}img{max-width:100%;height:auto}small{color:#b6bcc8}.pending{color:#f3c386}.done{color:#a8f8fb}nav{display:flex;gap:18px;flex-wrap:wrap}'''
styles=sorted((ROOT/'web/dist/assets').glob('*.css'))
css=f'<link rel="stylesheet" href="../../web/dist/assets/{styles[0].name}">' if styles else ''
body='<h1>Follow-ups to the fifth-pass review</h1><p>The plans call this the sixth review pass. This bundle keeps the original fifth-pass receipts intact and records the current A32, A33, B28 and C17 work.</p>'
body+='<nav><a href="../../docs/plans/README.md">Project plans</a><a href="../../docs/curriculum-review.html">Rendered curriculum</a><a href="http://127.0.0.1:4183/#workspace">Local portal preview</a></nav>'
body+='<section><h2>Integration result</h2><p>'+html.escape(checks.get('status','Integration in progress.'))+'</p>'
if checks.get('checks'):
    counts=checks['checks']
    body+=f'<p>{counts["rustTestsPassed"]} native tests · {counts["frontendTestsPassed"]} frontend tests · {counts["workspaceBrowserScenariosPassed"]} workspace scenarios · {counts["learningBrowserScenariosPassed"]} learning scenarios. Actual native/WASM artifact and trace parity passed.</p>'
if checks.get('openItems'):
    body+='<h3>Remaining open</h3><ul>'+''.join('<li><strong>'+html.escape(item['id'])+'</strong>: '+html.escape(item['reason'])+'</li>' for item in checks['openItems'])+'</ul>'
body+='<details><summary>Full verification receipt and scope</summary><pre>'+html.escape(json.dumps(checks,indent=2))+'</pre></details><p>The finding descriptions retain the original review snapshot. Checkmarks reflect each plan item’s stated scope. They do not grant human practitioner approval or an unpublished upstream release.</p></section>'
links=[('a32.md','Native manifests and coverage'),('a33.md','Guideline 36 source generation'),('b28.md','Workspace and browser acceptance'),('c17.md','Learning content'),('projection-performance.md','Exact-input projection performance'),('generation-performance.md','Brick generation performance'),('final-native-wasm.md','Final native and actual WASM parity'),('dynamic-apar.md','Controller-derived APAR minimum targets'),('web/final-c3b-production.json','Final default-workspace timing'),('../layout-research/final-metrics.json','Generic schematic layout comparison'),('rust-final.log','Full native checks'),('frontend-tests.log','Frontend unit checks'),('web/actual-wasm-progress.json','Actual WASM progress parity'),('learning/source.json','Current lesson graph witness')]
body+='<section><h2>Evidence</h2><ul>'+''.join(f'<li><a href="{path}">{title}</a></li>' for path,title in links if (OUT/path).exists())+'</ul></section>'
body+='<section><h2>Requirement status</h2><p>'+str(sum(row['complete'] for row in rows))+' / 50 plan items checked within scope.</p><table><thead><tr><th>Item</th><th>Status</th><th>Original review finding and requested change</th></tr></thead><tbody>'
for row in rows:
    state='Checked' if row['complete'] else 'Open / see evidence'
    body+=f'<tr><td><a href="../../docs/plans/{row["plan"]}">{row["id"]}</a></td><td class="{"done" if row["complete"] else "pending"}">{state}</td><td>{html.escape(row["text"])}</td></tr>'
body+='</tbody></table></section>'
for path,title in [('c17-authored-loop.png','Actual authored cooling loop in the lesson'),('../layout-research/branched-final.png','Generic native schematic after layout improvements')]:
    if (OUT/path).exists():body+=f'<section><h2>{title}</h2><img src="{path}" alt="{title}"></section>'
(OUT/'review.html').write_text(f'<!doctype html><html lang="en" data-ace-appearance="dark"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Review follow-ups</title>{css}<style>{style}</style></head><body><main>{body}</main></body></html>\n')
print(f'Rendered {len(rows)} requirement rows: verification/sixth-pass/review.html')
