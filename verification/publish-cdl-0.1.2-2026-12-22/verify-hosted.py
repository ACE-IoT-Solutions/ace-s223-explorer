"""Compare only reviewed public artifact categories; never copy bundled JS or endpoints to Git."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import argparse,datetime,hashlib,json,urllib.request
parser=argparse.ArgumentParser();parser.add_argument('--site',required=True);parser.add_argument('--output',required=True);parser.add_argument('--artifact-id',required=True,type=int);args=parser.parse_args()
site=Path(args.site);base='https://ace-iot-solutions.github.io/ace-s223-explorer/'
files=[site/'index.html',*sorted((site/'assets').glob('*.wasm')),*sorted((site/'assets').glob('*.js')),*sorted((site/'assets').glob('*.css')),*sorted((site/'validation').glob('*.json'))]
assert files and (site/'validation/shared-cdl.json').is_file()
assert json.loads((site/'validation/shared-cdl.json').read_text())['packages']['@ace-iot/cdl-diagram-vue']=='0.1.2'
def check(path):
 rel=path.relative_to(site).as_posix();request=urllib.request.Request(base+rel,headers={'Cache-Control':'no-cache'})
 with urllib.request.urlopen(request,timeout=120) as response:raw=response.read();code=response.status;content_type=response.headers.get('Content-Type')
 local=path.read_bytes()
 return {'path':rel,'status':code,'contentType':content_type,'bytes':len(raw),'artifactSha256':hashlib.sha256(local).hexdigest(),'hostedSha256':hashlib.sha256(raw).hexdigest(),'identical':raw==local}
with ThreadPoolExecutor(max_workers=4) as executor:rows=list(executor.map(check,files))
result={'capturedAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),'url':base,'sourceCommit':'05d44a5a2127f29494a234016880756ed6371d16','pagesRun':51187510767,'artifactId':args.artifact_id,'scope':'Actual hosted bytes compared with the successful Pages artifact: HTML, bundled JS/CSS/WASM and explicitly selected validation JSON. This does not establish independent physical accuracy or human learning.','status':'pass' if all(row['identical'] for row in rows) else 'fail','files':rows}
Path(args.output).write_text(json.dumps(result,indent=2)+'\n');print(result['status'],len(rows),'selected files')
if result['status']!='pass':raise SystemExit(1)
