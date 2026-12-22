//! Operation-local query snapshots; mutation invalidates every retained result.
use super::{op, QueryResults, QuerySolutionIter, QueryTripleIter, RdfError, RdfTerm, RefCell};
use oxigraph::model::Triple;
use oxigraph::sparql::{QuerySolution, Variable};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone)]
enum Snapshot {
    Boolean(bool),
    Solutions(Arc<[Variable]>, Vec<Vec<Option<RdfTerm>>>),
    Triples(Vec<Triple>),
}
impl Snapshot {
    fn result(&self) -> QueryResults<'static> {
        match self {
            Self::Boolean(v) => QueryResults::Boolean(*v),
            Self::Solutions(vars, rows) => QueryResults::Solutions(QuerySolutionIter::new(
                vars.clone(),
                rows.iter()
                    .map(|row| Ok(QuerySolution::from((vars.clone(), row.clone()))))
                    .collect::<Vec<_>>(),
            )),
            Self::Triples(rows) => QueryResults::Graph(QueryTripleIter::new(
                rows.iter().cloned().map(Ok).collect::<Vec<_>>().into_iter(),
            )),
        }
    }
}
#[derive(Clone, Default)]
pub(super) struct Cache {
    revision: u64,
    entries: BTreeMap<String, Snapshot>,
}
impl Cache {
    pub(super) fn get(&mut self, revision: u64, query: &str) -> Option<QueryResults<'static>> {
        if revision != self.revision {
            self.entries.clear();
            self.revision = revision;
        }
        self.entries.get(query).map(Snapshot::result)
    }
}
pub(super) fn retain(
    cache: &RefCell<Option<Cache>>,
    revision: u64,
    query: &str,
    output: QueryResults<'static>,
) -> Result<QueryResults<'static>, RdfError> {
    let mut cache = cache.try_borrow_mut().map_err(op)?;
    let Some(cache) = cache.as_mut() else {
        return Ok(output);
    };
    let snapshot = match output {
        QueryResults::Boolean(v) => Snapshot::Boolean(v),
        QueryResults::Solutions(rows) => {
            let vars: Arc<[Variable]> = Arc::from(rows.variables());
            let count = vars.len();
            let rows = rows
                .map(|row| row.map(|row| (0..count).map(|i| row.get(i).cloned()).collect()))
                .collect::<Result<Vec<_>, _>>()
                .map_err(op)?;
            Snapshot::Solutions(vars, rows)
        }
        QueryResults::Graph(rows) => {
            Snapshot::Triples(rows.collect::<Result<Vec<_>, _>>().map_err(op)?)
        }
    };
    if cache.revision != revision {
        cache.entries.clear();
        cache.revision = revision;
    }
    if cache.entries.len() >= 128 {
        cache.entries.clear();
    }
    let output = snapshot.result();
    cache.entries.insert(query.into(), snapshot);
    Ok(output)
}
