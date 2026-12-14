#!/usr/bin/env python3
"""Idempotent semantic-only authoring normalization; controller tuning is preserved."""
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def transform(path,document):
    old=document['project']['id']
    new=old if path.stem in {'single-duct-vav','branched-air-water','economizer-dual-path'} else path.stem
    def rename(value):
        if isinstance(value,str):return value.replace(f'urn:pid:{old}:',f'urn:pid:{new}:')
        if isinstance(value,list):return [rename(item) for item in value]
        if isinstance(value,dict):return {key:rename(item) for key,item in value.items()}
        return value
    document=rename(document);document['project']['id']=new
    equipment=document['equipment'];ids={e['id'] for e in equipment}|{s['id'] for s in document.get('systems',[])}
    def allocate(base):
        result=base;i=1
        while result in ids:result=f'{base}-{i}';i+=1
        ids.add(result);return result
    hosts={}
    for block in document['functionBlocks']:
        host=next((e for e in equipment if e['id']==block['equipment']),None)
        if host and host['template']=='controller':continue
        previous=block['equipment']
        if previous not in hosts:
            key=allocate(f'{previous}-controller');hosts[previous]=key
            entry={'id':key,'template':'controller','name':f'{host["name"] if host else previous} controller','layout':{'x':host['layout']['x']+80 if host else 80,'y':host['layout']['y']+240 if host else 80},'ports':[]}
            if host:entry['containedIn']=host['id']
            else:
                system=next((s for s in document.get('systems',[]) if s['id']==previous),None)
                if system:system['members'].append(key)
            equipment.append(entry)
        block['equipment']=hosts[previous]
    for domain in [e for e in equipment if e['template']=='zone-air-space']:
        zones=document.setdefault('semanticZones',[])
        if not any(domain['id'] in z['domainSpaces'] for z in zones):
            zones.append({'id':allocate(f'{domain["id"]}-zone'),'name':f'{domain["name"]} zone','domain':domain.get('domain','Domain-HVAC'),'domainSpaces':[domain['id']]})
    parents={e['id']:e.get('containedIn') for e in equipment}
    def under(member,other):
        visited=set()
        while member in parents and parents[member] and member not in visited:
            visited.add(member);member=parents[member]
            if member==other:return True
        return False
    for system in document.get('systems',[]):
        system['members']=[member for member in system['members'] if not any(under(member,other) for other in system['members'])]
    return document
if __name__=='__main__':
    for path in sorted((ROOT/'examples').glob('*.json')):
        document=json.loads(path.read_text())
        if document.get('schema')!='pid-project-v1':continue
        updated=transform(path,document)
        if updated!=document:path.write_text(json.dumps(updated,indent=2)+'\n');print(path.relative_to(ROOT))
