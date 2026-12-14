import {defineConfig} from '@playwright/test';
export default defineConfig({
 testDir:'./tests/browser',testMatch:'editor-idle-generation.spec.ts',workers:1,
 outputDir:'../artifacts/editor-idle/playwright',
 use:{baseURL:'http://127.0.0.1:4191',viewport:{width:1600,height:1100},trace:'retain-on-failure',launchOptions:process.env.CHROME_EXECUTABLE?{executablePath:process.env.CHROME_EXECUTABLE}:undefined},
});
