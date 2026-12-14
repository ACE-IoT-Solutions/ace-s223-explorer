"""Reproduce the old query-plan churn and check a separate blank-focus concern.
Uses an isolated copy of the pre-performance engine; never rewrites live sources.
"""
from pathlib import Path
import json,os,shutil,subprocess,tempfile,tomllib
ROOT=Path(__file__).resolve().parents[2]
OUT=Path(__file__).resolve().parent
scratch=Path(tempfile.mkdtemp(prefix='s223-perf-baseline-'))
shutil.copytree(ROOT/'vendor/shifty-engine',scratch/'engine',ignore=shutil.ignore_patterns('target','.git'))
original=subprocess.check_output(['git','show','HEAD:vendor/shifty-engine/src/report.rs'],cwd=ROOT)
(scratch/'engine/src/report.rs').write_bytes(original)
patch=tomllib.loads((ROOT/'Cargo.toml').read_text())['patch']['crates-io']
manifest='[package]\nname="s223-performance-baseline-probe"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nshifty-engine="=0.5.1"\nshifty-parse="=0.5.1"\nserde_json="1"\n[patch.crates-io]\n'
for name,entry in patch.items():
 path=scratch/'engine' if name=='shifty-engine' else ROOT/entry['path']
 manifest+=f'{name} = {{ path = {json.dumps(str(path))} }}\n'
(scratch/'Cargo.toml').write_text(manifest)
shutil.copyfile(ROOT/'Cargo.lock',scratch/'Cargo.lock')
(scratch/'src').mkdir()
(scratch/'src/main.rs').write_text(r'''
use shifty_engine::{CompiledShapes,SessionData,SessionOptions,FindingOptions};
fn main(){
 let shapes=shifty_parse::load_turtle(br#"@prefix sh:<http://www.w3.org/ns/shacl#>. @prefix ex:<urn:perf:>.
 ex:S a sh:NodeShape;sh:targetClass ex:Thing;sh:sparql[sh:select "PREFIX ex:<urn:perf:> SELECT $this ?value WHERE {$this ex:reading [ex:value ?value]. FILTER(?value < 0)}"]."#,None).unwrap();
 let compiled=CompiledShapes::compile(shapes).unwrap();let mut rows=vec![];
 for focus in ["<urn:perf:c>","_:c"]{
  let text=format!("@prefix ex:<urn:perf:>. ex:a a ex:Thing;ex:reading[ex:value -1].ex:b a ex:Thing;ex:reading[ex:value 2].{focus} a ex:Thing;ex:reading[ex:value -3].");
  let data=shifty_parse::load_turtle(text.as_bytes(),None).unwrap();shifty_engine::profile::enable();
  let session=compiled.session(SessionData::Separate(data.graph),SessionOptions::default()).unwrap();
  let report=session.report(&FindingOptions::default());let profile=shifty_engine::profile::take().unwrap();
  rows.push(serde_json::json!({"thirdFocus":focus,"findings":report.results.len(),"queryRecords":profile.records().len(),"focuses":report.results.iter().map(|r|r.focus.to_string()).collect::<Vec<_>>()}));
 }
 println!("{}",serde_json::to_string_pretty(&rows).unwrap());
}
''')
env={**os.environ,'RUSTUP_TOOLCHAIN':'1.85.0','RUSTC':'/Users/acedrew/.rustup/toolchains/1.85.0-aarch64-apple-darwin/bin/rustc','RUSTDOC':'/Users/acedrew/.rustup/toolchains/1.85.0-aarch64-apple-darwin/bin/rustdoc','CARGO_TARGET_DIR':str(ROOT/'target')}
result=subprocess.check_output(['cargo','run','--release','--offline','--manifest-path',str(scratch/'Cargo.toml')],env=env,text=True)
(OUT/'isolated-baseline-probe.json').write_text(result)
print(result)
