import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './tests/browser',
  testMatch: ['editor.spec.ts', 'editor-advanced.spec.ts', 'canvas-drag.spec.ts', 'canvas-grid.spec.ts', 'systems.spec.ts', 'physical-assemblies.spec.ts', 'brick-drag.spec.ts', 'generated.spec.ts', 'branched.spec.ts', 'accessibility.spec.ts', 'learning.spec.ts', 'labs.spec.ts'],
  fullyParallel: false,
  use: { baseURL: 'http://127.0.0.1:4183', browserName: 'chromium', trace: 'retain-on-failure' },
  webServer: { command: 'npm run preview -- --port 4183 --strictPort', url: 'http://127.0.0.1:4183', reuseExistingServer: false },
});
