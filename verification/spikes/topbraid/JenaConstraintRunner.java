import java.nio.file.*;
import java.util.*;
import org.apache.jena.graph.Node;
import org.apache.jena.rdf.model.*;
import org.apache.jena.riot.*;
import org.apache.jena.shacl.*;
import org.apache.jena.vocabulary.*;

/** A second constraint validator. AF closure is an explicit, separately pinned input. */
public class JenaConstraintRunner {
    public static void main(String[] args) throws Exception {
        if (args.length != 4) throw new IllegalArgumentException("ASSERTED INFERRED OUTPUT PROFILE");
        long started = System.nanoTime();
        Path output = Path.of(args[2]);
        Files.createDirectories(output);
        Model ontology = ModelFactory.createDefaultModel();
        List<String> sources = args[3].equals("brick")
                ? List.of("ontology/brick/Brick-imports-1.5.0.ttl")
                : List.of("ontology/223p.ttl", "ontology/imports/qudt-all-3.4.0.ttl",
                          "ontology/imports/shacl-2017.ttl", "ontology/imports/vaem.rdf", "ontology/imports/skos.rdf");
        for (String source : sources) RDFDataMgr.read(ontology, source);
        Model model = ModelFactory.createDefaultModel();
        RDFDataMgr.read(model, args[0]);
        Model inferred = ModelFactory.createDefaultModel();
        RDFDataMgr.read(inferred, args[1]);
        Model complete = ModelFactory.createDefaultModel().add(model).add(inferred);
        Set<Node> focus = new HashSet<>();
        complete.listStatements().forEachRemaining(st -> {
            focus.add(st.getSubject().asNode());
            focus.add(st.getObject().asNode());
        });
        Model data = ModelFactory.createDefaultModel().add(ontology).add(complete);
        // Jena's implicit-class target scheduler requires a SHACL instance of
        // rdfs:Class. Brick declares its class-shapes as owl:Class. Supply the
        // standard OWL metaclass axiom to target scheduling only; constraint
        // triples and the readable validation data remain exactly unchanged.
        Model scheduling = ModelFactory.createDefaultModel().add(ontology);
        boolean owlClassTargetMetadata = args[3].equals("brick");
        if (owlClassTargetMetadata) {
            scheduling.add(OWL.Class, RDFS.subClassOf, RDFS.Class);
            Model metadata = ModelFactory.createDefaultModel();
            metadata.add(OWL.Class, RDFS.subClassOf, RDFS.Class);
            try (var stream = Files.newOutputStream(output.resolve("targeting-metadata.ttl"))) {
                RDFDataMgr.write(stream, metadata, Lang.TURTLE);
            }
        }
        Shapes shapes = ShaclValidator.get().parse(scheduling.getGraph());
        ValidationReport.Builder report = ValidationReport.create();
        for (Node node : focus) {
            // Jena selects the shapes targeting this node. Nested values retain
            // unrestricted validation, including literal and blank-node values.
            ShaclValidator.get().validate(shapes, data.getGraph(), node).getEntries()
                    .forEach(report::addReportEntry);
        }
        ValidationReport result = report.build();
        try (var stream = Files.newOutputStream(output.resolve("report.ttl"))) {
            RDFDataMgr.write(stream, result.getModel(), Lang.TURTLE);
        }
        boolean conforms = result.getEntries().isEmpty();
        String json = "{\"validator\":\"Apache Jena SHACL\",\"version\":\"5.2.0\","
                + "\"scope\":\"All pinned constraints over model entry terms; AF delta supplied independently\","
                + "\"independentAfExecutionClaimed\":false,\"owlClassTargetMetadata\":" + owlClassTargetMetadata
                + ",\"targetShapeCount\":" + shapes.getTargetShapes().size()
                + ",\"shapeCount\":" + shapes.numShapes()
                + ",\"sourceTriples\":" + ontology.size()
                + ",\"assertedTriples\":" + model.size() + ",\"inferredTriples\":" + inferred.size()
                + ",\"entryTerms\":" + focus.size() + ",\"conforms\":" + conforms
                + ",\"reportResults\":" + result.getEntries().size()
                + ",\"elapsedSeconds\":" + ((System.nanoTime() - started) / 1e9) + "}\n";
        Files.writeString(output.resolve("result.json"), json);
        System.out.print(json);
    }
}
