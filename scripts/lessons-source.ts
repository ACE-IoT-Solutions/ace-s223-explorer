import type { Lesson, LessonCodeExample } from '../web/src/data/content';
import { lessonSources as sources } from '../web/src/lib/learning-citations';
import evidence from '../web/src/data/lesson-evidence.json' with { type: 'json' };
import supplements from '../web/src/data/lesson-supplements.json' with { type: 'json' };
import depth from '../web/src/data/lesson-depth.json' with { type: 'json' };
import depthEvidence from '../web/src/data/lesson-depth-evidence.json' with { type: 'json' };
const illustrated = depthEvidence as Record<string, LessonCodeExample>;


/** Original standards-centred teaching; source and human review status live in verification/c-followups.md. */
export const sourceLessons: Lesson[] = [
 {id:'lesson-1',title:'ASHRAE Standard 223: a model of building meaning',summary:'Use identifiers and relationships to explain a building system, then distinguish a model check from evidence about the building.',sources:sources('ashrae-223-publication','pinned-ontology','w3c-rdf','brick-schema','rec-model','haystack','bacnet'),sections:[
  {id:'lesson-1-standard-status',heading:'What Standard 223 describes',body:[
   'ASHRAE develops standards for building services. Its Standard 223, Semantic Data Model for Analytics and Automation Applications in Buildings, describes equipment, spaces, measurements and controls through a machine-readable graph. For example, an application can follow an air path to the exact sensor interface rather than guess what a point name means.',
   'ANSI/ASHRAE Standard 223-2026 is published. ASHRAE announced its availability in the December 4, 2026 Standards Actions publication notice. This course uses the pinned public ontology for learning; its revision identifies the model snapshot separately from the standard edition. The complete ontology IRI is http://data.ashrae.org/standard223/1.0/model/all. The shared term namespace is http://data.ashrae.org/standard223#.'
   ,...depth['lesson-1-standard-status']
  ],termIds:['semantic-model','ontology','entity'],...evidence['lesson-1']},
  {id:'lesson-1-rdf-identity',heading:'Resources, statements and evidence',body:[
   'An RDF statement has a subject, predicate and object. An IRI identifies a resource; a label helps a person read it. Two sensors can share a label and remain different resources. Stable IRIs keep relationships attached to the intended resource when a display name changes.',
   'Conformance means that the submitted graph satisfies the constraints of the declared model and validation profile. Read the chosen source version, report scope and findings together: the same graph can be checked against different versions or additional application shapes. Installation, calibration and commissioning use separate field evidence.'
   ,...depth['lesson-1-rdf-identity']
  ],termIds:['rdf','triple','iri','validation','verification']},
  {id:'lesson-1-semantic-ecosystem',heading:'How the neighboring technologies fit',body:[
   'Brick supplies building classes, Points and application-oriented relationships. RealEstateCore (REC) supplies complementary real-estate concepts, including spaces. Their alignments help relate models, but sharing a label does not make two classes interchangeable. Standard 223 adds detailed connection interfaces, conveyed media and information relationships.',
   'Haystack provides a tag-based ontology together with data types, formats and APIs for built-environment information. BACnet is a building-automation communications standard. A BACnet object reference can tell an application where to obtain a value; the semantic graph explains what that value means. Neither a protocol address nor a collection of tags automatically supplies all the Standard 223 relationships.'
   ,...depth['lesson-1-semantic-ecosystem']
  ],termIds:['brick','rec','external-reference','bacnet','context']}
 ]},
 {id:'lesson-2',title:'Interfaces, media and inferred paths',summary:'Describe where things connect, what flows, and how explicit connection facts support derived paths.',sources:sources('pinned-ontology','open223-modeling','open223-inference','s223-connections','s223-interfaces','s223-path-relations','s223-media'),sections:[
  {id:'lesson-2-interfaces',heading:'Model the interface, not just the equipment',body:[
   'Equipment, DomainSpaces and Junctions are Connectables. A ConnectionPoint belongs to exactly one Connectable and describes an interface such as a flange or terminal. A Connection represents the conveying path: a Duct for air, a Pipe for a fluid, or a Conductor for electricity. A fan symbol touching a line is not a substitute for these relationships.',
   'Direction comes from InletConnectionPoint, OutletConnectionPoint or BidirectionalConnectionPoint. hasMedium identifies the conveyed medium. hasRole adds functional meaning such as supply or heating; it does not mean inlet or outlet. At an assembly boundary, mapsTo relates the contained component interface to the corresponding parent interface.'
   ,...depth['lesson-2-interfaces']
  ],termIds:['equipment','connectable','connection-point','has-connection-point','connects-at','inlet-connection-point','outlet-connection-point','bidirectional-connection-point','connection','duct','pipe','conductor','maps-to'],...evidence['lesson-2']},
  {id:'lesson-2-medium-paths',heading:'Follow each medium through its own circuit',body:[
   'The reference coil couples an air path and a chilled-water path. Trace each medium through its own interfaces and connections. The coil exchanges heat between the two circuits while their air and water paths remain separate. The model distinguishes general water from service-specific chilled water and hot water.',
   'Substance-Medium organizes conveyed matter, energy and information. Mixtures use composedOf to reach constituent Property records; ofConstituent identifies the component described by each record. This makes composition explicit for media such as air or glycol solutions. A compatible connection then depends on declared medium relationships and constituent evidence, rather than the spelling of a medium label.'
   ,...depth['lesson-2-medium-paths']
  ],termIds:['medium','has-medium','constituent','mixture','composed-of','of-constituent','of-substance','topology'],turtleExample:illustrated['lesson-2-medium-composition']},
  {id:'lesson-2-asserted-inferred',heading:'Read a connection from several perspectives',body:[
   'cnx records adjacency used by connection rules. More specific relationships describe the same modeled arrangement from different perspectives: hasConnectionPoint associates the owner with its interface, connectsAt associates a Connection with an endpoint, and connectsThrough associates a ConnectionPoint with its Connection.',
   'connectedTo describes a directed relationship between Connectables. Inference can derive such relationships from the connection and direction facts. Inspect which statements were authored and which were derived; an inferred path is not a measured flow rate. Reversing a direction class changes the meaning the rules can derive, even if the drawing stays in place.'
   ,...depth['lesson-2-asserted-inferred']
  ],termIds:['inference','cnx','connected-to','connected-from','connected','connected-through','connects-through','topology'],turtleExample:supplements['lesson-2-asserted-inferred']}
 ]},
 {id:'lesson-3',title:'Assemblies, Systems and served spaces',summary:'Choose physical containment, logical membership and space relationships for the question the model must answer.',sources:sources('pinned-ontology','open223-modeling','open223-patterns','s223-roles','s223-zone'),sections:[
  {id:'lesson-3-assemblies-systems',heading:'Containment and membership answer different questions',body:[
   'The physical AirHandlingUnit contains internal components such as its filter, coil, fan, dampers and valve. contains records that assembly relationship. The mixing Junction is a Connectable and can be contained without becoming Equipment. Child-to-parent mapsTo relationships expose the actual component interfaces at the AHU boundary.',
   'A System is a logical collection assembled for a task. hasMember relates it to members without saying that a physical enclosure contains them. A collection can include equipment serving the same process while those devices occupy different rooms. AirHandlingUnit is an Equipment class, not a subclass of System. Inspect the graph relation before interpreting a visible frame.'
   ,...depth['lesson-3-assemblies-systems']
  ],termIds:['composition','junction','system','has-member','maps-to'],...evidence['lesson-3']},
  {id:'lesson-3-roles-domains',heading:'State function and service explicitly',body:[
   'A class says what kind of entity is modeled. A role says how it functions in context: a supply interface and a return interface can both carry air but serve different purposes. hasRole links a resource to a value such as Role-Supply. The connection-point direction class and the role describe different facts about that same interface.',
   'EnumerationKind organizes permitted values into a hierarchy. EnumerationKind-Role groups functional roles; EnumerationKind-Occupancy groups occupancy meanings. Choosing a specific value preserves its broader category, allowing a constraint or query to work at the needed level of detail. A Domain similarly identifies a service such as HVAC, lighting or plumbing, so one physical room can have several service DomainSpaces.'
   ,...depth['lesson-3-roles-domains']
  ],termIds:['role','enumeration-kind','domain','medium'],turtleExample:supplements['lesson-3-roles-domains']},
  {id:'lesson-3-space-zone',heading:'Separate the room, its service domain and its control grouping',body:[
   'PhysicalSpace describes architectural space. contains can nest a room within a floor, while encloses relates a PhysicalSpace to its service DomainSpace. A DomainSpace describes the portion or whole of a PhysicalSpace associated with one service domain and can participate in connections.',
   'A Zone groups DomainSpaces or other Zones for a service or control purpose, using hasDomainSpace or hasZone. It is neither a synonym for a room nor an air volume merely because its label says zone. In the reference, Office zone is the label of a PhysicalSpace enclosing the air DomainSpace; read its RDF class rather than inferring a class from that label.'
   ,...depth['lesson-3-space-zone']
  ],termIds:['physical-space','domain-space','zone','domain'],turtleExample:supplements['lesson-3-space-zone']}
 ]},
 {id:'lesson-4',title:'Authoring, inference and model exchange',summary:'Build a model from evidence, check its constraints, and exchange its graph without confusing validation with a site survey.',sources:sources('pinned-ontology','open223-inference','buildingmotif','w3c-shacl','w3c-rdf'),sections:[
  {id:'lesson-4-authoring-workflow',heading:'Begin with a modeling question and evidence',body:[
   'Decide which application question the model should answer: for example, which air interface is observed by a supply-temperature sensor? Identify the equipment, interface, property and source evidence needed to answer it. Assign stable identities, then add the smallest set of accurate relationships before broadening the scope.',
   'A template captures a reusable graph pattern and leaves parameters for project-specific resources. An AHU pattern can require identifiers for the handler, fan and interfaces; binding those parameters creates a concrete graph with the same relationship structure. BuildingMOTIF composes such templates and can validate their output. Review the bindings against site evidence, then use the resulting graph as the next authoring step.'
   ,...depth['lesson-4-authoring-workflow']
  ],termIds:['semantic-model','template','iri','verification'],...evidence['lesson-4']},
  {id:'lesson-4-shacl-reports',heading:'Use findings to repair specific facts',body:[
   'SHACL shapes describe constraints on a graph. A finding identifies a focus node and a failed condition, often including a path and severity. If a connection point is missing a medium, find that exact interface and determine which medium the real path carries; copying a nearby value without checking can create a different error.',
   'Read all findings, including warnings and information. Also check whether evaluation completed and whether the submitted graph is relevant to the selected model profile. An empty report for unrelated RDF does not certify a building model. Rule-derived statements may help complete a graph, but they remain conclusions from the modeled facts, not new field observations.'
   ,...depth['lesson-4-shacl-reports']
  ],termIds:['shacl','shape','validation-report','severity','inference'],turtleExample:supplements['lesson-4-shacl-reports'],demo:{kind:'validate-rdf',title:'Check a versioned AHU graph',src:'models/ahu-reference-a13.ttl',sourcePath:'verification/corpus/a13-single-duct-vav-7866e8a8775f.ttl'}},
  {id:'lesson-4-model-exchange',heading:'Exchange graphs while retaining their meaning',body:[
   'Turtle serializes an RDF graph. Prefixes shorten IRIs without changing identity. A dataset can also contain named graphs, for example to separate a standards model from application layout or source metadata; TriG can preserve that dataset structure. Copying only the default graph does not preserve all named-graph information.',
   'Keep a record of source version, transformations and validation scope with exchanged models. When an application cannot edit unfamiliar RDF, preserving it read-only is safer than silently dropping statements. Importing or downloading a file establishes exchange, while successful reconstruction, model checks and field verification answer separate questions.'
   ,...depth['lesson-4-model-exchange']
  ],termIds:['serialization','rdf-preservation','validation','context'],turtleExample:illustrated['lesson-4-dataset-example']}
 ]},
 {id:'lesson-5',title:'Properties, exact observations and actuation',summary:'Describe what a value represents, where it is observed, and how a command or external reference relates to equipment.',sources:sources('pinned-ontology','qudt-units','bacnet','open223-modeling','s223-properties','s223-enumerations','s223-external'),sections:[
  {id:'lesson-5-property-kinds',heading:'Choose a value model that matches the meaning',body:[
   'A QuantifiableObservableProperty can represent measured temperature with a quantity kind and unit. A QuantifiableActuatableProperty can represent a valve command. Both specialize QuantifiableProperty, so quantities and units remain available while their observable or actuatable role is explicit.',
   'EnumerableProperty uses an enumeration family and selected value instead of a continuous quantity. For example, an EnumeratedObservableProperty can report Occupied-True from the occupancy family; an EnumeratedActuatableProperty can carry a declared enable or mode command. The property class identifies the information role, and hasEnumerationKind identifies the permitted value family.',
   'hasAspect adds context to a property: Aspect-Setpoint can identify a desired-value interpretation. hasSetpoint relates the controlled property to its setpoint property, while hasDeadband relates a setpoint to its allowed variation range. The measured supply temperature and its desired value are therefore distinct resources linked by an explicit relation.'
   ,...depth['lesson-5-property-kinds']
  ],termIds:['property','observable-property','actuatable-property','quantity-kind','unit','enumerable-property','aspect','has-aspect','setpoint','has-setpoint','deadband','quantifiable-property','quantifiable-observable-property','quantifiable-actuatable-property'],...evidence['lesson-5'],additionalExamples:[illustrated['lesson-5-aspect-example']]},
  {id:'lesson-5-observation-location',heading:'Put the observation at its actual interface',body:[
   'A Sensor observes a property and hasObservationLocation identifies where that observation applies. The reference supply-air temperature is located at the AHU supply outlet ConnectionPoint. That interface hasProperty the measured property; the sensor observes the same property at the same location. A value elsewhere in the air path must not be substituted merely because its name includes temperature.',
   'A differential sensor needs two locations: the observation location and hasReferenceLocation for the baseline. A pressure difference across a pump is not the absolute pressure at its outlet. Trace both interfaces and the property definition before interpreting the sign or comparing values.'
   ,...depth['lesson-5-observation-location']
  ],termIds:['sensor','connection-point','differential-sensor','property'],turtleExample:supplements['lesson-5-observation-location']},
  {id:'lesson-5-actuation-references',heading:'Connect a value to action and to its data source',body:[
   'An Actuator acts on Equipment through actuates. In the hot-water example, a valve actuator acts on the valve and is actuatedByProperty its command property. Follow the chain from a Function output property to the actuator and its physical target. This separates the information being sent from the device that moves and the equipment it changes.',
   'hasExternalReference links a property to an external telemetry reference. A BACnetExternalReference can identify device, object and property information using the BACnet vocabulary. The semantic property supplies the measurement meaning; the external reference supplies device/object/property addressing. A consumer combines that mapping with its connection settings and the sample’s time and quality.'
   ,...depth['lesson-5-actuation-references']
  ],termIds:['actuator','actuatable-property','external-reference','bacnet','telemetry'],turtleExample:supplements['lesson-5-actuation-references']}
 ]},
 {id:'lesson-6',title:'Brick, REC and detailed S223 topology',summary:'Relate an application-oriented Brick view to exact connection interfaces and explain what a projection preserves or omits.',sources:sources('pinned-ontology','brick-schema','brick-pinned','brick-relationships','s223-connections','brick-release-1-4','rec-model'),sections:[
  {id:'lesson-6-brick-alignment',heading:'Use complementary abstractions deliberately',body:[
   'Brick organizes building entities and Points for applications. Its v1.4.0 release includes S223 extension and mapping work; the connection guide describes using that alignment for detailed interfaces and conveying paths. Inspect the model’s imports to see which alignment vocabulary it uses. Brick equipment-level relationships and S223 interface detail answer different application questions.',
   'The pinned Brick 1.5 file records Space and HVAC_Zone as deprecated since 1.4.0, with REC Space and HVACZone replacements. This portal chooses to project an HVAC S223 Zone as REC HVACZone and its service DomainSpace as REC Zone. These two projections are portal policy: the pinned Brick–223 alignment does not declare these Zone and DomainSpace translations. They remain distinct source resources: the service-area endpoint and its logical grouping have different meanings. Physical spatial hierarchy uses REC hasPart/isPartOf, while Zone grouping uses REC includes so the group does not become a second physical parent. Source IRIs let a reader trace those declared mapping choices back to the source graph.'
   ,...depth['lesson-6-brick-alignment']
  ],termIds:['brick','rec','brick-class','source-identity'],...evidence['lesson-6']},
  {id:'lesson-6-points-feeds',heading:'Distinguish a Point from equipment and from a path',body:[
   'A Brick Point describes a measurement, command, setpoint or related information resource. hasPoint associates it with the entity it describes. A physical temperature Sensor in an S223 graph and a Brick temperature Point are different modeling roles, even when an application shows them together.',
   'The portal separates internal leafFlows from aggregateFlows. Leaf paths retain internal equipment adjacency; aggregate paths lift through physical containment and mapped interfaces. The Brick relationships and Turtle retain internal leaf feeds as well as aggregate feeds, such as AHU to VAV to served space; the collapsed view emphasizes the aggregates. Each path retains its actual medium and evidence. Junction traversal is supported; ambiguous directions or media produce diagnostics instead of guessed paths.'
   ,...depth['lesson-6-points-feeds']
  ],termIds:['brick-relationship','has-point','feeds','sensor','maps-to'],turtleExample:supplements['lesson-6-points-feeds']},
  {id:'lesson-6-container-views',heading:'Compare the expanded model with its application view',body:[
   'An expanded AHU shows its fan, coil, dampers, interfaces and paths. Equipment composition uses Brick hasPart; a logical S223 System projects to Brick Collection and its membership uses REC includes. Spatial composition uses REC hasPart/isPartOf. The collapsed view keeps aggregate equipment relationships while the leaf-flow record preserves the internal circuit.',
   'The projection derives Point classes from property roles, quantities, media and exact observation locations. Junction-port observations lift to containing equipment, and actuator commands follow their physical targets. Supported Brick-class recipes create actual S223 resources; unsupported or ambiguous class choices return diagnostics. Review each recipe’s created composition and complete application-specific details before checking conformance.'
   ,...depth['lesson-6-container-views']
  ],termIds:['has-part','system','has-member','semantic-view','diagnostic']}
 ]},
 {id:'lesson-7',title:'Reading graphics without losing graph meaning',summary:'Trace symbols, service lines and displayed values to their resources while keeping routing and data quality explicit.',sources:sources('pinned-ontology','w3c-rdf','s223-connections','portal-model-basis'),sections:[
  {id:'lesson-7-graphic-identity',heading:'Read the symbol, interface and source together',body:[
   'A useful generated graphic keeps each symbol and visible value connected to its source identity. Distinct fan, coil, damper and sensor symbols help a reader recognize equipment, but the graph supplies the class, interface and relationship evidence. A sensor leader should end at the location it observes, not simply the nearest equipment rectangle.',
   'For the reference supply-temperature sensor, follow hasObservationLocation to the AHU supply outlet, then follow the property observed there. This distinguishes supply temperature from mixed air, coil discharge and downstream terminal temperature even when several temperatures share the same unit.'
   ,...depth['lesson-7-graphic-identity']
  ],termIds:['graphic','source-identity','connection-point','sensor'],...evidence['lesson-7']},
  {id:'lesson-7-route-presentation',heading:'A route is presentation of a modeled path',body:[
   'Topology records connected resource identities. The editor canvas has its own coordinates and authored route waypoints. The generated P&ID independently derives topology, placement, engineering symbols and routes from RDF; it does not reuse those editor positions or bends. Moving an editor fan without changing RDF therefore leaves the generated layout unchanged.',
   'A missing graph connection and an awkward editor route are different problems. Repair the model when an interface is unconnected; edit the authoring geometry when the editor path is hard to read. Regenerating a P&ID uses its own layout process. Shared geometric routing functions do not make the two drawings share positions. Neither a line crossing nor icon proximity creates a semantic connection.'
   ,...depth['lesson-7-route-presentation']
  ],termIds:['geometry','topology','connection','graphic']},
  {id:'lesson-7-value-quality',heading:'A value needs a time and an interpretation',body:[
   'A value badge needs context: unit, source, timestamp or freshness, and quality. Missing and stale values should remain distinguishable from current values. A retained last sample may be useful, but it should not look like a newly observed condition.',
   'An abnormal value is not automatically a diagnosed fault. A rule may also need operating mode, other measurements and a persistence window. Use the graphic to locate the affected resource and inspect the evidence rather than treating an alarm color as a complete explanation.'
   ,...depth['lesson-7-value-quality']
  ],termIds:['data-quality','telemetry','diagnostic','fdd']}
 ]},
 {id:'lesson-8',title:'APAR: connect AHU fault rules to graph evidence',summary:'Bind research-based AHU rules to exact measurements, operating conditions and time evidence; distinguish a fault from an unmet prerequisite.',sources:sources('pinned-ontology','nist-apar-rules','nist-apar-operation','doe-fdd-overview','qudt-units','w3c-sparql'),sections:[
  {id:'lesson-8-rule-patterns',heading:'A rule begins with a matched pattern',body:[
   'A topology-bound fault rule first identifies the system pattern and required properties. For an AHU temperature check, the coil, airflow path and observed supply interface must refer to the intended equipment. A graph pattern can select those resources reproducibly; a collection of labels that happen to contain SAT cannot replace that match.',
   'A SPARQL pattern used to bind a rule is a query, not an asserted building fact. Keep its matched source resources with the rule explanation. If the pattern cannot match the required topology, report the missing prerequisite rather than inventing a connection or declaring an equipment failure.',
   'AHU Performance Assessment Rules (APAR) are published research rules using temperatures, setpoints, commands and operating proof. This course uses the 28 expressions and numbering in NIST TN1924 Table 2, with operating and temporal guidance from NISTIR7365. For example, rule 27 evaluates `Tma > max(Tra, Toa) + epsilonT`: mixed air exceeds both inlet temperatures by the temperature tolerance. Rule 26 tests the lower bound. The variables refer to matched measurement properties, so the graph and the rule expression can be inspected together. Standard 223 supplies modeling context; it does not prescribe these fault expressions. A supply-temperature property alone cannot replace missing outdoor, return or mixed-air channels needed by another rule.'
   ,...depth['lesson-8-rule-patterns']
  ],termIds:['fdd','topology','property','semantic-model'],...evidence['lesson-8'],additionalExamples:[illustrated['lesson-8-temperature-query']]},
  {id:'lesson-8-operating-context',heading:'Specify mode, units, threshold and persistence',body:[
   'A rule is meaningful only under its stated operating conditions. For example, a cooling-performance check should not be interpreted as though cooling were enabled when its mode prerequisite is absent. Document threshold values and whether they come from a cited rule source, a tutorial assumption or site-specific commissioning.',
   'Before comparing values, check quantity kinds, units, finite samples and timestamps. Celsius and Fahrenheit require a conversion with an offset, not raw-number comparison. A rule implementation must either perform a supported conversion or return an explicit incompatible-unit diagnostic. A time window or persistence requirement separates sustained behavior from a brief transient.',
   'APAR distinguishes heating, outdoor-air cooling and mechanical-cooling modes using explicit command and operating evidence. The NIST operating guidance uses smoothing, startup and steady-mode delays, then continuous fault persistence. Missing samples and mode changes interrupt that evidence; an average crossing a limit does not prove the condition persisted. Commissioned minimum outdoor fraction, damper minimum and changeover temperature must be supplied rather than invented.',
   'Keep absolute temperatures separate from temperature differences. Converting an absolute Celsius reading to Fahrenheit needs a scale and offset; converting a tolerance of 2°C multiplies by 1.8 to give a 3.6°F difference, with no offset. NIST recommended tolerances and delays are adjustable research inputs, not universal commissioned limits.'
   ,...depth['lesson-8-operating-context']
  ],termIds:['unit','data-quality','telemetry'],workedExample:{prompt:'Assume APAR27 is applicable after its operating delays. Filtered outdoor, return and mixed-air temperatures are 30°C, 24°C and 35°C, and the tolerance is 2°C. What follows?',reasoning:['The upper mixed-air bound is max(30,24)+2 = 32°C.','The expression 35 > 32 is true, but one evaluated point does not establish continuous persistence.'],answer:'The fault condition is true at that point; a fault outcome additionally needs the configured time evidence. This synthetic calculation does not diagnose a real building.'}},
  {id:'lesson-8-evaluation-evidence',heading:'Keep conclusions proportional to the evidence',body:[
   'Healthy means the evaluated rule condition was not a fault under its prerequisites and data; fault means it was satisfied as a fault condition. Unknown means evidence was insufficient or unusable. Not applicable means the rule does not apply to the system or operating conditions. These outcomes should not be collapsed into a single green status.',
   'A result interface can carry applicability separately from its healthy/fault/unknown state. Read both the applicability and the prerequisite explanation: a known incompatible operating mode or absent required graph sensor differs from a bound sensor whose samples are missing. Neither case is a healthy evaluation of the fault condition.',
   'A useful explanation includes the matched property IDs, evaluated time window, units, threshold, operating context and any unmet prerequisite. Injected sample series can test the rule behavior, but a simulated or synthetic fault is not proof of a fault in the real building. The Control layer identifies its supported Guideline 36 sequence scope and source comparisons; APAR retains its separate NIST rule basis.'
   ,...depth['lesson-8-evaluation-evidence']
  ],termIds:['fdd','diagnostic','verification','data-quality']}
 ]},
 {id:'lesson-9',title:'Functions, CDL blocks and control exchange',summary:'Separate S223 information relationships from the control algorithm, its block composition and its exchange representation.',sources:sources('pinned-ontology','s223-functions','cdl-vocabulary','obc-cdl'),sections:[
  {id:'lesson-9-functions-blocks',heading:'A Function describes information transformation',body:[
   'The official S223 term is Function. hasInput and hasOutput relate it to the properties whose information it consumes and produces. This describes information transfer or transformation, not the detailed algorithm. An editor may call its record a function block, but that does not create an S223 FunctionBlock class.',
   'A Controller is regulating Equipment that executes Functions; the pinned Equipment shape also permits other Equipment to execute Functions. The executes relation identifies the execution host; hasInput and hasOutput identify information properties, while physical connections describe conveyed media. For the reference cooling loop, trace the host to the Function, then the temperature/setpoint inputs and valve-command output. The algorithm reference identifies the control block whose connector meanings complete that information path.',
   'For a published core implementation, the portal also records the actual S231 block class and its typed connector and Parameter records. Its binding profile connects those records to the S223 properties. This keeps building context and algorithm wiring inspectable as separate, linked parts of the graph.'
   ,...depth['lesson-9-functions-blocks']
  ],termIds:['function','function-block','controller','executes'],...evidence['lesson-9']},
  {id:'lesson-9-cdl-cxf',heading:'A language, a block library and an exchange format',body:[
   'Control Description Language (CDL) expresses control logic using typed connectors, parameters and blocks. An elementary block provides a defined operation. A composite block connects instances and exposes an interface; its behavior depends on both its internal wiring and its parameters. Two blocks with similar labels need not have the same interface or semantics.',
   'This course uses the Standard 231 vocabulary bundled with the pinned ace-cdl-explorer crates and their CXF core. Control eXchange Format (CXF) is the JSON-LD exchange representation for block definitions, instances and wiring. A runtime consumes that exchanged graph together with the block library. Preserve class identity, connector direction, data type, array dimensions and units when exchanging a sequence.'
   ,...depth['lesson-9-cdl-cxf']
  ],termIds:['cdl','cxf','elementary-block','composite-block','implementation','unit']},
  {id:'lesson-9-control-execution',heading:'Read the complete signal path',body:[
   'In the reference, u_s is the supply-temperature setpoint input, u_m is the measured supply temperature at the actual outlet, and y is the valve command. Follow each connector to its property rather than selecting a point because the name looks plausible. A 0–100 percent signal needs explicit scaling before a 0–1 interface consumes it.',
   'Before execution, check control action, limits, initialization, timing and plant assumptions. For a two-block sequence, inspect the shared property between the first output and second input, then follow the exposed boundary connectors. Compare the executed outputs with the same composite graph represented in CXF.'
   ,...depth['lesson-9-control-execution']
  ],termIds:['closed-loop','actuatable-property','validation','verification']}
 ]},
 {id:'lesson-10',title:'From a semantic model to a controlled experiment',summary:'Use topology, control bindings and declared boundaries together, then interpret trends without mistaking the model for a building test.',sources:sources('pinned-ontology','portal-model-basis','lbl-mixing-volumes','cdl-vocabulary'),sections:[
  {id:'lesson-10-model-boundaries',heading:'Declare the question and the boundaries',body:[
   'A semantic graph identifies equipment, paths, measurements and commands for a simulation. A physical model then adds flows, storage volumes, source temperatures and boundary conditions. Use those declared inputs together with the exact graph bindings to define the experiment you want to run.',
   'The educational reference uses prescribed return-air and chilled-water-reservoir temperatures. Those are boundary inputs, not predictions of room or chiller dynamics. Branch and parallel-path examples need enough flow and hydraulic information to determine their behavior. Consult the model-basis page for equations, numerical assumptions and the supported component set.'
   ,...depth['lesson-10-model-boundaries']
  ],termIds:['simulation','boundary-condition','topology'],...evidence['lesson-10']},
  {id:'lesson-10-feedback-response',heading:'Follow measurement, decision and physical response',body:[
   'A closed loop compares a measured property with a desired value, produces an actuator command, and changes the process observed by later measurements. The semantic bindings must connect all of those steps to the intended resources. Replacing the supply-outlet observation with another temperature can change the apparent loop behavior without changing the controller code.',
   'For an achievable target, compare measured and desired values with the valve response after a perturbation. An intermediate command has room to move higher or lower within its configured limits. The resulting cooling response depends on the declared plant and actuator behavior; command-space headroom does not guarantee physical capacity. A command held at a limit calls for reviewing capacity, control action and binding; the trend and command together explain more than either one alone.'
   ,...depth['lesson-10-feedback-response']
  ],termIds:['closed-loop','setpoint','actuatable-property','simulation']},
  {id:'lesson-10-interpret-results',heading:'Ask what the experiment establishes',body:[
   'Compare trends with energy and mass accounting, boundary exchanges and diagnostics. Initial air/water temperatures and storage volumes affect transients; a prescribed boundary remains prescribed even when an internal state changes. A signed coil heat transfer must enter the two fluid balances with opposite signs.',
   'A plausible trace does not establish a calibrated plant model, a commissioned sequence or installed-system performance. Record inputs and source revisions so the experiment can be repeated. An unsupported component or underspecified boundary should produce a diagnostic instead of a guessed trajectory; a fault conclusion still requires the rule prerequisites and data taught in the previous lessons.'
   ,...depth['lesson-10-interpret-results']
  ],termIds:['verification','diagnostic','simulation']}
 ]}
];

