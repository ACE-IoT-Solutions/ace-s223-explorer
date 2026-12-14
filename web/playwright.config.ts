import {browserAcceptance} from './browser-acceptance';
import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './tests/browser',
  testMatch: browserAcceptance,
  fullyParallel: false,
  use: { baseURL: 'http://127.0.0.1:4173', browserName: 'chromium', trace: 'retain-on-failure' },
  webServer: [
    { command: 'npm run dev -- --port 4173 --strictPort', url: 'http://127.0.0.1:4173', reuseExistingServer: false, env: { VITE_QUIZ_RESULTS_ENDPOINT: '' } },
    { command: 'npm run dev -- --port 4174 --strictPort', url: 'http://127.0.0.1:4174', reuseExistingServer: false,
      env: { VITE_QUIZ_RESULTS_ENDPOINT: 'https://script.google.com/a/macros/example.test/s/test-s223-receiver/exec' } },
  ],
});
