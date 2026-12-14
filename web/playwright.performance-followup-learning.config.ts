import {defineConfig} from '@playwright/test';
import base from './playwright.performance-followup.config';
export default defineConfig({...base,testMatch:'fifth-pass-learning.spec.ts',outputDir:'../verification/performance-followup/learning-browser',reporter:[['list'],['json',{outputFile:'../verification/performance-followup/learning-browser-results.json'}]]});
