"""Read exact RDF terms for comparisons, avoiding RDFLib numeric-token coercion."""
import rdflib
from rdflib import Graph, Literal, XSD
from pyoxigraph import parse, RdfFormat

rdflib.NORMALIZE_LITERALS = False


def load_graph(path):
    """Preserve numeric lexical forms and unify only RDF 1.1 term equivalences."""
    format_ = RdfFormat.N_TRIPLES if path.suffix == ".nt" else RdfFormat.TURTLE
    parser = parse(input=path.read_bytes(), format=format_)
    triples = "\n".join(f"{quad} ." for quad in parser)
    parsed = Graph().parse(data=triples, format="nt")
    graph = Graph()
    for prefix, namespace in parser.prefixes.items():
        graph.bind(prefix, namespace, replace=True)
    for subject, predicate, value in parsed:
        if isinstance(value, Literal):
            if value.language:
                value = Literal(str(value), lang=value.language.lower(), normalize=False)
            elif value.datatype is None:
                value = Literal(str(value), datatype=XSD.string, normalize=False)
        graph.add((subject, predicate, value))
    return graph
