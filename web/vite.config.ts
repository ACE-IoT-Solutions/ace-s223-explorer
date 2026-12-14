import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  base: "./",
  plugins: [vue()],
  // Workers and the lazy viewer discover these after Vite's entry scan.
  // Prepare them together so the first diagram cannot trigger a page reload.
  optimizeDeps: {
    include: ["@ace-iot/cdl-diagram", "@ace-iot/cdl-diagram-vue", "@ace-iot/cdl-inspector"],
  },
  preview: { port: 4191, strictPort: true },
  server: { port: 4191, strictPort: true, fs: { allow: [".."] } },
});
