use oxigraph::io::{RdfFormat, RdfParser};
use oxrdf::{BlankNodeRef, Graph, LiteralRef, NamedNodeRef, NamedOrBlankNodeRef, Term, TermRef, Triple, TripleRef};
use shifty_engine::{CompiledShapes, FindingOptions, SessionData, SessionOptions};
use shifty_engine::profile;
use std::{collections::HashMap, fs::File, io::{Read, Write}};
use web_time::Instant;

const ARTIFACT: &str = "target/official-graph.bin";
const ARTIFACT_BYTES: &[u8] = include_bytes!("../../../../target/official-graph.bin");
const SOURCES: [(&str, &str, RdfFormat); 4] = [
    ("qudt", include_str!("../../../../ontology/imports/qudt-all-3.4.0.ttl"), RdfFormat::Turtle),
    ("shacl", include_str!("../../../../ontology/imports/shacl-2017.ttl"), RdfFormat::Turtle),
    ("vaem", include_str!("../../../../ontology/imports/vaem.rdf"), RdfFormat::RdfXml),
    ("skos", include_str!("../../../../ontology/imports/skos.rdf"), RdfFormat::RdfXml),
];
fn put_bytes(w: &mut impl Write, s: &str) { w.write_all(&(s.len() as u32).to_le_bytes()).unwrap(); w.write_all(s.as_bytes()).unwrap(); }
fn get_bytes<'a>(r: &mut &'a [u8]) -> Result<&'a str, String> {
    let mut n=[0;4]; r.read_exact(&mut n).map_err(|e|e.to_string())?;
    let len=u32::from_le_bytes(n) as usize;
    if r.len()<len {return Err("truncated artifact string".into())}
    let (value,rest)=r.split_at(len); *r=rest;
    std::str::from_utf8(value).map_err(|e|e.to_string())
}
fn get_u32(r: &mut &[u8]) -> Result<u32,String> {let mut n=[0;4];r.read_exact(&mut n).map_err(|e|e.to_string())?;Ok(u32::from_le_bytes(n))}

fn term_id(t: Term, ids: &mut HashMap<Term,u32>, terms: &mut Vec<Term>) -> u32 { if let Some(id)=ids.get(&t) { *id } else { let id=terms.len() as u32; terms.push(t.clone()); ids.insert(t,id); id } }
fn encode(loaded: &shifty_parse::Loaded) {
    let g=&loaded.graph;
    let mut ids=HashMap::new(); let mut terms=Vec::new(); let mut rows=Vec::new();
    for t in g.iter() {
        let s=match t.subject { oxrdf::NamedOrBlankNodeRef::NamedNode(n)=>Term::NamedNode(n.into_owned()), oxrdf::NamedOrBlankNodeRef::BlankNode(b)=>Term::BlankNode(b.into_owned()) };
        rows.push((term_id(s,&mut ids,&mut terms),term_id(Term::NamedNode(t.predicate.into_owned()),&mut ids,&mut terms),term_id(t.object.into_owned(),&mut ids,&mut terms)));
    }
    let mut w=File::create(ARTIFACT).unwrap(); w.write_all(b"S223G001").unwrap(); w.write_all(&(terms.len() as u32).to_le_bytes()).unwrap();
    for t in terms { match t { Term::NamedNode(n)=>{w.write_all(&[0]).unwrap();put_bytes(&mut w,n.as_str())}, Term::BlankNode(b)=>{w.write_all(&[1]).unwrap();put_bytes(&mut w,b.as_str())}, Term::Literal(l)=>{w.write_all(&[2]).unwrap();put_bytes(&mut w,l.value());put_bytes(&mut w,l.language().unwrap_or(""));put_bytes(&mut w,l.datatype().as_str())} } }
    w.write_all(&(rows.len() as u32).to_le_bytes()).unwrap(); for (s,p,o) in rows { for id in [s,p,o] { w.write_all(&id.to_le_bytes()).unwrap(); } }
    w.write_all(&(loaded.prefixes.len() as u32).to_le_bytes()).unwrap(); for (p,ns) in &loaded.prefixes {put_bytes(&mut w,p);put_bytes(&mut w,ns)}
    println!("artifact encoded: {} terms, {} triples, {} bytes", ids.len(),g.len(),std::fs::metadata(ARTIFACT).unwrap().len());
}
fn decode() -> Result<shifty_parse::Loaded,String> {
    let mut r=ARTIFACT_BYTES; let mut magic=[0;8];r.read_exact(&mut magic).map_err(|e|e.to_string())?;
    if &magic!=b"S223G001" {return Err("bad artifact magic".into())}
    let term_count=get_u32(&mut r)?;
    let mut terms:Vec<TermRef<'_>>=Vec::with_capacity(term_count as usize);
    for _ in 0..term_count {
        let mut tag=[0];r.read_exact(&mut tag).map_err(|e|e.to_string())?;
        terms.push(match tag[0] {
            0=>TermRef::NamedNode(NamedNodeRef::new_unchecked(get_bytes(&mut r)?)),
            1=>TermRef::BlankNode(BlankNodeRef::new_unchecked(get_bytes(&mut r)?)),
            2=>{
                let value=get_bytes(&mut r)?; let lang=get_bytes(&mut r)?; let datatype=get_bytes(&mut r)?;
                let lit=if !lang.is_empty() {LiteralRef::new_language_tagged_literal_unchecked(value,lang)}
                    else {LiteralRef::new_typed_literal(value,NamedNodeRef::new_unchecked(datatype))};
                TermRef::Literal(lit)
            }
            _=>return Err("invalid artifact term tag".into()),
        });
    }
    let row_count=get_u32(&mut r)?;let mut graph=Graph::new();
    for _ in 0..row_count {
        let s=get_u32(&mut r)? as usize;let p=get_u32(&mut r)? as usize;let o=get_u32(&mut r)? as usize;
        let subject=match *terms.get(s).ok_or("subject term ID out of bounds")? {
            TermRef::NamedNode(n)=>NamedOrBlankNodeRef::NamedNode(n),TermRef::BlankNode(b)=>NamedOrBlankNodeRef::BlankNode(b),_=>return Err("literal subject in artifact".into())
        };
        let predicate=match *terms.get(p).ok_or("predicate term ID out of bounds")? {TermRef::NamedNode(n)=>n,_=>return Err("non-IRI predicate in artifact".into())};
        let object=*terms.get(o).ok_or("object term ID out of bounds")?;
        graph.insert(TripleRef::new(subject,predicate,object));
    }
    let prefix_count=get_u32(&mut r)?;let mut prefixes=Vec::new();
    for _ in 0..prefix_count {prefixes.push((get_bytes(&mut r)?.to_owned(),get_bytes(&mut r)?.to_owned()));}
    if !r.is_empty(){return Err("trailing artifact bytes".into())}
    Ok(shifty_parse::Loaded{graph,prefixes,base:None})
}

fn parse() -> shifty_parse::Loaded {
    let mut loaded=shifty_parse::load_turtle(include_bytes!("../../../../ontology/223p.ttl"),None).unwrap();
    for (_,body,fmt) in SOURCES {for q in RdfParser::from_format(fmt).rename_blank_nodes().for_reader(body.as_bytes()){let q=q.unwrap();loaded.graph.insert(&Triple::new(q.subject,q.predicate,q.object));}}loaded
}
fn run(label:&str,g:shifty_parse::Loaded) { let count=g.graph.len(); profile::enable(); let t=Instant::now();let c=CompiledShapes::compile(g);println!("{label} compile {:?} rows={count}",t.elapsed());let c=c.unwrap();let t=Instant::now();let s=c.session(SessionData::Separate(Graph::new()),SessionOptions{inference:true,..SessionOptions::default()}).unwrap();println!("{label} empty inference {:?} inferred={}",t.elapsed(),s.inferred().len());let t=Instant::now();let _=s.report(&FindingOptions::default());println!("{label} empty report {:?}",t.elapsed());println!("{label} storage {:?}",profile::take().unwrap().storage());assert_eq!(count,141904);}
fn main(){ if std::env::args().any(|arg|arg=="--generate"){let t=Instant::now();let g=parse();println!("parse source {:?} rows={}",t.elapsed(),g.graph.len());encode(&g);return;}let t=Instant::now();let g=decode().unwrap();println!("borrowed decode {:?} rows={}",t.elapsed(),g.graph.len());run("artifact",g);let t=Instant::now();let g=parse();println!("Turtle load {:?} rows={}",t.elapsed(),g.graph.len());run("turtle",g); }

fn timed_path(label: &str, artifact: bool) -> Result<serde_json::Value, wasm_bindgen::JsValue> {
    profile::enable();
    let t=Instant::now();
    let loaded=if artifact {decode().map_err(|e|wasm_bindgen::JsValue::from_str(&e))?} else {parse()};
    let load_ms=t.elapsed().as_secs_f64()*1000.0;let rows=loaded.graph.len();
    let t=Instant::now();
    let compiled=CompiledShapes::compile(loaded).map_err(|e|wasm_bindgen::JsValue::from_str(&e.to_string()))?;
    let compile_ms=t.elapsed().as_secs_f64()*1000.0;
    let t=Instant::now();
    let session=compiled.session(SessionData::Separate(Graph::new()),SessionOptions{inference:true,..SessionOptions::default()}).map_err(|e|wasm_bindgen::JsValue::from_str(&e.to_string()))?;
    let session_ms=t.elapsed().as_secs_f64()*1000.0;
    let t=Instant::now();let report=session.report(&FindingOptions::default());
    let report_ms=t.elapsed().as_secs_f64()*1000.0;
    let storage=profile::take().map(|p|p.storage().clone()).unwrap_or_default();
    Ok(serde_json::json!({"path":label,"rows":rows,"loadMs":load_ms,"compileMs":compile_ms,"sessionMs":session_ms,"reportMs":report_ms,"reportConforms":report.conforms,"reportResults":report.results.len(),"sourceBuildUs":storage.source_encode_us,"sourceRows":storage.source_rows,"indexBytes":storage.index_bytes}))
}
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn benchmark_one(artifact: bool) -> Result<String, wasm_bindgen::JsValue> {
    let label=if artifact {"artifact"}else{"turtle"};
    serde_json::to_string(&timed_path(label,artifact)?).map_err(|e|wasm_bindgen::JsValue::from_str(&e.to_string()))
}
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn benchmark_paths() -> Result<String, wasm_bindgen::JsValue> {
    let baseline=timed_path("turtle",false)?;let artifact=timed_path("artifact",true)?;
    serde_json::to_string(&serde_json::json!({"baseline":baseline,"artifact":artifact})).map_err(|e|wasm_bindgen::JsValue::from_str(&e.to_string()))
}
