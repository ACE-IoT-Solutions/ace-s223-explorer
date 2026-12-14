import type {Lesson,LessonSection} from '../web/src/data/content';
import {lessonPresentationOrder,type LearningLayer} from '../web/src/data/layer-learning';
import running from '../web/src/data/layer-learning-evidence.json' with {type:'json'};
const layerByLesson:Record<string,LearningLayer>={'lesson-7':'hmi','lesson-6':'brick','lesson-8':'analytics','lesson-10':'simulation','lesson-9':'control'};
const titles:Record<string,string>={
 'lesson-1':'One model, many uses','lesson-2':'Things, interfaces and connected paths','lesson-3':'Assemblies, Systems and served spaces',
 'lesson-5':'Points: Properties, observations and actuation','lesson-4':'Checking and exchanging the model','lesson-7':'HMI: values at modeled equipment',
 'lesson-6':'Brick: another view of the same model','lesson-8':'Analytics: rules bound to model evidence','lesson-10':'Simulation: review physical inputs',
 'lesson-9':'Control: generate from equipment and points',
};
const scopeConsolidation:Record<string,string>={
 'A useful explanation includes the matched property IDs, evaluated time window, units, threshold, operating context and any unmet prerequisite. Injected sample series can test the rule behavior, but a simulated or synthetic fault is not proof of a fault in the real building. The Control layer identifies its supported Guideline 36 sequence scope and source comparisons; APAR retains its separate NIST rule basis.':'A useful explanation includes the matched Property identities, evaluated time window, units, threshold, operating context and any unmet prerequisite. Inject sample series to test the expression and its time behavior, then restore the healthy series and compare outcomes. The Control layer identifies its Guideline 36 sequence source and scope; APAR retains its separate NIST rule basis.',
 'A plausible trace does not establish a calibrated plant model, a commissioned sequence or installed-system performance. Record inputs and source revisions so the experiment can be repeated. An unsupported component or underspecified boundary should produce a diagnostic instead of a guessed trajectory; a fault conclusion still requires the rule prerequisites and data taught in the previous lessons.':'Record inputs and source revisions so another learner can repeat the experiment. Inspect diagnostics for any unsupported component or underspecified boundary, then compare the resulting trends with the declared equations and assumptions. For an analytics conclusion, follow the same Property identities into the rule prerequisites and time evidence taught earlier.',
};
const exploration:Record<string,string>={
 'lesson-1':'Choose one temperature point you know. What relationships would let two different applications reuse it without guessing its abbreviation?',
 'lesson-2':'Try the live asserted/inferred view. Follow a directed connection back to the exact endpoint and medium facts that support it.',
 'lesson-3':'Choose a room in the model and follow its service DomainSpace and Zone. Explain which relationship you would use for a second service.',
 'lesson-5':'Select the running supply-temperature Property, then follow its sensor, observation location and setpoint into the layer workspace.',
 'lesson-4':'Make one intentional model edit and read the resulting finding or inferred change. Trace the explanation to its named resource.',
 'lesson-7':'Select a temperature on the graphic and follow its source identity. Compare the visible value and quality with the same Property in another layer.',
 'lesson-6':'Expand one Brick container and trace its temperature Point and equipment feeds back to the detailed S223 model.',
 'lesson-8':'Try a healthy series and an injected sensor bias. Compare the matched signals, operating prerequisites and persistent fault condition.',
 'lesson-10':'Change one physical assumption, compare the temperature and command response, then explain which equipment and observation facts stayed shared.',
};
const openings:Record<string,string[]>={
 'lesson-1':[
  'Build one S223 model, then use it for an HMI, Brick view, analytics, simulation and control. Each layer reuses the same equipment, connections and Properties with the settings its task needs. Many settings already come from the model, example defaults or software. Change one modeled fact and inspect which uses change with it.',
  'Start with a familiar BAS point name: `AHU1_SAT`. At another building, SAT might mean supply air at a different interface or use a different unit. A flat list leaves each application to guess again. The graph makes the path explicit: `Sensor → observes → Property ← hasProperty ← ConnectionPoint(Outlet)`. Following the sensor’s `hasObservationLocation` identifies the exact interface. The same Property identity can then connect a controller, a simulated sample, an HMI value, an APAR signal and a Brick Point.',
  'Follow the instrumented AHU throughout this course. Its `Supply air temperature` Property is `urn:pid:apar-instrumented-ahu:entity:supply-temp`. The visible label helps you read it; the shared identity carries its meaning between layers. Use the model-use and settings table to see which facts and settings are already available, then identify any missing inputs.'
 ],
 'lesson-7':['The HMI reads the running model’s equipment, topology, observation locations and Property labels. No new inputs are needed to generate the spatial layout. Simulation or telemetry supplies samples to those already identified Properties. Follow Supply air temperature at the AHU supply outlet, then select it to locate the same resource in the other layers.'],
 'lesson-6':['The Brick layer reads the same running AHU model: equipment, containment, roles, Properties and directed paths. You may add presentation groups to organise a view. Trace Supply air temperature from its S223 observation to its Brick Point; both views retain the source Property IRI.'],
 'lesson-8':['Analytics reads the instrumented AHU’s air path, equipment and ten required signal Properties. The evaluation uses tolerances, operating parameters and time windows. Examples already supply defaults; review their sources and override them only when needed. Supply air temperature remains the same resource used by the HMI, simulation and controller. Inspect a rule’s applicable conditions and matched Property before changing its evaluation context.'],
 'lesson-10':['Simulation reads connected equipment, media, observation locations and the control graph. The run uses design flows, thermal conditions and physical assumptions. Reuse values already supplied by the model or example, then provide or override inputs for the experiment. In the running AHU, the supply-outlet state produces samples for the same Supply air temperature Property used by the HMI and APAR. Change a boundary input to explore another experiment while retaining those model identities.'],
 'lesson-9':['Generated control reads equipment configuration, required points and served relationships from the model. The sequence uses design settings such as flows and setpoints. Review values already supplied by model Properties or the example, and provide only missing inputs. A recognised Guideline 36 configuration selects its supported sequence; authored CDL blocks remain the path for configurations outside that library. The sequence’s required-point bindings give the control, HMI, simulation and analytics one shared Property identity.'],
};
/** Reorder presentation without reassigning stable lesson or section identities. */
export function layerCurriculum(original:Lesson[]):Lesson[]{
 const byId=new Map(original.map(lesson=>[lesson.id,lesson]));
 return lessonPresentationOrder.map(id=>{
  const lesson=byId.get(id)!;
  const snippet=running.snippets[id as keyof typeof running.snippets];
  const sections=lesson.sections.map((section,index):LessonSection=>({
   ...section,demo:section.demo?{...section.demo,title:'Check the running instrumented AHU graph',src:'models/one-model-running.ttl',sourcePath:'web/public/models/one-model-running.ttl'}:undefined,body:index===0?[...(openings[id]??[]),...section.body.map(paragraph=>scopeConsolidation[paragraph]??paragraph)]:[...section.body.map(paragraph=>scopeConsolidation[paragraph]??paragraph),...(index===lesson.sections.length-1&&exploration[id]?[exploration[id]!]:[])],
   turtleExample:index===0?{...snippet,format:'turtle'}:undefined,additionalExamples:undefined,
   layer:index===0?layerByLesson[id]:undefined,layerTable:id==='lesson-1'&&index===0,
   sensorTrace:id==='lesson-1'&&index===0,
   interactive:section.id==='lesson-2-asserted-inferred'||section.id==='lesson-3-space-zone'?'inference':undefined,
  }));
  if(id==='lesson-9')sections.push({id:'lesson-9-generated-sequences',g36Source:true,heading:'Recognise equipment, bind points, then review design settings',termIds:['function','controller','connection-point','property','topology'],body:[
   'Begin with the selected equipment or System. Follow its declared classes, contained components and air connections to identify the supported configuration: for example, a VAV terminal with a reheat coil, or an AHU serving several VAV zones. A contained reheat coil distinguishes the implemented terminal profile. The actual supply fan, mapped supply outlet and served-terminal paths establish the implemented AHU profiles. Inspect the source profile and named coverage for each structural option, then click a recognised fact back to its model element.',
   'The selected sequence then requires particular measurements and commands. Bind by role, aspect and observation location: a supply-fan outlet pressure observation has a different meaning from a room pressure Property. Coverage names the missing point and its intended location so the model can be completed. Setpoints, design airflows, zone areas and ventilation values may already be supplied by model Properties or the example. Inspect their sources and provide any missing values.',
   'Trim-and-respond uses requests from served zones to adjust a reset target. A zone sends requests to the AHU that actually serves it, found by following the modeled connections. The HMI and Brick views use those same paths for their own presentations. Inspect request values during simulation, then relate the aggregate request to the reset response. For configurations outside the supported generated library, use the authored CDL block path and keep its implementation and bindings inspectable.',
   'The sequence library imports Buildings 15.0.0 CDL source: the VAV reheat Controller, multi-zone AHU SupplyTemperature reset, SupplyFan with static-pressure reset, and TrimAndRespond. The reheat source explicitly identifies Guideline 36, May 2020, section 5.6; the selected AHU source uses the general Guideline 36 designation. Read this class-specific source basis rather than assuming a release number implies complete 2021 or later-addenda coverage. Control records the exact executable scope and source comparisons. Open a generated sequence read-only to follow its blocks, or detach it when you deliberately choose an authored variant.'
  ]});
  if(id==='lesson-9')sections.push({id:'lesson-9-change-one-triple',heading:'Change one triple, watch the layers',termIds:['property','source-identity','has-observation-location'],interactive:'layers',sensorTrace:true,
   body:[
    'Try a small experiment on the running AHU: change the label of its supply-temperature Property. The Property IRI stays fixed. Regenerate the layers and inspect the changed reading in HMI and Brick, then follow the unchanged identity into analytics and control. You can separate a presentation change from a physical-model change by tracing which graph fact changed.',
    'Next move the supply sensor’s observation location to a different air interface. That changes what the observation means. The supply-specific bindings may lose coverage even when a temperature value and unit are still present. The workspace names the missing requirement so you can restore the intended sensor location.',
    'Compare that with changing a PI parameter or an outdoor-air simulation input. Those edits add layer context: the equipment and observation model can remain identical while the resulting response changes. Use the layer headers and coverage lists to explain the difference. Finish by selecting the supply-temperature Property and following its five uses through the workspace.'
   ]});
  return {...lesson,title:titles[id]??lesson.title,sections};
 });
}
