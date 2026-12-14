import base from './playwright.production.config';
import {defineConfig} from '@playwright/test';
export default defineConfig({...base,workers:2,outputDir:'../target/publish-production-remote',webServer:{command:'npm run preview -- --outDir /tmp/s223-production-remote --port 4183 --strictPort',url:'http://127.0.0.1:4183',reuseExistingServer:false}});
