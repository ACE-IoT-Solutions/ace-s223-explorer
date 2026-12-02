use oxigraph::io::{RdfFormat, RdfParser};
use oxrdf::graph::{CanonicalizationAlgorithm, CanonicalizationHashAlgorithm};
use oxrdf::{BlankNode, Graph, NamedOrBlankNode, Term, Triple};
use sha2::{Digest, Sha256};
use shifty_parse::Loaded;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

const SOURCES: [(&str, &str, &str, Option<usize>); 5] = [
    (
        "ontology/223p.ttl",
        "08f80bd6e15052f28cdfd354bdf46ff96e5e1afdba36a4dbed5186fc1ea51c41",
        "turtle",
        None,
    ),
    (
        "ontology/imports/qudt-all-3.4.0.ttl",
        "fc7ab1041a382e18fccdda7a99bd2c2a5a3d27e2aaa407561d68c3cf089b562c",
        "turtle",
        Some(131169),
    ),
    (
        "ontology/imports/shacl-2017.ttl",
        "0e5d8aea0eab98a072d4a02faaee1ee914ec99eab2ca473429726faed4a13f69",
        "turtle",
        Some(1128),
    ),
    (
        "ontology/imports/vaem.rdf",
        "b2f19510a089aeee23b7773b7f619fe06f05e6e4185f250a0829df1d8d9cf62c",
        "rdfxml",
        Some(564),
    ),
    (
        "ontology/imports/skos.rdf",
        "e79633b8d0564816cee8a99f5c9acf9a0e6fc7257c7209acd684ecad53a89dd6",
        "rdfxml",
        Some(252),
    ),
];

fn main() {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let root = root.canonicalize().expect("workspace root");
    for (relative, expected, _, _) in SOURCES {
        let path = root.join(relative);
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = fs::read(&path).expect("read pinned RDF source");
        let actual = format!("{:x}", Sha256::digest(&bytes));
        assert_eq!(actual, expected, "pinned RDF hash changed: {relative}");
    }

    let primary = fs::read(root.join(SOURCES[0].0)).expect("read primary ontology");
    let mut loaded = shifty_parse::load_turtle(&primary, None).expect("parse primary ontology");
    loaded.prefixes.sort_unstable();
    let mut triples = scoped_triples(&parse_source_graph(&primary, RdfFormat::Turtle), 0);
    for (document_index, (relative, _, format, expected_count)) in
        SOURCES.iter().skip(1).enumerate()
    {
        let content = fs::read(root.join(relative)).expect("read imported RDF source");
        let format = match *format {
            "turtle" => RdfFormat::Turtle,
            "rdfxml" => RdfFormat::RdfXml,
            _ => unreachable!(),
        };
        let imported = parse_source_graph(&content, format);
        assert_eq!(
            imported.len(),
            expected_count.unwrap(),
            "import graph count changed: {relative}"
        );
        triples.extend(scoped_triples(&imported, document_index + 1));
    }
    triples.sort_unstable_by_key(ToString::to_string);
    loaded.graph = Graph::from_triples_bulk(triples.iter().map(Triple::as_ref));
    assert_eq!(loaded.graph.len(), 141_904, "pinned source closure changed");

    let artifact = encode(&loaded);
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("official-source.bin");
    fs::write(out, artifact).expect("write compiled source artifact");
}

fn parse_source_graph(content: &[u8], format: RdfFormat) -> Graph {
    let quads = RdfParser::from_format(format)
        .for_reader(content)
        .collect::<Result<Vec<_>, _>>()
        .expect("parse pinned RDF source");
    let triples = quads
        .into_iter()
        .map(|quad| {
            assert!(
                quad.graph_name.is_default_graph(),
                "pinned RDF source contains a named graph"
            );
            Triple::new(quad.subject, quad.predicate, quad.object)
        })
        .collect::<Vec<_>>();
    let mut graph = Graph::from_triples_bulk(triples.iter().map(Triple::as_ref));
    graph.canonicalize(CanonicalizationAlgorithm::Rdfc10 {
        hash_algorithm: CanonicalizationHashAlgorithm::Sha256,
    });
    graph
}

fn scoped_triples(graph: &Graph, document_index: usize) -> Vec<Triple> {
    let mut blank_nodes = HashMap::new();
    graph
        .iter()
        .map(|triple| {
            let subject = stable_blank_node(
                triple.subject.into_owned(),
                document_index,
                &mut blank_nodes,
            );
            let object = stable_term(triple.object.into_owned(), document_index, &mut blank_nodes);
            Triple::new(subject, triple.predicate.into_owned(), object)
        })
        .collect()
}

fn encode(loaded: &Loaded) -> Vec<u8> {
    let mut ids = HashMap::<Term, u32>::new();
    let mut terms = Vec::<Term>::new();
    let mut rows = Vec::<[u32; 3]>::with_capacity(loaded.graph.len());
    let mut triples = loaded
        .graph
        .iter()
        .map(|triple| {
            Triple::new(
                triple.subject.into_owned(),
                triple.predicate.into_owned(),
                triple.object.into_owned(),
            )
        })
        .collect::<Vec<_>>();
    triples.sort_unstable_by_key(ToString::to_string);
    for triple in triples {
        let subject: Term = triple.subject.into();
        let predicate = Term::NamedNode(triple.predicate);
        let object = triple.object;
        rows.push([
            intern(subject, &mut ids, &mut terms),
            intern(predicate, &mut ids, &mut terms),
            intern(object, &mut ids, &mut terms),
        ]);
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"S223G002");
    put_u32(&mut out, terms.len());
    for term in terms {
        match term {
            Term::NamedNode(node) => {
                out.push(0);
                put_str(&mut out, node.as_str());
            }
            Term::BlankNode(node) => {
                out.push(1);
                put_str(&mut out, node.as_str());
            }
            Term::Literal(literal) => {
                out.push(2);
                if let Some(language) = literal.language() {
                    out.push(0);
                    put_str(&mut out, literal.value());
                    put_str(&mut out, language);
                } else {
                    out.push(1);
                    put_str(&mut out, literal.value());
                    put_str(&mut out, literal.datatype().as_str());
                }
            }
        }
    }
    put_u32(&mut out, rows.len());
    for row in rows {
        for id in row {
            out.extend_from_slice(&id.to_le_bytes());
        }
    }
    put_u32(&mut out, loaded.prefixes.len());
    for (prefix, iri) in &loaded.prefixes {
        put_str(&mut out, prefix);
        put_str(&mut out, iri);
    }
    match &loaded.base {
        Some(base) => {
            out.push(1);
            put_str(&mut out, base);
        }
        None => out.push(0),
    }
    out
}

fn intern(term: Term, ids: &mut HashMap<Term, u32>, terms: &mut Vec<Term>) -> u32 {
    if let Some(id) = ids.get(&term) {
        return *id;
    }
    let id = u32::try_from(terms.len()).expect("source term dictionary exceeds u32");
    terms.push(term.clone());
    ids.insert(term, id);
    id
}

fn stable_blank_node(
    node: NamedOrBlankNode,
    document_index: usize,
    blank_nodes: &mut HashMap<BlankNode, BlankNode>,
) -> NamedOrBlankNode {
    match node {
        NamedOrBlankNode::NamedNode(node) => NamedOrBlankNode::NamedNode(node),
        NamedOrBlankNode::BlankNode(node) => {
            NamedOrBlankNode::BlankNode(stable_blank(node, document_index, blank_nodes))
        }
    }
}

fn stable_term(
    term: Term,
    document_index: usize,
    blank_nodes: &mut HashMap<BlankNode, BlankNode>,
) -> Term {
    match term {
        Term::BlankNode(node) => Term::BlankNode(stable_blank(node, document_index, blank_nodes)),
        other => other,
    }
}

fn stable_blank(
    node: BlankNode,
    document_index: usize,
    blank_nodes: &mut HashMap<BlankNode, BlankNode>,
) -> BlankNode {
    if let Some(stable) = blank_nodes.get(&node) {
        return stable.clone();
    }
    let stable = BlankNode::new(format!("source{document_index}{}", node.as_str()))
        .expect("valid stable blank node");
    blank_nodes.insert(node, stable.clone());
    stable
}

fn put_u32(out: &mut Vec<u8>, value: usize) {
    out.extend_from_slice(
        &u32::try_from(value)
            .expect("source artifact exceeds u32")
            .to_le_bytes(),
    );
}

fn put_str(out: &mut Vec<u8>, value: &str) {
    put_u32(out, value.len());
    out.write_all(value.as_bytes()).unwrap();
}
