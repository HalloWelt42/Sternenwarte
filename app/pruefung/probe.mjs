// Ein Rundgang durch die echte App: eigener Datenordner, eigene Kopie des Materials, eine Liste von Prüfpunkten.
//
// STERNENWARTE_PROBE nennt einen Ordner mit "bilder" (Arbeitsordner) und "Teleskop" (Quelle für den Import). Kopiert wird
// als Klon des Dateisystems; das kostet keinen Platz, und das Original bleibt unberührt.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { App, bis, ordner, warten } from "./stand.mjs";

export { bis, warten };

const PROBE = process.env.STERNENWARTE_PROBE;
const FOTOS = process.env.STERNENWARTE_FOTOS;

export async function rundgang(tun, { bestand = true, breite = 1440, hoehe = 860 } = {}) {
  const thema = basename(process.argv[1], ".mjs");
  if (!PROBE || !existsSync(PROBE)) throw new Error("STERNENWARTE_PROBE nennt keinen Ordner mit Probematerial");
  const wo = ordner();
  const bilder = join(wo, "bilder");
  execFileSync("cp", ["-Rc", join(PROBE, "bilder"), bilder]);
  mkdirSync(join(wo, "daten"));
  if (bestand) writeFileSync(join(wo, "daten/einstellungen.json"), JSON.stringify({ arbeitsordner: bilder, quelle: join(PROBE, "Teleskop") }));

  let [gut, schlecht] = [0, 0];
  const punkt = (name, ja, mehr = "") => {
    if (ja) gut += 1;
    else schlecht += 1;
    console.log(`${ja ? "ok    " : "FEHLER"} ${name}${mehr === "" ? "" : `: ${typeof mehr === "string" ? mehr : JSON.stringify(mehr)}`}`);
  };
  const a = new App(wo);
  Object.assign(a, {
    punkt, wo, bilder, probe: PROBE,
    klickText: (wahl, text) =>
      a.js(`(() => { const e = [...document.querySelectorAll(${JSON.stringify(wahl)})].find((e) => e.innerText.includes(${JSON.stringify(text)})); e?.click(); return !!e })()`),
    zahl: (wahl) => a.js(`document.querySelectorAll(${JSON.stringify(wahl)}).length`),
    inhalt: (wahl) => a.js(`document.querySelector(${JSON.stringify(wahl)})?.innerText ?? ""`),
    eingeben: (wahl, wert, ereignis = "input") =>
      a.js(`(() => { const e = document.querySelector(${JSON.stringify(wahl)}); e.value = ${JSON.stringify(wert)}; e.dispatchEvent(new Event(${JSON.stringify(ereignis)}, { bubbles: true })); return 1 })()`),
    /** Wartet, bis der Text eines Elements passt; ein Prüfpunkt, kein Abbruch */
    erwarte: async (name, wahl, muster, frist = 6000) => {
      const text = () => a.inhalt(wahl);
      const da = await bis(name, async () => muster.test(await text()), frist).catch(() => false);
      punkt(name, da, (await text()).replace(/\s+/g, " ").slice(0, 110));
    },
    foto: async (name) => FOTOS && a.bild(join(FOTOS, `${thema}-${name}.png`)),
    einstellungen: () => JSON.parse(readFileSync(join(wo, "daten/einstellungen.json"), "utf8")),
    async vorbereiten() {
      await a.starten();
      await a.js('window.__f = []; addEventListener("error", (e) => __f.push(e.message)); addEventListener("unhandledrejection", (e) => __f.push(String(e.reason))); 1');
      await a.fragen({ art: "groesse", breite, hoehe });
      await warten(900);
    },
    async neustart() {
      punkt("Beendet sich sauber", (await a.beenden())?.code === 0);
      await a.vorbereiten();
    },
  });
  try {
    await a.vorbereiten();
    await tun(a);
    const fehler = [...new Set(await a.js("window.__f"))];
    punkt("Keine Fehler in der Oberfläche", fehler.length === 0, fehler);
  } catch (f) {
    punkt("Rundgang bis zum Ende", false, `${f.message} ${await a.abgelehnt().catch(() => "")}`);
    await a.foto("abbruch")?.catch(() => {});
  } finally {
    if ((await a.beenden()) === "läuft noch") await a.aus();
    // Nur der selbst angelegte Ordner dieser Prüfung
    rmSync(wo, { recursive: true, force: true });
  }
  console.log(`${thema}: ${gut} gut, ${schlecht} schlecht`);
  process.exitCode = schlecht ? 1 : 0;
}
