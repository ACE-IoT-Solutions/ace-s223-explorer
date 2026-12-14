import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

export default defineConfig({ base: "./", plugins: [vue()], preview: { port: 4191, strictPort: true }, server: { port: 4191, strictPort: true, fs: { allow: [".."] } } });
