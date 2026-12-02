// Measure the actual production browser worker RPC, including cold worker preparation.
import { createRequire } from 'node:module';
const require = createRequire(new URL('../web/package.json', import.meta.url));
const { chromium } = require('@playwright/test');
const browser = await chromium.launch({ headless: true });
try {
  const page = await browser.newPage();
  await page.addInitScript(() => {
    const OriginalWorker = window.Worker;
    window.__engineTimings = [];
    window.Worker = class extends OriginalWorker {
      constructor(...args) {
        super(...args);
        this.requests = new Map();
        this.addEventListener('message', event => {
          const request = this.requests.get(event.data.id);
          if (!request) return;
          this.requests.delete(event.data.id);
          const semantic = event.data.value?.semantic;
          window.__engineTimings.push({ operation: request.operation, elapsedMs: Math.round(performance.now() - request.started), conforms: semantic?.conforms, complete: semantic?.complete, findings: semantic?.issues.length });
        });
      }
      postMessage(message, ...args) {
        this.requests.set(message.id, { operation: message.operation, started: performance.now() });
        return super.postMessage(message, ...args);
      }
    };
  });
  const base = process.argv[2] ?? 'http://127.0.0.1:4185/';
  await page.goto(new URL('#editor', base.endsWith('/') ? base : `${base}/`).href);
  await page.getByRole('heading', { name: 'Conforms to checked shapes', exact: true }).waitFor();
  await page.getByRole('button', { name: 'Compile model', exact: true }).click();
  await page.waitForFunction(() => window.__engineTimings.filter(item => item.operation === 'compile_project').length === 2);
  const samples = await page.evaluate(() => window.__engineTimings.filter(item => item.operation === 'compile_project'));
  if (samples.some(sample => !sample.conforms || !sample.complete || sample.findings || sample.elapsedMs >= 2000)) throw new Error(`Browser reference budget failed: ${JSON.stringify(samples)}`);
  console.log(JSON.stringify({ runtime: 'Chromium production browser worker', browserVersion: browser.version(), samples }, null, 2));
} finally {
  await browser.close();
}
