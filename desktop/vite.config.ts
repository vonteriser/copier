import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// `--mode demo` builds the browser preview that ships with the website.
export default defineConfig(({ mode }) => ({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  base: "./",
  build: {
    target: "es2022",
    outDir: mode === "demo" ? "../public/preview" : "dist",
    emptyOutDir: true,
  },
}));
