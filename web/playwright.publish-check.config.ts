import {defineConfig} from '@playwright/test';
import {browserAcceptance} from './browser-acceptance';
export default defineConfig({testDir:'./tests/browser',testMatch:browserAcceptance,workers:2,timeout:60000,outputDir:'../target/publish-browser',use:{baseURL:'http://127.0.0.1:4191',browserName:'chromium',viewport:{width:1600,height:1000},trace:'retain-on-failure'},reporter:[['list']]});
