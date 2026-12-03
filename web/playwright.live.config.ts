import { defineConfig } from '@playwright/test';

const baseURL = process.env.PORTAL_URL;
if (!baseURL || new URL(baseURL).protocol !== 'https:') {
  throw new Error('Set PORTAL_URL to the deployed HTTPS portal URL.');
}

export default defineConfig({
  testDir: './tests/browser',
  testMatch: ['editor.spec.ts', 'editor-advanced.spec.ts', 'canvas-drag.spec.ts', 'canvas-grid.spec.ts', 'systems.spec.ts', 'physical-assemblies.spec.ts', 'brick-drag.spec.ts', 'generated.spec.ts', 'branched.spec.ts', 'accessibility.spec.ts', 'learning.spec.ts', 'labs.spec.ts'],
  fullyParallel: false,
  use: { baseURL, browserName: 'chromium', trace: 'retain-on-failure' },
});
