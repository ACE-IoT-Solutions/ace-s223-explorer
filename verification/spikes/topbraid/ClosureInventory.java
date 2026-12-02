import java.nio.file.*;
import org.apache.jena.rdf.model.*;
import org.apache.jena.riot.*;

/** Independent per-document inventory with exact RDF 1.1 Jena terms. */
public class ClosureInventory {
    public static void main(String[] args) throws Exception {
        Path out = Path.of(args[0]); Files.createDirectories(out);
        Model union = ModelFactory.createDefaultModel();
        for (int i = 1; i < args.length; i++) {
            Model document = ModelFactory.createDefaultModel();
            RDFDataMgr.read(document, args[i]);
            System.out.println(args[i] + " triples=" + document.size() + " overlap=" + union.intersection(document).size());
            try (var stream = Files.newOutputStream(out.resolve(Path.of(args[i]).getFileName() + ".nt"))) {
                RDFDataMgr.write(stream, document, Lang.NTRIPLES);
            }
            union.add(document);
        }
        System.out.println("closure=" + union.size());
    }
}
