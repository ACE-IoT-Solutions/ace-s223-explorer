#!/usr/bin/env python3
"""Extract explicitly labelled inferred/report and supplemental plant examples."""
import argparse
import json
import re
from pathlib import Path
from rdflib import Graph, Namespace, RDF, URIRef
from rdflib.compare import isomorphic
ROOT=Path(__file__).resolve().parents[1]
S=Namespace('http://data.ashrae.org/standard223#'); SH=Namespace('http://www.w3.org/ns/shacl#')
E=Namespace('urn:pid:reference-vav:entity:'); P=Namespace('urn:pid:reference-vav:port:')
H=Namespace('urn:pid:hot-water-plant:entity:'); HP=Namespace('urn:pid:hot-water-plant:port:')
HOT='verification/corpus/a13-hot-water-plant-f71f4096e069.ttl'
B=Namespace('https://brickschema.org/schema/Brick#'); BR=Namespace('urn:pid:branched-air-water:entity:')
SPECS={
 'lesson-2-asserted-inferred':('verification/a13-single-duct-vav-topbraid/inferred.ttl','Derived reference statements from the independent inference run; not additional field observations.',[(P['ahu:supply-air-out'],S.cnx,None),(P['ahu:supply-air-out'],S.connectsThrough,None),(E.ahu,S.connectedTo,E.vav),(E.vav,S.connectedFrom,E.ahu),(E.ahu,S.connected,E.vav),(E.ahu,S.connectedThrough,E.c5)]),
 'lesson-3-roles-domains':('verification/corpus/a13-single-duct-vav-7866e8a8775f.ttl','A supply role is distinct from outlet direction and air medium.',[(P['ahu:supply-air-out'],RDF.type,None),(P['ahu:supply-air-out'],S.hasRole,None),(P['ahu:supply-air-out'],S.hasMedium,None)]),
 'lesson-3-space-zone':(HOT,'Supplemental hot-water plant: PhysicalSpace nesting and a real S223 Zone, distinct from the reference label Office zone.',[(H.building,S.contains,None),(H.room,S.encloses,None),(H['hvac-zone'],RDF.type,None),(H['hvac-zone'],S.hasDomainSpace,None)]),
 'lesson-4-shacl-reports':('verification/a13-single-duct-vav-topbraid/report.ttl','Independent reference SHACL report excerpt: conformance belongs to this graph and check.',[(None,RDF.type,SH.ValidationReport),(None,SH.conforms,None)]),
 'lesson-5-observation-location':(HOT,'Supplemental hot-water plant: the differential pressure sensor identifies both pump interfaces.',[(H['dp-sensor'],S.hasObservationLocation,None),(H['dp-sensor'],S.hasReferenceLocation,None),(H['dp-sensor'],S.observes,None),(H['pump-differential-pressure'],Namespace('http://qudt.org/schema/qudt/').isDeltaQuantity,None)]),
 'lesson-6-points-feeds':('verification/followups/generated-current-checkpoint/branched-air-water/brick.ttl','A versioned branched example: aggregate AHU-to-VAV flow and a source-linked temperature Point.',[(BR.ahu,RDF.type,B.AHU),(BR.ahu,B.feeds,BR.vav),(BR.ahu,B.hasPoint,BR['supply-temp']),(BR['supply-temp'],RDF.type,B.Supply_Air_Temperature_Sensor)]),
 'lesson-5-actuation-references':(HOT,'Supplemental hot-water plant: physical actuation and an external BACnet telemetry reference.',[(H['valve-actuator'],S.actuates,None),(H['leaving-water-temperature'],S.hasExternalReference,None),(URIRef('urn:pid:hot-water-plant:reference:leaving-water-temperature:0'),None,None)]),
}
def main():
 parser=argparse.ArgumentParser();parser.add_argument('--check',action='store_true');args=parser.parse_args();out={}
 for section,(source,caption,selectors) in SPECS.items():
  graph=Graph().parse(ROOT/source,format='turtle'); selected=Graph()
  for pattern in selectors:
   triples=list(graph.triples(pattern))
   if not triples:raise ValueError(f'{section}: empty source selector {pattern}')
   for triple in triples:selected.add(triple)
  for prefix,ns in [('qudt',Namespace('http://qudt.org/schema/qudt/')),('s223',S),('entity',E),('port',P),('plant',H),('plantport',HP),('sh',SH),('brick',B),('branch',BR),('bacnet',Namespace('http://data.ashrae.org/bacnet/2020#'))]:selected.bind(prefix,ns)
  code=selected.serialize(format='turtle').strip()
  body='\n'.join(line for line in code.splitlines() if not line.startswith('@prefix'))
  code='\n'.join(line for line in code.splitlines() if not (match:=re.match(r'@prefix ([\w-]+):',line)) or re.search(r'(?<![\w-])'+re.escape(match[1])+':',body))
  if not isomorphic(selected,Graph().parse(data=code,format='turtle')):raise ValueError('serialization changed selected graph')
  out[section]={'caption':caption,'code':code,'sourcePath':source}
 path=ROOT/'web/src/data/lesson-supplements.json';encoded=json.dumps(out,indent=2)+'\n'
 if args.check:
  if path.read_text()!=encoded:raise ValueError('stale supplemental teaching evidence')
 else:path.write_text(encoded)
 print(f'{len(out)} inferred/report/plant excerpts verified against actual artifacts.')
if __name__=='__main__':main()
