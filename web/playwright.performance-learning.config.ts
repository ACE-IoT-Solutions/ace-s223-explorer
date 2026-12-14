import {defineConfig} from '@playwright/test';
import base from './playwright.performance.config';
export default defineConfig({...base,testMatch:'fifth-pass-learning.spec.ts',outputDir:'../verification/performance-review/learning-browser',reporter:[['list'],['json',{outputFile:'../verification/performance-review/learning-browser-results.json'}]]});
