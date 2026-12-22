use super::{diag, BTreeMap, BTreeSet, Diagnostic};
use s223_rdf::{Graph, QueryResults, RdfTerm};
/// Actual directed air paths, including exposed mapsTo aliases; water links never qualify.
pub(crate) fn reaches(graph: &Graph, from: &str, target: &str) -> Result<bool, Vec<Diagnostic>> {
    let query = format!(
        r"PREFIX s223:<{}>
      SELECT DISTINCT ?from ?to WHERE {{
        ?from s223:hasConnectionPoint ?out.
        ?out a s223:OutletConnectionPoint; s223:hasMedium s223:Fluid-Air.
        ?to s223:hasConnectionPoint ?in.
        ?in a s223:InletConnectionPoint; s223:hasMedium s223:Fluid-Air.
        ?out (s223:mapsTo|^s223:mapsTo)* ?a.
        ?in (s223:mapsTo|^s223:mapsTo)* ?b.
        ?connection s223:connectsAt ?a,?b.
        FILTER(?a != ?b && ?from != ?to)
      }}",
        s223_rdf::S223_NS
    );
    let QueryResults::Solutions(rows) = graph
        .query(&query)
        .map_err(|e| vec![diag("AparAirflowQuery", e.to_string(), vec![])])?
    else {
        return Ok(false);
    };
    let mut edges = BTreeMap::<String, BTreeSet<String>>::new();
    for row in rows {
        let row = row.map_err(|e| vec![diag("AparAirflowQuery", e.to_string(), vec![])])?;
        if let (Some(RdfTerm::NamedNode(a)), Some(RdfTerm::NamedNode(b))) = (row.get(0), row.get(1))
        {
            edges
                .entry(a.as_str().into())
                .or_default()
                .insert(b.as_str().into());
        }
    }
    let fans = super::binding::candidates(graph, "?p a s223:Fan.")?;
    let mut pending = vec![from.to_owned()];
    let mut seen = BTreeSet::new();
    while let Some(current) = pending.pop() {
        if current == target {
            return Ok(true);
        }
        // A measurement belongs to the first downstream fan. Recirculating
        // return air cannot carry another branch's coil through a different fan.
        if fans.contains(&current) {
            continue;
        }
        if seen.insert(current.clone()) {
            pending.extend(edges.get(&current).into_iter().flatten().cloned());
        }
    }
    Ok(false)
}
