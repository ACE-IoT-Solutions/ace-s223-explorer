import java.nio.file.*;
import java.util.*;
import org.apache.jena.graph.Node;
import org.apache.jena.rdf.model.*;
import org.apache.jena.riot.*;
import org.topbraid.shacl.rules.RuleUtil;
import org.topbraid.shacl.validation.*;

/** Offline independent oracle: plain models prevent implicit network imports. */
public class ReferenceRunner {
    public static void main(String[] args) throws Exception {
        if (args.length < 2) throw new IllegalArgumentException("DATA OUTPUT [validate]");
        long started = System.nanoTime();
        Path out = Path.of(args[1]);
        Files.createDirectories(out);
        Model shapes = ModelFactory.createDefaultModel();
        List<String> sources = args.length > 3 && args[3].equals("brick")
            ? List.of("ontology/brick/Brick-imports-1.5.0.ttl")
            : List.of("ontology/223p.ttl",
                "ontology/imports/qudt-all-3.4.0.ttl", "ontology/imports/shacl-2017.ttl",
                "ontology/imports/vaem.rdf", "ontology/imports/skos.rdf");
        for (String path : sources) {
            RDFDataMgr.read(shapes, path);
        }
        Model model = ModelFactory.createDefaultModel();
        RDFDataMgr.read(model, args[0]);
        Model data = ModelFactory.createDefaultModel().add(shapes).add(model);
        Model delta = ModelFactory.createDefaultModel();
        List<Long> additions = new ArrayList<>();
        for (int pass = 0; pass < 20; pass++) {
            Model inferred = RuleUtil.executeRules(data, shapes, null, null);
            Model fresh = inferred.difference(data);
            additions.add(fresh.size());
            System.out.println("pass " + (pass + 1) + ": " + fresh.size());
            if (fresh.isEmpty()) break;
            data.add(fresh);
            delta.add(fresh);
            if (pass == 19) throw new IllegalStateException("No global fixed point");
        }
        try (var stream = Files.newOutputStream(out.resolve("inferred.ttl"))) {
            RDFDataMgr.write(stream, delta, Lang.TURTLE);
        }
        Files.copy(Path.of(args[0]), out.resolve("asserted-input.ttl"), StandardCopyOption.REPLACE_EXISTING);
        String hash = HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256")
                .digest(Files.readAllBytes(Path.of(args[0]))));
        String validation = "\"validationRun\":false";
        if (args.length > 2 && args[2].equals("validate")) {
            Set<Node> focus = new HashSet<>();
            model.add(delta).listStatements().forEachRemaining(st -> {
                focus.add(st.getSubject().asNode());
                focus.add(st.getObject().asNode());
            });
            ValidationEngine engine = ValidationUtil.createValidationEngine(data, shapes, false);
            engine.setFocusNodeFilter(node -> focus.contains(node.asNode()));
            Resource report = engine.validateAll();
            try (var stream = Files.newOutputStream(out.resolve("report.ttl"))) {
                RDFDataMgr.write(stream, report.getModel(), Lang.TURTLE);
            }
            String sh = "http://www.w3.org/ns/shacl#";
            validation = "\"validationRun\":true,\"conforms\":"
                    + report.getProperty(report.getModel().createProperty(sh + "conforms")).getBoolean()
                    + ",\"reportResults\":" + report.listProperties(report.getModel().createProperty(sh + "result")).toList().size();
            System.out.println("validation seconds: " + ((System.nanoTime() - started) / 1e9));
        }
        Files.writeString(out.resolve("result.json"), "{\"validator\":\"TopBraid SHACL\",\"version\":\"1.4.4\","
                + "\"dataSha256\":\"" + hash + "\",\"globalSchedule\":true,\"passAdditions\":" + additions
                + ",\"inferredTriples\":" + delta.size() + "," + validation + ",\"elapsedSeconds\":"
                + ((System.nanoTime() - started) / 1e9) + "}\n");
    }
}
