#!/usr/bin/env python3
"""Author explicit illustrative two-zone design, then invoke the source-derived native generator."""
import copy,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];OUT=ROOT/'examples/guideline36-two-zone.json'
D=json.loads((ROOT/'examples/single-duct-vav.json').read_text());D['project']={'id':'guideline36-two-zone','name':'Source-generated two-zone VAV reheat'}
D['functionBlocks']=[];D.pop('functionWires',None);D['zones']=[];D.pop('semanticZones',None)
D['connections']=[c for c in D['connections'] if c['id'] not in ['c5','c10','c11']]
D['equipment']=[e for e in D['equipment'] if e['id'] not in ['vav','vav-damper','zone-air-space']]
unpositioned_sensors=set()
def equip(id,template,ports,parent=None,x=0,y=0,roles=None):
 e={'id':id,'template':template,'name':id.replace('-',' ').title(),'layout':{'x':x,'y':y},'brickContainer':None,'ports':ports}
 if parent:e['containedIn']=parent
 if roles:e['roles']=roles
 D['equipment'].append(e);return e
def port(id,medium='air',role='inlet',maps=None):
 p={'id':id,'medium':medium,'role':role}
 if maps:p['mapsTo']={'equipment':maps[0],'port':maps[1]}
 return p
def connect(id,a,b):D['connections'].append({'id':id,'from':{'equipment':a[0],'port':a[1]},'to':{'equipment':b[0],'port':b[1]},'route':[]})
def prop(id,owner,kind='DimensionlessRatio',unit='UNITLESS',value=None,behavior=None,**kw):
 p={'id':id,'owner':owner,'name':id.replace('-',' ').title(),'quantityKind':'http://qudt.org/vocab/quantitykind/'+kind,'unit':'http://qudt.org/vocab/unit/'+unit,'value':str(value) if value is not None else None,**kw}
 if behavior:p['behavior']=behavior
 D['properties'].append(p);return p
def boolean(id,owner,value=None,behavior='value',kind='Binary-Logical'):
 p=prop(id,owner,value=None,behavior=behavior);p.update(quantityKind='',unit='',enumerationKind=kind)
 if value is not None:p['enumerationValue']='Logical-True' if value else 'Logical-False'
 return p
def sensor(id,property,location,template='temperature-sensor',parent=None):
 equip(id,template,[],parent=parent);D['sensors'].append({'id':id+'-observation','equipment':id,'observes':property,'property':property,'observationLocation':location})
 unpositioned_sensors.add(id)
def association(property,sequence,port):
 classes={'vav-reheat':'Buildings.Controls.OBC.ASHRAE.G36.TerminalUnits.Reheat.Controller','supply-temperature':'Buildings.Controls.OBC.ASHRAE.G36.AHUs.MultiZone.VAV.SetPoints.SupplyTemperature','supply-fan':'Buildings.Controls.OBC.ASHRAE.G36.AHUs.MultiZone.VAV.SetPoints.SupplyFan'}
 D.setdefault('designValues',[]).append({'property':property,'keys':['http://data.ashrae.org/S231#'+classes[sequence]+'#'+port]})
equip('supply-branches','junction',[port('air-in'),port('zone-1',role='outlet'),port('zone-2',role='outlet')],x=1370,y=250)
equip('return-branches','junction',[port('zone-1'),port('zone-2'),port('air-out',role='outlet')],x=300,y=700)
# Parent AHU boundary aliases represent these exact physical junction ports.

connect('fan-supply-branches',('ahu','supply-air-out'),('supply-branches','air-in'));connect('return-to-damper',('return-branches','air-out'),('ahu','return-air-in'))
prop('outdoor-temperature','ahu:outdoor-air-in','Temperature','DEG_C');sensor('outdoor-temperature-sensor','outdoor-temperature','ahu:outdoor-air-in',parent='ahu')
prop('duct-static-pressure','ahu:supply-air-out','Pressure','PA');sensor('duct-pressure-sensor','duct-static-pressure','ahu:supply-air-out','pressure-sensor',parent='ahu');D['sensors'][-1]['referenceLocation']='zone-1'
boolean('fan-running','fan',behavior='observable')['aspects']=['Aspect-OperatingStatus'];sensor('fan-proof-sensor','fan-running','fan','sensor',parent='ahu')
prop('supply-fan-speed','fan',behavior='actuatable')
boolean('fan-enable-command','fan',behavior='actuatable',kind='Binary-OnOff')
# One explicit model schedule produces operation mode for the AHU and its served zones.
prop('system-operating-mode','ahu',behavior='value',aspects=['Aspect-OperatingMode'])
D['functionBlocks'].append({'id':'system-occupancy-schedule','equipment':'ahu-controller','classIri':'http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Integers.Sources.Pulse','parameters':{'amplitude':{'type':'integer','value':-6},'offset':{'type':'integer','value':7},'period':{'type':'real','value':86400.},'width':{'type':'real','value':2/3}},'bindings':[{'port':'y','property':'system-operating-mode'}]})
prop('outdoor-airflow','ahu:outdoor-air-in','VolumeFlowRate','M3-PER-SEC',behavior='observable');sensor('outdoor-airflow-sensor','outdoor-airflow','ahu:outdoor-air-in','flow-sensor',parent='ahu')
prop('return-damper-command','return-air-damper',behavior='actuatable')
for index in [1,2]:
 terminal=f'vav-{index}';zone=f'zone-{index}';damper=terminal+'-damper';coil=terminal+'-reheat';valve=terminal+'-valve';pump=terminal+'-pump'
 equip(terminal,'vav-terminal',[port('air-in'),port('air-out',role='outlet'),port('hot-water-in','hot-water'),port('hot-water-out','hot-water','outlet')],x=1800,y=200+(index-1)*700)
 equip(damper,'damper',[port('air-in',maps=(terminal,'air-in')),port('air-out',role='outlet')],terminal,x=1840,y=300+(index-1)*700)
 equip(coil,'heating-coil',[port('air-in'),port('air-out',role='outlet',maps=(terminal,'air-out')),port('water-in','hot-water'),port('water-out','hot-water','outlet',maps=(terminal,'hot-water-out'))],terminal,x=2120,y=300+(index-1)*700,roles=['Role-Heating'])
 equip(valve,'control-valve',[port('water-in','hot-water',maps=(terminal,'hot-water-in')),port('water-out','hot-water','outlet')],terminal,x=1850,y=480+(index-1)*700)
 equip(pump,'pump',[port('water-in','hot-water'),port('water-out','hot-water','outlet')],x=2100,y=1250+index*200)
 prop(pump+'-supply-temperature',pump,'Temperature','DEG_C',value=45.);D.setdefault('designValues',[]).append({'property':pump+'-supply-temperature','keys':['urn:ace:s223-context:hotWaterSupplyC']})
 equip(zone,'zone-air-space',[port('supply-in'),port('return-out',role='outlet')],x=2450,y=300+(index-1)*700)
 D['zones'].append({'id':f'room-{index}','name':f'Room {index}','airSpace':zone})
 connect(terminal+'-supply',('supply-branches',zone),(terminal,'air-in'));connect(terminal+'-damper-coil',(damper,'air-out'),(coil,'air-in'));connect(terminal+'-zone',(terminal,'air-out'),(zone,'supply-in'));connect(terminal+'-return',(zone,'return-out'),('return-branches',zone))
 connect(terminal+'-water-1',(pump,'water-out'),(terminal,'hot-water-in'));connect(terminal+'-water-2',(valve,'water-out'),(coil,'water-in'));connect(terminal+'-water-3',(terminal,'hot-water-out'),(pump,'water-in'))
 prop(terminal+'-damper-command',damper,behavior='actuatable');prop(terminal+'-valve-command',valve,behavior='actuatable')
 p=prop(zone+'-temperature',zone,'Temperature','DEG_C');p['setpoint']=zone+'-cooling-setpoint';p['behavior']='observable';sensor(zone+'-temperature-sensor',p['id'],zone)
 for name,value in [('cooling',24),('heating',20)]:prop(zone+'-'+name+'-setpoint',terminal,'Temperature','DEG_C',value=value);association(zone+'-'+name+'-setpoint','vav-reheat','TCooSet' if name=='cooling' else 'THeaSet')
 for suffix,kind,unit,template in [('discharge-temperature','Temperature','DEG_C','temperature-sensor'),('discharge-airflow','VolumeFlowRate','L-PER-SEC','flow-sensor')]:
  p=prop(terminal+'-'+suffix,terminal+':air-out',kind,unit,behavior='observable');sensor(terminal+'-'+suffix+'-sensor',p['id'],terminal+':air-out',template,parent=terminal)
 # A real hot-water pump operating proof replaces a fake source-port placeholder.
 boolean(pump+'-running',pump,behavior='observable')['aspects']=['Aspect-OperatingStatus']
 sensor(pump+'-proof-sensor',pump+'-running',pump,'sensor')
# Complete the canonical AHU's real physical instrumentation and authored coil control.
# The imported terminal/SAT/fan sequences stay unchanged; AHU coils/fixed OA are explicit authored scope.
reference=json.loads((ROOT/'examples/apar-instrumented-ahu.json').read_text())
sequence=json.loads((ROOT/'examples/sequence-heating-cooling.json').read_text())
for id in ['heating-coil','heating-valve','heating-pump','return-temperature-sensor','mixed-temperature-sensor','occupied-proof-sensor']:
 D['equipment'].append(copy.deepcopy(next(e for e in reference['equipment'] if e['id']==id)))
next(e for e in D['equipment'] if e['id']=='occupied-proof-sensor')['physicalLocation']='room-1'
next(e for e in D['equipment'] if e['id']=='ahu')['ports'].extend(copy.deepcopy([p for p in next(e for e in reference['equipment'] if e['id']=='ahu')['ports'] if p['id'].startswith('hot-water-')]))
next(c for c in D['connections'] if c['id']=='c3')['to']={'equipment':'heating-coil','port':'air-in'}
for id in ['heating-air','heating-supply','heating-valve-coil','heating-return']:
 D['connections'].append(copy.deepcopy(next(c for c in reference['connections'] if c['id']==id)))
for id in ['return-temperature','mixed-temperature','occupied-proof','heating-valve-command','outdoor-damper-command','heating-pump-supply-temperature']:
 D['properties'].append(copy.deepcopy(next(p for p in reference['properties'] if p['id']==id)))
for id in ['return-temperature-observation','mixed-temperature-observation','occupied-proof-observation']:
 D['sensors'].append(copy.deepcopy(next(o for o in reference['sensors'] if o['id']==id)))
for item in reference['designValues']:
 if item['property'] in ['heating-pump-supply-temperature']:D.setdefault('designValues',[]).append(copy.deepcopy(item))
# The complete imported AHU Controller owns coils, economizer, ventilation and fan.
# Its source outputs bind the same real actuator Properties used by the physical plant.
# Explicit physical presentation positions keep child Sensor bounds inside their owning frames.
physical_layouts={'outdoor-temperature-sensor': [100, -40], 'duct-pressure-sensor': [850, -40], 'fan-proof-sensor': [1100, -40], 'ahu-controller': [600, 420], 'chw-pump': [1100, 900], 'return-branches': [300, 900], 'zone-1-temperature-sensor': [2450, 480], 'zone-2-temperature-sensor': [2450, 1180], 'vav-1-discharge-temperature-sensor': [2120, 480], 'vav-1-discharge-airflow-sensor': [1840, 120], 'vav-2-discharge-temperature-sensor': [2120, 1180], 'vav-2-discharge-airflow-sensor': [1840, 820], 'occupied-proof-sensor': [2700, 300]}
for equipment in D['equipment']:
 if equipment['id'] in physical_layouts:
  x,y=physical_layouts[equipment['id']];equipment['layout']={'x':x,'y':y}
  unpositioned_sensors.discard(equipment['id'])
# Place new instrumentation beside its actual observation owner, with the native
# editor's 154 x 94 card footprint plus room for labels and connection points.
# Containers have no card body; their children remain collision obstacles.
owners={e['id']:e for e in D['equipment']}
containers={e['containedIn'] for e in D['equipment'] if e.get('containedIn')}
occupied=[e['layout'] for e in D['equipment'] if e['id'] not in containers|unpositioned_sensors]
for observation in D['sensors']:
 if observation['equipment'] not in unpositioned_sensors:continue
 owner=owners[observation['observationLocation'].split(':',1)[0]]
 origin=owner['layout'];placed=False
 for ring in range(1,len(D['equipment'])+1):
  for dx,dy in [(ring,row) for row in range(ring)]+[(col,ring) for col in range(ring+1)]:
   candidate={'x':origin['x']+220*dx,'y':origin['y']+140*dy}
   if any(abs(candidate['x']-p['x'])<186 and abs(candidate['y']-p['y'])<126 for p in occupied):continue
   owners[observation['equipment']]['layout']=candidate;occupied.append(candidate);placed=True;break
  if placed:break
 if not placed:raise RuntimeError('No clear presentation position for '+observation['equipment'])
OUT.write_text(json.dumps(D,indent=2)+'\n')
# These values are explicitly illustrative design choices, never validation fixture defaults.
designs={'VAreBreZon_flow':.006,'VPopBreZon_flow':.009,'VMin_flow':.06,'VCooMax_flow':.5,'VHeaMin_flow':0.,'VHeaMax_flow':.3,'TiCooCon':900.,'TiHeaCon':900.,'TiDam':30.,'TiVal':60.,'TSupCoo_min':286.15,'TSupCoo_max':291.15,'TOut_min':289.15,'TOut_max':294.15,'maxSet':450.,'k':.5,'Ti':60.,'pMaxSet':450.,'pNumIgnReq':0.,'ignReqSupTem':0.,'VUncDesOutAir_flow':.03,'VDesTotOutAir_flow':.03}
values=ROOT/'target/g36-import/example-design.json';values.parent.mkdir(parents=True,exist_ok=True);values.write_text(json.dumps(designs))
for owner in ['vav-1','vav-2','ahu']:
 result=subprocess.run([str(ROOT/'target/release/g36-project'),'generate',str(OUT),owner,str(values)],capture_output=True,text=True)
 if result.returncode:raise RuntimeError(result.stderr)
 OUT.write_text(result.stdout)
print(OUT)
