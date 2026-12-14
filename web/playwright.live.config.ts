import {browserAcceptance} from './browser-acceptance';
import { defineConfig } from '@playwright/test';

const baseURL = process.env.PORTAL_URL;
if (!baseURL || new URL(baseURL).protocol !== 'https:') {
  throw new Error('Set PORTAL_URL to the deployed HTTPS portal URL.');
}

export default defineConfig({
  testDir: './tests/browser',
  testMatch: browserAcceptance,
  fullyParallel: false,
  use: { baseURL, browserName: 'chromium', trace: 'retain-on-failure' },
});
