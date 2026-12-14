#!/usr/bin/env node
// Mechanical JSON Schema projection of the Rust-generated serialization contract.
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const require = createRequire(new URL('../web/package.json', import.meta.url));
const ts = require('typescript');
const source = ts.createSourceFile('generated.ts', readFileSync(new URL('../contracts/generated.ts', import.meta.url), 'utf8'), ts.ScriptTarget.Latest, true);
// Rust Option fields accept omission even when ts-rs describes their serialized
// output as a required nullable member. This schema validates input documents.
function nullable(node) {
  if (ts.isParenthesizedTypeNode(node)) return nullable(node.type);
  return ts.isUnionTypeNode(node) && node.types.some(type => ts.isLiteralTypeNode(type) && type.literal.kind === ts.SyntaxKind.NullKeyword);
}
function schema(node) {
  switch (node.kind) {
    case ts.SyntaxKind.StringKeyword: return { type: 'string' };
    case ts.SyntaxKind.NumberKeyword: return { type: 'number' };
    // ts-rs i64 maps to bigint, while serde_json serializes it as a JSON integer.
    case ts.SyntaxKind.BigIntKeyword: return { type: 'integer' };
    case ts.SyntaxKind.BooleanKeyword: return { type: 'boolean' };
    case ts.SyntaxKind.UnknownKeyword: return {};
  }
  if (ts.isParenthesizedTypeNode(node)) return schema(node.type);
  if (ts.isLiteralTypeNode(node)) {
    if (node.literal.kind === ts.SyntaxKind.NullKeyword) return { type: 'null' };
    if (ts.isStringLiteral(node.literal)) return { const: node.literal.text, type: 'string' };
    if (node.literal.kind === ts.SyntaxKind.TrueKeyword || node.literal.kind === ts.SyntaxKind.FalseKeyword) return { const: node.literal.kind === ts.SyntaxKind.TrueKeyword, type: 'boolean' };
  }
  if (ts.isUnionTypeNode(node)) return { anyOf: node.types.map(schema) };
  if (ts.isTupleTypeNode(node)) return { type:'array', prefixItems:node.elements.map(schema), minItems:node.elements.length, maxItems:node.elements.length, items:false };
  if (ts.isArrayTypeNode(node)) return { type: 'array', items: schema(node.elementType) };
  if (ts.isTypeReferenceNode(node)) {
    const name = node.typeName.getText(source);
    if (name === 'Array' && node.typeArguments?.length === 1) return { type: 'array', items: schema(node.typeArguments[0]) };
    if (!aliases.has(name)) throw new Error(`Unresolved Rust-generated type: ${name}`);
    return { $ref: `#/$defs/${name}` };
  }
  if (ts.isMappedTypeNode(node) && node.type && node.typeParameter.constraint?.kind === ts.SyntaxKind.StringKeyword && !node.nameType) {
    return { type: 'object', additionalProperties: schema(node.type) };
  }
  if (ts.isTypeLiteralNode(node)) {
    const properties = {}, required = [];
    for (const member of node.members) {
      if (!ts.isPropertySignature(member) || !member.type) throw new Error('Unsupported contract member');
      const name = ts.isStringLiteral(member.name) ? member.name.text : member.name.getText(source);
      properties[name] = schema(member.type);
      if (!member.questionToken && !nullable(member.type)) required.push(name);
    }
    return { type: 'object', properties, required, additionalProperties: false };
  }
  throw new Error(`Unsupported Rust contract syntax: ${node.getText(source)}`);
}
const aliases = new Map(source.statements.filter(ts.isTypeAliasDeclaration).map(node => [node.name.text, node.type]));
const output = {
  $schema: 'https://json-schema.org/draft/2020-12/schema',
  $id: 'https://ace-iot-solutions.github.io/ace-s223-explorer/project-schema.json',
  title: 'ACE S223 editor project',
  description: 'Structural serialization schema generated from the Rust contract. This is not an ontology or SHACL conformance check.',
  $ref: '#/$defs/ProjectDocument',
  $defs: Object.fromEntries([...aliases].map(([name, node]) => [name, schema(node)])),
};
// Preserve Rust's non-Option input defaults (currently the empty quantity/unit
// strings used by enumerated properties), which serialized TS cannot express.
const rustSchema = readFileSync(new URL('../crates/pid-model/src/schema.rs', import.meta.url),'utf8');
for (const [,name,body] of rustSchema.matchAll(/pub struct (\w+)\s*\{([\s\S]*?)\n\}/g)) {
  const optional = [...body.matchAll(/#\[serde\(default\)\]\s+pub (\w+):/g)].map(([,field])=>field.replace(/_([a-z])/g,(_,letter)=>letter.toUpperCase()));
  const definition = output.$defs[name];
  if (definition?.required) definition.required = definition.required.filter(field=>!optional.includes(field));
}
const text = JSON.stringify(output, null, 2) + '\n';
const targets = ['../web/public/project-schema.json', '../contracts/pid-project-v1.schema.json'];
for (const path of targets) {
  const target = new URL(path, import.meta.url);
  if (process.argv.includes('--check')) {
    if (readFileSync(target, 'utf8') !== text) throw new Error(`Project schema is stale: ${fileURLToPath(target)}; run scripts/generate-public-schema.mjs`);
  } else writeFileSync(target, text);
  console.log(`Project schema: ${aliases.size} generated Rust types → ${fileURLToPath(target)}`);
}
