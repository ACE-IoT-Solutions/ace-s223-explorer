#!/usr/bin/env python3
"""Extract actual reference triples for authored lessons and audit their pinned terms.
Run with the pinned oracle environment: .venv/bin/python scripts/learning-evidence.py [--check].
The manifest records a staged snapshot, not a conformance or human-review claim.
"""
import argparse
import hashlib
import json
import re
from pathlib import Path
from rdflib import Graph, Namespace, RDF, RDFS, URIRef

ROOT = Path(__file__).resolve().parents[1]
SOURCE = 'verification/corpus/a13-single-duct-vav-7866e8a8775f.ttl'
S = Namespace('http://data.ashrae.org/standard223#')
E = Namespace('urn:pid:reference-vav:entity:')
P = Namespace('urn:pid:reference-vav:port:')
Q = Namespace('http://qudt.org/schema/qudt/')
# Each pair selects emitted statements; it does not manufacture an example graph.
SELECTIONS = {
 'lesson-1': [(E.ahu, RDF.type), (E.ahu, RDFS.label), (E.sensor, S.observes), (E.sensor, S.hasObservationLocation)],
 'lesson-2': [(P['fan:air-out'], RDF.type), (P['fan:air-out'], S.hasMedium), (P['fan:air-out'], S.mapsTo), (E.c5, S.connectsAt), (E.c5, S.hasMedium)],
 'lesson-3': [(E.ahu, S.contains, E.fan), (E['zone-1'], S.encloses), (E['zone-air-space'], S.hasDomain)],
 'lesson-4': [(E.c4, S.connectsAt), (P['fan:air-in'], RDF.type), (P['fan:air-in'], S.hasMedium)],
 'lesson-5': [(E['supply-temp'], RDF.type), (E['supply-temp'], S.hasSetpoint), (E['supply-temp'], Q.hasUnit), (E['supply-temp'], Q.hasQuantityKind)],
 'lesson-6': [(E.vav, S.contains, E['vav-damper']), (P['vav-damper:air-in'], S.mapsTo), (P['vav-damper:air-out'], S.mapsTo)],
 'lesson-7': [(E.ahu, S.hasConnectionPoint, P['ahu:supply-air-out']), (P['ahu:supply-air-out'], S.hasProperty), (P['ahu:supply-air-out'], S.hasRole), (E.c5, RDF.type)],
 'lesson-8': [(E.coil, RDF.type), (E.coil, S.hasConnectionPoint), (E.ahu, S.contains, E.coil), (E.sensor, RDF.type)],
 'lesson-9': [(E.ahu, S.executes), (E['cooling-loop'], RDF.type), (E['cooling-loop'], S.hasInput), (E['cooling-loop'], S.hasOutput)],
 'lesson-10': [(E.valve, S.actuatedByProperty), (E['cooling-valve-command'], RDF.type), (E['cooling-valve-command'], Q.hasUnit), (E['cooling-valve-command'], Q.hasQuantityKind)],
}
WORKED = {
 'lesson-1': ('Two points are both labeled SAT. How do you identify the reference supply measurement?', ['Start with the sensor resource rather than its label.', 'Follow observes to supply-temp and hasObservationLocation to the AHU supply outlet.'], 'Use the resource identity and its exact observation location; matching labels alone are insufficient.'),
 'lesson-2': ('Air leaves the fan and reaches the VAV. Which interfaces and medium justify that path?', ['The fan outlet maps to the AHU supply outlet.', 'Connection c5 links that AHU outlet to the VAV inlet and declares Fluid-Air.'], 'The declared outlet, mapped interface, connection endpoints and air medium support the path; a drawn line alone does not.'),
 'lesson-3': ('The AHU frame contains a fan, while a logical maintenance group also includes the external pump. Are these the same relation?', ['The physical AHU contains its internal fan.', 'A task-oriented System can use hasMember without placing the pump inside the physical enclosure.'], 'Use contains for the assembly and hasMember for the logical collection; keep the two meanings separate.'),
 'lesson-4': ('A report identifies the fan inlet as missing its medium. How should the author repair it?', ['Locate the exact focus-node interface and the connected process.', 'Confirm the path conveys air, add the medium fact and rerun the checks.'], 'Repair the interface using model and installation evidence; do not copy a nearby value blindly.'),
 'lesson-5': ('The AHU supply temperature and the fan discharge temperature share a unit. Can either be used without checking location?', ['The reference sensor observes supply-temp at the AHU supply outlet.', 'The fan outlet maps to that assembly interface; another temperature location may not.'], 'Resolve the exact observation and mapping before treating values as the same measurement.'),
 'lesson-6': ('A collapsed view shows AHU feeds VAV. What detail should remain available underneath?', ['Retain the AHU and VAV source identities.', 'Inspect the assembly boundary, mapped fan interface, duct and precise measurement location.'], 'The application relationship summarizes a supported path; it must not erase the detailed S223 evidence.'),
 'lesson-7': ('A fan moves on the editor canvas without an RDF change. What happens to topology and generated P&ID placement?', ['Compare source connection identities and endpoints before and after the editor move.', 'The generated P&ID derives a separate layout from RDF rather than copying the editor coordinates.'], 'The semantic topology and generated layout remain unchanged; only the authoring drawing moved.'),
 'lesson-8': ('A temperature rule has a matching AHU but no usable supply-temperature samples. Is the AHU healthy?', ['Topology matching identifies the intended property.', 'The rule still needs finite, unit-qualified samples in its stated time window.'], 'The result is unknown because evidence is insufficient; absence of samples is not evidence of healthy operation.'),
 'lesson-9': ('Which property is the control output in the reference Function?', ['Read hasInput for the measured temperature and setpoint.', 'Read hasOutput for cooling-valve-command, then inspect the valve binding.'], 'cooling-valve-command is the output property; the Function name does not by itself define an executable algorithm.'),
 'lesson-10': ('A requested supply target cannot be reached and the valve command remains at its limit. What should be reviewed?', ['Confirm the exact measured location, setpoint and output bindings.', 'Review available cooling capacity, boundary conditions, control action and limits.'], 'Inspect the model and control assumptions before claiming regulation or a real-building fault.'),
}
FIGURES = {
 'lesson-1': ('Identity connects the building model to its data context.', 'AHU equipment and a supply outlet connect to an observed property; an external protocol reference is a separate data-source context.'),
 'lesson-2': ('The air path preserves each physical interface.', 'A coil outlet connects to a fan inlet; the fan outlet maps to the AHU supply outlet, which connects by duct to the VAV inlet.'),
 'lesson-3': ('Physical containment, logical membership and served space are separate relationships.', 'An AHU frame contains coil and fan; a separate System includes AHU and pump; a PhysicalSpace encloses a DomainSpace grouped by a Zone.'),
 'lesson-4': ('Author facts, inspect derived statements, and interpret the report.', 'An authoring stage flows to inference and a findings report, with a feedback arrow returning a repair to the source facts.'),
 'lesson-5': ('Observe at the exact interface and keep the setpoint distinct.', 'A temperature sensor observes a property at the AHU supply outlet; the measured property links to a separate setpoint property.'),
 'lesson-6': ('An application view summarizes the detailed source topology.', 'An expanded AHU contains coil and fan with exact interfaces; a separate collapsed view shows AHU feeding a VAV while retaining source identity.'),
 'lesson-7': ('The generated P&ID uses source identities and an independent layout.', 'Fan and coil process symbols connect through a service line; a sensor leader ends at the supply interface and a value badge distinguishes source and freshness.'),
 'lesson-8': ('A matched graph pattern is only one prerequisite for a fault conclusion.', 'AHU topology and a bound temperature property feed a rule window together with operating mode, threshold, units and sample quality; the result can remain unknown.'),
 'lesson-9': ('Information relationships and control implementation are distinct layers.', 'Measured and desired properties enter an S223 Function; the output drives a valve command, while a separate CDL composite and CXF exchange describe implementation.'),
 'lesson-10': ('A controlled experiment closes the measurement path through the modeled plant.', 'Setpoint and measured outlet temperature enter a controller; its valve command changes the plant, whose exact outlet observation feeds back; boundary inputs remain explicit.'),
}

CAPTIONS = {
 'lesson-1':'The AHU and its supply-temperature observation',
 'lesson-2':'Air interfaces between the fan and terminal',
 'lesson-3':'A contained fan and the served air space',
 'lesson-4':'A connected fan inlet with a declared medium',
 'lesson-5':'The measured supply property and its setpoint',
 'lesson-6':'Terminal composition and its mapped interfaces behind an aggregate view',
 'lesson-7':'The source interface, its property and its conveying Duct',
 'lesson-8':'Reference coil interfaces, containment and sensor class: part of a rule prerequisite',
 'lesson-9':'A Function host, its inputs and its output',
 'lesson-10':'A dimensionless command and the physical valve responding to it',
}

def build():
 graph = Graph().parse(ROOT / SOURCE, format='turtle')
 graph.bind('s223', S); graph.bind('entity', E); graph.bind('port', P)
 graph.bind('qudt', Q)
 outputs = {}
 audit = {}
 for lesson, patterns in SELECTIONS.items():
  selected = Graph()
  for pattern in patterns:
   subject,predicate=pattern[:2]
   object_=pattern[2] if len(pattern)==3 else None
   triples = list(graph.triples((subject, predicate, object_)))
   if not triples:
    raise ValueError(f'{lesson}: selector has no emitted triples: {subject} {predicate}')
   for triple in triples: selected.add(triple)
  # Namespace compaction changes spelling, not triples. Every line is an actual assertion.
  for name, namespace in [('s223', S), ('entity', E), ('port', P), ('qudt', Q)]: selected.bind(name, namespace)
  code = selected.serialize(format='turtle').strip()
  assert set(Graph().parse(data=code, format='turtle')) == set(selected)
  prompt, reasoning, answer = WORKED[lesson]
  caption, alt = FIGURES[lesson]
  outputs[lesson] = {'turtleExample': {'caption':CAPTIONS[lesson], 'code':code, 'sourcePath':SOURCE}, 'figure': {'caption':caption, 'alt':alt, 'src':f'figures/{lesson}.svg'}, 'workedExample': {'prompt':prompt, 'reasoning':reasoning, 'answer':answer}}
  audit[lesson] = {'sourcePath':SOURCE, 'tripleCount':len(selected), 'selectors': [[str(term) for term in pattern] for pattern in patterns]}
 manifest = {'oracleResultPath':'verification/a13-single-duct-vav-topbraid/result.json', 'status':'A13-source-and-independent-report-verified-final-portal-and-practitioner-review-pending', 'sourceSha256':hashlib.sha256((ROOT / SOURCE).read_bytes()).hexdigest(), 'lessons':audit}
 return outputs, manifest

def main():
 parser=argparse.ArgumentParser(); parser.add_argument('--check', action='store_true'); args=parser.parse_args()
 outputs, manifest=build()
 for path, value in [('web/src/data/lesson-evidence.json', outputs), ('verification/c8-excerpt-manifest.json', manifest)]:
  target=ROOT/path; encoded=json.dumps(value,ensure_ascii=False,indent=2)+'\n'
  if args.check:
   if target.read_text()!=encoded: raise ValueError(f'stale learning evidence: {path}')
  else: target.write_text(encoded)
 ontology=Graph().parse(ROOT/'ontology/223p.ttl',format='turtle')
 text=(ROOT/'web/src/data/lessons.ts').read_text()
 text+='\n'+'\n'.join(paragraph for paragraphs in json.loads((ROOT/'web/src/data/lesson-depth.json').read_text()).values() for paragraph in paragraphs)
 for line in (ROOT/'web/src/data/glossary.ts').read_text().splitlines():
  if line.lstrip().startswith('{"id"'):
   item=json.loads(line.strip().removesuffix(',')); text+='\n'+item['term']+' '+item['definition']
 terms=set(re.findall(r'\bs223:([A-Za-z][A-Za-z0-9_-]*)',text))
 for item in outputs.values(): terms.update(re.findall(r'\bs223:([A-Za-z][A-Za-z0-9_-]*)',item['turtleExample']['code']))
 unknown=sorted(term for term in terms if not any(ontology.triples((S[term],None,None))))
 if unknown: raise ValueError(f'unknown pinned S223 terms: {unknown}')
 # Audit unprefixed names used in explanatory prose as well as compact Turtle.
 locals_={str(subject)[len(str(S)):] for subject in ontology.subjects() if str(subject).startswith(str(S))}
 words=set(re.findall(r'\b[A-Za-z][A-Za-z0-9_-]*\b', text))
 used=sorted(terms | (words & locals_))
 camel=set(re.findall(r'\b(?:[A-Z][a-z]+[A-Z][A-Za-z]*|[a-z]+[A-Z][A-Za-z]*)\b',text))
 non_s223={'BuildingMOTIF','DomainSpaces','FunctionBlock','RealEstateCore','TriG','authoredLessons','eXchange','hasPart','hasPoint','sourceCatalog','termIds','turtleExample','workedExample','sourcePath','lessonSources','leafFlows','aggregateFlows','isPartOf','epsilonT','LessonCodeExample','additionalExamples','depthEvidence','VolumeFraction','isDeltaQuantity','TemperatureSensor','ConnectionPoints','PhysicalSpaces'}
 unexpected=sorted(camel-locals_-non_s223)
 if unexpected: raise ValueError(f'unclassified ontology-like terms: {unexpected}')
 ontology_lines=(ROOT/'ontology/223p.ttl').read_text().splitlines()
 witnesses={term:next(i for i,line in enumerate(ontology_lines,1) if line.startswith(f's223:{term} ')) for term in used}
 audit={'status':'pinned-vocabulary-resolution-not-practitioner-acceptance','sourcePath':'ontology/223p.ttl','terms':witnesses,'excludedNames':{'FunctionBlock':'Explicitly described as not an S223 class.','hasPart':'Brick predicate.','hasPoint':'Brick predicate.'}}
 target=ROOT/'verification/c8-ontology-terms.json'; encoded=json.dumps(audit,indent=2)+'\n'
 if args.check:
  if target.read_text()!=encoded: raise ValueError('stale C8 ontology-term audit')
 else: target.write_text(encoded)
 print(f'{len(outputs)} actual-reference excerpts verified; {len(used)} prefixed/unprefixed S223 names resolve in pinned ontology.')
if __name__=='__main__': main()
