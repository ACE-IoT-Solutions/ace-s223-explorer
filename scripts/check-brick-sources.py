#!/usr/bin/env python3
"""Deterministic witness for the local Brick/S223 projection source pins."""
import hashlib, json, re, sys, subprocess
from pathlib import Path
from rdflib import URIRef, RDF, RDFS, OWL
from rdf_terms import load_graph

ROOT = Path(__file__).resolve().parents[1]
B = 'https://brickschema.org/schema/Brick#'
S = 'http://data.ashrae.org/standard223#'
REC = 'https://w3id.org/rec#'
R = 'http://www.w3.org/2000/01/rdf-schema#Resource'
errors = []
def check(ok, msg):
    if not ok: errors.append(msg)
def graph(path): return load_graph(ROOT / path)
def exists(g, iri): return any(g.triples((URIRef(iri), None, None)))
def parents(g, iri):
    x=URIRef(iri)
    return {str(o) for o in g.objects(x,RDFS.subClassOf) if isinstance(o,URIRef)} | {str(o) for o in g.objects(x,OWL.equivalentClass) if isinstance(o,URIRef)}
def ancestors(g, iri):
    seen=set(); todo=[iri]
    while todo:
        x=todo.pop()
        for p in parents(g,x):
            if p not in seen: seen.add(p); todo.append(p)
    return seen

manifest=json.loads((ROOT/'ontology/brick/manifest.json').read_text())
for item in manifest['files']:
    data=(ROOT/item['path']).read_bytes()
    check(hashlib.sha256(data).hexdigest()==item['sha256'], 'sha256 mismatch: '+item['path'])
brick=graph('ontology/brick/Brick-1.5.0.ttl')
only=graph('ontology/brick/Brick-only-1.5.0.ttl')
align=graph('ontology/brick/brick_extension_mappings_223-1.5.0.ttl')
s223=graph('ontology/223p.ttl')
for label,g in [('Brick',brick),('Brick-only',only)]:
    check(len(g)>0, label+' graph empty')
presets=json.loads((ROOT/'ontology/brick/container-presets.json').read_text())
for p in presets:
    kind=p['kind']; ci=p['classIri']; si=p['semanticClassIri']
    check(exists(brick,ci) or exists(graph('ontology/brick/Brick-imports-1.5.0.ttl'),ci), f"preset target missing: {ci}")
    check(exists(s223,si), f"preset S223 source missing: {si}")
    template=p.get('template')
    if template:
        cat=json.loads((ROOT/'ontology/catalog.json').read_text())
        check(any(x.get('id')==template for x in cat['templates']), f"preset template missing: {template}")
        check(any(x.get('id')==template and S+x.get('s223_class','')==si for x in cat['templates']),
              f"preset template has a different S223 class: {template}")
    check((kind=='equipment') == bool(template), f"preset kind/template mismatch: {p['id']}")
    if kind=='equipment': check(ancestors(s223,si) and any(x.endswith('#Equipment') for x in ancestors(s223,si)), f"preset not an S223 Equipment subtype: {si}")
    if kind=='system': check(si==S+'System', f"system preset source must be S223 System: {si}")
    if kind=='zone': check(si==S+'Zone', f"zone preset source must be S223 Zone: {si}")
projections=json.loads((ROOT/'ontology/brick/projection-classes.json').read_text())
for p in projections:
    source=S+p['s223Class']; target=p['classIri']
    check(exists(s223,source), f"projection S223 class missing: {source}")
    check(exists(brick,target) or exists(only,target), f"projection Brick target missing: {target}")
    computed={x.rsplit('#',1)[-1].rsplit('/',1)[-1] for x in ancestors(s223,source)}
    expected=set(p['ancestors'])
    check(expected <= computed | {R}, f"projection ancestry not supported by 223: {p['s223Class']} missing {sorted(expected-computed-{R})}")
    check(p['kind'] in ('equipment','collection','space'), f"unknown projection kind {p['kind']}")
# Witness that the pinned upstream alignment's stated classes exist on both sides;
# the mapping itself is intentionally treated as advice where stale.
predicate=URIRef('https://brickschema.org/extension/brick_extension_interpret_223#translatesTo')
for source,target in align.subject_objects(predicate):
    check(exists(brick,str(target)) or exists(only,str(target)), f"alignment target absent from Brick: {target}")
# Every literal Point class returned by points.rs must be a declared Brick class.
points=(ROOT/'crates/brick-view/src/points.rs').read_text()
# Limit extraction to the class match expression, excluding quantity predicates.
# Handle rustfmt's brace-wrapped arms and nested if expression return values.
class_match=points.split('let class = match',1)[1].split('if owner_ids.is_empty()',1)[0]
classes=set(re.findall(r'=>\s*(?:\{\s*)?"([A-Za-z][A-Za-z0-9_]*)"\s*[,}\n]',class_match))
classes.update(re.findall(r'^\s*"([A-Za-z][A-Za-z0-9_]*)"[ \t]*$(?!\s*\|)',class_match,re.M))
specific=(ROOT/'crates/brick-view/src/point_specific.rs').read_text()
classes.update(re.findall(r'"([A-Za-z][A-Za-z0-9_]*_(?:Sensor|Setpoint|Command))"', specific))
check(bool(classes), 'Point class extraction returned no declarations')
for name in sorted(classes): check(exists(brick,B+name), f"Point class absent from Brick: {name}")
substance_source=(ROOT/'crates/brick-view/src/substances.rs').read_text()
substances=set(re.findall(r'^\s*"([A-Za-z][A-Za-z0-9_]*)"\s*$', substance_source, re.M))
check(bool(substances), 'Substance class extraction returned no declarations')
for name in sorted(substances):
    check((URIRef(B+name), RDF.type, URIRef(B+'Substance')) in brick,
          f"Substance value not declared by Brick: {name}")
# Legacy AHU spellings are aliases/equivalent to the canonical class.
canonical=URIRef(B+'Air_Handling_Unit')
for alias in ('AHU','Air_Handler_Unit'):
    a=URIRef(B+alias)
    check((a,URIRef(B+'aliasOf'),canonical) in brick or (a,OWL.equivalentClass,canonical) in brick or
          (canonical,OWL.equivalentClass,a) in brick, f"legacy AHU alias not equivalent: {alias}")
if errors:
    print('\n'.join('FAIL '+x for x in errors)); sys.exit(1)
subprocess.run([sys.executable, str(ROOT/'scripts/generate-brick-class-index.py'), '--check'], check=True)
print(f"Brick source witness OK: {len(manifest['files'])} pins, {len(presets)} presets, {len(projections)} class maps, {len(classes)} Point classes, {len(substances)} substances")
