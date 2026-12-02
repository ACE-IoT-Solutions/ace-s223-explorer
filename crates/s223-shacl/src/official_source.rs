use oxrdf::{BlankNode, Graph, Literal, NamedNode, NamedOrBlankNodeRef, Term, TripleRef};
use shifty_parse::Loaded;

const ARTIFACT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/official-source.bin"));

pub(crate) fn load() -> Result<Loaded, String> {
    decode(ARTIFACT)
}

fn decode(mut input: &[u8]) -> Result<Loaded, String> {
    if take(&mut input, 8)? != b"S223G002" {
        return Err("official source artifact has an invalid header".into());
    }
    let term_count = read_u32(&mut input)? as usize;
    if term_count > input.len() {
        return Err("official source artifact term count is invalid".into());
    }
    let mut terms = Vec::with_capacity(term_count);
    for _ in 0..term_count {
        let tag = take(&mut input, 1)?[0];
        let term = match tag {
            0 => Term::NamedNode(NamedNode::new(read_string(&mut input)?).map_err(err)?),
            1 => Term::BlankNode(BlankNode::new(read_string(&mut input)?).map_err(err)?),
            2 => {
                let kind = take(&mut input, 1)?[0];
                let value = read_string(&mut input)?;
                let literal = match kind {
                    0 => Literal::new_language_tagged_literal(value, read_string(&mut input)?)
                        .map_err(err)?,
                    1 => Literal::new_typed_literal(
                        value,
                        NamedNode::new(read_string(&mut input)?).map_err(err)?,
                    ),
                    _ => return Err("official source artifact literal kind is invalid".into()),
                };
                Term::Literal(literal)
            }
            _ => return Err("official source artifact term kind is invalid".into()),
        };
        terms.push(term);
    }

    let row_count = read_u32(&mut input)? as usize;
    if row_count > input.len() / 12 {
        return Err("official source artifact row count is invalid".into());
    }
    let mut triples = Vec::with_capacity(row_count);
    for _ in 0..row_count {
        let subject = get_term(&terms, read_u32(&mut input)?)?;
        let predicate = get_term(&terms, read_u32(&mut input)?)?;
        let object = get_term(&terms, read_u32(&mut input)?)?;
        let subject = match subject {
            Term::NamedNode(node) => NamedOrBlankNodeRef::NamedNode(node.as_ref()),
            Term::BlankNode(node) => NamedOrBlankNodeRef::BlankNode(node.as_ref()),
            Term::Literal(_) => return Err("official source artifact has a literal subject".into()),
        };
        let Term::NamedNode(predicate) = predicate else {
            return Err("official source artifact has a non-IRI predicate".into());
        };
        triples.push(TripleRef::new(subject, predicate.as_ref(), object.as_ref()));
    }

    let prefix_count = read_u32(&mut input)? as usize;
    if prefix_count > input.len() / 8 {
        return Err("official source artifact prefix count is invalid".into());
    }
    let mut prefixes = Vec::with_capacity(prefix_count);
    for _ in 0..prefix_count {
        prefixes.push((read_string(&mut input)?, read_string(&mut input)?));
    }
    let base = match take(&mut input, 1)?[0] {
        0 => None,
        1 => Some(read_string(&mut input)?),
        _ => return Err("official source artifact base marker is invalid".into()),
    };
    if !input.is_empty() {
        return Err("official source artifact has trailing bytes".into());
    }

    let graph = Graph::from_triples_bulk(triples);
    if graph.len() != row_count {
        return Err("official source artifact contains duplicate triples".into());
    }
    Ok(Loaded {
        graph,
        prefixes,
        base,
    })
}

fn get_term(terms: &[Term], id: u32) -> Result<&Term, String> {
    terms
        .get(id as usize)
        .ok_or_else(|| "official source artifact term ID is out of bounds".into())
}

fn read_u32(input: &mut &[u8]) -> Result<u32, String> {
    Ok(u32::from_le_bytes(take(input, 4)?.try_into().map_err(
        |_| "truncated official source artifact integer",
    )?))
}

fn read_string(input: &mut &[u8]) -> Result<String, String> {
    let len = read_u32(input)? as usize;
    String::from_utf8(take(input, len)?.to_vec()).map_err(err)
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], String> {
    if input.len() < len {
        return Err("truncated official source artifact".into());
    }
    let (value, rest) = input.split_at(len);
    *input = rest;
    Ok(value)
}

fn err(error: impl std::fmt::Display) -> String {
    format!("invalid official source artifact term: {error}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxrdf::{NamedNodeRef, TermRef};

    #[test]
    fn decoder_preserves_distinct_numeric_lexical_forms() {
        let graph = decode(&numeric_terms_artifact()).unwrap().graph;
        assert_eq!(graph.len(), 2);
        let values = graph
            .objects_for_subject_predicate(
                NamedNodeRef::new_unchecked("urn:source"),
                NamedNodeRef::new_unchecked("urn:value"),
            )
            .map(|term| match term {
                TermRef::Literal(literal) => literal.value().to_owned(),
                _ => panic!("numeric source value is not a literal"),
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(values, ["01", "1"].into_iter().map(str::to_owned).collect());
    }

    #[test]
    fn decoder_rejects_truncated_artifacts() {
        assert!(decode(b"S223G002").is_err());
    }

    fn numeric_terms_artifact() -> Vec<u8> {
        let mut bytes = b"S223G002".to_vec();
        put_u32(&mut bytes, 4);
        bytes.push(0);
        put_string(&mut bytes, "urn:source");
        bytes.push(0);
        put_string(&mut bytes, "urn:value");
        for lexical in ["01", "1"] {
            bytes.extend_from_slice(&[2, 1]);
            put_string(&mut bytes, lexical);
            put_string(&mut bytes, "http://www.w3.org/2001/XMLSchema#integer");
        }
        put_u32(&mut bytes, 2);
        for object in [2u32, 3u32] {
            for id in [0u32, 1u32, object] {
                bytes.extend_from_slice(&id.to_le_bytes());
            }
        }
        put_u32(&mut bytes, 0);
        bytes.push(0);
        bytes
    }

    fn put_string(out: &mut Vec<u8>, value: &str) {
        put_u32(out, value.len() as u32);
        out.extend_from_slice(value.as_bytes());
    }

    fn put_u32(out: &mut Vec<u8>, value: u32) {
        out.extend_from_slice(&value.to_le_bytes());
    }
}
