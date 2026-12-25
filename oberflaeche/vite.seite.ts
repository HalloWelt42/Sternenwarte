// Die Projektseite auf GitHub Pages. Vorher schreibt der Kern ihre Himmelsdaten, siehe README.
import { readFileSync } from "node:fs";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

const { version } = JSON.parse(readFileSync(new URL("../version.json", import.meta.url), "utf8"));

export default defineConfig({
  root: "seite",
  base: "./",
  plugins: [svelte({ configFile: "../svelte.config.js" })],
  define: { FASSUNG: JSON.stringify(version) },
  build: { target: "es2022", outDir: "../dist-seite", emptyOutDir: true },
});
