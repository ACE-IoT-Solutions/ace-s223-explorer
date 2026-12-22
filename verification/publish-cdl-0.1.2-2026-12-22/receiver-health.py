"""Read-only check; never submit quiz rows or retain the endpoint URL."""
from pathlib import Path
import argparse,datetime,json,re,urllib.request
parser=argparse.ArgumentParser();parser.add_argument('--site',required=True);parser.add_argument('--output',required=True);args=parser.parse_args()
urls=set()
for path in (Path(args.site)/'assets').glob('*.js'):
 urls.update(re.findall(r'https://script\.google\.com/(?:a/)?macros/[^\s"\'`<>]+?/exec',path.read_text()))
urls={url for url in urls if 'example.test' not in url}
r={'capturedAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),'scope':'Read-only GET health check of the receiver configured in the successful Pages artifact. No participant records or result submissions are requested.','liveWorkbookDeliveryValidated':False,'configured':len(urls)==1}
if len(urls)==1:
 try:
  with urllib.request.urlopen(next(iter(urls)),timeout=60) as response:body=json.load(response)
  r['response']={key:body[key] for key in ['ok','service','receiverVersion','storage','resultSchemaVersion','error'] if key in body}
  r['status']='pass' if body.get('ok') and body.get('storage')=='bound_workbook' else 'fail'
 except Exception as error:r['status']='blocked';r['errorType']=type(error).__name__
else:r['status']='pending';r['reason']='No unique production endpoint found; remote collection is not certified.'
Path(args.output).write_text(json.dumps(r,indent=2)+'\n');print('Read-only receiver health:',r['status'])
