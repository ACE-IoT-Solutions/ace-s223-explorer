"""Render the local performance review with links, tables and full scope visible."""
from pathlib import Path
import html,re
OUT=Path(__file__).resolve().parent
ROOT=OUT.parents[1]
def inline(value):
 value=html.escape(value)
 value=re.sub(r'`([^`]+)`',r'<code>\1</code>',value)
 value=re.sub(r'\*\*([^*]+)\*\*',r'<strong>\1</strong>',value)
 return re.sub(r'\[([^\]]+)\]\(([^)]+)\)',r'<a href="\2">\1</a>',value)
blocks=[]
for block in re.split(r'\n\s*\n', (OUT/'review.md').read_text().strip()):
 block=block.strip()
 lines=block.splitlines()
 if lines[0].startswith('#'):
  m=re.match(r'(#+) (.*)',lines[0]);n=len(m[1]);blocks.append(f'<h{n}>{inline(m[2])}</h{n}>')
 elif lines[0].startswith('|'):
  cells=lambda line:[inline(v.strip()) for v in line.strip('|').split('|')]
  head=cells(lines[0]);rows=[cells(line) for line in lines[2:]]
  blocks.append('<table><thead><tr>'+''.join(f'<th>{v}</th>' for v in head)+'</tr></thead><tbody>'+''.join('<tr>'+''.join(f'<td>{v}</td>' for v in row)+'</tr>' for row in rows)+'</tbody></table>')
 elif lines[0].startswith('- '):blocks.append('<ul>'+''.join('<li>'+inline(line[2:])+'</li>' for line in lines)+'</ul>')
 elif re.match(r'\d+\. ',lines[0]):
  m=re.match(r'(\d+)\. (.*)',lines[0]);blocks.append(f'<ol start="{m[1]}"><li>'+inline(m[2])+'</li></ol>')
 else:blocks.append('<p>'+inline(' '.join(lines))+'</p>')
css=next(iter(sorted((ROOT/'web/dist/assets').glob('*.css'))),None)
stylelink=f'<link rel="stylesheet" href="../../web/dist/assets/{css.name}">' if css else ''
style='''body{margin:0;background:var(--ace-bg,#171a23);color:var(--ace-text,#f7f9fb);font:16px/1.65 var(--ace-font-body,system-ui,sans-serif)}main{max-width:1120px;margin:auto;padding:32px}h1,h2{line-height:1.3}h1{font-size:30px}h2{font-size:22px;margin-top:32px;padding-top:24px;border-top:1px solid var(--ace-border,#454b59)}p{margin:14px 0}ol,ul{padding-left:25px;margin:16px 0}li{padding:4px}table{border-collapse:collapse;width:100%;margin:24px 0;background:var(--ace-bg-soft,#202431)}th,td{padding:12px;border:1px solid var(--ace-border,#454b59);text-align:left}th{color:#a8f8fb}td:nth-child(n+2){white-space:nowrap}code{font-size:.9em;overflow-wrap:anywhere}a{overflow-wrap:anywhere}@media(max-width:650px){main{padding:16px}th,td{padding:8px;font-size:14px}}'''
(OUT/'review.html').write_text('<!doctype html><html lang="en" data-ace-appearance="dark"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Performance follow-up</title>'+stylelink+'<style>'+style+'</style></head><body><main>'+''.join(blocks)+'</main></body></html>\n')
print('Rendered verification/performance-followup/review.html')
