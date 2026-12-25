// Die Projektseite und die Seite Draußen auf GitHub Pages. Vorher schreibt der Kern ihre Daten, siehe README.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

const { version } = JSON.parse(readFileSync(new URL("../version.json", import.meta.url), "utf8"));

const pfad = (datei: string) => fileURLToPath(new URL(datei, import.meta.url));

export default defineConfig({
  root: "seite",
  base: "./",
  plugins: [svelte({ configFile: "../svelte.config.js" })],
  // Draußen läuft ohne die Mac-App: Dieselben Bausteine fragen dort eine andere Hülle
  resolve: { alias: [{ find: /^(\.|\.\.\/lib)\/huelle$/, replacement: pfad("seite/src/draussen/huelle.ts") }] },
  define: { FASSUNG: JSON.stringify(version) },
  build: { target: "es2022", outDir: "../dist-seite", emptyOutDir: true, rolldownOptions: { input: [pfad("seite/index.html"), pfad("seite/draussen/index.html")] } },
});
