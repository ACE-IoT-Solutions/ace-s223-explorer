#!/usr/bin/env python3
"""Import pinned Buildings Modelica connections with OpenModelica's typed instance AST.

No sequence logic is reimplemented: composite children and wires come from OMC;
leaf interfaces and execution come from the pinned published CDL core.
"""
import argparse
import hashlib
import json
import operator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PREFIX = 'http://data.ashrae.org/S231#'
CDL = 'Buildings.Controls.OBC.CDL.'
META = {'label': None, 'description': None, 'annotations': {}}

def digest(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def typename(value): return value['name'] if isinstance(value, dict) else value
def cref(node): return '.'.join(p['name'] for p in node['parts'])
def empty_meta(**values): return {**META, **values}
def units(el):
    mods=el.get('modifiers',{});mods=mods if isinstance(mods,dict) else {}
    def text(key):
        val=mods.get(key);val=val.get('$value') if isinstance(val,dict) else val
        if not isinstance(val,str):return None
        try:return json.loads(val)
        except json.JSONDecodeError:return val
    unit=text('unit');display=text('displayUnit');quantity=text('quantity')
    names={'K':'K','degC':'DEG_C','Pa':'PA','m3/s':'M3-PER-SEC','kg/s':'KiloGM-PER-SEC','1':'UNITLESS','s':'SEC','ppm':'PPM','1/K':'PER-K','s/K':'SEC-PER-K','J/kg':'J-PER-KiloGM'}
    kinds={'ThermodynamicTemperature':'Temperature','TemperatureDifference':'TemperatureDifference','PressureDifference':'Pressure','VolumeFlowRate':'VolumeFlowRate','Time':'Time','MassFlowRate':'MassFlowRate'}
    if unit and unit not in names:raise ValueError('Unmapped source unit '+unit)
    return {key:value for key,value in {'unit':'http://qudt.org/vocab/unit/'+names[unit] if unit else None,'display_unit':'http://qudt.org/vocab/unit/'+names[display] if display in names else None,'quantity_kind':'http://qudt.org/vocab/quantitykind/'+kinds[quantity] if quantity in kinds else None}.items() if value is not None}

def literal(value, kind='Real'):
    if isinstance(value, bool): return {'type':'boolean','value':value}
    if isinstance(value, str): return {'type':'enum' if isinstance(kind,dict) else 'string','value':value.rsplit('.',1)[-1] if isinstance(kind,dict) else value}
    if isinstance(value, list): return {'type':'array','value':[literal(x,kind) for x in value]}
    return {'type':'integer' if kind=='Integer' else 'real','value':int(value) if kind=='Integer' else value}

def concatenate(dimension, *arrays):
    """Modelica cat uses a one-based axis and equal sizes on every other axis."""
    def shape(value):
        if not isinstance(value, list):return ()
        children=[shape(child) for child in value]
        if children and any(child!=children[0] for child in children):
            raise ValueError('Ragged Modelica cat array')
        return (len(value),)+(children[0] if children else ())
    if type(dimension) is not int or not arrays:
        raise ValueError('Modelica cat requires an integer dimension and arrays')
    shapes=[shape(array) for array in arrays]
    if not 1<=dimension<=len(shapes[0]) or any(len(s)!=len(shapes[0]) for s in shapes):
        raise ValueError('Modelica cat dimension out of range')
    if any(any(a!=b for axis,(a,b) in enumerate(zip(shapes[0],s),1) if axis!=dimension) for s in shapes):
        raise ValueError('Modelica cat sizes differ outside concatenated dimension')
    def join(values,axis):
        if axis==1:return [item for value in values for item in value]
        return [join(list(items),axis-1) for items in zip(*values)]
    return join(arrays,dimension)

def import_instance(model, core, stem, original_root=None):
    parameters = {}; env = {}; busy = set(); classes={}; formulas={}; sources={}; enumerations={}
    def index(m,path):
        for el in m.get('elements',[]):
            name=el.get('name'); typ=el.get('type'); key=path+'.'+str(name)
            if el.get('prefixes',{}).get('variability') in ['parameter','constant']:
                parameters[key]=el
                raw=el.get('value',{});binding=raw.get('binding',{})
                if isinstance(binding,dict) and binding.get('$kind')=='cref' and cref(binding).startswith('Buildings.') and 'value' in raw:
                    external=cref(binding);resolved=raw['value']
                    if isinstance(resolved,dict) and resolved.get('$kind')!='enum':raise ValueError('Nonliteral external constant '+external)
                    parameters.setdefault(external,{'type':el['type'],'value':{'binding':resolved},'compilerResolvedConstant':True,'sourceReference':binding})
            if isinstance(typ,dict) and typ.get('restriction')=='block': index(typ,key)
    index(model,'root')
    def value(key):
        if key in env:return env[key]
        if key in busy:raise ValueError('Cyclic parameter '+key)
        busy.add(key); el=parameters[key];raw=el.get('value',{})
        if 'binding' not in raw:raise ValueError('Unbound source parameter '+key)
        result=evaluate(raw['binding'],key.rsplit('.',1)[0])
        env[key]=result;busy.remove(key);return result
    def lookup(name,path):
        if original_root and name.startswith(original_root+'.'):name='root.'+name[len(original_root)+1:]
        if name in parameters:return value(name)
        if name=='Modelica.Constants.eps':return 1e-15
        if name=='Modelica.Constants.inf':return 1e60
        current=path
        while current:
            key=current+'.'+name
            if key in parameters and key not in busy:return value(key)
            current=current.rsplit('.',1)[0] if '.' in current else ''
        # OMC references include the validation instance's original name.
        suffix='.'+name
        choices=[k for k in parameters if k.endswith(suffix)]
        if len(choices)==1:return value(choices[0])
        raise KeyError('Unresolved source parameter '+name+' at '+path)
    def evaluate(n,path):
        if not isinstance(n,dict):return [evaluate(x,path) for x in n] if isinstance(n,list) else n
        kind=n.get('$kind')
        if kind=='cref':return lookup(cref(n),path)
        if kind=='enum':return n['name']
        if kind=='binary_op':
            a=evaluate(n['lhs'],path); b=evaluate(n['rhs'],path)
            return {'+':operator.add,'-':operator.sub,'*':operator.mul,'/':operator.truediv,'^':operator.pow,'>':operator.gt,'>=':operator.ge,'<':operator.lt,'<=':operator.le,'==':operator.eq,'<>':operator.ne,'and':lambda x,y:x and y,'or':lambda x,y:x or y}[n['op']](a,b)
        if kind=='unary_op':
            v=evaluate(n['operand'],path);return not v if n['op']=='not' else -v if n['op']=='-' else v
        if kind=='if':return evaluate(n['true'] if evaluate(n['condition'],path) else n['false'],path)
        if kind=='call':
            args=[evaluate(a,path) for a in n['arguments']]
            if n['name']=='cat':return concatenate(*args)
            return {'min':min,'max':max,'abs':abs,'integer':int,'ceil':__import__('math').ceil,'floor':__import__('math').floor}[n['name']](*args)
        raise ValueError('Unsupported source expression '+str(n))
    def endpoint(n,scope):
        path=[p['name']+('['+','.join(str(i) for i in p['subscripts'])+']' if p.get('subscripts') else '') for p in n['parts']]
        prefix=([original_root] if original_root else [])+scope.split('.')[1:]
        if prefix and path[:len(prefix)]==prefix:path=path[len(prefix):]
        if len(path)==1:return {'instance':None,'connector':path[0]}
        if len(path)!=2:raise ValueError('Nested connection endpoint '+str(n))
        return {'instance':path[0],'connector':path[1]}
    def expression(n):
        if isinstance(n,bool):return str(n).lower()
        if isinstance(n,(int,float)):return str(n)
        if isinstance(n,str):return json.dumps(n)
        if isinstance(n,list):return '{'+','.join(expression(v) for v in n)+'}'
        kind=n.get('$kind')
        if kind=='cref':return cref(n)
        if kind=='enum':return n['name']
        if kind=='binary_op':return '('+expression(n['lhs'])+' '+n['op']+' '+expression(n['rhs'])+')'
        if kind=='unary_op':return '('+n['op']+' '+expression(n['operand'])+')'
        if kind=='if':return '(if '+expression(n['condition'])+' then '+expression(n['true'])+' else '+expression(n['false'])+')'
        if kind=='call':return n['name']+'('+','.join(expression(v) for v in n['arguments'])+')'
        raise ValueError('Cannot preserve source expression '+str(n))
    def dimensions(el):
        dims=el.get('dims',el.get('dimensions',[]))
        if isinstance(dims,dict):dims=dims.get('typed',dims.get('absyn',[]))
        return [{'Size':int(v)} if isinstance(v,(str,int)) and str(v).isdigit() and int(v)>0 else {'Expr':v if isinstance(v,str) else expression(v)} for v in dims]
    def declarations(m,path):
        result=[]
        for el in m.get('elements',[]):
            if el.get('prefixes',{}).get('variability') not in ['parameter','constant']:continue
            typ=el.get('type');data_type=typ
            if isinstance(typ,dict):
                eid=PREFIX+typ['name'];data_type={'Enumeration':eid}
                members=[v['name'] for v in typ.get('elements',[]) if v.get('$kind')=='component']
                if not members:raise ValueError('Unsupported composite parameter type '+typ['name'])
                enumerations[eid]={'id':eid,'members':members,'meta':empty_meta(label=typ.get('comment'))}
            raw=el.get('value',{});binding=raw.get('binding')
            default=None if 'binding' not in raw else {'type':'expr','value':expression(binding)} if isinstance(binding,dict) else literal(binding,typ)
            result.append({'name':el['name'],'data_type':data_type,'default':default,'units':units(el),'min':None,'max':None,'dimensions':dimensions(el),'meta':empty_meta(label=el.get('comment'),annotations={'urn:ace:g36:parameterAst':raw,'urn:ace:g36:sourcePath':path+'.'+el['name']})})
        return result
    def visit(m,path):
        id='urn:ace:g36:buildings-15:'+stem+':'+stem.replace('-','_')+'__'+path.replace('.','__')
        inputs=[];outputs=[];children=[];wires=[];active=set()
        for el in m.get('elements',[]):
            if el.get('condition') is False:continue
            typ=el.get('type');name=el.get('name')
            if not isinstance(typ,dict):continue
            tn=typ['name'];restriction=typ.get('restriction')
            if restriction=='connector':
                direction=typ.get('prefixes',{}).get('direction')
                if direction not in ['input','output']:raise ValueError('Unknown connector direction '+tn)
                dt=next((k for k in ['Real','Integer','Boolean'] if k in tn),None)
                if not dt:raise ValueError('Unknown connector '+tn)
                con={'name':name,'direction':direction.title(),'data_type':dt,'units':units(el),'dimensions':dimensions(el),'required':True,'meta':empty_meta(label=el.get('comment'))}
                (inputs if direction=='input' else outputs).append(con);active.add(name)
            elif restriction=='block':
                key=path+'.'+name
                if tn.startswith(CDL) and PREFIX+tn in core['classes']:
                    cl=core['classes'][PREFIX+tn];assignments=[]
                    for par in cl['parameters']:
                        pkey=key+'.'+par['name']
                        if pkey not in parameters:continue
                        try:pv=value(pkey)
                        except ValueError as err:
                            if 'Unbound source parameter' in str(err):continue
                            raise
                        assignments.append({'name':par['name'],'value':literal(pv,par['data_type']),'meta':META})
                        formulas[pkey]=parameters[pkey].get('value',{})
                    childid=PREFIX+tn
                else:
                    childid=visit(typ,key);assignments=[]
                children.append({'name':name,'class':childid,'assignments':assignments,'connectors':[],'parameters':[],'meta':META});active.add(name)
        for edge in m.get('connections',[]):
            a=endpoint(edge['lhs'],path);b=endpoint(edge['rhs'],path)
            if (a['instance'] or a['connector']) not in active or (b['instance'] or b['connector']) not in active:continue
            def present(end):
                if end['instance'] is None:return True
                child=next(i for i in children if i['name']==end['instance']);cl=classes.get(child['class'],core['classes'].get(child['class']))
                return any(p['name']==end['connector'].split('[',1)[0] for p in cl['inputs']+cl['outputs'])
            if not present(a) or not present(b):continue
            wires.append({'a':a,'b':b,'meta':META})
        source=dict(m.get('source',{}));filename=source.get('filename')
        if filename:
            relative=filename.split('/Buildings/',1)[-1];relative='Buildings/'+relative if '/Buildings/' in filename else Path(filename).name
            if Path(filename).is_file():sources[relative]=digest(filename)
            source['filename']=relative
        classes[id]={'id':id,'kind':'Composite','inputs':inputs,'outputs':outputs,'parameters':declarations(m,path),'constants':[],'body':{'instances':children,'connections':wires},'breaks_algebraic_loop':False,'meta':empty_meta(label=m.get('comment'),annotations={'urn:ace:g36:sourceClass':m['name'],'urn:ace:g36:sourcePath':path,'urn:ace:g36:source':source})}
        return id
    root=visit(model,'root')
    document={'library':{'classes':classes,'enumerations':enumerations,'meta':META},'root':{'name':'sequence','class':root,'assignments':[],'connectors':[],'parameters':[],'meta':META}}
    return document, {'parameters':parameters,'effectiveParameters':env,'primitiveAssignments':formulas,'sources':sources}

def main():
    p=argparse.ArgumentParser();p.add_argument('--instance',type=Path,required=True);p.add_argument('--component');p.add_argument('--core',type=Path,default=ROOT/'target/g36-import/core.json');p.add_argument('--output',type=Path,required=True);p.add_argument('--name',required=True);a=p.parse_args()
    model=json.loads(a.instance.read_text());core=json.loads(a.core.read_text())
    if a.component:model=next(e['type'] for e in model['elements'] if e.get('name')==a.component)
    document,evidence=import_instance(model,core,a.name,a.component);a.output.mkdir(parents=True,exist_ok=True)
    (a.output/'document.json').write_text(json.dumps(document,indent=2)+'\n');(a.output/'import.json').write_text(json.dumps({'sourceInstanceSha256':digest(a.instance),'coreSha256':digest(a.core),**evidence},indent=2)+'\n')
    print(json.dumps({'classes':len(document['library']['classes']),'instances':sum(len(c['body']['instances']) for c in document['library']['classes'].values()),'sourceFiles':len(evidence['sources'])}))
if __name__=='__main__':main()
