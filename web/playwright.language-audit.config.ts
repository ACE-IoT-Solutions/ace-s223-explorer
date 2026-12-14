import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'./tests/browser',testMatch:'fifth-pass-learning.spec.ts',outputDir:'../verification/language-audit/browser',workers:1,use:{baseURL:'http://127.0.0.1:4191',viewport:{width:1440,height:1000},trace:'retain-on-failure'},reporter:[['list'],['json',{outputFile:'../verification/language-audit/browser-results.json'}]]});
