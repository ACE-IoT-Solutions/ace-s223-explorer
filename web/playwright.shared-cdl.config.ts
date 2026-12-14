import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'./tests/browser',testMatch:'shared-cdl.spec.ts',workers:1,timeout:180000,outputDir:'../verification/shared-cdl/browser',use:{baseURL:'http://127.0.0.1:4191',viewport:{width:1600,height:1100},trace:'retain-on-failure'},reporter:[['list'],['json',{outputFile:'../verification/shared-cdl/browser-results.json'}]]});
