# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: sixth-workspace.spec.ts >> a blank model gives each layer its own prerequisite without claiming evaluation
- Location: tests/browser/sixth-workspace.spec.ts:99:1

# Error details

```
Error: expect(locator).toContainText(expected) failed

Locator: locator('#layer-panel-hmi')
Timeout: 120000ms
Expected pattern: /connected equipment/i
Received string:  "OPERATIONS AND ENGINEERINGSystem graphicDownload SVGAbout this display · Operator display readyThe model’s physical connections, equipment and sampled values share one spatial display. Select a reading to trace the same Property through every layer.Spatial HMIReading summarySymbols onlyScroll leftScroll rightScroll upScroll down−%+Fit graphicNative size
.engineering-line{stroke:var(--ace-text-muted,#4D5668);stroke-width:1.6;fill:none;stroke-linejoin:round}
.boundary-continuation{stroke:var(--ace-text-muted,#4D5668);stroke-width:1.6;fill:none;stroke-linejoin:round}
.duct-air{stroke:var(--ace-graph-teal,#0B766E);stroke-width:2.6}
.pipe-chilled-water{stroke:var(--ace-secondary,#1446A0)}
.pipe-condenser-water{stroke:var(--ace-graph-green,#157347);stroke-dasharray:12 4 4 4}
.pipe-hot-water{stroke:var(--ace-warning-text,#815000);stroke-dasharray:10 3 2 3}
.pipe-water{stroke:var(--ace-text-muted,#4D5668);stroke-dasharray:8 3}
.signal,.measurement-leader{stroke:var(--ace-text-subtle,#596174);stroke-dasharray:4 3}
.electrical{stroke-dasharray:12 3 2 3;stroke-width:2}
AHUmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:chilled-water-inurn:pid:apar-instrumented-ahu:port:ahu:chilled-water-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:chilled-water-outurn:pid:apar-instrumented-ahu:port:ahu:chilled-water-outmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:hot-water-inurn:pid:apar-instrumented-ahu:port:ahu:hot-water-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:hot-water-outurn:pid:apar-instrumented-ahu:port:ahu:hot-water-outmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:outdoor-air-inurn:pid:apar-instrumented-ahu:port:ahu:outdoor-air-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:return-air-inurn:pid:apar-instrumented-ahu:port:ahu:return-air-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:supply-air-outurn:pid:apar-instrumented-ahu:port:ahu:supply-air-outVAV boxmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:vav:air-inurn:pid:apar-instrumented-ahu:port:vav:air-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:vav:air-outurn:pid:apar-instrumented-ahu:port:vav:air-outduct-airduct-airduct-airduct-airduct-airduct-airduct-airpipe-chilled-waterpipe-chilled-waterpipe-chilled-waterduct-airduct-airpipe-hot-waterpipe-hot-waterpipe-hot-waterAirAirAirAirAirAirAirWater, chilled serviceWater, chilled serviceWater, chilled serviceAirAirWater, hot serviceWater, hot serviceWater, hot serviceAHU controllerCHW pumpChilled water coilSupply fanXT101Fan running proof sensorFilterHeating coilHeating loop pumpHeating valveTT102Mixed Temperature sensorMixing box junctionYT103AHU occupied operating-input sourceOutdoor air damperTT104Outdoor Temperature sensorReturn air damperTT105Return Temperature sensorTT106Supply air temperature sensorCHW valveVAV internal damperOffice air domain.spatial-equipment.state-running{color:var(--ace-success-text);stroke:var(--ace-success-text)}.spatial-equipment.state-stopped{color:var(--ace-text-muted)}.spatial-equipment.state-unknown{color:var(--ace-text-subtle)}.spatial-equipment.state-running .equipment-mark{transform-box:fill-box;transform-origin:center;animation:spatial-spin 2s linear infinite}@keyframes spatial-spin{to{transform:rotate(360deg)}}@media(prefers-reduced-motion:reduce){.spatial-equipment.state-running .equipment-mark{animation:none}}Cooling setpoint · missingCooling setpoint: — °C · missingHeating setpoint · missingHeating setpoint: — °C · missingOccupied operating boundary · missingOccupied operating boundary: — · missingOutdoor Temperature · missingOutdoor Temperature: — °C · missingReturn Temperature · missingReturn Temperature: — °C · missingSupply air temperature · missingSupply air temperature: — °C · missingOperator enable permissive · missingOperator enable permissive: — · missingFan enable from occupied operation · missingFan enable from occupied operation: — · missingFan running proof from simulated airflow · missingFan running proof from simulated airflow: — · missingHeating valve command · missingHeating valve command: — · missingMixed Temperature · missingMixed Temperature: — °C · missingDeclared minimum outdoor damper command · missingDeclared minimum outdoor damper command: — · missingCooling valve command · missingCooling valve command: — · missingDesign values read from the model · 6Mixed-air target allowing declared1.1K fan rise11.9 °CModel valueSat deadband1.0 °CModel valueSupply air temperature setpoint13.0 °CModel valueEconomizer cooling changeover temperature20.0 °CModel valueMinimum outdoor air fraction0.2 Model valueHot water supply boundary temperature45.0 °CModel valuePoint bindingsSample freshness settingsUse the same time clock as the supplied trace. Leave values empty to use the model engine’s defaults.Current sample-clock time (seconds)−+Maximum sample age (seconds)−+Cooling setpointurn:pid:apar-instrumented-ahu:entity:cooling-setpointOn AHU— °CmissingHeating setpointurn:pid:apar-instrumented-ahu:entity:heating-setpointOn AHU— °CmissingMixed-air target allowing declared1.1K fan riseurn:pid:apar-instrumented-ahu:entity:mixed-air-setpointOn AHU11.9 °Cmodel valueOccupied operating boundaryurn:pid:apar-instrumented-ahu:entity:occupied-proofOn AHU, AHU occupied operating-input source—missingOutdoor Temperatureurn:pid:apar-instrumented-ahu:entity:outdoor-temperatureOn AHU, Outdoor Temperature sensor— °CmissingReturn Temperatureurn:pid:apar-instrumented-ahu:entity:return-temperatureOn AHU, Return Temperature sensor— °CmissingSat deadbandurn:pid:apar-instrumented-ahu:entity:sat-deadbandOn AHU1.0 °Cmodel valueSupply air temperatureurn:pid:apar-instrumented-ahu:entity:supply-tempOn AHU, Supply air temperature sensor— °CmissingSupply air temperature setpointurn:pid:apar-instrumented-ahu:entity:supply-temp-setpointOn AHU13.0 °Cmodel valueEconomizer cooling changeover temperatureurn:pid:apar-instrumented-ahu:entity:economizer-changeover-design-valueOn AHU controller20.0 °Cmodel valueMinimum outdoor air fractionurn:pid:apar-instrumented-ahu:entity:minimum-outdoor-design-valueOn AHU controller0.2model valueOperator enable permissiveurn:pid:apar-instrumented-ahu:entity:operation-enableOn AHU controller—missingFan enable from occupied operationurn:pid:apar-instrumented-ahu:entity:fan-enable-commandOn Supply fan—missingFan running proof from simulated airflowurn:pid:apar-instrumented-ahu:entity:fan-running-proofOn Supply fan, Fan running proof sensor—missingHot water supply boundary temperatureurn:pid:apar-instrumented-ahu:entity:heating-pump-supply-temperatureOn Heating loop pump45.0 °Cmodel valueHeating valve commandurn:pid:apar-instrumented-ahu:entity:heating-valve-commandOn Heating valve—missingMixed Temperatureurn:pid:apar-instrumented-ahu:entity:mixed-temperatureOn Mixed Temperature sensor, Mixing box junction— °CmissingDeclared minimum outdoor damper commandurn:pid:apar-instrumented-ahu:entity:outdoor-damper-commandOn Outdoor air damper—missingCooling valve commandurn:pid:apar-instrumented-ahu:entity:cooling-valve-commandOn CHW valve—missing"

Call log:
  - Expect "toContainText" locator('#layer-panel-hmi') with timeout 120000ms
  - waiting for locator('#layer-panel-hmi')
    47 × locator resolved to <section role="tabpanel" data-v-1427c1d4="" id="layer-panel-hmi" aria-labelledby="layer-tab-hmi">…</section>
       - unexpected value "Preparing the model and its generated layers"
    194 × locator resolved to <section role="tabpanel" data-v-1427c1d4="" id="layer-panel-hmi" aria-labelledby="layer-tab-hmi">…</section>
        - unexpected value "OPERATIONS AND ENGINEERINGSystem graphicDownload SVGAbout this display · Operator display readyThe model’s physical connections, equipment and sampled values share one spatial display. Select a reading to trace the same Property through every layer.Spatial HMIReading summarySymbols onlyScroll leftScroll rightScroll upScroll down−%+Fit graphicNative size
.engineering-line{stroke:var(--ace-text-muted,#4D5668);stroke-width:1.6;fill:none;stroke-linejoin:round}
.boundary-continuation{stroke:var(--ace-text-muted,#4D5668);stroke-width:1.6;fill:none;stroke-linejoin:round}
.duct-air{stroke:var(--ace-graph-teal,#0B766E);stroke-width:2.6}
.pipe-chilled-water{stroke:var(--ace-secondary,#1446A0)}
.pipe-condenser-water{stroke:var(--ace-graph-green,#157347);stroke-dasharray:12 4 4 4}
.pipe-hot-water{stroke:var(--ace-warning-text,#815000);stroke-dasharray:10 3 2 3}
.pipe-water{stroke:var(--ace-text-muted,#4D5668);stroke-dasharray:8 3}
.signal,.measurement-leader{stroke:var(--ace-text-subtle,#596174);stroke-dasharray:4 3}
.electrical{stroke-dasharray:12 3 2 3;stroke-width:2}
AHUmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:chilled-water-inurn:pid:apar-instrumented-ahu:port:ahu:chilled-water-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:chilled-water-outurn:pid:apar-instrumented-ahu:port:ahu:chilled-water-outmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:hot-water-inurn:pid:apar-instrumented-ahu:port:ahu:hot-water-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:hot-water-outurn:pid:apar-instrumented-ahu:port:ahu:hot-water-outmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:outdoor-air-inurn:pid:apar-instrumented-ahu:port:ahu:outdoor-air-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:return-air-inurn:pid:apar-instrumented-ahu:port:ahu:return-air-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:ahu:supply-air-outurn:pid:apar-instrumented-ahu:port:ahu:supply-air-outVAV boxmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:vav:air-inurn:pid:apar-instrumented-ahu:port:vav:air-inmapsTo boundary projection: urn:pid:apar-instrumented-ahu:port:vav:air-outurn:pid:apar-instrumented-ahu:port:vav:air-outduct-airduct-airduct-airduct-airduct-airduct-airduct-airpipe-chilled-waterpipe-chilled-waterpipe-chilled-waterduct-airduct-airpipe-hot-waterpipe-hot-waterpipe-hot-waterAirAirAirAirAirAirAirWater, chilled serviceWater, chilled serviceWater, chilled serviceAirAirWater, hot serviceWater, hot serviceWater, hot serviceAHU controllerCHW pumpChilled water coilSupply fanXT101Fan running proof sensorFilterHeating coilHeating loop pumpHeating valveTT102Mixed Temperature sensorMixing box junctionYT103AHU occupied operating-input sourceOutdoor air damperTT104Outdoor Temperature sensorReturn air damperTT105Return Temperature sensorTT106Supply air temperature sensorCHW valveVAV internal damperOffice air domain.spatial-equipment.state-running{color:var(--ace-success-text);stroke:var(--ace-success-text)}.spatial-equipment.state-stopped{color:var(--ace-text-muted)}.spatial-equipment.state-unknown{color:var(--ace-text-subtle)}.spatial-equipment.state-running .equipment-mark{transform-box:fill-box;transform-origin:center;animation:spatial-spin 2s linear infinite}@keyframes spatial-spin{to{transform:rotate(360deg)}}@media(prefers-reduced-motion:reduce){.spatial-equipment.state-running .equipment-mark{animation:none}}Cooling setpoint · missingCooling setpoint: — °C · missingHeating setpoint · missingHeating setpoint: — °C · missingOccupied operating boundary · missingOccupied operating boundary: — · missingOutdoor Temperature · missingOutdoor Temperature: — °C · missingReturn Temperature · missingReturn Temperature: — °C · missingSupply air temperature · missingSupply air temperature: — °C · missingOperator enable permissive · missingOperator enable permissive: — · missingFan enable from occupied operation · missingFan enable from occupied operation: — · missingFan running proof from simulated airflow · missingFan running proof from simulated airflow: — · missingHeating valve command · missingHeating valve command: — · missingMixed Temperature · missingMixed Temperature: — °C · missingDeclared minimum outdoor damper command · missingDeclared minimum outdoor damper command: — · missingCooling valve command · missingCooling valve command: — · missingDesign values read from the model · 6Mixed-air target allowing declared1.1K fan rise11.9 °CModel valueSat deadband1.0 °CModel valueSupply air temperature setpoint13.0 °CModel valueEconomizer cooling changeover temperature20.0 °CModel valueMinimum outdoor air fraction0.2 Model valueHot water supply boundary temperature45.0 °CModel valuePoint bindingsSample freshness settingsUse the same time clock as the supplied trace. Leave values empty to use the model engine’s defaults.Current sample-clock time (seconds)−+Maximum sample age (seconds)−+Cooling setpointurn:pid:apar-instrumented-ahu:entity:cooling-setpointOn AHU— °CmissingHeating setpointurn:pid:apar-instrumented-ahu:entity:heating-setpointOn AHU— °CmissingMixed-air target allowing declared1.1K fan riseurn:pid:apar-instrumented-ahu:entity:mixed-air-setpointOn AHU11.9 °Cmodel valueOccupied operating boundaryurn:pid:apar-instrumented-ahu:entity:occupied-proofOn AHU, AHU occupied operating-input source—missingOutdoor Temperatureurn:pid:apar-instrumented-ahu:entity:outdoor-temperatureOn AHU, Outdoor Temperature sensor— °CmissingReturn Temperatureurn:pid:apar-instrumented-ahu:entity:return-temperatureOn AHU, Return Temperature sensor— °CmissingSat deadbandurn:pid:apar-instrumented-ahu:entity:sat-deadbandOn AHU1.0 °Cmodel valueSupply air temperatureurn:pid:apar-instrumented-ahu:entity:supply-tempOn AHU, Supply air temperature sensor— °CmissingSupply air temperature setpointurn:pid:apar-instrumented-ahu:entity:supply-temp-setpointOn AHU13.0 °Cmodel valueEconomizer cooling changeover temperatureurn:pid:apar-instrumented-ahu:entity:economizer-changeover-design-valueOn AHU controller20.0 °Cmodel valueMinimum outdoor air fractionurn:pid:apar-instrumented-ahu:entity:minimum-outdoor-design-valueOn AHU controller0.2model valueOperator enable permissiveurn:pid:apar-instrumented-ahu:entity:operation-enableOn AHU controller—missingFan enable from occupied operationurn:pid:apar-instrumented-ahu:entity:fan-enable-commandOn Supply fan—missingFan running proof from simulated airflowurn:pid:apar-instrumented-ahu:entity:fan-running-proofOn Supply fan, Fan running proof sensor—missingHot water supply boundary temperatureurn:pid:apar-instrumented-ahu:entity:heating-pump-supply-temperatureOn Heating loop pump45.0 °Cmodel valueHeating valve commandurn:pid:apar-instrumented-ahu:entity:heating-valve-commandOn Heating valve—missingMixed Temperatureurn:pid:apar-instrumented-ahu:entity:mixed-temperatureOn Mixed Temperature sensor, Mixing box junction— °CmissingDeclared minimum outdoor damper commandurn:pid:apar-instrumented-ahu:entity:outdoor-damper-commandOn Outdoor air damper—missingCooling valve commandurn:pid:apar-instrumented-ahu:entity:cooling-valve-commandOn CHW valve—missing"

```

```yaml
- tabpanel "HMI":
  - article:
    - text: OPERATIONS AND ENGINEERING
    - heading "System graphic" [level=2]
    - button "Download SVG"
    - group: About this display · Operator display ready
    - group "Graphic view":
      - button "Spatial HMI" [pressed]
      - button "Reading summary"
      - button "Symbols only"
    - toolbar "Generated graphic controls":
      - button "Scroll left"
      - button "Scroll right"
      - button "Scroll up"
      - button "Scroll down"
      - button "Decrease value": −
      - spinbutton "Generated graphic zoom percent": "100"
      - button "Increase value": +
      - button "Fit graphic"
      - button "Native size"
    - img "Equipment operator display with sampled values":
      - img:
        - text: AHU VAV box AHU controller CHW pump Chilled water coil Supply fan XT 101 Fan running proof sensor Filter Heating coil Heating loop pump Heating valve TT 102 Mixed Temperature sensor Mixing box junction YT 103 AHU occupied operating-input source Outdoor air damper TT 104 Outdoor Temperature sensor Return air damper TT 105 Return Temperature sensor TT 106 Supply air temperature sensor CHW valve VAV internal damper Office air domain
        - 'button "Cooling setpoint: —"': "Cooling setpoint: — °C · missing"
        - 'button "Heating setpoint: —"': "Heating setpoint: — °C · missing"
        - 'button "Occupied operating boundary: —"': "Occupied operating boundary: — · missing"
        - 'button "Outdoor Temperature: —"': "Outdoor Temperature: — °C · missing"
        - 'button "Return Temperature: —"': "Return Temperature: — °C · missing"
        - 'button "Supply air temperature: —"': "Supply air temperature: — °C · missing"
        - 'button "Operator enable permissive: —"': "Operator enable permissive: — · missing"
        - 'button "Fan enable from occupied operation: —"': "Fan enable from occupied operation: — · missing"
        - 'button "Fan running proof from simulated airflow: —"': "Fan running proof from simulated airflow: — · missing"
        - 'button "Heating valve command: —"': "Heating valve command: — · missing"
        - 'button "Mixed Temperature: —"': "Mixed Temperature: — °C · missing"
        - 'button "Declared minimum outdoor damper command: —"': "Declared minimum outdoor damper command: — · missing"
        - 'button "Cooling valve command: —"': "Cooling valve command: — · missing"
    - group: Design values read from the model · 6
    - heading "Point bindings" [level=3]
    - group: Sample freshness settings
    - list:
      - listitem:
        - strong: Cooling setpoint
        - text: On AHU
        - strong: — °C
        - text: missing
      - listitem:
        - strong: Heating setpoint
        - text: On AHU
        - strong: — °C
        - text: missing
      - listitem:
        - strong: Mixed-air target allowing declared1.1K fan rise
        - text: On AHU
        - strong: 11.9 °C
        - text: model value
      - listitem:
        - strong: Occupied operating boundary
        - text: On AHU, AHU occupied operating-input source
        - strong: —
        - text: missing
      - listitem:
        - strong: Outdoor Temperature
        - text: On AHU, Outdoor Temperature sensor
        - strong: — °C
        - text: missing
      - listitem:
        - strong: Return Temperature
        - text: On AHU, Return Temperature sensor
        - strong: — °C
        - text: missing
      - listitem:
        - strong: Sat deadband
        - text: On AHU
        - strong: 1.0 °C
        - text: model value
      - listitem:
        - strong: Supply air temperature
        - text: On AHU, Supply air temperature sensor
        - strong: — °C
        - text: missing
      - listitem:
        - strong: Supply air temperature setpoint
        - text: On AHU
        - strong: 13.0 °C
        - text: model value
      - listitem:
        - strong: Economizer cooling changeover temperature
        - text: On AHU controller
        - strong: 20.0 °C
        - text: model value
      - listitem:
        - strong: Minimum outdoor air fraction
        - text: On AHU controller
        - strong: "0.2"
        - text: model value
      - listitem:
        - strong: Operator enable permissive
        - text: On AHU controller
        - strong: —
        - text: missing
      - listitem:
        - strong: Fan enable from occupied operation
        - text: On Supply fan
        - strong: —
        - text: missing
      - listitem:
        - strong: Fan running proof from simulated airflow
        - text: On Supply fan, Fan running proof sensor
        - strong: —
        - text: missing
      - listitem:
        - strong: Hot water supply boundary temperature
        - text: On Heating loop pump
        - strong: 45.0 °C
        - text: model value
      - listitem:
        - strong: Heating valve command
        - text: On Heating valve
        - strong: —
        - text: missing
      - listitem:
        - strong: Mixed Temperature
        - text: On Mixed Temperature sensor, Mixing box junction
        - strong: — °C
        - text: missing
      - listitem:
        - strong: Declared minimum outdoor damper command
        - text: On Outdoor air damper
        - strong: —
        - text: missing
      - listitem:
        - strong: Cooling valve command
        - text: On CHW valve
        - strong: —
        - text: missing
```

# Test source

```ts
  1   | import {expect,test,type Page} from '@playwright/test';
  2   | import fs from 'node:fs';
  3   | test.setTimeout(240000);
  4   | async function documentFromUi(page:Page){const tools=page.locator('.project-tools');if(!await tools.evaluate(node=>(node as HTMLDetailsElement).open))await tools.locator(':scope>summary').click();await tools.getByRole('button',{name:'Project JSON',exact:true}).click();const value=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click();if(await tools.evaluate(node=>(node as HTMLDetailsElement).open))await tools.locator(':scope>summary').click();return value}
  5   | 
  6   | for(const width of [1440,1024])test(`workspace uses readable docked canvases at ${width}px`,async({page},info)=>{
  7   |  await page.setViewportSize({width,height:900});await page.goto('./#workspace/example/guideline36-two-zone?layer=hmi');
  8   |  await expect(page.locator('.workspace-status').filter({hasText:'Preparing the model and its generated layers'})).toBeVisible();
  9   |  await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});
  10  |  const svg=page.locator('.native-canvas-svg');await expect(svg).toBeVisible();
  11  |  const dimensions=await svg.boundingBox();expect(dimensions!.height).toBeGreaterThan(350);
  12  |  if(width===1024){await page.getByRole('button',{name:'HMI layer',exact:true}).click();await expect(svg).toBeHidden();}
  13  |  await expect(page.locator('.graphics-panel .generated-svg svg')).toBeVisible({timeout:120000});
  14  |  await expect(page.locator('.graphics-panel').getByRole('spinbutton',{name:'Generated graphic zoom percent'})).toHaveValue('100');
  15  |  await page.screenshot({path:info.outputPath(`workspace-${width}.png`)});
  16  |  const errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
  17  |  if(width===1024)await page.getByRole('button',{name:'Model',exact:true}).click();
  18  |  await page.getByRole('button',{name:'Inspector',exact:true}).click();
  19  |  const overlap=await page.evaluate(()=>{const canvas=document.querySelector('.canvas-panel')!.getBoundingClientRect(),inspector=document.querySelector('.inspector-stack')!.getBoundingClientRect();return Math.min(canvas.right,inspector.right)-Math.max(canvas.left,inspector.left)});expect(overlap).toBeLessThanOrEqual(1);
  20  |  await page.screenshot({path:info.outputPath(`docked-inspector-${width}.png`)});expect(errors).toEqual([]);
  21  | });
  22  | test('required observation repair preserves its Property and restores the Sensor in one action',async({page},info)=>{
  23  |  const document=JSON.parse(fs.readFileSync('../examples/guideline36-two-zone.json','utf8'));
  24  |  const sensor=document.sensors.find((item:{observes:string})=>item.observes==='zone-1-temperature');expect(sensor).toBeTruthy();
  25  |  document.sensors=document.sensors.filter((item:{id:string})=>item.id!==sensor.id);document.equipment=document.equipment.filter((item:{id:string})=>item.id!==sensor.equipment);
  26  |  document.properties=document.properties.filter((item:{owner:string})=>item.owner!==sensor.equipment);
  27  |  await page.addInitScript(document=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(document)),document);
  28  |  await page.goto('./#workspace?layer=control');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});
  29  |  const card=page.getByRole('article',{name:'Equipment-generated control'});const owners=card.getByRole('combobox',{name:'System or equipment'});
  30  |  await expect(owners).toBeVisible({timeout:120000});const terminal=await owners.locator('option').filter({hasText:/Vav 1/i}).first().getAttribute('value');await owners.selectOption(terminal!);
  31  |  const repair=card.getByRole('button',{name:'Add required observation',exact:true});await expect(repair.first()).toBeVisible();await repair.first().click();
  32  |  await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').sensors?.length,{timeout:120000}).toBe(document.sensors.length+1);
  33  |  const result=JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}');const created=result.sensors.find((item:{id:string})=>!document.sensors.some((old:{id:string})=>old.id===item.id));expect(created.observationLocation).toBe(sensor.observationLocation);
  34  |  const property=result.properties.find((item:{id:string})=>item.id===created.observes);expect(property.owner).toBe(sensor.observationLocation);expect(property.quantityKind).toContain('Temperature');expect(property.unit).toContain('DEG_C');
  35  |  await expect(page.getByRole('region',{name:'Add sensor observation'})).toHaveCount(0);await expect(card.getByText('Generated · read-only',{exact:true})).toBeVisible({timeout:120000});
  36  |  await page.screenshot({path:info.outputPath('one-action-observation-repaired.png')});
  37  | });
  38  | test('palette adds real equipment with one reversible model change',async({page},info)=>{
  39  |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=hmi');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});
  40  |  const fixture=JSON.parse(fs.readFileSync('../examples/apar-instrumented-ahu.json','utf8'));await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue(fixture.project.name,{timeout:120000});const original=await documentFromUi(page);
  41  |  await page.getByRole('button',{name:'Palette',exact:true}).click();await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill('Fan');
  42  |  await page.locator('.native-palette .palette-item').filter({has:page.locator('strong').filter({hasText:/^Fan$/})}).first().click();
  43  |  await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').equipment.length,{timeout:120000}).toBe(original.equipment.length+1);
  44  |  const created=JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}');expect(created.equipment.some((item:{id:string;template:string})=>item.template==='fan'&&!original.equipment.some((old:{id:string})=>old.id===item.id))).toBe(true);
  45  |  await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'Undo',exact:true}).click();
  46  |  await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').equipment.length).toBe(original.equipment.length);
  47  |  await page.screenshot({path:info.outputPath('palette-equipment-undo.png')});
  48  | });
  49  | test('detaching a terminal keeps its real generated Functions as editable authored control',async({page},info)=>{
  50  |  await page.goto('./#workspace/example/guideline36-two-zone?layer=control');const card=page.getByRole('article',{name:'Equipment-generated control'}),owners=card.getByRole('combobox',{name:'System or equipment'});
  51  |  await expect(owners).toBeVisible({timeout:120000});const owner=await owners.locator('option').filter({hasText:/Vav 1/i}).first().getAttribute('value');await owners.selectOption(owner!);
  52  |  await expect(card.getByText('Generated · read-only',{exact:true})).toBeVisible({timeout:120000});const before=await documentFromUi(page);const source=before.generatedControls.find((item:{owner:string})=>item.owner===owner);expect(source.functionIds.length).toBeGreaterThan(0);
  53  |  await card.getByRole('button',{name:'Detach for editing',exact:true}).click();await expect(card.getByText('Authored · detached',{exact:true})).toBeVisible({timeout:120000});
  54  |  const after=JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}');const detached=after.generatedControls.find((item:{owner:string})=>item.owner===owner);expect(detached.detached).toBe(true);expect(detached.functionIds).toEqual(source.functionIds);expect(source.functionIds.every((id:string)=>after.functionBlocks.some((block:{id:string})=>block.id===id))).toBe(true);
  55  |  await page.screenshot({path:info.outputPath('terminal-detached-actual-functions.png')});
  56  | });
  57  | test('charts, APAR and Brick select the same model Property and RDF remains available',async({page},info)=>{
  58  |  const iri='urn:pid:apar-instrumented-ahu:entity:supply-temp';
  59  |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=simulation');const trends=page.getByRole('region',{name:'Measured values and setpoints'});await expect(trends).toBeVisible({timeout:180000});
  60  |  await trends.getByRole('button',{name:'Supply air temperature',exact:true}).first().click();await expect(page.locator('.native-source')).toHaveText(iri,{timeout:60000});
  61  |  await page.getByRole('tab',{name:/^Analytics/}).click();const apar=page.getByRole('article',{name:'AHU performance assessment'});await expect(apar).toBeVisible({timeout:120000});await apar.getByText('Points read from the model',{exact:true}).click();await apar.locator(`[data-property-id="${iri}"]`).click();await expect(page.locator('.native-source')).toHaveText(iri);
  62  |  await page.getByRole('tab',{name:/^Brick/}).click();const brick=page.locator('#layer-panel-brick .brick-diagram-svg');await expect(brick).toBeVisible({timeout:120000});const point=brick.locator(`.brick-point-row[data-source="${iri}"]`);await expect(point).toBeVisible();await expect(point).toBeInViewport();await point.focus();await point.press('Enter');await expect(page.locator('.native-source')).toHaveText(iri);
  63  |  await page.getByRole('tab',{name:/^RDF/}).click();await expect(page.locator('#layer-panel-rdf')).toContainText('Compiled S223 dataset');await expect(page.locator('#layer-panel-rdf')).toContainText('supply-temp');
  64  |  await page.screenshot({path:info.outputPath('same-property-rdf-lineage.png')});
  65  | });
  66  | test('native solver samples update request values on actual model connections before completion',async({page},info)=>{
  67  |  const events:{time:number;final:boolean;properties:Record<string,number>}[]=[];
  68  |  await page.addInitScript(()=>{const Base=window.Worker;(window as unknown as {__progressFrames:unknown[]}).__progressFrames=[];window.Worker=class extends Base{constructor(...args:ConstructorParameters<typeof Worker>){super(...args);this.addEventListener('message',event=>{if('progress' in event.data)(window as unknown as {__progressFrames:unknown[]}).__progressFrames.push(event.data.progress)})}}});
  69  |  await page.goto('./#workspace/example/guideline36-two-zone?layer=control');await expect(page.locator('.native-request-layer [data-request-zone]').first()).toBeVisible({timeout:120000});
  70  |  await expect(page.locator('.solver-progress')).toBeVisible({timeout:180000});
  71  |  await expect(page.locator('.native-request-reading[data-live-value]').first()).toBeAttached();
  72  |  const progress=await page.evaluate(()=>(window as unknown as {__progressFrames:{timeSeconds:number;propertyValues:Record<string,number>}[]}).__progressFrames);expect(progress.length).toBeGreaterThan(0);expect(progress.every(sample=>Object.keys(sample.propertyValues).every(iri=>iri.startsWith('urn:')||iri.startsWith('http')))).toBe(true);
  73  |  const paths=await page.locator('.native-request-path').evaluateAll(nodes=>nodes.map(node=>node.getAttribute('data-connection-iri')));expect(paths.length).toBeGreaterThan(0);expect(paths.every(iri=>iri?.startsWith('urn:')||iri?.startsWith('http'))).toBe(true);
  74  |  await page.screenshot({path:info.outputPath('actual-mid-run-request-values.png')});await info.attach('actual-native-progress',{body:JSON.stringify(progress),contentType:'application/json'});
  75  | });
  76  | test('authored control repairs its required Sensor through native manifest context without changing its Property',async({page},info)=>{
  77  |  const document=JSON.parse(fs.readFileSync('../examples/apar-instrumented-ahu.json','utf8'));const sensor=document.sensors.find((item:{observes:string})=>item.observes==='supply-temp');expect(sensor).toBeTruthy();const originalProperty=document.properties.find((item:{id:string})=>item.id===sensor.observes);
  78  |  document.sensors=document.sensors.filter((item:{id:string})=>item.id!==sensor.id);document.equipment=document.equipment.filter((item:{id:string})=>item.id!==sensor.equipment);document.properties=document.properties.filter((item:{owner:string})=>item.owner!==sensor.equipment);
  79  |  await page.addInitScript(document=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(document)),document);await page.goto('./#workspace?layer=control');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});
  80  |  const header=page.locator('.layer-scroll>.layer-header');await expect(header).toContainText('model prerequisites to complete',{timeout:120000});await header.locator('.coverage-needs>summary').click();const repair=header.getByRole('button',{name:'Add required observation',exact:true});await expect(repair.first()).toBeVisible();await repair.first().click();
  81  |  await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').sensors?.length,{timeout:120000}).toBe(document.sensors.length+1);
  82  |  const repaired=JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}');const observed=repaired.sensors.find((item:{observes:string})=>item.observes===originalProperty.id);expect(observed.observationLocation).toBe(sensor.observationLocation);expect(repaired.properties.find((item:{id:string})=>item.id===originalProperty.id)).toEqual(originalProperty);
  83  |  await expect(page.getByRole('region',{name:'Add sensor observation'})).toHaveCount(0);await page.screenshot({path:info.outputPath('authored-observation-repair-from-manifest.png')});
  84  | });
  85  | test('Sensor selection traces its measured Property, delete names affected layers, and the tour resets',async({page},info)=>{
  86  |  const fixture=JSON.parse(fs.readFileSync('../examples/apar-instrumented-ahu.json','utf8'));const sensor=fixture.sensors.find((item:{observes:string})=>item.observes==='supply-temp');const equipment=fixture.equipment.find((item:{id:string})=>item.id===sensor.equipment);
  87  |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=hmi');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});await expect(page.locator('.layer-summary')).toBeVisible({timeout:120000});
  88  |  const node=page.locator(`.native-node[data-target="${sensor.equipment}"]`);await node.focus();await node.press('Enter');const analytics=page.locator('.lineage-uses>div').filter({has:page.getByRole('button',{name:'Analytics',exact:true})});await expect(analytics).toBeVisible();await expect(analytics.locator('.unused')).toHaveCount(0);await expect(page.getByRole('textbox',{name:'External references',exact:true})).toHaveCount(0);
  89  |  const inspector=page.getByRole('complementary',{name:'Selection inspector'});await inspector.getByRole('button',{name:'Delete',exact:true}).click();const dialog=page.getByRole('dialog',{name:'Delete model element'});await expect(dialog).toContainText(equipment.name);await expect(dialog).toContainText('Control');await expect(dialog).toContainText('Analytics');await dialog.getByRole('button',{name:'Cancel deletion',exact:true}).click();
  90  |  const before=(await page.locator('.native-canvas').boundingBox())!.height;await page.getByRole('button',{name:'Explore the layers',exact:true}).click();await expect(page.getByRole('region',{name:'Guided layers tour'})).toBeVisible();expect((await page.locator('.native-canvas').boundingBox())!.height).toBeGreaterThanOrEqual(before-1);
  91  |  await page.getByRole('navigation',{name:'Main navigation'}).getByRole('link',{name:'Learn',exact:true}).click();await page.getByRole('navigation',{name:'Main navigation'}).getByRole('link',{name:'Workspace',exact:true}).click();await expect(page.getByRole('region',{name:'Guided layers tour'})).toHaveCount(0);
  92  |  await page.getByRole('button',{name:'Explore the layers',exact:true}).click();await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'New project',exact:true}).click();await expect(page.getByRole('region',{name:'Guided layers tour'})).toHaveCount(0);await page.screenshot({path:info.outputPath('new-model-resets-tour.png')});
  93  | });
  94  | test('source-driven APAR minima show actual controller Properties instead of ignored overrides',async({page},info)=>{
  95  |  await page.goto('./#workspace/example/guideline36-two-zone?layer=analytics');const apar=page.getByRole('article',{name:'AHU performance assessment'});await expect(apar).toBeVisible({timeout:120000});await apar.locator('summary').filter({hasText:/^Evaluation context/}).click();
  96  |  for(const id of ['minimumOutdoorFraction','minimumDamperPosition']){const field=apar.locator(`.ace-field:has(label[for="apar-${id}"])`);await expect(field).toContainText('Source-driven');await expect(field.locator('input')).toHaveCount(0);await expect(field.locator('.source-point button').first()).toBeVisible();const sources=await field.locator('.source-point button').evaluateAll(nodes=>nodes.map(node=>({iri:node.getAttribute('data-property-id'),label:node.textContent})));expect(sources.every(item=>item.iri?.startsWith('urn:')&&item.label&&!item.label.includes('urn:'))).toBe(true);}
  97  |  await page.screenshot({path:info.outputPath('source-owned-apar-minima.png')});
  98  | });
  99  | test('a blank model gives each layer its own prerequisite without claiming evaluation',async({page},info)=>{
  100 |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=hmi');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'New project',exact:true}).click();
> 101 |  for(const [layer,needs] of [['HMI','connected equipment'],['Analytics','observation'],['Simulation','equipment'],['Control','control'],['Brick','model content']] as const){await page.getByRole('tab',{name:new RegExp(`^${layer}`)}).click();const panel=page.locator(`#layer-panel-${layer.toLowerCase()}`);await expect(panel).toContainText(new RegExp(needs,'i'),{timeout:120000});await expect(panel).not.toContainText('evaluation complete');}
      |                                                                                                                                                                                                                                                                                                                                     ^ Error: expect(locator).toContainText(expected) failed
  102 |  await page.screenshot({path:info.outputPath('blank-layer-prerequisites.png')});
  103 | });
  104 | 
```