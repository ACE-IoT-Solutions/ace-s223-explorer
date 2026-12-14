import {expect,test,type Page} from '@playwright/test';
const ready=(page:Page)=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
const source=`@prefix s223:<http://data.ashrae.org/standard223#>.
@prefix qudt:<http://qudt.org/schema/qudt/>. @prefix qk:<http://qudt.org/vocab/quantitykind/>.
@prefix unit:<http://qudt.org/vocab/unit/>. @prefix rdfs:<http://www.w3.org/2000/01/rdf-schema#>.
<urn:focus:fan> a s223:Fan; rdfs:label "Focus fan"; s223:hasConnectionPoint <urn:focus:in>,<urn:focus:out>.
<urn:focus:in> a s223:InletConnectionPoint; s223:hasMedium s223:Fluid-Air.
<urn:focus:out> a s223:OutletConnectionPoint; s223:hasMedium s223:Fluid-Air;
 s223:hasRole s223:Role-Supply; s223:hasProperty <urn:focus:temperature>.
<urn:focus:temperature> a s223:QuantifiableObservableProperty; rdfs:label "Outlet temperature";
 qudt:hasQuantityKind qk:Temperature; qudt:hasUnit unit:DEG_C.`;
async function imported(page:Page){
 await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'Import RDF',exact:true}).click();
 await page.getByRole('textbox',{name:'Turtle or TriG source',exact:true}).fill(source);
 await page.getByRole('button',{name:'Import source',exact:true}).click();await ready(page);
 await expect(page.getByRole('region',{name:'Preserved RDF graph',exact:true})).toHaveCount(0);
}
for(const [kind,iri] of [['port','urn:focus:out'],['property','urn:focus:temperature']] as const){
 test(`Generated ${kind} diagnostic focuses its original imported IRI and drawable owner`,async({page},info)=>{
  await imported(page);await page.getByRole('link',{name:'Generated',exact:true}).click();
  const focus=page.getByRole('button',{name:new RegExp(`^Focus <?${iri}>?$`)}).first();await expect(focus).toBeVisible({timeout:60000});
  const diagnostic=focus.locator('xpath=ancestor::li[1]');await expect(diagnostic.locator('p')).not.toHaveText(/SPARQLConstraintComponent/);
  await focus.click();await ready(page);
  const inspector=page.getByRole('complementary',{name:'Selection inspector',exact:true});await expect(inspector.locator('.native-source')).toHaveText(iri);
  const owner=page.locator('.native-node').filter({has:page.locator('.native-node-payload').getByText('Focus fan',{exact:true})});
  await expect(owner).toBeFocused();await expect(owner).toBeInViewport();
  if(kind==='port'){
   const semantics=page.locator('.canvas-semantics');await expect(semantics).toContainText(/\bair\b/i);await expect(semantics).toContainText('Role-Supply');await expect(semantics).toContainText('Outlet temperature');await expect(semantics).toContainText('DEG_C');
   await expect(owner.locator('.native-port text').last()).toContainText(/\bair\b/i);
  }
  await info.attach(`${kind}-focus`,{body:JSON.stringify({originalIri:iri,focusedOwner:await owner.getAttribute('data-target')}),contentType:'application/json'});
 });
}
test('branched example opens at native size and example status does not reduce its canvas',async({page})=>{
 await page.setViewportSize({width:1280,height:800});await page.goto('./#editor');await ready(page);
 const canvas=page.locator('.native-canvas-svg'),before=(await canvas.boundingBox())!;
 await page.getByRole('combobox',{name:'Load authored example',exact:true}).selectOption('branched');await ready(page);
 await expect(page.getByRole('region',{name:'Model examples',exact:true}).getByRole('status')).not.toBeEmpty();
 await expect(page.getByRole('spinbutton',{name:'Zoom percent',exact:true})).toHaveValue('100');
 const after=(await canvas.boundingBox())!;expect(after.width).toBeCloseTo(before.width,0);expect(after.height).toBeCloseTo(before.height,0);
 const palette=page.getByRole('button',{name:'Palette',exact:true});if(await palette.getAttribute('aria-expanded')!=='true')await palette.click();
 expect((await page.locator('.native-palette-list').boundingBox())!.height).toBeGreaterThanOrEqual(180);
});
