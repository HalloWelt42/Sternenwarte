// Der Weg vom ersten Start bis zum Import, dazu Einstellungen, Hilfe und die Größen
import { mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { bis, rundgang, warten } from "./probe.mjs";

/** Was über den Rand seiner Leiste ragt oder sich mit dem Nachbarn überschneidet */
const GEDRAENGT = `(() => {
  const funde = [];
  const name = (e) => (e.innerText || e.title || e.className || e.tagName).toString().trim().slice(0, 24);
  for (const l of document.querySelectorAll(".kopf, .leiste, .fuss, .tabs, .gruppe, .reihe")) {
    const rand = l.getBoundingClientRect();
    const kinder = [...l.children].map((e) => [e, e.getBoundingClientRect()]).filter(([, r]) => r.width > 0);
    for (const [e, r] of kinder) if (r.right > rand.right + 1 || r.right > innerWidth + 1 || (l.matches(".leiste, .kopf, .fuss") && r.bottom > rand.bottom + 1)) funde.push("ragt hinaus: " + name(e));
    kinder.forEach(([e, r], i) => { const n = kinder[i + 1]; if (n && Math.abs(n[1].top - r.top) < 4 && n[1].left < r.right - 1) funde.push("überdeckt: " + name(e) + " | " + name(n[0])); });
  }
  if (document.documentElement.scrollWidth > innerWidth) funde.push("Seite rollt quer");
  return [...new Set(funde)];
})()`;

await rundgang(async (a) => {
  await a.erwarte("Erster Start fragt nach dem Ordner", ".leer", /In welchem Ordner/);
  await a.foto("start");
  const leer = join(a.wo, "leer");
  mkdirSync(leer);
  await a.waehle(leer);
  await a.menue("arbeitsordner");
  await a.erwarte("Leerer Ordner sagt, was fehlt", ".leer", /Ordner/);
  await a.foto("leer");

  // Import in den leeren Ordner
  await a.menue("importieren");
  await warten(300);
  await a.waehle(join(a.probe, "Teleskop"));
  await a.klickText(".blatt .ordnerwahl button", "Wählen");
  await a.erwarte("Quelle gewählt", ".blatt", /Teleskop/);
  await a.klickText(".blatt .fuss button", "Importieren");
  await bis("Import läuft", () => a.zahl(".blatt .fortschritt"), 3000).catch(() => {});
  await a.klickText(".blatt .fortschritt button", "Abbrechen");
  await bis("Import steht", async () => (await a.zahl(".blatt .fortschritt")) === 0, 20_000);
  await a.foto("import");
  await a.klickText(".blatt .fuss button", "Importieren");
  await a.erwarte("Nach dem Abbruch vollständig importiert", ".blatt .werte", /Neu\s+\d|Ergänzt\s+[1-9]/, 40_000);
  await a.klickText(".blatt .fuss button", "Importieren");
  await warten(300);
  await a.erwarte("Zweiter Import kopiert nichts", ".blatt .werte", /Neu\s+0\s+Ergänzt\s+0[\s\S]*nichts/, 20_000);
  await a.taste("Escape");
  await warten(500);
  a.punkt("Importiertes steht in der Liste", (await a.zahl(".eintrag")) > 0, `${await a.zahl(".eintrag")}, Ordner: ${readdirSync(leer)}`);

  await a.waehle(a.bilder);
  await a.menue("arbeitsordner");
  await bis("Bestand gewechselt", async () => (await a.zahl(".eintrag")) > 10);

  // Einstellungen
  await a.menue("einstellungen");
  await warten(300);
  await a.foto("einstellungen");
  await a.eingeben("#breite", "48.14", "change");
  await a.eingeben("#laenge", "999", "change");
  await a.eingeben("#profil", "Eigenes Instrument", "change");
  await warten(400);
  await a.eingeben("#brennweitewert", "400", "change");
  await warten(500);
  const e = a.einstellungen();
  a.punkt("Standort gemerkt, Unsinn abgelehnt", e.ort.breite === 48.14 && e.ort.laenge === 13.41, e.ort);
  a.punkt("Eigenes Instrument mit eigener Brennweite", e.instrument.brennweite === 400 && !e.instrument.name.startsWith("DWARF"), e.instrument.name);
  await a.taste("Escape");
  await a.menue("hilfe");
  await a.erwarte("Hilfe", ".blatt", /Hilfe/);
  await a.foto("hilfe");
  await a.taste("Escape");
  await warten(200);
  a.punkt("Esc schließt das Blatt", (await a.zahl(".blatt")) === 0);

  // Jede Schriftstufe, kleinstes und übliches Fenster, jeder Bereich
  await a.menue("schrift_kleiner");
  for (const stufe of [-1, 0, 1, 2]) {
    for (const [breite, hoehe] of [[1080, 700], [1280, 800]]) {
      await a.fragen({ art: "groesse", breite, hoehe });
      const funde = [];
      for (const bereich of ["dunkelkammer", "sternkompass", "wissen", "draussen"]) {
        await a.menue(bereich);
        await warten(/stern|drau/.test(bereich) ? 500 : 250);
        for (const f of await a.js(GEDRAENGT)) funde.push(`${bereich}: ${f}`);
        if (stufe === 2 && breite === 1080) await a.foto(`eng-${bereich}`);
      }
      a.punkt(`Schrift ${stufe}, ${breite} x ${hoehe}: nichts gedrängt`, funde.length === 0, funde);
    }
    await a.menue("schrift_groesser");
    await warten(150);
  }
}, { bestand: false });
