import { benchmark_one } from '../../../target/cold-source-wasm/cold_source_probe.js';
const artifact = process.argv[2] === 'artifact';
console.log(benchmark_one(artifact));
