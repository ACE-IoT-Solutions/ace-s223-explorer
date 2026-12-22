import {defineConfig} from '@playwright/test';
import {browserAcceptance} from './browser-acceptance';

const baseURL=process.env.PORTAL_URL??'http://127.0.0.1:4191/';
if(new URL(baseURL).origin!=='http://127.0.0.1:4191'){
 throw new Error('Local acceptance must use the single current preview on port 4191.');
}
// Exercise the single current preview, whether it serves development or built assets.
// Start or restart that preview explicitly; acceptance must not leave extra servers.
export default defineConfig({
 testDir: './tests/browser',
 testMatch: browserAcceptance,
 fullyParallel: false,
 workers: 1,
 reporter: process.env.S223_ACCEPTANCE_REPORT
  ? [['line'],['json',{outputFile:process.env.S223_ACCEPTANCE_REPORT}]]
  : [['list']],
 use: {baseURL,browserName:'chromium',trace:'retain-on-failure'},
 outputDir: '../target/release-browser',
});
