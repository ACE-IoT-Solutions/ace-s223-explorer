#!/usr/bin/env python3
"""Build the three reviewed A13 plant examples from the ontology-derived catalog."""
import copy
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = {t['id']: t for t in json.loads((ROOT/'ontology/catalog.json').read_text())['templates']}


def equipment(key, template, name, x, y, service=None):
    ports = copy.deepcopy(CATALOG[template]['ports'])
    for port in ports:
        old = port.pop('boundaryRole', None)
        if old:
            port['semanticRole'] = {'outdoor-air':'Role-OutdoorAirIntake', 'return-air':'Role-Return', 'supply-air':'Role-Supply', 'exhaust-air':'Role-Exhaust'}[old]
        if service and port['medium'] in ('water', 'hot-water', 'chilled-water'):
            port['medium'] = service
    return {'id':key, 'template':template, 'name':name, 'layout':{'x':x,'y':y}, 'brickContainer':None, 'ports':ports}


def connection(key, source, target):
    def endpoint(value):
        owner, port = value.split(':', 1)
        return {'equipment':owner,'port':port}
    return {'id':key, 'from':endpoint(source), 'to':endpoint(target), 'route':[]}


def qualify_boundaries(project):
    connected = {(c[e]['equipment'],c[e]['port']) for c in project['connections'] for e in ('from','to')}
    for item in project['equipment']:
        for port in item['ports']:
            port.pop('isBoundary', None)
            if item['template'] != 'zone-air-space' and not item.get('containedIn') and not port.get('mapsTo') and (item['id'],port['id']) not in connected:
                port['isBoundary'] = True


def plant(name, source, service, coil, temperature):
    doc = {'schema':'pid-project-v1', 'project':{'id':name,'name':name.replace('-', ' ').title()},
           'equipment':[], 'connections':[], 'zones':[], 'properties':[], 'sensors':[],
           'functionBlocks':[], 'brickContainers':[]}
    doc['equipment'] = [equipment('source',source,source.title(),80,320,service), equipment('pump','pump','Plant pump',320,320,service),
        equipment('valve','control-valve','Coil control valve',560,320,service), equipment('coil',coil,'Air coil',800,120,service),
        equipment('fan','fan','Supply fan',560,80), equipment('space','zone-air-space','Served air domain',1080,80),
        equipment('water-sensor','temperature-sensor','Plant outlet water temperature',120,520),
        equipment('dp-sensor','differential-pressure-sensor','Pump differential pressure',360,520),
        equipment('occupancy-sensor','occupancy-sensor','Room occupancy sensor',1080,300),
        equipment('valve-actuator','actuator','Valve actuator',600,520)]
    doc['equipment'][-1]['actuates']='valve'
    doc['connections']=[connection('water-1','source:water-out','pump:water-in'),connection('water-2','pump:water-out','valve:water-in'),
        connection('water-3','valve:water-out','coil:water-in'),connection('water-4','coil:water-out','source:water-in'),
        connection('air-1','fan:air-out','coil:air-in'),connection('air-2','coil:air-out','space:supply-in')]
    doc['zones']=[{'id':'building','name':'Building'},{'id':'room','name':'Served room','containedIn':'building','airSpace':'space'}]
    doc['semanticZones']=[{'id':'hvac-zone','name':'Served HVAC zone','domain':'Domain-HVAC','domainSpaces':['space']}]
    q='http://qudt.org/vocab/quantitykind/'
    u='http://qudt.org/vocab/unit/'
    doc['properties']=[{'id':'leaving-water-temperature','owner':'source:water-out','name':'Leaving water temperature','quantityKind':q+'Temperature','unit':u+'DEG_C','value':None,'ofMedium':service,
                        'externalReferences':[{'deviceIdentifier':'device,1001','objectIdentifier':'analog-input,1','propertyIdentifier':'present-value'}]},
        {'id':'pump-differential-pressure','owner':'pump:water-out','name':'Pump differential pressure','quantityKind':q+'Pressure','unit':u+'PA','value':'25000','ofMedium':service},
        {'id':'pump-enable-command','owner':'pump','name':'Pump enable command','enumerationKind':'Binary-OnOff','enumerationValue':'OnOff-On','behavior':'actuatable','value':None},
        {'id':'room-occupancy','owner':'space','name':'Room occupancy','enumerationKind':'Occupancy-Occupied','enumerationValue':'Occupied-True','behavior':'observable','value':None},
        {'id':'valve-position-command','owner':'valve-actuator','name':'Valve position command','quantityKind':q+'DimensionlessRatio','unit':u+'UNITLESS','behavior':'actuatable','value':'0.5'}]
    doc['sensors']=[{'id':'occupancy-observation','equipment':'occupancy-sensor','observes':'room-occupancy','property':'room-occupancy','observationLocation':'space'},
        {'id':'water-observation','equipment':'water-sensor','observes':'leaving-water-temperature','property':'leaving-water-temperature','observationLocation':'source:water-out'},
        {'id':'dp-observation','equipment':'dp-sensor','observes':'pump-differential-pressure','property':'pump-differential-pressure','observationLocation':'pump:water-out','referenceLocation':'pump:water-in'}]
    qualify_boundaries(doc)
    return doc


def economizer():
    doc=json.loads((ROOT/'examples/single-duct-vav.json').read_text())
    doc['project']={'id':'economizer-dual-path','name':'Dual-path AHU with economizer relief'}
    ahu=next(e for e in doc['equipment'] if e['id']=='ahu')
    ahu['ports'].append({'id':'relief-air-out','medium':'air','role':'outlet','semanticRole':'Role-Relief'})
    splitter=equipment('return-split','junction','Return and relief split',40,430)
    splitter['containedIn']='ahu'
    splitter['ports']=[{'id':'return-in','medium':'air','role':'inlet','semanticRole':'Role-Return','mapsTo':{'equipment':'ahu','port':'return-air-in'}},
        {'id':'recirculated-out','medium':'air','role':'outlet'},{'id':'relief-out','medium':'air','role':'outlet'}]
    relief=equipment('relief-damper','damper','Relief air damper',300,510)
    relief['containedIn']='ahu'
    relief['ports'][1]['mapsTo']={'equipment':'ahu','port':'relief-air-out'}
    relief['ports'][1]['semanticRole']='Role-Relief'
    return_damper=next(e for e in doc['equipment'] if e['id']=='return-air-damper')
    next(p for p in return_damper['ports'] if p['id']=='air-in').pop('mapsTo',None)
    doc['equipment'] += [splitter,relief]
    doc['connections'] += [connection('return-recirculation','return-split:recirculated-out','return-air-damper:air-in'),connection('return-relief','return-split:relief-out','relief-damper:air-in')]
    for key,location,x,y in [('outdoor-temperature','ahu:outdoor-air-in',20,20),('return-temperature','return-split:return-in',20,600),('mixed-temperature','mixing-box:mixed-out',600,600)]:
        doc['equipment'].append(equipment(key+'-sensor','temperature-sensor',key.replace('-',' ').title(),x,y))
        doc['equipment'][-1]['containedIn']='ahu'
        doc['properties'].append({'id':key,'owner':location,'name':key.replace('-',' ').title(),'quantityKind':'http://qudt.org/vocab/quantitykind/Temperature','unit':'http://qudt.org/vocab/unit/DEG_C','value':None,'ofMedium':'air'})
        doc['sensors'].append({'id':key+'-observation','equipment':key+'-sensor','observes':key,'property':key,'observationLocation':location})
    qualify_boundaries(doc)
    return doc


if __name__=='__main__':
    projects={'hot-water-plant':plant('hot-water-plant','boiler','hot-water','heating-coil',60),
              'chilled-water-plant':plant('chilled-water-plant','chiller','chilled-water','cooling-coil',7),
              'economizer-dual-path':economizer()}
    for key,project in projects.items():
        (ROOT/'examples'/f'{key}.json').write_text(json.dumps(project,indent=2)+'\n')
        print(key)
