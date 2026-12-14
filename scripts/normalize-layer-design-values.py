#!/usr/bin/env python3
"""Migrate reviewed example design numbers to single valued S223 Properties."""
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
CLASS='http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.'
CONTEXT='urn:ace:s223-context:'
def property_record(identifier,owner,label,value,temperature=False,minimum=False):
    return {'id':identifier,'owner':owner,'name':label,'quantityKind':'http://qudt.org/vocab/quantitykind/'+('Temperature' if temperature else 'Dimensionless'),'unit':'http://qudt.org/vocab/unit/'+('DEG_C' if temperature else 'UNITLESS'),'behavior':'value','value':str(value),**({'aspects':['Aspect-Minimum']} if minimum else {})}
def migrate(path):
    doc=json.loads(path.read_text())
    if doc.get('schema')!='pid-project-v1':return
    design=doc.get('designValues',[])
    def add(record,keys):
        if not any(p['id']==record['id'] for p in doc['properties']):doc['properties'].append(record)
        existing=next((b for b in design if b['property']==record['id']),None)
        if existing:existing['keys']=sorted(set(existing['keys']+keys))
        else:design.append({'property':record['id'],'keys':keys})
    for function in doc['functionBlocks']:
        if function['id']=='minimum-outdoor' and function['classIri']==CLASS+'Sources.Constant':
            value=function.get('parameters',{}).get('k',{}).get('value',0.2)
            prop='minimum-outdoor-design-value'
            add(property_record(prop,function['equipment'],'Minimum outdoor air fraction',value,minimum=True),[CONTEXT+'minimumOutdoorFraction',CONTEXT+'minimumDamperPosition'])
            function['parameters']={k:v for k,v in function.get('parameters',{}).items() if k!='k'}
            function['bindings']=[b for b in function['bindings'] if b['port']!='y']+[{'port':'y','property':prop}]
            for wire in doc.get('functionWires',[]) or []:
                if wire['from']['functionId']==function['id'] and wire['from']['port']=='y':wire['property']=prop
        if function['id']=='economizer-changeover' and function['classIri']==CLASS+'LessThreshold':
            value=function.get('parameters',{}).get('t',{}).get('value',20)
            prop='economizer-changeover-design-value'
            add(property_record(prop,function['equipment'],'Economizer cooling changeover temperature',value,temperature=True),[CONTEXT+'coolingChangeoverC',function['classIri']+'#t'])
            function['parameters']={k:v for k,v in function.get('parameters',{}).items() if k!='t'}
    for equipment in doc['equipment']:
        if equipment['template']=='pump' and any(p['medium']=='hot-water' for p in equipment['ports']):
            add(property_record(equipment['id']+'-supply-temperature',equipment['id'],'Hot water supply boundary temperature',45,temperature=True),[CONTEXT+'hotWaterSupplyC'])
    if design:doc['designValues']=design
    content=json.dumps(doc,indent=2)+'\n'
    if content!=path.read_text():path.write_text(content)
for path in sorted((ROOT/'examples').glob('*.json')):migrate(path)
# A pump boundary already authored as one valued model Property is not repeated
# in the simulation assumptions. Only remove an exact duplicate, never a
# deliberately different boundary or a value without a matching model.
for request_path in sorted((ROOT/'examples').glob('*request.json')):
    request=json.loads(request_path.read_text())
    temperatures=request.get('network',{}).get('boundaryTemperaturesC',{})
    if not temperatures:continue
    model=None
    for suffix in ['-plant-request','-simulation-request','-request']:
        if request_path.stem.endswith(suffix):
            candidate=request_path.with_name(request_path.stem[:-len(suffix)]+'.json')
            if candidate.exists():
                value=json.loads(candidate.read_text())
                if value.get('schema')=='pid-project-v1':model=value;break
    if model is None:continue
    removed=[]
    for equipment in model['equipment']:
        if equipment['template']!='pump' or not any(p['medium']=='hot-water' for p in equipment['ports']):continue
        values=[float(p['value']) for p in model['properties'] if p['owner']==equipment['id'] and p.get('value') is not None and p.get('quantityKind')=='http://qudt.org/vocab/quantitykind/Temperature' and p.get('unit')=='http://qudt.org/vocab/unit/DEG_C']
        for key in list(temperatures):
            if (key==equipment['id'] or key.endswith(':entity:'+equipment['id'])) and len(values)==1 and temperatures[key]==values[0]:
                del temperatures[key];removed.append(key)
    if removed:request_path.write_text(json.dumps(request,indent=2)+'\n')
