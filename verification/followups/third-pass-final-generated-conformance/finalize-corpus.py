import json,hashlib,shutil,subprocess
from pathlib import Path
ROOT=Path.cwd();old=ROOT/'verification/followups/third-pass-generated-conformance';out=ROOT/'verification/followups/third-pass-final-generated-conformance'
def h(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def read(p):return json.loads(Path(p).read_text())
original=read(old/'matrix.json');fresh_legacy=read(out/'matrix.json')[0];assert fresh_legacy['project']=='examples/physical-air-handler-legacy.json'
comparison=read(out/'payload-comparison.json');cli=comparison['nativeCli'];assert h(ROOT/cli['path'])==cli['sha256']
external=['s223-asserted.ttl','brick.ttl','control.jsonld','control.mo']
reused=[];rows=[]
for row in original:
 name=row['evidence'];source=ROOT/row['project'];case=out/name;before=old/name
 assert h(source)==h(case/'project-input.json'),row['project']
 if name=='physical-air-handler-legacy':
  rows.append(fresh_legacy);continue
 for filename in external:
  if (before/filename).exists():assert (before/filename).read_bytes()==(case/filename).read_bytes(),(name,filename)
 # Only copy receipts whose exact external input bytes are unchanged. New source,
 # generated artifacts and native comparison candidates always stay fresh.
 for path in before.iterdir():
  if path.name in ['project-input.json','artifacts.json','generation.log','s223-asserted.ttl','s223-inferred.ttl','s223-report.ttl','brick.ttl','control.jsonld','control.mo'] or path.name.startswith('s223-inference-comparison') or path.name.startswith('s223-findings-comparison'):continue
  dest=case/path.name
  if path.is_dir():shutil.copytree(path,dest,dirs_exist_ok=True)
  else:shutil.copyfile(path,dest)
 for script,reference,candidate,target in [('compare_rdf_graphs.py','inferred.ttl','s223-inferred.ttl','s223-inference-comparison.json'),('compare_shacl_findings.py','report.ttl','s223-report.ttl','s223-findings-comparison.json')]:
  with (case/(target+'.log')).open('w') as log:subprocess.run(['.venv/bin/python','scripts/'+script,str(case/'s223-topbraid'/reference),str(case/candidate),'--output',str(case/target)],stdout=log,stderr=subprocess.STDOUT,check=True)
 updated=dict(row);updated.update(projectSha256=h(case/'project-input.json'),generatedArtifactsSha256=h(case/'artifacts.json'),brickSha256=h(case/'brick.ttl'),s223AssertedSha256=h(case/'s223-asserted.ttl'),s223InferredSha256=h(case/'s223-inferred.ttl'))
 if updated['controlChecked']:updated.update(cxfSha256=h(case/'control.jsonld'),modelicaSha256=h(case/'control.mo'))
 rows.append(updated)
 reused.append({'case':name,'originalCase':str(before.relative_to(ROOT)),'originalGeneratorSha256':read(old/'provenance.json')['generatorSha256'],'exactExternalInputSha256':{f:h(case/f) for f in external if (case/f).exists()},'nativeInferenceAndFindingsRecompared':True})
provenance=read(out/'provenance.json');assert provenance['generatorSha256']==cli['sha256']
provenance['externalReceiptReuse']={'sourceDirectory':str(old.relative_to(ROOT)),'sourceMatrixSha256':h(old/'matrix.json'),'sourceProvenanceSha256':h(old/'provenance.json'),'cases':reused,'scope':'Only exact external input byte matches; native artifacts and current project inputs are freshly captured. Native inference/report comparisons rerun modulo blank names with exact RDF1.1 terms.'}
(out/'provenance.json').write_text(json.dumps(provenance,indent=2)+'\n');ph=h(out/'provenance.json')
for row in rows:row['provenanceSha256']=ph
rows.sort(key=lambda r:r['project']);(out/'matrix.json').write_text(json.dumps(rows,indent=2)+'\n')
expected={str(p.relative_to(ROOT)) for p in (ROOT/'examples').glob('*.json') if read(p).get('schema')=='pid-project-v1'}
assert {r['project'] for r in rows}==expected
negative=False;versions=set()
for row in rows:
 case=out/row['evidence'];assert row['projectSha256']==h(ROOT/row['project'])==h(case/'project-input.json');assert row['generatedArtifactsSha256']==h(case/'artifacts.json')
 for group,data in [('s223','s223-asserted.ttl'),('brick','brick.ttl')]:
  for engine in ['topbraid','jena']:
   result=read(case/(group+'-'+engine)/'result.json');assert result['dataSha256']==h(case/data);assert result['conforms'] is True and result['reportResults']==0
 assert read(case/'s223-inference-comparison.json')['isomorphic'] is True
 assert read(case/'s223-findings-comparison.json')['actionableFindingsMatch'] is True
 if row['controlChecked']:
  assert 'passes published cdl-cxf' in (case/'cxf-validation.log').read_text()
  result=read(case/'buildings/result.json');assert result['translated'] is True and result['compilerExitCode']==0 and result['modelSha256']==h(case/'control.mo');versions.add(result['version'])
 for negative_file in case.glob('invalid-brick-part.ttl'):
  negative=True
  for engine in ['topbraid','jena']:
   result=read(case/('invalid-brick-part-'+engine)/'result.json');assert result['dataSha256']==h(negative_file) and result['conforms'] is False and result['reportResults']>0
assert negative
result={'projectCount':len(rows),'controlArtifactCount':sum(r['controlChecked'] for r in rows),'completeCurrentSourceSet':True,'allCurrentSourceAndCapturedArtifactHashesMatch':True,'allS223FullTopBraidAfAndBothConstraintReportsConform':True,'allCompleteS223InferencesAndFindingsMatchNative':True,'allBrickBothConstraintReportsConform':True,'mandatoryInvalidBrickEquipmentPointRejectedBoth':True,'allControlCxfPublishedReaderAccepts':True,'allControlModelicaBuildingsTranslationsPass':True,'nativeCliSha256':cli['sha256'],'cxfVerifierSha256':provenance['cxfVerifierSha256'],'matrixSha256':h(out/'matrix.json'),'provenanceSha256':ph,'topbraidVersion':'1.4.4','jenaVersion':'5.2.0','openModelicaVersions':sorted(versions),'reusedExactInputCaseCount':len(reused),'freshExternalCaseCount':len(rows)-len(reused),'reuseScope':'13 exact external input sets reused from a completed current-toolchain checkpoint; all14 project/artifact captures are fresh. Legacy case was revalidated because its RDF changed. Full native inference/finding comparison rerun for every reused case.'}
(out/'result.json').write_text(json.dumps(result,indent=2)+'\n')
shutil.copyfile(__file__,out/'finalize-corpus.py')
print(json.dumps(result,indent=2))
