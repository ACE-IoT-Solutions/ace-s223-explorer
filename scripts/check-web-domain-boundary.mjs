#!/usr/bin/env node
import fs from 'node:fs';
import { createHash } from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from '../web/node_modules/typescript/lib/typescript.js';

const ROOT = path.resolve(import.meta.dirname, '..');
const ALLOWED_INSTRUCTIONAL_DATA = new Set(['web/src/data/lessons.ts','web/src/data/sources.ts','web/src/data/glossary.ts','web/src/data/labs.ts','web/src/data/questions.json']);
const SEMANTIC_HELPERS = new Set([
  'web/src/lib/physicalEditing.ts', 'web/src/lib/systemEditing.ts',
  'web/src/lib/physicalGeometry.ts', 'web/src/lib/systemGeometry.ts',
]);
const ONTOLOGY = /(?:https?:\\?\/\\?\/(?:data\.ashrae\.org\/standard223|brickschema\.org|qudt\.org)|(?:urn:pid:|urn:ace:s223|(?:s223|brick):[A-Z])[\w-]*)/i;
const MUTATION = /(?:updateContainment|updateDirectChild|updatePortMapping|createSystem|deleteSystem|translatePhysical|translateSystem|cascadeDelete|autoBind|mapsTo)/i;
const LAYOUT = /(?:draftPhysicalFrames|draftSystemFrames|systemBoundaryPaths|mappingReaches|containmentDescendantIds|systemDescendants)/i;
const CLASS_SWITCH = /(?:switch\s*\([^)]*(?:class|type|role)|(?:===|==)\s*['\"](?:AHU|Fan|System|AirHandlingUnit|Junction|Connectable)['\"])/i;

function collectExecutable(sf) {
  const functions = [], runtimeLiterals = [], runtimeNodes = [], runtimeConstants = [];
  function inType(node) {
    for (let p=node.parent;p;p=p.parent) {
      if (ts.isTypeNode(p) || ts.isInterfaceDeclaration(p) || ts.isTypeAliasDeclaration(p)) return true;
      if (ts.isStatement(p) || ts.isFunctionLike(p)) break;
    }
    return false;
  }
  function visit(node) {
    if (ts.isFunctionLike(node) && node.body) functions.push(sf.text.slice(node.body.getStart(sf),node.body.end));
    if ((ts.isStringLiteralLike(node) || ts.isNoSubstitutionTemplateLiteral(node)) && !inType(node)) { runtimeLiterals.push(node.text); if (ts.isVariableDeclaration(node.parent) && node.parent.initializer === node) runtimeConstants.push(node.text); }
    if ((ts.isCallExpression(node) || ts.isNewExpression(node)) && !inType(node)) runtimeNodes.push(sf.text.slice(node.getStart(sf),node.end));
    ts.forEachChild(node,visit);
  }
  visit(sf);
  return {functions,runtimeLiterals,runtimeNodes,runtimeConstants};
}
function vueScripts(source) {
  const blocks = [...source.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/gi)].map(m => m[1]);
  const template = source.replace(/<script\b[^>]*>[\s\S]*?<\/script>/gi, '');
  // Only bindings/interpolations are executable; ordinary labels and RDF examples stay prose.
  for (const m of template.matchAll(/{{([\s\S]*?)}}/g)) blocks.push(m[1]);
  for (const m of template.matchAll(/(?:[:@#][\w.-]+)\s*=\s*(["'])([\s\S]*?)\1/g)) blocks.push(m[2]);
  return blocks;
}
function files(dir) {
  return fs.readdirSync(dir,{withFileTypes:true}).flatMap(d=>d.isDirectory()?files(path.join(dir,d.name)):[path.join(dir,d.name)]);
}
export function analyzeSource(file, source) {
  const rel = file.replaceAll('\\','/');
  // Upstream icon metadata includes ontology labels for artwork selection. Only
  // the byte-identical, manifest-pinned visual library receives this exception.
  if (rel === 'web/src/vendor/ace/lib/iconLibrary.ts') {
    const manifest = JSON.parse(fs.readFileSync(path.join(ROOT, 'web/src/vendor/ace/manifest.json'), 'utf8'));
    const pinned = manifest.files.find(file => file.path === 'lib/iconLibrary.ts');
    const actual = createHash('sha256').update(source).digest('hex');
    return pinned?.sha256 === actual ? [] : [`${rel}: shared visual source differs from the pinned upstream snapshot`];
  }
  const isVue = rel.endsWith('.vue');
  const sources = isVue ? vueScripts(source) : [source];
  const issues=[];
  const instructional = ALLOWED_INSTRUCTIONAL_DATA.has(rel);
  const generated = rel.startsWith('web/src/types/');
  if (SEMANTIC_HELPERS.has(rel)) issues.push(`${rel}: semantic edit/layout helper remains in TypeScript`);
  sources.forEach((text,index)=>{
    const sf=ts.createSourceFile(`${rel}.${index}.ts`,text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
    if (generated && sf.statements.some(node => !(ts.isInterfaceDeclaration(node) || ts.isTypeAliasDeclaration(node)
      || ts.isImportDeclaration(node) || ts.isExportDeclaration(node) || ts.isEmptyStatement(node)))) {
      issues.push(`${rel}: generated type wrappers may not contain runtime declarations`);
    }
    const executableParts = collectExecutable(sf);
    const executableFunctions = executableParts.functions;
    if ((instructional || generated) && executableFunctions.length) issues.push(`${rel}: executable function is not allowed in instructional/generated data`);
    for (const literal of executableParts.runtimeLiterals) {
      if (!instructional && !generated && ONTOLOGY.test(literal)) issues.push(`${rel}: ontology IRI or term in executable code`);
    }
    if ((instructional || generated) && executableParts.runtimeConstants.some(value => ONTOLOGY.test(value))) issues.push(`${rel}: runtime ontology constant in data/type source`);
    for (const executable of [...executableFunctions, ...executableParts.runtimeNodes]) {
      if (/schema\s*:\s*['"]pid-project-v1['"]/.test(executable) && /equipment\s*:\s*\[/.test(executable)) issues.push(`${rel}: semantic document factory remains in TypeScript`);
      if (ONTOLOGY.test(executable)) issues.push(`${rel}: ontology IRI or term in executable code`);
      if (CLASS_SWITCH.test(executable)) issues.push(`${rel}: ontology class/role decision in executable code`);
      if ((MUTATION.test(executable) || /document\s*\.\s*(?:equipment|systems|connections)/i.test(executable)) && /(?:document\s*\.\s*(?:equipment|systems|connections)|\.map\s*\(|\.filter\s*\(|return\s*\{)/.test(executable)) issues.push(`${rel}: semantic document mutation/compatibility logic in executable code`);
      if (LAYOUT.test(executable) && /(?:document|frame|boundary|endpoint)/i.test(executable)) issues.push(`${rel}: semantic layout/cycle helper in executable code`);
    }
  });
  return [...new Set(issues)];
}
function run() {
  const roots=['web/src']; let failed=[];
  for(const root of roots) for(const file of files(path.join(ROOT,root))) {
    if(!/\.(ts|vue)$/.test(file)) continue;
    const rel=path.relative(ROOT,file).replaceAll('\\','/');
    failed.push(...analyzeSource(rel,fs.readFileSync(file,'utf8')));
  }
  if(failed.length){console.error(failed.join('\n'));process.exitCode=1;} else console.log('Web domain boundary check passed.');
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url) && process.argv.includes('--self-test')) {
  const examples=[
    ['bad.ts',`function iri(id:string){ return 'http://data.ashrae.org/standard223#' + id }`],
    ['bad.ts',`function cls(x:string){ return x==='AHU' ? 'AirHandlingUnit' : 'System' }`],
    ['bad.ts',`function edit(document:any){ return {...document,equipment:document.equipment.map((x:any)=>x)} }`],
    ['bad.ts',`function layout(document:any){ return draftSystemFrames(document) }`],
  ];
  for(const [file,source] of examples) if(!analyzeSource(file,source).length) throw new Error(`missed fixture: ${source}`);
  if(analyzeSource('web/src/data/lessons.ts',`export const x={body:['s223:AirHandlingUnit and mapsTo']}`)[0]) throw new Error('lesson data rejected');
  if(analyzeSource('web/src/types/generated.ts',`export type X='s223:AirHandlingUnit'`).length) throw new Error('generated contract rejected');
  console.log('Self-test passed.');
} else if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) run();
