use oxrdf::{Graph, Triple};
use oxrdfio::{RdfFormat, RdfParser};
use std::collections::HashSet;
use std::time::{Duration, Instant};

fn main() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../ontology/");
    let files = [
        ("223p.ttl", RdfFormat::Turtle),
        ("imports/qudt-all-3.4.0.ttl", RdfFormat::Turtle),
        ("imports/shacl-2017.ttl", RdfFormat::Turtle),
        ("imports/vaem.rdf", RdfFormat::RdfXml),
        ("imports/skos.rdf", RdfFormat::RdfXml),
    ];
    let mut triples = Vec::<Triple>::new();
    for (file, format) in files {
        let path = format!("{root}{file}");
        let content = std::fs::read(&path).unwrap();
        let parsed = RdfParser::from_format(format)
            .rename_blank_nodes()
            .for_reader(content.as_slice())
            .map(|quad| {
                let quad = quad.unwrap();
                assert!(quad.graph_name.is_default_graph());
                Triple::new(quad.subject, quad.predicate, quad.object)
            });
        triples.extend(parsed);
    }
    println!("parsed {} source triples", triples.len());
    let refs = triples.iter().map(Triple::as_ref).collect::<Vec<_>>();
    let expected = triples.iter().cloned().collect::<HashSet<_>>();
    let mut incremental = Vec::new();
    let mut bulk = Vec::new();
    let rounds = 9;
    for round in 0..rounds {
        if round % 2 == 0 {
            let start = Instant::now();
            let mut graph = Graph::new();
            for triple in &triples { graph.insert(triple.as_ref()); }
            incremental.push(start.elapsed());
            assert_eq!(graph.iter().map(|t| t.into_owned()).collect::<HashSet<_>>(), expected);

            let start = Instant::now();
            let graph = Graph::from_iter(refs.iter().copied());
            bulk.push(start.elapsed());
            assert_eq!(graph.iter().map(|t| t.into_owned()).collect::<HashSet<_>>(), expected);
        } else {
            let start = Instant::now();
            let graph = Graph::from_iter(refs.iter().copied());
            bulk.push(start.elapsed());
            assert_eq!(graph.iter().map(|t| t.into_owned()).collect::<HashSet<_>>(), expected);

            let start = Instant::now();
            let mut graph = Graph::new();
            for triple in &triples { graph.insert(triple.as_ref()); }
            incremental.push(start.elapsed());
            assert_eq!(graph.iter().map(|t| t.into_owned()).collect::<HashSet<_>>(), expected);
        }
    }
    println!("incremental {:?}; bulk {:?}; unique graph {}", median(incremental), median(bulk), expected.len());
}
fn median(mut times: Vec<Duration>) -> Duration {
    times.sort_unstable();
    times[times.len()/2]
}
