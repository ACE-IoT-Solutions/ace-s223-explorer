#!/usr/bin/env python3
"""Bind current native captures to unchanged independently validated payloads."""
import argparse,copy,hashlib,json,shutil,subprocess
from pathlib import Path
import rdflib
from rdflib.compare import to_canonical_graph
ROOT=Path(__file__).resolve().parents[1]
rdflib.NORMALIZE_LITERALS=False
S=rdflib.Namespace('http://data.ashrae.org/standard223#')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def ordered(value,key=''):
 if isinstance(value,str) and key in ['turtle','assertedTurtle','inferredTurtle','reportTurtle','modelTurtle']:
  return sorted(tuple(t.n3() for t in triple) for triple in to_canonical_graph(rdflib.Graph().parse(data=value,format='turtle')))
 if isinstance(value,list):return [ordered(x) for x in value]
 if isinstance(value,dict):return {k:ordered(v,k) for k,v in value.items()}
 return value

def main():
 p=argparse.ArgumentParser();p.add_argument('--base',type=Path,required=True);p.add_argument('--output',type=Path,required=True);p.add_argument('--cli',type=Path,required=True);args=p.parse_args()
 base=args.base.resolve();out=args.output.resolve();assert not out.exists(),'Keep each completed capture immutable; select a new output directory.'
 previous=json.loads((base/'result.json').read_text());assert previous['status']=='pass';assert sha(base/'matrix.json')==previous['matrixSha256']
 shutil.copytree(base,out);cli=out/'generator-cli';shutil.copy2(args.cli.resolve(strict=True),cli)
 matrix=json.loads((out/'matrix.json').read_text());proof=[]
 for row in matrix:
  stem=Path(row['project']).stem;case=out/stem/row['evidence'];source=case/'project-input.json';assert sha(source)==row['projectSha256']==sha(ROOT/row['project'])
  artifact=case/'artifacts.json';assert sha(artifact)==row['generatedArtifactsSha256'];old=json.loads(artifact.read_text())
  run=subprocess.run([str(cli),'generate-project',str(source)],cwd=ROOT,capture_output=True,text=True,check=True);new=json.loads(run.stdout)
  comparison=copy.deepcopy(new);graph=rdflib.Graph().parse(data=new['semantic']['modelTurtle'],format='turtle');tags=[]
  for binding in comparison['scene']['bindings']:
   actual=binding.pop('operatingStatus',None);expected=(rdflib.URIRef(binding['propertyId']),S.hasAspect,S['Aspect-OperatingStatus']) in graph
   assert actual==(True if expected else None),(row['project'],binding['propertyId'],actual,expected)
   if actual:tags.append(binding['propertyId'])
  assert ordered(comparison)==ordered(old),(row['project'],'A field other than verified operating-status metadata changed')
  shutil.copy2(artifact,case/'externally-validated-artifacts.json');artifact.write_text(run.stdout)
  old_sha=row['generatedArtifactsSha256'];row['generatedArtifactsSha256']=sha(artifact);row['externalValidatedArtifactSha256']=old_sha
  proof.append({'project':row['project'],'sourceSha256':row['projectSha256'],'externalValidatedArtifactSha256':old_sha,'currentArtifactSha256':sha(artifact),'allOtherFieldsEqual':True,'operatingStatusProperties':tags})
 (out/'matrix.json').write_text(json.dumps(matrix,indent=2)+'\n');(out/'scene-metadata-rebinding.json').write_text(json.dumps(proof,indent=2)+'\n')
 result={**previous,'cliSha256':sha(cli),'matrixSha256':sha(out/'matrix.json'),'externalBase':str(base.relative_to(ROOT)),'externalBaseResultSha256':sha(base/'result.json'),'sceneMetadataProofSha256':sha(out/'scene-metadata-rebinding.json'),'scope':'Current full artifacts; only actual RDF-derived operatingStatus display metadata added. All other fields equal, RDF compared as exact RDF1.1 terms modulo blank-node identity. Original independent S223/Brick/CXF/Modelica receipts and inputs retained unchanged; no new external execution claimed for unchanged payloads.'}
 (out/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(f'{len(matrix)} current captures bind to unchanged independent payloads; operating-status flags match actual RDF.')
if __name__=='__main__':main()
