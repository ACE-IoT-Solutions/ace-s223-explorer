import java.nio.file.*;
import org.apache.jena.rdf.model.*;
import org.apache.jena.riot.*;

/** Compare the complete production graph directly with pinned raw documents. */
public class ReferenceGraphComparison {
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        Model reference = ModelFactory.createDefaultModel();
        for (int i = 2; i < args.length; i++) RDFDataMgr.read(reference, args[i]);
        Model production = ModelFactory.createDefaultModel();
        RDFDataMgr.read(production, args[0]);
        boolean match = reference.isIsomorphicWith(production);
        String result = "{\"reference\":\"Jena direct raw pinned Turtle/RDFXML union\","
                + "\"comparison\":\"Complete graph isomorphism, RDF 1.1 term identity\","
                + "\"referenceTriples\":" + reference.size() + ",\"productionTriples\":" + production.size()
                + ",\"isomorphic\":" + match + ",\"elapsedSeconds\":"
                + ((System.nanoTime() - start) / 1e9) + "}\n";
        Files.writeString(Path.of(args[1]), result);
        System.out.print(result);
        if (!match) System.exit(1);
    }
}
