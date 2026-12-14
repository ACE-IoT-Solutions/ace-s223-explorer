# C9 independent factual and pedagogical review

Independent AI source QA of bank6. This is not practitioner acceptance. I read each final keyed choice text against the corresponding authored lesson section and its cited source basis. The JSON file contains all 93 per-ID records, exact answer text, full mapped section prose, cited source basis, each distractor text with its specific contrast to the key, and flags.

## Coverage and length-rank assessment

- Reviewed 93/93 IDs; exact final key text recorded for each.
- Strict longest: 23/93 (24.7%). Strict shortest: 36/93 (38.7%).
- The <=40% guard is too permissive: 36 keyed answers are strict shortest. This creates a noticeable short-answer cue even though correct positions are balanced. Require both strict shortest and longest near chance / report full rank histogram; revise semantically for parallel specificity. Never pad or move keys without moving answer text.

## Findings requiring attention

- The lesson set explicitly marks Brick container authoring, CDL feature integration and FDD library work as pending. Questions are acceptable only where phrased as conceptual distinctions or conditional checks; no question should be read as claiming these features execute today.
- Questions about Brick projection/feed/hasPoint should retain conditional language: the section itself says unsupported Junctions and ambiguous paths must not become invented feeds.
- Exact SAT premises should remain anchored to the AHU supply-outlet ConnectionPoint. S223 physical AHU remains Equipment; System is logical membership.
- Data outcomes correctly distinguish missing mode/samples (Unknown) from known incompatible mode (Not applicable); unit conversion needs offset or explicit incompatibility.
- CDL/CXF is described as exchange structure and does not prove execution; simulation questions are bounded by supported models and prescribed boundaries.

## Item ledger

### rdf-triple-order — verified

**Key:** Subject, predicate, object

**Taught in:** `lesson-1` / `lesson-1-rdf-identity` — Resources, statements and evidence.

**Why:** The subject identifies what the statement concerns, the predicate identifies the relationship, and the object is its value or target.

**Lesson evidence:** An RDF statement has a subject, predicate and object. An IRI identifies a resource; a label helps a person read it. Two sensors may have the same label and remain different resources. Renaming a label should not change which resource a property or connection identifies. A model can be checked against a declared collection of shapes and rules. A conforming result concerns the submitted graph and that check. It does not show that a sensor is installed correctly, a control sequence is commissioned,

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### rdf-type-purpose — verified

**Key:** The resource ahu is an AirHandlingUnit instance

**Taught in:** `lesson-1` / `lesson-1-rdf-identity` — Resources, statements and evidence.

**Why:** rdf:type asserts class membership. It does not create a subclass relationship or verify an installed asset.

**Lesson evidence:** An RDF statement has a subject, predicate and object. An IRI identifies a resource; a label helps a person read it. Two sensors may have the same label and remain different resources. Renaming a label should not change which resource a property or connection identifies. A model can be checked against a declared collection of shapes and rules. A conforming result concerns the submitted graph and that check. It does not show that a sensor is installed correctly, a control sequence is commissioned,

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### iri-vs-label — verified

**Key:** Their different IRIs

**Taught in:** `lesson-1` / `lesson-1-rdf-identity` — Resources, statements and evidence.

**Why:** An IRI identifies a resource. Labels, units and source file names can provide context but do not replace resource identity.

**Lesson evidence:** An RDF statement has a subject, predicate and object. An IRI identifies a resource; a label helps a person read it. Two sensors may have the same label and remain different resources. Renaming a label should not change which resource a property or connection identifies. A model can be checked against a declared collection of shapes and rules. A conforming result concerns the submitted graph and that check. It does not show that a sensor is installed correctly, a control sequence is commissioned,

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### standard-status-edition — verified

**Key:** Those identify the model revision, not a published edition year

**Taught in:** `lesson-1` / `lesson-1-standard-status` — What Standard 223 describes.

**Why:** The lesson distinguishes the accepted model revision from publication status. Neither a file date nor a namespace establishes a published edition year.

**Lesson evidence:** Standard 223 provides a vocabulary and constraints for describing building equipment, spaces, properties and their relationships in RDF. It lets a program follow the modeled air path to a sensor location instead of guessing from a point name. The model represents what the author asserts about a system; it is not the system itself. The accepted source for this course is the open223.info publication of the Standard 223 model at the pinned commit. Open223 describes 223P as emerging or proposed and 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### source-authority-open223 — verified

**Key:** The pinned open223.info model publication

**Taught in:** `lesson-1` / `lesson-1-standard-status` — What Standard 223 describes.

**Why:** The accepted source is the open223.info publication at the pinned commit. Explanatory guides and editor labels are different evidence categories.

**Lesson evidence:** Standard 223 provides a vocabulary and constraints for describing building equipment, spaces, properties and their relationships in RDF. It lets a program follow the modeled air path to a sensor location instead of guessing from a point name. The model represents what the author asserts about a system; it is not the system itself. The accepted source for this course is the open223.info publication of the Standard 223 model at the pinned commit. Open223 describes 223P as emerging or proposed and 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### physical-v-semantic — verified

**Key:** The graph satisfies that check, within its stated scope

**Taught in:** `lesson-1` / `lesson-1-rdf-identity` — Resources, statements and evidence.

**Why:** Graph validation concerns the submitted statements and the selected checks. Calibration, commissioning and field topology need their own evidence.

**Lesson evidence:** An RDF statement has a subject, predicate and object. An IRI identifies a resource; a label helps a person read it. Two sensors may have the same label and remain different resources. Renaming a label should not change which resource a property or connection identifies. A model can be checked against a declared collection of shapes and rules. A conforming result concerns the submitted graph and that check. It does not show that a sensor is installed correctly, a control sequence is commissioned,

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### semantic-ecosystem-bacnet — verified

**Key:** The meaning and relationships of the value

**Taught in:** `lesson-1` / `lesson-1-semantic-ecosystem` — How the neighboring technologies fit.

**Why:** A protocol reference locates a data source. The semantic model supplies the resource context and relationships needed to interpret its value.

**Lesson evidence:** Brick supplies building classes, Points and application-oriented relationships. RealEstateCore (REC) supplies complementary real-estate concepts, including spaces. Their alignments help relate models, but sharing a label does not make two classes interchangeable. Standard 223 adds detailed connection interfaces, conveyed media and information relationships. Haystack provides a tag-based ontology together with data types, formats and APIs for built-environment information. BACnet is a building-au

**Distractors:** Distractors are wrong, but one or more are weak/obvious straw alternatives; improve with a realistic nearby misconception.

**Flags:** evidence_or_data_semantics_reviewed

### semantic-ecosystem-haystack — verified

**Key:** A tag-based ontology with data types, formats and APIs

**Taught in:** `lesson-1` / `lesson-1-semantic-ecosystem` — How the neighboring technologies fit.

**Why:** Haystack supplies ontology terms alongside a broader data exchange stack. It is not simply a transport protocol or drawing format.

**Lesson evidence:** Brick supplies building classes, Points and application-oriented relationships. RealEstateCore (REC) supplies complementary real-estate concepts, including spaces. Their alignments help relate models, but sharing a label does not make two classes interchangeable. Standard 223 adds detailed connection interfaces, conveyed media and information relationships. Haystack provides a tag-based ontology together with data types, formats and APIs for built-environment information. BACnet is a building-au

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### semantic-ecosystem-alignment — verified

**Key:** Their class meanings still require an explicit mapping decision

**Taught in:** `lesson-1` / `lesson-1-semantic-ecosystem` — How the neighboring technologies fit.

**Why:** Shared labels do not establish formal equivalence. Check definitions, alignments and the intended application before mapping classes.

**Lesson evidence:** Brick supplies building classes, Points and application-oriented relationships. RealEstateCore (REC) supplies complementary real-estate concepts, including spaces. Their alignments help relate models, but sharing a label does not make two classes interchangeable. Standard 223 adds detailed connection interfaces, conveyed media and information relationships. Haystack provides a tag-based ontology together with data types, formats and APIs for built-environment information. BACnet is a building-au

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### ports-purpose — verified

**Key:** An interface on one Connectable

**Taught in:** `lesson-2` / `lesson-2-interfaces` — Model the interface, not just the equipment.

**Why:** ConnectionPoint models where a Connectable connects. Connection describes the conveying path, while System and Property have different roles.

**Lesson evidence:** Equipment, DomainSpaces and Junctions are Connectables. A ConnectionPoint belongs to exactly one Connectable and describes an interface such as a flange or terminal. A Connection represents the conveying path: a Duct for air, a Pipe for a fluid, or a Wire for electricity. A fan symbol touching a line is not a substitute for these relationships. Direction comes from InletConnectionPoint, OutletConnectionPoint or BidirectionalConnectionPoint. hasMedium identifies the conveyed medium. hasRole adds 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### direction-evidence — verified

**Key:** Its InletConnectionPoint class

**Taught in:** `lesson-2` / `lesson-2-interfaces` — Model the interface, not just the equipment.

**Why:** Direction is expressed by the connection-point class. A functional role, medium or measured property does not replace that class.

**Lesson evidence:** Equipment, DomainSpaces and Junctions are Connectables. A ConnectionPoint belongs to exactly one Connectable and describes an interface such as a flange or terminal. A Connection represents the conveying path: a Duct for air, a Pipe for a fluid, or a Wire for electricity. A fan symbol touching a line is not a substitute for these relationships. Direction comes from InletConnectionPoint, OutletConnectionPoint or BidirectionalConnectionPoint. hasMedium identifies the conveyed medium. hasRole adds 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### medium-continuity — verified

**Key:** Compatibility of the declared interface media

**Taught in:** `lesson-2` / `lesson-2-medium-paths` — Follow each medium through its own circuit.

**Why:** Medium compatibility is a constraint on the actual interfaces and path. Shared containment or labels cannot make air and water compatible.

**Lesson evidence:** The reference coil couples an air path and a chilled-water path. Air and water do not become one medium because both pass through a coil. Check the interface medium on each side before connecting them. The model distinguishes general water from service-specific chilled water and hot water. The vocabulary also describes substances, constituents and mixtures. A mixture is a modeled substance with constituent information, not a label pasted onto an unrelated medium. The composedOf and ofConstituent

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### connection-resource-purpose — verified

**Key:** A Duct connection

**Taught in:** `lesson-2` / `lesson-2-interfaces` — Model the interface, not just the equipment.

**Why:** Duct specializes a physical connection for the air path. The outlet and inlet are interfaces rather than the conveying path itself.

**Lesson evidence:** Equipment, DomainSpaces and Junctions are Connectables. A ConnectionPoint belongs to exactly one Connectable and describes an interface such as a flange or terminal. A Connection represents the conveying path: a Duct for air, a Pipe for a fluid, or a Wire for electricity. A fan symbol touching a line is not a substitute for these relationships. Direction comes from InletConnectionPoint, OutletConnectionPoint or BidirectionalConnectionPoint. hasMedium identifies the conveyed medium. hasRole adds 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### port-owner — verified

**Key:** Each connection point retains its own single Connectable owner

**Taught in:** `lesson-2` / `lesson-2-interfaces` — Model the interface, not just the equipment.

**Why:** mapsTo relates corresponding child and parent interfaces. It does not remove each ConnectionPoint's single-owner identity.

**Lesson evidence:** Equipment, DomainSpaces and Junctions are Connectables. A ConnectionPoint belongs to exactly one Connectable and describes an interface such as a flange or terminal. A Connection represents the conveying path: a Duct for air, a Pipe for a fluid, or a Wire for electricity. A fan symbol touching a line is not a substitute for these relationships. Direction comes from InletConnectionPoint, OutletConnectionPoint or BidirectionalConnectionPoint. hasMedium identifies the conveyed medium. hasRole adds 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### media-mixture — verified

**Key:** Explicit constituent information in the substance model

**Taught in:** `lesson-2` / `lesson-2-medium-paths` — Follow each medium through its own circuit.

**Why:** Mixtures have constituent semantics, including composedOf/ofConstituent information. A label alone supplies neither composition nor compatibility evidence.

**Lesson evidence:** The reference coil couples an air path and a chilled-water path. Air and water do not become one medium because both pass through a coil. Check the interface medium on each side before connecting them. The model distinguishes general water from service-specific chilled water and hot water. The vocabulary also describes substances, constituents and mixtures. A mixture is a modeled substance with constituent information, not a label pasted onto an unrelated medium. The composedOf and ofConstituent

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### cnx-inference-purpose — verified

**Key:** It records symmetric adjacency used by connection inference

**Taught in:** `lesson-2` / `lesson-2-asserted-inferred` — Read a connection from several perspectives.

**Why:** cnx is adjacency in the connection model. It is not geometric length, a measurement or a unit declaration.

**Lesson evidence:** cnx records adjacency used by connection rules. More specific relationships describe the same modeled arrangement from different perspectives: hasConnectionPoint associates the owner with its interface, connectsAt associates a Connection with an endpoint, and connectsThrough associates a ConnectionPoint with its Connection. connectedTo describes a directed relationship between Connectables. Inference can derive such relationships from the connection and direction facts. Inspect which statements 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### connected-to-direction — verified

**Key:** A directed modeled relationship from the AHU toward the VAV

**Taught in:** `lesson-2` / `lesson-2-asserted-inferred` — Read a connection from several perspectives.

**Why:** connectedTo supplies direction in the modeled topology. A flow rate, property transfer or containment claim requires different facts.

**Lesson evidence:** cnx records adjacency used by connection rules. More specific relationships describe the same modeled arrangement from different perspectives: hasConnectionPoint associates the owner with its interface, connectsAt associates a Connection with an endpoint, and connectsThrough associates a ConnectionPoint with its Connection. connectedTo describes a directed relationship between Connectables. Inference can derive such relationships from the connection and direction facts. Inspect which statements 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### connects-through-perspective — verified

**Key:** From a ConnectionPoint to its Connection

**Taught in:** `lesson-2` / `lesson-2-asserted-inferred` — Read a connection from several perspectives.

**Why:** connectsThrough expresses the connection-point perspective of a path. The other pairs correspond to distinct information or organization relationships.

**Lesson evidence:** cnx records adjacency used by connection rules. More specific relationships describe the same modeled arrangement from different perspectives: hasConnectionPoint associates the owner with its interface, connectsAt associates a Connection with an endpoint, and connectsThrough associates a ConnectionPoint with its Connection. connectedTo describes a directed relationship between Connectables. Inference can derive such relationships from the connection and direction facts. Inspect which statements 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### inference-and-source-graph — verified

**Key:** To trace what the author supplied and what rules concluded

**Taught in:** `lesson-2` / `lesson-2-asserted-inferred` — Read a connection from several perspectives.

**Why:** Separating statement provenance makes the reasoning path inspectable. Inference does not create new field measurements.

**Lesson evidence:** cnx records adjacency used by connection rules. More specific relationships describe the same modeled arrangement from different perspectives: hasConnectionPoint associates the owner with its interface, connectsAt associates a Connection with an endpoint, and connectsThrough associates a ConnectionPoint with its Connection. connectedTo describes a directed relationship between Connectables. Inference can derive such relationships from the connection and direction facts. Inspect which statements 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### editor-construct-boundary — verified

**Key:** AHU contains fan

**Taught in:** `lesson-3` / `lesson-3-assemblies-systems` — Containment and membership answer different questions.

**Why:** Physical assembly containment uses contains. Logical System membership and space-domain relationships have different meanings.

**Lesson evidence:** The physical AirHandlingUnit contains internal components such as its filter, coil, fan, dampers and valve. contains records that assembly relationship. The mixing Junction is a Connectable and can be contained without becoming Equipment. Child-to-parent mapsTo relationships expose the actual component interfaces at the AHU boundary. A System is a logical collection assembled for a task. hasMember relates it to members without saying that a physical enclosure contains them. A collection can incl

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### connectivity-vs-containment — verified

**Key:** Their connection interfaces and conveying connection

**Taught in:** `lesson-3` / `lesson-3-assemblies-systems` — Containment and membership answer different questions.

**Why:** Containment does not specify every internal connection. The path requires interfaces, compatible media and actual connection relationships.

**Lesson evidence:** The physical AirHandlingUnit contains internal components such as its filter, coil, fan, dampers and valve. contains records that assembly relationship. The mixing Junction is a Connectable and can be contained without becoming Equipment. Child-to-parent mapsTo relationships expose the actual component interfaces at the AHU boundary. A System is a logical collection assembled for a task. hasMember relates it to members without saying that a physical enclosure contains them. A collection can incl

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### logical-system-membership — verified

**Key:** hasMember

**Taught in:** `lesson-3` / `lesson-3-assemblies-systems` — Containment and membership answer different questions.

**Why:** System membership expresses a logical collection. It does not assert that the pump is physically inside the AHU enclosure.

**Lesson evidence:** The physical AirHandlingUnit contains internal components such as its filter, coil, fan, dampers and valve. contains records that assembly relationship. The mixing Junction is a Connectable and can be contained without becoming Equipment. Child-to-parent mapsTo relationships expose the actual component interfaces at the AHU boundary. A System is a logical collection assembled for a task. hasMember relates it to members without saying that a physical enclosure contains them. A collection can incl

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### ahu-class-system-distinction — verified

**Key:** AirHandlingUnit is Equipment; System is a logical grouping

**Taught in:** `lesson-3` / `lesson-3-assemblies-systems` — Containment and membership answer different questions.

**Why:** The physical equipment class and the logical collection are distinct ontology concepts. A shared drawing frame or label does not equate them.

**Lesson evidence:** The physical AirHandlingUnit contains internal components such as its filter, coil, fan, dampers and valve. contains records that assembly relationship. The mixing Junction is a Connectable and can be contained without becoming Equipment. Child-to-parent mapsTo relationships expose the actual component interfaces at the AHU boundary. A System is a logical collection assembled for a task. hasMember relates it to members without saying that a physical enclosure contains them. A collection can incl

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### junction-class-distinction — verified

**Key:** As a Connectable rather than Equipment

**Taught in:** `lesson-3` / `lesson-3-assemblies-systems` — Containment and membership answer different questions.

**Why:** Junction is a Connectable specialization for a branching or mixing point. Physical containment does not turn it into Equipment.

**Lesson evidence:** The physical AirHandlingUnit contains internal components such as its filter, coil, fan, dampers and valve. contains records that assembly relationship. The mixing Junction is a Connectable and can be contained without becoming Equipment. Child-to-parent mapsTo relationships expose the actual component interfaces at the AHU boundary. A System is a logical collection assembled for a task. hasMember relates it to members without saying that a physical enclosure contains them. A collection can incl

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### roles-vs-direction — verified

**Key:** Inlet class plus a functional return role

**Taught in:** `lesson-3` / `lesson-3-roles-domains` — State function and service explicitly.

**Why:** The connection-point class expresses direction and hasRole expresses functional context. Both can qualify the same interface without duplicate ownership.

**Lesson evidence:** A class says what kind of entity is modeled. A role says how it functions in context: a supply interface and a return interface can both carry air but serve different purposes. Roles are values from the role enumeration vocabulary linked with hasRole. The inlet/outlet direction class is a separate fact. A Domain identifies a building service such as HVAC, lighting or plumbing. The same physical room may have several service domains. Keep these distinctions explicit rather than deriving a role or

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### space-domain-multiple-services — verified

**Key:** One PhysicalSpace with distinct service DomainSpaces

**Taught in:** `lesson-3` / `lesson-3-roles-domains` — State function and service explicitly.

**Why:** DomainSpaces distinguish service context within a physical region. A second service does not by itself require a second architectural room.

**Lesson evidence:** A class says what kind of entity is modeled. A role says how it functions in context: a supply interface and a return interface can both carry air but serve different purposes. Roles are values from the role enumeration vocabulary linked with hasRole. The inlet/outlet direction class is a separate fact. A Domain identifies a building service such as HVAC, lighting or plumbing. The same physical room may have several service domains. Keep these distinctions explicit rather than deriving a role or

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### zone-domainspace — verified

**Key:** DomainSpaces or other Zones

**Taught in:** `lesson-3` / `lesson-3-space-zone` — Separate the room, its service domain and its control grouping.

**Why:** Zone is a logical service/control grouping, distinct from a PhysicalSpace or an equipment assembly.

**Lesson evidence:** PhysicalSpace describes architectural space. contains can nest a room within a floor, while encloses relates a PhysicalSpace to its service DomainSpace. A DomainSpace describes the portion or whole of a PhysicalSpace associated with one service domain and can participate in connections. A Zone groups DomainSpaces or other Zones for a service or control purpose, using hasDomainSpace or hasZone. It is neither a synonym for a room nor an air volume merely because its label says zone. In the referen

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### physicalspace-nesting — verified

**Key:** Floor contains room; room encloses the DomainSpace

**Taught in:** `lesson-3` / `lesson-3-space-zone` — Separate the room, its service domain and its control grouping.

**Why:** PhysicalSpace nesting uses contains, while encloses links a PhysicalSpace to a DomainSpace. These are not interchangeable relationships.

**Lesson evidence:** PhysicalSpace describes architectural space. contains can nest a room within a floor, while encloses relates a PhysicalSpace to its service DomainSpace. A DomainSpace describes the portion or whole of a PhysicalSpace associated with one service domain and can participate in connections. A Zone groups DomainSpaces or other Zones for a service or control purpose, using hasDomainSpace or hasZone. It is neither a synonym for a room nor an air volume merely because its label says zone. In the referen

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### zone-label-class — verified

**Key:** Use the declared class, not the word zone in its label

**Taught in:** `lesson-3` / `lesson-3-space-zone` — Separate the room, its service domain and its control grouping.

**Why:** Labels are human-readable text. The declared RDF class and relations establish whether the resource is a PhysicalSpace, Zone or another concept.

**Lesson evidence:** PhysicalSpace describes architectural space. contains can nest a room within a floor, while encloses relates a PhysicalSpace to its service DomainSpace. A DomainSpace describes the portion or whole of a PhysicalSpace associated with one service domain and can participate in connections. A Zone groups DomainSpaces or other Zones for a service or control purpose, using hasDomainSpace or hasZone. It is neither a synonym for a room nor an air volume merely because its label says zone. In the referen

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### model-review-order — verified

**Key:** The application question and supporting source evidence

**Taught in:** `lesson-4` / `lesson-4-authoring-workflow` — Begin with a modeling question and evidence.

**Why:** A modeling question and source evidence determine which identities and relationships are needed. Expected counts or a permissive class do not establish accurate meaning.

**Lesson evidence:** Decide which application question the model should answer: for example, which air interface is observed by a supply-temperature sensor? Identify the equipment, interface, property and source evidence needed to answer it. Assign stable identities, then add the smallest set of accurate relationships before broadening the scope. Templates can encode repeatable patterns, but the author must still supply the correct equipment identities, media and locations. BuildingMOTIF is a toolkit for composing a

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### template-review-responsibility — verified

**Key:** Review the supplied identities and relationships for the installation

**Taught in:** `lesson-4` / `lesson-4-authoring-workflow` — Begin with a modeling question and evidence.

**Why:** Templates express reusable patterns; the author must bind and review them against the particular installation and modeling purpose.

**Lesson evidence:** Decide which application question the model should answer: for example, which air interface is observed by a supply-temperature sensor? Identify the equipment, interface, property and source evidence needed to answer it. Assign stable identities, then add the smallest set of accurate relationships before broadening the scope. Templates can encode repeatable patterns, but the author must still supply the correct equipment identities, media and locations. BuildingMOTIF is a toolkit for composing a

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### shacl-shapes-purpose — verified

**Key:** Constraints used to check graph data

**Taught in:** `lesson-4` / `lesson-4-shacl-reports` — Use findings to repair specific facts.

**Why:** SHACL describes constraints on RDF data and reports results of checking it. Field procedures and runtime models are separate concerns.

**Lesson evidence:** SHACL shapes describe constraints on a graph. A finding identifies a focus node and a failed condition, often including a path and severity. If a connection point is missing a medium, find that exact interface and determine which medium the real path carries; copying a nearby value without checking can create a different error. Read all findings, including warnings and information. Also check whether evaluation completed and whether the submitted graph is relevant to the selected model profile. 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope, evidence_or_data_semantics_reviewed

### shacl-validation-not-repair — verified

**Key:** Verify the real path medium and add it at that interface

**Taught in:** `lesson-4` / `lesson-4-shacl-reports` — Use findings to repair specific facts.

**Why:** Repair should reflect the actual modeled interface and process. Hiding the node or weakening the class does not establish a correct model.

**Lesson evidence:** SHACL shapes describe constraints on a graph. A finding identifies a focus node and a failed condition, often including a path and severity. If a connection point is missing a medium, find that exact interface and determine which medium the real path carries; copying a nearby value without checking can create a different error. Read all findings, including warnings and information. Also check whether evaluation completed and whether the submitted graph is relevant to the selected model profile. 

**Distractors:** Distractors are wrong, but one or more are weak/obvious straw alternatives; improve with a realistic nearby misconception.

**Flags:** evidence_or_data_semantics_reviewed

### shacl-report-severities — verified

**Key:** Inspect them alongside violations and evaluation scope

**Taught in:** `lesson-4` / `lesson-4-shacl-reports` — Use findings to repair specific facts.

**Why:** All reported severities are useful model-review evidence. Their presence does not directly diagnose installed equipment.

**Lesson evidence:** SHACL shapes describe constraints on a graph. A finding identifies a focus node and a failed condition, often including a path and severity. If a connection point is missing a medium, find that exact interface and determine which medium the real path carries; copying a nearby value without checking can create a different error. Read all findings, including warnings and information. Also check whether evaluation completed and whether the submitted graph is relevant to the selected model profile. 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### semantic-report-separation — verified

**Key:** That evaluation completed and the model was applicable

**Taught in:** `lesson-4` / `lesson-4-shacl-reports` — Use findings to repair specific facts.

**Why:** An empty report is not enough when the submitted graph is outside the relevant profile or evaluation did not finish.

**Lesson evidence:** SHACL shapes describe constraints on a graph. A finding identifies a focus node and a failed condition, often including a path and severity. If a connection point is missing a medium, find that exact interface and determine which medium the real path carries; copying a nearby value without checking can create a different error. Read all findings, including warnings and information. Also check whether evaluation completed and whether the submitted graph is relevant to the selected model profile. 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### trig-named-graph-exchange — verified

**Key:** TriG dataset syntax

**Taught in:** `lesson-4` / `lesson-4-model-exchange` — Exchange graphs while retaining their meaning.

**Why:** TriG represents RDF datasets including named graphs. A default-graph-only Turtle serialization does not preserve every graph name and its statements.

**Lesson evidence:** Turtle serializes an RDF graph. Prefixes shorten IRIs without changing identity. A dataset can also contain named graphs, for example to separate a standards model from application layout or source metadata; TriG can preserve that dataset structure. Copying only the default graph does not preserve all named-graph information. Keep a record of source version, transformations and validation scope with exchanged models. When an application cannot edit unfamiliar RDF, preserving it read-only is safe

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### rdf-preserve-unfamiliar — verified

**Key:** Keep the statement available in a read-only graph

**Taught in:** `lesson-4` / `lesson-4-model-exchange` — Exchange graphs while retaining their meaning.

**Why:** Preservation avoids losing source statements. Editable recovery needs a supported faithful representation rather than guessed replacement semantics.

**Lesson evidence:** Turtle serializes an RDF graph. Prefixes shorten IRIs without changing identity. A dataset can also contain named graphs, for example to separate a standards model from application layout or source metadata; TriG can preserve that dataset structure. Copying only the default graph does not preserve all named-graph information. Keep a record of source version, transformations and validation scope with exchanged models. When an application cannot edit unfamiliar RDF, preserving it read-only is safe

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### inference-rule-scope — verified

**Key:** A conclusion within that graph and rule set

**Taught in:** `lesson-4` / `lesson-4-shacl-reports` — Use findings to repair specific facts.

**Why:** Inference derives statements from modeled premises. It does not independently survey, measure or contact the installed building.

**Lesson evidence:** SHACL shapes describe constraints on a graph. A finding identifies a focus node and a failed condition, often including a path and severity. If a connection point is missing a medium, find that exact interface and determine which medium the real path carries; copying a nearby value without checking can create a different error. Read all findings, including warnings and information. Also check whether evaluation completed and whether the submitted graph is relevant to the selected model profile. 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### observed-property — verified

**Key:** QuantifiableProperty

**Taught in:** `lesson-5` / `lesson-5-property-kinds` — Choose a value model that matches the meaning.

**Why:** A quantifiable value is described with quantity kind and unit. An enumeration-valued property represents a different kind of information.

**Lesson evidence:** A QuantifiableProperty represents a quantity qualified by a quantity kind and unit, such as temperature in degrees Celsius. Observable and actuatable specializations distinguish a measured value from a value used for actuation. EnumerableProperty represents a value drawn from an enumeration rather than a continuous number; an occupied/unoccupied state is not a temperature. hasAspect adds context using enumeration values, for example that a property is a setpoint or a deadband. hasSetpoint relate

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### enumerated-occupancy — verified

**Key:** An EnumerableProperty with an enumeration value

**Taught in:** `lesson-5` / `lesson-5-property-kinds` — Choose a value model that matches the meaning.

**Why:** Occupancy is an enumerated state rather than a continuous temperature quantity. Preserve the state vocabulary and resource identity separately.

**Lesson evidence:** A QuantifiableProperty represents a quantity qualified by a quantity kind and unit, such as temperature in degrees Celsius. Observable and actuatable specializations distinguish a measured value from a value used for actuation. EnumerableProperty represents a value drawn from an enumeration rather than a continuous number; an occupied/unoccupied state is not a temperature. hasAspect adds context using enumeration values, for example that a property is a setpoint or a deadband. hasSetpoint relate

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### setpoint-measurement-distinction — verified

**Key:** The desired controlled value

**Taught in:** `lesson-5` / `lesson-5-property-kinds` — Choose a value model that matches the meaning.

**Why:** A setpoint describes the target, not an observation or proof that the process has reached that target.

**Lesson evidence:** A QuantifiableProperty represents a quantity qualified by a quantity kind and unit, such as temperature in degrees Celsius. Observable and actuatable specializations distinguish a measured value from a value used for actuation. EnumerableProperty represents a value drawn from an enumeration rather than a continuous number; an occupied/unoccupied state is not a temperature. hasAspect adds context using enumeration values, for example that a property is a setpoint or a deadband. hasSetpoint relate

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### property-aspect-context — verified

**Key:** Context such as a setpoint or deadband interpretation

**Taught in:** `lesson-5` / `lesson-5-property-kinds` — Choose a value model that matches the meaning.

**Why:** hasAspect qualifies the property meaning using enumerations. Direction, transport configuration and geometry are separate concerns.

**Lesson evidence:** A QuantifiableProperty represents a quantity qualified by a quantity kind and unit, such as temperature in degrees Celsius. Observable and actuatable specializations distinguish a measured value from a value used for actuation. EnumerableProperty represents a value drawn from an enumeration rather than a continuous number; an occupied/unoccupied state is not a temperature. hasAspect adds context using enumeration values, for example that a property is a setpoint or a deadband. hasSetpoint relate

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### sensor-location-inference — verified

**Key:** The AHU supply outlet ConnectionPoint

**Taught in:** `lesson-5` / `lesson-5-observation-location` — Put the observation at its actual interface.

**Why:** The emitted reference identifies the AHU supply outlet as hasObservationLocation. An equipment label or downstream region is not a substitute for that interface.

**Lesson evidence:** A Sensor observes a property and hasObservationLocation identifies where that observation applies. The reference supply-air temperature is located at the AHU supply outlet ConnectionPoint. That interface hasProperty the measured property; the sensor observes the same property at the same location. A value elsewhere in the air path must not be substituted merely because its name includes temperature. A differential sensor needs two locations: the observation location and hasReferenceLocation for 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### differential-sensor-reference — verified

**Key:** hasReferenceLocation pointing to the inlet

**Taught in:** `lesson-5` / `lesson-5-observation-location` — Put the observation at its actual interface.

**Why:** The reference location defines the baseline of a differential observation. It is distinct from a setpoint, medium and architectural location.

**Lesson evidence:** A Sensor observes a property and hasObservationLocation identifies where that observation applies. The reference supply-air temperature is located at the AHU supply outlet ConnectionPoint. That interface hasProperty the measured property; the sensor observes the same property at the same location. A value elsewhere in the air path must not be substituted merely because its name includes temperature. A differential sensor needs two locations: the observation location and hasReferenceLocation for 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### sensor-role — verified

**Key:** The property the sensor measures

**Taught in:** `lesson-5` / `lesson-5-observation-location` — Put the observation at its actual interface.

**Why:** observes relates a Sensor to its observed property. Physical action, transformation and protocol references use other concepts.

**Lesson evidence:** A Sensor observes a property and hasObservationLocation identifies where that observation applies. The reference supply-air temperature is located at the AHU supply outlet ConnectionPoint. That interface hasProperty the measured property; the sensor observes the same property at the same location. A value elsewhere in the air path must not be substituted merely because its name includes temperature. A differential sensor needs two locations: the observation location and hasReferenceLocation for 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### actuator-equipment-target — verified

**Key:** An Actuator and the Equipment it acts on

**Taught in:** `lesson-5` / `lesson-5-actuation-references` — Connect a value to action and to its data source.

**Why:** actuates describes the physical actuator-to-equipment relationship. A command property remains a separate information resource.

**Lesson evidence:** An Actuator acts on Equipment through actuates. An actuatable property can describe a command associated with the equipment being driven. Model the physical actuator, the equipment it changes and the command value as distinct resources when the application needs that detail; a control output label alone does not supply those relationships. hasExternalReference links a property to an external telemetry reference. A BACnetExternalReference can identify device, object and property information using

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### bacnet-property-reference — verified

**Key:** A link to the property's external telemetry source

**Taught in:** `lesson-5` / `lesson-5-actuation-references` — Connect a value to action and to its data source.

**Why:** The reference identifies protocol source information. Reading values, authenticating and checking freshness or unit quality require additional behavior.

**Lesson evidence:** An Actuator acts on Equipment through actuates. An actuatable property can describe a command associated with the equipment being driven. Model the physical actuator, the equipment it changes and the command value as distinct resources when the application needs that detail; a control output label alone does not supply those relationships. hasExternalReference links a property to an external telemetry reference. A BACnetExternalReference can identify device, object and property information using

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### missing-data-meaning — verified

**Key:** Its value is absent, not a zero-degree measurement

**Taught in:** `lesson-5` / `lesson-5-property-kinds` — Choose a value model that matches the meaning.

**Why:** Unit metadata gives a scale, not a current sample. Missing data cannot be silently converted into zero, a setpoint or a diagnosed equipment fault.

**Lesson evidence:** A QuantifiableProperty represents a quantity qualified by a quantity kind and unit, such as temperature in degrees Celsius. Observable and actuatable specializations distinguish a measured value from a value used for actuation. EnumerableProperty represents a value drawn from an enumeration rather than a continuous number; an occupied/unoccupied state is not a temperature. hasAspect adds context using enumeration values, for example that a property is a setpoint or a deadband. hasSetpoint relate

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### brick-s223-distinction — verified

**Key:** Source identity and each ontology’s meaning

**Taught in:** `lesson-6` / `lesson-6-brick-alignment` — Use complementary abstractions deliberately.

**Why:** Alignment supports a useful cross-view, but it does not make the ontologies identical. Retain the source resource and check the declared mapping.

**Lesson evidence:** Brick organizes building entities and Points for applications. Its connection modeling introduced in 1.4 uses Standard 223 interfaces and conveying paths for detail that a simple equipment relationship does not express. The Brick S223 extension supplies alignment vocabulary; read the versions and imports of a model rather than assuming every Brick file contains every alignment. The pinned Brick 1.5 file records Space and HVAC_Zone as deprecated since 1.4.0, with REC Space and HVACZone replacemen

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope

### brick-space-deprecation — verified

**Key:** Deprecated since 1.4.0, with REC replacements

**Taught in:** `lesson-6` / `lesson-6-brick-alignment` — Use complementary abstractions deliberately.

**Why:** The pinned Brick file marks both deprecated since 1.4.0 and recommends REC replacements. A replacement still needs an intentional mapping.

**Lesson evidence:** Brick organizes building entities and Points for applications. Its connection modeling introduced in 1.4 uses Standard 223 interfaces and conveying paths for detail that a simple equipment relationship does not express. The Brick S223 extension supplies alignment vocabulary; read the versions and imports of a model rather than assuming every Brick file contains every alignment. The pinned Brick 1.5 file records Space and HVAC_Zone as deprecated since 1.4.0, with REC Space and HVACZone replacemen

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope, evidence_or_data_semantics_reviewed

### brick-alignment-imports — verified

**Key:** Inspect the actual imports and mappings

**Taught in:** `lesson-6` / `lesson-6-brick-alignment` — Use complementary abstractions deliberately.

**Why:** Brick files can use different versions and imports. Check the actual vocabulary and mappings instead of assuming alignment is universally present.

**Lesson evidence:** Brick organizes building entities and Points for applications. Its connection modeling introduced in 1.4 uses Standard 223 interfaces and conveying paths for detail that a simple equipment relationship does not express. The Brick S223 extension supplies alignment vocabulary; read the versions and imports of a model rather than assuming every Brick file contains every alignment. The pinned Brick 1.5 file records Space and HVAC_Zone as deprecated since 1.4.0, with REC Space and HVACZone replacemen

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope

### brick-haspoint — verified

**Key:** brick:hasPoint

**Taught in:** `lesson-6` / `lesson-6-points-feeds` — Distinguish a Point from equipment and from a path.

**Why:** Brick hasPoint associates an information Point with the entity it describes. An S223 physical Sensor or ConnectionPoint plays a different role.

**Lesson evidence:** A Brick Point describes a measurement, command, setpoint or related information resource. hasPoint associates it with the entity it describes. A physical temperature Sensor in an S223 graph and a Brick temperature Point are different modeling roles, even when an application shows them together. feeds expresses an upstream-to-downstream application relationship. A detailed S223 path can support a lifted equipment relationship, while the underlying connection points retain the precise interface lo

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope

### brick-feeds-direction — verified

**Key:** From the AHU toward the VAV

**Taught in:** `lesson-6` / `lesson-6-points-feeds` — Distinguish a Point from equipment and from a path.

**Why:** feeds is oriented from the upstream entity toward the downstream entity. It does not itself state a measured flow rate or physical containment.

**Lesson evidence:** A Brick Point describes a measurement, command, setpoint or related information resource. hasPoint associates it with the entity it describes. A physical temperature Sensor in an S223 graph and a Brick temperature Point are different modeling roles, even when an application shows them together. feeds expresses an upstream-to-downstream application relationship. A detailed S223 path can support a lifted equipment relationship, while the underlying connection points retain the precise interface lo

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope

### brick-point-v-sensor — verified

**Key:** A Point describes information; a Sensor observes a property

**Taught in:** `lesson-6` / `lesson-6-points-feeds` — Distinguish a Point from equipment and from a path.

**Why:** A Brick Point is an information resource; the S223 physical Sensor observes a modeled property. An application may relate these roles without forcing them into one identity.

**Lesson evidence:** A Brick Point describes a measurement, command, setpoint or related information resource. hasPoint associates it with the entity it describes. A physical temperature Sensor in an S223 graph and a Brick temperature Point are different modeling roles, even when an application shows them together. feeds expresses an upstream-to-downstream application relationship. A detailed S223 path can support a lifted equipment relationship, while the underlying connection points retain the precise interface lo

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope, evidence_or_data_semantics_reviewed

### brick-haspart — verified

**Key:** brick:hasPart

**Taught in:** `lesson-6` / `lesson-6-container-views` — Compare the expanded model with its application view.

**Why:** Brick hasPart expresses composition in the application view. The mapping should be based on the source contains relationship, not visual proximity.

**Lesson evidence:** An expanded AHU shows its contained fan, coil, dampers, interfaces and paths. A collapsed application view may emphasize AHU, terminal and served-space relationships instead. Physical contains can support Brick hasPart; logical System hasMember can support REC includes. Neither relationship should be inferred from screen proximity alone. Check which classes, Points and relationships a particular projection actually emits. A presentation can preserve source identity yet omit unsupported concepts.

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope

### brick-system-membership — verified

**Key:** REC includes for logical membership

**Taught in:** `lesson-6` / `lesson-6-container-views` — Compare the expanded model with its application view.

**Why:** Logical System membership is distinct from physical contains. A view may use REC includes for that grouping rather than assert a physical part.

**Lesson evidence:** An expanded AHU shows its contained fan, coil, dampers, interfaces and paths. A collapsed application view may emphasize AHU, terminal and served-space relationships instead. Physical contains can support Brick hasPart; logical System hasMember can support REC includes. Neither relationship should be inferred from screen proximity alone. Check which classes, Points and relationships a particular projection actually emits. A presentation can preserve source identity yet omit unsupported concepts.

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### brick-projection-omissions — verified

**Key:** The source may still contain properties and sensors

**Taught in:** `lesson-6` / `lesson-6-container-views` — Compare the expanded model with its application view.

**Why:** A projection can preserve some source identities while omitting unsupported concepts. Absence from the view is not proof of absence in the source.

**Lesson evidence:** An expanded AHU shows its contained fan, coil, dampers, interfaces and paths. A collapsed application view may emphasize AHU, terminal and served-space relationships instead. Physical contains can support Brick hasPart; logical System hasMember can support REC includes. Neither relationship should be inferred from screen proximity alone. Check which classes, Points and relationships a particular projection actually emits. A presentation can preserve source identity yet omit unsupported concepts.

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope

### graphic-point-binding — verified

**Key:** The bound property and its exact observation location

**Taught in:** `lesson-7` / `lesson-7-graphic-identity` — Read the symbol, interface and source together.

**Why:** Trace the binding to the property and its observation location. For the reference supply measurement, that location is the AHU supply outlet.

**Lesson evidence:** A useful generated graphic keeps each symbol and visible value connected to its source identity. Distinct fan, coil, damper and sensor symbols help a reader recognize equipment, but the graph supplies the class, interface and relationship evidence. A sensor leader should end at the location it observes, not simply the nearest equipment rectangle. For the reference supply-temperature sensor, follow hasObservationLocation to the AHU supply outlet, then follow the property observed there. This dist

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### graphic-symbol-class — verified

**Key:** Source identity resolved to its declared graph class

**Taught in:** `lesson-7` / `lesson-7-graphic-identity` — Read the symbol, interface and source together.

**Why:** Symbols aid recognition, while graph identity and class provide the modeled evidence. Geometry alone does not establish resource meaning.

**Lesson evidence:** A useful generated graphic keeps each symbol and visible value connected to its source identity. Distinct fan, coil, damper and sensor symbols help a reader recognize equipment, but the graph supplies the class, interface and relationship evidence. A sensor leader should end at the location it observes, not simply the nearest equipment rectangle. For the reference supply-temperature sensor, follow hasObservationLocation to the AHU supply outlet, then follow the property observed there. This dist

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### graphic-leader-endpoint — verified

**Key:** Use the modeled location and repair the misleading leader

**Taught in:** `lesson-7` / `lesson-7-graphic-identity` — Read the symbol, interface and source together.

**Why:** A leader should point to the observed location. When it does not, inspect the binding and treat the graphic as misleading rather than changing semantic meaning.

**Lesson evidence:** A useful generated graphic keeps each symbol and visible value connected to its source identity. Distinct fan, coil, damper and sensor symbols help a reader recognize equipment, but the graph supplies the class, interface and relationship evidence. A sensor leader should end at the location it observes, not simply the nearest equipment rectangle. For the reference supply-temperature sensor, follow hasObservationLocation to the AHU supply outlet, then follow the property observed there. This dist

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### graphic-derived-route — verified

**Key:** Presentation changed; check endpoints for any topology edit

**Taught in:** `lesson-7` / `lesson-7-route-presentation` — A route is presentation of a modeled path.

**Why:** A visual route and layout coordinates describe presentation. Topology changes only if the modeled endpoint relationships change.

**Lesson evidence:** Topology records connected resource identities. Layout coordinates and route waypoints record how those identities are drawn. Moving a fan can reroute a line or preserve authored bends according to the editor behavior; it should not silently change the connection endpoints, medium or property identity. A missing graph connection and an awkward visual route are different problems. Repair the model when an interface is unconnected; adjust geometry when the graph is correct but hard to read. Neithe

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### graphic-line-crossing — verified

**Key:** Inspect explicit endpoints rather than infer a connection

**Taught in:** `lesson-7` / `lesson-7-route-presentation` — A route is presentation of a modeled path.

**Why:** Graph connectivity comes from modeled resources and relations, not line crossings or icon proximity.

**Lesson evidence:** Topology records connected resource identities. Layout coordinates and route waypoints record how those identities are drawn. Moving a fan can reroute a line or preserve authored bends according to the editor behavior; it should not silently change the connection endpoints, medium or property identity. A missing graph connection and an awkward visual route are different problems. Repair the model when an interface is unconnected; adjust geometry when the graph is correct but hard to read. Neithe

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### graphic-route-repair — verified

**Key:** Adjust geometry while preserving the endpoints

**Taught in:** `lesson-7` / `lesson-7-route-presentation` — A route is presentation of a modeled path.

**Why:** When graph topology is correct and the view is hard to read, adjust the presentation route without changing modeled endpoints.

**Lesson evidence:** Topology records connected resource identities. Layout coordinates and route waypoints record how those identities are drawn. Moving a fan can reroute a line or preserve authored bends according to the editor behavior; it should not silently change the connection endpoints, medium or property identity. A missing graph connection and an awkward visual route are different problems. Repair the model when an interface is unconnected; adjust geometry when the graph is correct but hard to read. Neithe

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### graphic-stale-value — verified

**Key:** Retained sample with its original time and stale status

**Taught in:** `lesson-7` / `lesson-7-value-quality` — A value needs a time and an interpretation.

**Why:** A retained sample can remain useful if its age is clear. It should not be presented as a newly observed condition.

**Lesson evidence:** A value badge needs context: unit, source, timestamp or freshness, and quality. Missing and stale values should remain distinguishable from current values. A retained last sample may be useful, but it should not look like a newly observed condition. An abnormal value is not automatically a diagnosed fault. A rule may also need operating mode, other measurements and a persistence window. Use the graphic to locate the affected resource and inspect the evidence rather than treating an alarm color a

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### graphic-abnormal-not-fault — verified

**Key:** A value needing investigation and operating context

**Taught in:** `lesson-7` / `lesson-7-value-quality` — A value needs a time and an interpretation.

**Why:** An unusual value is evidence to inspect, not a diagnosis by itself. Rules may require mode, other measurements and persistence.

**Lesson evidence:** A value badge needs context: unit, source, timestamp or freshness, and quality. Missing and stale values should remain distinguishable from current values. A retained last sample may be useful, but it should not look like a newly observed condition. An abnormal value is not automatically a diagnosed fault. A rule may also need operating mode, other measurements and a persistence window. Use the graphic to locate the affected resource and inspect the evidence rather than treating an alarm color a

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### graphic-quality-fields — verified

**Key:** Source, unit, sample time and data quality

**Taught in:** `lesson-7` / `lesson-7-value-quality` — A value needs a time and an interpretation.

**Why:** The bound source, unit, sample time and quality explain how to interpret a displayed value; geometry or a render timestamp does not replace observation metadata.

**Lesson evidence:** A value badge needs context: unit, source, timestamp or freshness, and quality. Missing and stale values should remain distinguishable from current values. A retained last sample may be useful, but it should not look like a newly observed condition. An abnormal value is not automatically a diagnosed fault. A rule may also need operating mode, other measurements and a persistence window. Use the graphic to locate the affected resource and inspect the evidence rather than treating an alarm color a

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### fdd-topology — verified

**Key:** A graph pattern joining topology and property locations

**Taught in:** `lesson-8` / `lesson-8-rule-patterns` — A rule begins with a matched pattern.

**Why:** A topology pattern reproducibly selects the intended coil, path and property. Labels alone can match unrelated assets.

**Lesson evidence:** A topology-bound fault rule first identifies the system pattern and required properties. For an AHU temperature check, the coil, airflow path and observed supply interface must refer to the intended equipment. A graph pattern can select those resources reproducibly; a collection of labels that happen to contain SAT cannot replace that match. A SPARQL pattern used to bind a rule is a query, not an asserted building fact. Keep its matched source resources with the rule explanation. If the pattern 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### fdd-pattern-is-query — verified

**Key:** A query selecting resources from graph facts

**Taught in:** `lesson-8` / `lesson-8-rule-patterns` — A rule begins with a matched pattern.

**Why:** The pattern is a query used to bind resources. Preserve the matched source facts separately from the query.

**Lesson evidence:** A topology-bound fault rule first identifies the system pattern and required properties. For an AHU temperature check, the coil, airflow path and observed supply interface must refer to the intended equipment. A graph pattern can select those resources reproducibly; a collection of labels that happen to contain SAT cannot replace that match. A SPARQL pattern used to bind a rule is a query, not an asserted building fact. Keep its matched source resources with the rule explanation. If the pattern 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### fdd-unmatched-prerequisite — verified

**Key:** An unmet prerequisite rather than a healthy conclusion

**Taught in:** `lesson-8` / `lesson-8-rule-patterns` — A rule begins with a matched pattern.

**Why:** If the required model pattern cannot be matched, evidence is insufficient. Do not invent topology or call the equipment faulty.

**Lesson evidence:** A topology-bound fault rule first identifies the system pattern and required properties. For an AHU temperature check, the coil, airflow path and observed supply interface must refer to the intended equipment. A graph pattern can select those resources reproducibly; a collection of labels that happen to contain SAT cannot replace that match. A SPARQL pattern used to bind a rule is a query, not an asserted building fact. Keep its matched source resources with the rule explanation. If the pattern 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### fdd-units — verified

**Key:** Convert correctly, or report unit incompatibility

**Taught in:** `lesson-8` / `lesson-8-operating-context` — Specify mode, units, threshold and persistence.

**Why:** Celsius and Fahrenheit conversions include an offset. Raw-number comparison is invalid; an unsupported conversion should be explicit.

**Lesson evidence:** A rule is meaningful only under its stated operating conditions. For example, a cooling-performance check should not be interpreted as though cooling were enabled when its mode prerequisite is absent. Document threshold values and whether they come from a cited rule source, a tutorial assumption or site-specific commissioning. Before comparing values, check quantity kinds, units, finite samples and timestamps. Celsius and Fahrenheit require a conversion with an offset, not raw-number comparison.

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### fdd-mode-prerequisite — verified

**Key:** Unknown until required mode evidence is available

**Taught in:** `lesson-8` / `lesson-8-operating-context` — Specify mode, units, threshold and persistence.

**Why:** Missing required operating evidence makes the evaluation unknown. A known incompatible mode is a different case and can make the rule not applicable.

**Lesson evidence:** A rule is meaningful only under its stated operating conditions. For example, a cooling-performance check should not be interpreted as though cooling were enabled when its mode prerequisite is absent. Document threshold values and whether they come from a cited rule source, a tutorial assumption or site-specific commissioning. Before comparing values, check quantity kinds, units, finite samples and timestamps. Celsius and Fahrenheit require a conversion with an offset, not raw-number comparison.

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### fdd-persistence — verified

**Key:** To separate sustained behavior from a short transient

**Taught in:** `lesson-8` / `lesson-8-operating-context` — Specify mode, units, threshold and persistence.

**Why:** A time window or persistence requirement prevents a brief transient from being treated as sustained behavior.

**Lesson evidence:** A rule is meaningful only under its stated operating conditions. For example, a cooling-performance check should not be interpreted as though cooling were enabled when its mode prerequisite is absent. Document threshold values and whether they come from a cited rule source, a tutorial assumption or site-specific commissioning. Before comparing values, check quantity kinds, units, finite samples and timestamps. Celsius and Fahrenheit require a conversion with an offset, not raw-number comparison.

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### fdd-missing-data — verified

**Key:** Unknown: required evidence is insufficient

**Taught in:** `lesson-8` / `lesson-8-evaluation-evidence` — Keep conclusions proportional to the evidence.

**Why:** Unknown indicates insufficient or unusable evidence. It is distinct from a supported healthy result or a rule that does not apply.

**Lesson evidence:** Healthy means the evaluated rule condition was not a fault under its prerequisites and data; fault means it was satisfied as a fault condition. Unknown means evidence was insufficient or unusable. Not applicable means the rule does not apply to the system or operating conditions. These outcomes should not be collapsed into a single green status. A useful explanation includes the matched property IDs, evaluated time window, units, threshold, operating context and any unmet prerequisite. Injected 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### fdd-not-applicable — verified

**Key:** Not applicable in that known operating context

**Taught in:** `lesson-8` / `lesson-8-evaluation-evidence` — Keep conclusions proportional to the evidence.

**Why:** Known operating context can make a rule inapplicable. Unknown is reserved for insufficient or unusable evidence.

**Lesson evidence:** Healthy means the evaluated rule condition was not a fault under its prerequisites and data; fault means it was satisfied as a fault condition. Unknown means evidence was insufficient or unusable. Not applicable means the rule does not apply to the system or operating conditions. These outcomes should not be collapsed into a single green status. A useful explanation includes the matched property IDs, evaluated time window, units, threshold, operating context and any unmet prerequisite. Injected 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### fdd-explanation-evidence — verified

**Key:** Matched inputs and the evaluated conditions

**Taught in:** `lesson-8` / `lesson-8-evaluation-evidence` — Keep conclusions proportional to the evidence.

**Why:** Matched property IDs, time window, units, threshold, mode context and unmet prerequisites allow a reader to trace a rule conclusion to its evaluated evidence.

**Lesson evidence:** Healthy means the evaluated rule condition was not a fault under its prerequisites and data; fault means it was satisfied as a fault condition. Unknown means evidence was insufficient or unusable. Not applicable means the rule does not apply to the system or operating conditions. These outcomes should not be collapsed into a single green status. A useful explanation includes the matched property IDs, evaluated time window, units, threshold, operating context and any unmet prerequisite. Injected 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### function-not-block — verified

**Key:** Information relationships, distinct from the algorithm

**Taught in:** `lesson-9` / `lesson-9-functions-blocks` — A Function describes information transformation.

**Why:** S223 Function with hasInput/hasOutput describes information relationships. The algorithm implementation is a separate concern.

**Lesson evidence:** The official S223 term is Function. hasInput and hasOutput relate it to the properties whose information it consumes and produces. This describes information transfer or transformation, not the detailed algorithm. An editor may call its record a function block, but that does not create an S223 FunctionBlock class. Controller is an Equipment specialization associated with execution of Functions through executes. Keep the host, the algorithm reference and the property bindings distinct. A sensor o

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### function-controller-executes — verified

**Key:** executes

**Taught in:** `lesson-9` / `lesson-9-functions-blocks` — A Function describes information transformation.

**Why:** Controller and Function are distinct resources; executes associates the controller with the Function it runs.

**Lesson evidence:** The official S223 term is Function. hasInput and hasOutput relate it to the properties whose information it consumes and produces. This describes information transfer or transformation, not the detailed algorithm. An editor may call its record a function block, but that does not create an S223 FunctionBlock class. Controller is an Equipment specialization associated with execution of Functions through executes. Keep the host, the algorithm reference and the property bindings distinct. A sensor o

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope, evidence_or_data_semantics_reviewed

### function-binding-separation — verified

**Key:** Host, Function, properties and implementation reference

**Taught in:** `lesson-9` / `lesson-9-functions-blocks` — A Function describes information transformation.

**Why:** Keep the executing host, information bindings and algorithm reference separate so each role can be traced.

**Lesson evidence:** The official S223 term is Function. hasInput and hasOutput relate it to the properties whose information it consumes and produces. This describes information transfer or transformation, not the detailed algorithm. An editor may call its record a function block, but that does not create an S223 FunctionBlock class. Controller is an Equipment specialization associated with execution of Functions through executes. Keep the host, the algorithm reference and the property bindings distinct. A sensor o

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### cdl-elementary-composite — verified

**Key:** Elementary: defined operation; composite: wired instances

**Taught in:** `lesson-9` / `lesson-9-cdl-cxf` — A language, a block library and an exchange format.

**Why:** An elementary block supplies an operation; a composite connects block instances and exposes an interface. Parameters and wiring affect behavior.

**Lesson evidence:** Control Description Language (CDL) expresses control logic using typed connectors, parameters and blocks. An elementary block provides a defined operation. A composite block connects instances and exposes an interface; its behavior depends on both its internal wiring and its parameters. Two blocks with similar labels need not have the same interface or semantics. This course uses the Standard 231 vocabulary bundled with the pinned ace-cdl-explorer crates and their CXF core. Control eXchange Form

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### cxf-exchange — verified

**Key:** A JSON-LD control exchange representation

**Taught in:** `lesson-9` / `lesson-9-cdl-cxf` — A language, a block library and an exchange format.

**Why:** CXF is the Control eXchange Format, an exchange representation. Exporting it does not mean the sequence is running.

**Lesson evidence:** Control Description Language (CDL) expresses control logic using typed connectors, parameters and blocks. An elementary block provides a defined operation. A composite block connects instances and exposes an interface; its behavior depends on both its internal wiring and its parameters. Two blocks with similar labels need not have the same interface or semantics. This course uses the Standard 231 vocabulary bundled with the pinned ace-cdl-explorer crates and their CXF core. Control eXchange Form

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### cdl-231-distinction — verified

**Key:** Separate control-language and building-model roles

**Taught in:** `lesson-9` / `lesson-9-cdl-cxf` — A language, a block library and an exchange format.

**Why:** CDL/231 and S223 have related but distinct roles. The building graph and control block vocabulary should not be conflated.

**Lesson evidence:** Control Description Language (CDL) expresses control logic using typed connectors, parameters and blocks. An elementary block provides a defined operation. A composite block connects instances and exposes an interface; its behavior depends on both its internal wiring and its parameters. Two blocks with similar labels need not have the same interface or semantics. This course uses the Standard 231 vocabulary bundled with the pinned ace-cdl-explorer crates and their CXF core. Control eXchange Form

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### cdl-signal-units — verified

**Key:** Explicit compatible scaling at the interface

**Taught in:** `lesson-9` / `lesson-9-control-execution` — Read the complete signal path.

**Why:** Signal interfaces need compatible type and scale. A percentage range cannot be silently consumed as a unit interval.

**Lesson evidence:** In the reference, u_s is the supply-temperature setpoint input, u_m is the measured supply temperature at the actual outlet, and y is the valve command. Follow each connector to its property rather than selecting a point because the name looks plausible. A 0–100 percent signal needs explicit scaling before a 0–1 interface consumes it. Before execution, check the control action, limits, initialization, timing and plant assumptions. Exported text, structural validation and execution are separate e

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### cdl-sequence-evidence — verified

**Key:** The checked structure, with execution still unproven

**Taught in:** `lesson-9` / `lesson-9-control-execution` — Read the complete signal path.

**Why:** Exchange validity and runtime execution are different evidence. Structural checks do not demonstrate controller execution or plant response.

**Lesson evidence:** In the reference, u_s is the supply-temperature setpoint input, u_m is the measured supply temperature at the actual outlet, and y is the valve command. Follow each connector to its property rather than selecting a point because the name looks plausible. A 0–100 percent signal needs explicit scaling before a 0–1 interface consumes it. Before execution, check the control action, limits, initialization, timing and plant assumptions. Exported text, structural validation and execution are separate e

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope

### cdl-control-action — verified

**Key:** Action, limits, timing, initialization and plant assumptions

**Taught in:** `lesson-9` / `lesson-9-control-execution` — Read the complete signal path.

**Why:** These details shape signal response and behavior. A Function name or exported sequence alone does not establish them.

**Lesson evidence:** In the reference, u_s is the supply-temperature setpoint input, u_m is the measured supply temperature at the actual outlet, and y is the valve command. Follow each connector to its property rather than selecting a point because the name looks plausible. A 0–100 percent signal needs explicit scaling before a 0–1 interface consumes it. Before execution, check the control action, limits, initialization, timing and plant assumptions. Exported text, structural validation and execution are separate e

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### simulation-boundary-input — verified

**Key:** Boundary inputs to the experiment

**Taught in:** `lesson-10` / `lesson-10-model-boundaries` — Declare the question and the boundaries.

**Why:** Prescribed temperatures are boundary conditions, not predictions of room or chiller dynamics.

**Lesson evidence:** A semantic graph can identify the equipment, paths, measurements and commands needed by a simulation. It does not supply every physical parameter or guarantee support for every catalog class. Flows, storage volumes, source temperatures and boundary conditions must be stated for the model that will run. The educational reference uses prescribed return-air and chilled-water-reservoir temperatures. Those are boundary inputs, not predictions of room or chiller dynamics. Branch and parallel-path exam

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### simulation-unsupported-class — verified

**Key:** A supported physical component model, or a diagnostic

**Taught in:** `lesson-10` / `lesson-10-model-boundaries` — Declare the question and the boundaries.

**Why:** Semantic presence does not supply a physical model. Unsupported components should be mapped deliberately or reported rather than guessed.

**Lesson evidence:** A semantic graph can identify the equipment, paths, measurements and commands needed by a simulation. It does not supply every physical parameter or guarantee support for every catalog class. Flows, storage volumes, source temperatures and boundary conditions must be stated for the model that will run. The educational reference uses prescribed return-air and chilled-water-reservoir temperatures. Those are boundary inputs, not predictions of room or chiller dynamics. Branch and parallel-path exam

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope, evidence_or_data_semantics_reviewed

### simulation-flow-boundary — verified

**Key:** Specify enough flow and boundary information

**Taught in:** `lesson-10` / `lesson-10-model-boundaries` — Declare the question and the boundaries.

**Why:** A branch needs enough hydraulic information to determine behavior. Missing boundary data should not be replaced with an unstated assumption.

**Lesson evidence:** A semantic graph can identify the equipment, paths, measurements and commands needed by a simulation. It does not supply every physical parameter or guarantee support for every catalog class. Flows, storage volumes, source temperatures and boundary conditions must be stated for the model that will run. The educational reference uses prescribed return-air and chilled-water-reservoir temperatures. Those are boundary inputs, not predictions of room or chiller dynamics. Branch and parallel-path exam

**Distractors:** Distractors are wrong, but one or more are weak/obvious straw alternatives; improve with a realistic nearby misconception.

**Flags:** evidence_or_data_semantics_reviewed

### simulation-loop-path — verified

**Key:** Measurement → decision → command → physical response

**Taught in:** `lesson-10` / `lesson-10-feedback-response` — Follow measurement, decision and physical response.

**Why:** A loop links a measured property and desired value through control logic and an actuator to a later process response.

**Lesson evidence:** A closed loop compares a measured property with a desired value, produces an actuator command, and changes the process observed by later measurements. The semantic bindings must connect all of those steps to the intended resources. Replacing the supply-outlet observation with another temperature can change the apparent loop behavior without changing the controller code. For an achievable target, compare the measured and desired values with the valve response after a perturbation. Saturation can 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### simulation-achievable-target — verified

**Key:** Capacity, action, bindings and model assumptions

**Taught in:** `lesson-10` / `lesson-10-feedback-response` — Follow measurement, decision and physical response.

**Why:** Saturation can reflect an unreachable target, wrong action or binding, or assumptions that need review. A plot scale cannot correct the cause.

**Lesson evidence:** A closed loop compares a measured property with a desired value, produces an actuator command, and changes the process observed by later measurements. The semantic bindings must connect all of those steps to the intended resources. Replacing the supply-outlet observation with another temperature can change the apparent loop behavior without changing the controller code. For an achievable target, compare the measured and desired values with the valve response after a perturbation. Saturation can 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### simulation-binding-substitution — verified

**Key:** The loop response, despite unchanged controller code

**Taught in:** `lesson-10` / `lesson-10-feedback-response` — Follow measurement, decision and physical response.

**Why:** Using a different observed location changes what the loop measures and can alter its response without changing controller code.

**Lesson evidence:** A closed loop compares a measured property with a desired value, produces an actuator command, and changes the process observed by later measurements. The semantic bindings must connect all of those steps to the intended resources. Replacing the supply-outlet observation with another temperature can change the apparent loop behavior without changing the controller code. For an achievable target, compare the measured and desired values with the valve response after a perturbation. Saturation can 

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** none

### simulation-energy-sign — verified

**Key:** Opposite signs for the two fluids

**Taught in:** `lesson-10` / `lesson-10-interpret-results` — Ask what the experiment establishes.

**Why:** Energy transferred out of one fluid enters the other with the opposite sign under a consistent convention.

**Lesson evidence:** Compare trends with energy and mass accounting, boundary exchanges and diagnostics. Initial air/water temperatures and storage volumes affect transients; a prescribed boundary remains prescribed even when an internal state changes. A signed coil heat transfer must enter the two fluid balances with opposite signs. A plausible trace does not establish a calibrated plant model, a commissioned sequence or installed-system performance. Record inputs and source revisions so the experiment can be repea

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed

### simulation-plausible-trace — verified

**Key:** A result conditional on model and inputs

**Taught in:** `lesson-10` / `lesson-10-interpret-results` — Ask what the experiment establishes.

**Why:** A plausible trace is conditional on assumptions and inputs. It does not establish calibrated equipment or commissioned operation.

**Lesson evidence:** Compare trends with energy and mass accounting, boundary exchanges and diagnostics. Initial air/water temperatures and storage volumes affect transients; a prescribed boundary remains prescribed even when an internal state changes. A signed coil heat transfer must enter the two fluid balances with opposite signs. A plausible trace does not establish a calibrated plant model, a commissioned sequence or installed-system performance. Record inputs and source revisions so the experiment can be repea

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** runtime_or_projection_claim_reviewed_against_scope, evidence_or_data_semantics_reviewed

### simulation-repeatability — verified

**Key:** Inputs, boundaries and model/source revisions

**Taught in:** `lesson-10` / `lesson-10-interpret-results` — Ask what the experiment establishes.

**Why:** Recording inputs and revisions makes the experiment repeatable and clarifies which assumptions produced the result.

**Lesson evidence:** Compare trends with energy and mass accounting, boundary exchanges and diagnostics. Initial air/water temperatures and storage volumes affect transients; a prescribed boundary remains prescribed even when an internal state changes. A signed coil heat transfer must enter the two fluid balances with opposite signs. A plausible trace does not establish a calibrated plant model, a commissioned sequence or installed-system performance. Record inputs and source revisions so the experiment can be repea

**Distractors:** All three distractors are relevant neighboring concepts or recognizable modeling mistakes; each conflicts with the taught distinction stated in the explanation.

**Flags:** evidence_or_data_semantics_reviewed


## Specific distractor and wording findings

- **semantic-ecosystem-haystack:** Wrong answers are remote categories (protocol, shape language, geometry), so they are conspicuously implausible; replace at least two with nearby misconceptions such as tag vocabulary without data formats, or formats/APIs without ontology terms.
- **cnx-inference-purpose:** The three alternatives (length, unit, measured flow) are easy category mismatches; replace with realistic graph confusions, e.g. directed connectedTo, endpoint association, or authored-vs-inferred adjacency.
- **shacl-shapes-purpose:** Field calibration, transport addressing, and solver equations are outside the SHACL neighborhood; use distractors that confuse shapes with SHACL rules, reports, or application profiles.
- **semantic-ecosystem-alignment:** The alternatives vary in plausibility; label identity and relation direction are useful, while universal shape substitution is too absolute. Make each a realistic mapping error.
- **brick-point-v-sensor:** Distinction is useful, but the categorical phrasing “A Point describes information; a Sensor observes a property” compresses ontology-specific modeling choices; retain “in this lesson/view” to avoid implying every Brick Point is always a Sensor counterpart.

Three concrete answer-length/distractor rewrites are recorded in the JSON `pedagogicalFindings.answerLengthRewriteExamples`. They preserve semantic content, keep each correct answer attached to its text, and improve parallelism without padding.

## Pinned ontology checks

I checked the repository-pinned `ontology/223p.ttl` and `ontology/brick/Brick-only-1.5.0.ttl` for the special assertions raised in the handoff: Brick 1.4.0 deprecation metadata and REC guidance; `hasPoint`, `feeds`, and `hasPart` mappings; S223 `hasSetpoint`/`hasAspect`; `cnx` inference rules; connection-point direction; and property/location distinction. The question-specific mapped lesson section remains the primary teaching evidence, and the answer text is captured per ID in the JSON.
