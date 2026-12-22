import type { Lab } from './content';

/** Current native-worker exercises; browser evidence and human acceptance are separate. */
export const followupLabs: Lab[] = [
 {
  id:'lab-brick-recipe',title:'Compose a physical AHU with a Brick recipe',
  summary:'Create the basic AHU assembly preset, inspect its real components and mapped interfaces, and compare S223 facts with the Brick projection.',
  objective:'Show how a Brick class recipe creates a real S223 assembly and how contains/mapsTo differ from projected hasPart.',
  lessonIds:['lesson-2','lesson-3','lesson-6'],
  steps:[
   'Open Editor and click **New project**. In the palette choose **Brick**, search for `Air handling`, and choose **Air handling unit**. This optional basic ventilation recipe creates actual S223 content: two dampers, a mixing Junction, a filter and a fan inside the physical AHU.',
   'Select the physical AHU frame and inspect **Contained components**. Locate the fan child whose ID ends in `-fan`, the filter, the mixing Junction and the two inlet dampers. Follow the four internal air connections from the dampers through the mixing Junction and filter to the fan.',
   'In the model records select the fan’s `air-out` Connection point and inspect **Maps to parent port**: it exposes the AHU `supply-air-out` interface. Inspect each inlet damper’s `air-in` mapping to the corresponding AHU outdoor/return inlet. Compare the different child and parent interface identities; each retains its own owner.',
   'Click **Compile model** and inspect the semantic report. Export S223 Turtle. Find the actual AHU `contains` relationships and child-port `mapsTo` assertions. The Junction is a Connectable, not Equipment; the physical components and interfaces remain distinct resources.',
   'Enable **Brick view**, select the AHU frame, and use **Expand selected**. Compare the contained equipment with the collapsed AHU class view. Click **Export Brick Turtle** and inspect the AHU classification and projected equipment `hasPart` statements, keeping their source identities.',
   'Record what the preset establishes: a basic ventilation assembly with real contained components and interface mappings. It has no coil or commissioned heating/cooling controller. A class recipe is a starting pattern, not evidence that this arrangement is installed. Reload the reference before another exercise.'
  ]
 },
 {
  id:'lab-two-block-control',title:'Wire two CDL blocks and read their Functions',
  summary:'Drive both inputs of a real Add block from one Constant output and inspect shared information in Turtle and CXF.',
  objective:'Distinguish a physical host, S223 Functions/properties, typed CDL instances and generated composite wiring.',
  lessonIds:['lesson-5','lesson-9'],
  steps:[
   'Open Editor, click **Load reference**, and select `AHU AirHandlingUnit` in the model records. In the **controls** palette search for `Reals.Sources.Constant` and choose **Constant**. Its host is the selected physical AHU.',
   'In the selected block’s parameter panel, whose heading is its block label followed by **parameters**, set **k real** to `3.5`. Search the controls palette for `CDL.Reals.Add` and choose **Add**. Use **Fit control blocks** if necessary to see both new blocks; the existing reference controller remains separate.',
   'Drag the new Constant’s `y` connector to the new Add’s `u1`, then drag that same `y` connector to `u2`. Inspect both native signal wires. **Project JSON** records two function wires sharing one property identity, rather than two unrelated measurements.',
   'Click **Update CDL composite**. Read the two generated `connect` statements and Constant parameter. Change **Source format** to `CXF JSON-LD` and use **Download CXF JSON-LD** to inspect the same instances and wiring.',
   'Click **Compile model**, then **Export S223 Turtle**. Locate the two new Function resources and the shared information property: the Constant hasOutput and the Add hasInput identify the same information. Keep that signal path separate from the air/water ConnectionPoints of the physical AHU.',
   'Record the implementation classes, host, parameter and shared property ID. Exported text is evidence of this authored composite; a physical controller deployment or plant response needs its own execution evidence. Reload the reference to remove the added blocks.'
  ]
 },
 {
  id:'lab-apar-evidence',title:'Inject synthetic APAR evidence and trace a fault',
  summary:'Evaluate a source-bound mixed-air rule with healthy, persistent fault and missing-evidence series.',
  objective:'Trace APAR27 from its published expression through actual graph bindings, units and tutorial timing to a qualified result.',
  lessonIds:['lesson-4','lesson-5','lesson-8'],
  resources:[
   {label:'Load instrumented AHU',href:'#editor/example/apar-instrumented-ahu'},
   {label:'Open tutorial parameters JSON',href:'models/apar-lab-parameters.json'},
   {label:'Open healthy series JSON',href:'models/apar-lab-healthy.json'},
   {label:'Open fault series JSON',href:'models/apar-lab-mixed-air-high.json'},
   {label:'Open missing-evidence JSON',href:'models/apar-lab-missing.json'}
  ],
  steps:[
   'Use **Load instrumented AHU** above, or select that authored example in Editor. Wait for the project name `Instrumented heating/cooling AHU with graph-bound APAR`. Open **Generated** and wait for the requested layer to finish generating.',
   'In **APAR rule library and evaluation**, open **Model bindings and prerequisites**. Trace outdoor, return and mixed temperatures to their real source properties and sensor locations. Open **Browse the 28 published rules** and locate Rule 27: mixed air above max(return, outdoor) plus temperature tolerance.',
   'Open the tutorial parameters JSON in another tab and copy it into **APAR evaluation parameters → APAR parameters JSON**. This explicitly uses 60-second samples, zero startup/mode delays, a 120-second violation window and no smoothing. These accelerated teaching overrides do not replace the cited research defaults or commissioned settings.',
   'Copy the healthy series JSON into **APAR point series JSON** and click **Evaluate APAR**. Read Rule 27: Applicable, healthy, with the expression false. The declared outdoor/return/mixed temperatures are 30/24/25°C and the tolerance is 2°C.',
   'Replace the input with the fault series JSON and evaluate again. Only the mixed temperature changes to 35°C. The bound is max(30,24)+2 = 32°C; Rule 27 reports a fault after 180 seconds of continuously supplied evidence against the 120-second tutorial requirement.',
   'Replace the series with the missing-evidence JSON (`[]`) and evaluate. Rule 27 becomes unknown with an explanation about missing aligned finite observations. Read applicability separately from state; an unsupported or missing graph prerequisite is a different case.',
   'Record the exact property IDs, rule source, units, parameters and time evidence. These files are deliberately synthetic sample injection: they test rule behavior and do not establish a physical fault or commissioned building alarm.'
  ]
 },
 {
  id:'lab-published-generation',title:'Generate views from a published S223 graph',
  summary:'Load the bundled, pinned Open223 A-2 model and preserve its original graph while generating supported views.',
  objective:'Inspect source-preserving editable recovery, original resource identity and generator prerequisite diagnostics on a published model.',
  lessonIds:['lesson-1','lesson-4','lesson-6','lesson-7'],
  resources:[{label:'Load published VAV RDF',href:'#editor/published/open223-vav'},{label:'Open published model provenance',href:'models/published-open223-vav.source.json'}],
  steps:[
   'In Editor click **Load published VAV RDF**. This loads the pinned Open223 `guideline36-2021-A-2.ttl`; inspect its provenance resource above for commit and checksum. Its filename does not establish Guideline 36 conformance of this portal.',
   'Inspect the recovered editable canvas and model records. Find the source `VAVWithReheat` resource and its original namespace. Compile and export S223 Turtle and an editable dataset to inspect preserved statements, including facts beyond the available form fields. Recovery keeps the original resources rather than substituting the reference example.',
   'Choose **Generated**. Read the semantic report and retain all severities; published examples can have findings under the current pinned profile. Completion, applicability and conformance answer different questions.',
   'Inspect the independent system graphic and S223 Turtle panel. Find `VAVWithReheat` and the original source namespace in the retained graph. Use **Download SVG** and inspect the same source identity; the view derives from the imported RDF rather than unrelated cached editor geometry.',
   'Inspect available Brick, rule and control outputs with their prerequisite diagnostics. An unavailable output identifies an unmet generator prerequisite, not a reason to replace the source graph with the reference model. Return to Editor to export the recovered dataset again or restore the reference.'
  ]
 },
 {
  id:'lab-plant-examples',title:'Compare three authored plant patterns',
  summary:'Open hot-water, chilled-water and dual-path economizer examples and connect their graph patterns to the lessons.',
  objective:'Compare media, spaces, observations, actuation and topology across distinct examples without assuming identical physical solver support.',
  lessonIds:['lesson-2','lesson-3','lesson-5','lesson-7','lesson-10'],
  resources:[{label:'Load hot-water plant',href:'#editor/example/hot-water-plant'},{label:'Load chilled-water plant',href:'#editor/example/chilled-water-plant'},{label:'Load dual-path economizer',href:'#editor/example/economizer-dual-path'}],
  steps:[
   'Use **Load hot-water plant** above, or the **Authored model examples** picker in Editor. Compile the model and inspect the boiler/hot-water medium, nested PhysicalSpaces and S223 Zone. Find the differential-pressure observation and its reference location, enumerated occupancy, actuator and BACnet reference; connect these to lessons 2, 3 and 5.',
   'Load the chilled-water plant. Compile and compare cooling equipment, water interfaces and physical paths with the hot-water case. Inspect exact source identities rather than treating every water temperature or pump as interchangeable.',
   'Load the dual-path economizer. Compile and trace the separate air paths, Junctions, dampers and served space. Compare explicit connectivity and observation locations with the generated graphic and with lesson 7.',
   'For each example record its project name, checked report status and one exact graph relation that differs from the other examples. Authoring/semantic support does not imply every component has a physical solver law; read any simulation diagnostic before interpreting a trend.'
  ]
 }
];
