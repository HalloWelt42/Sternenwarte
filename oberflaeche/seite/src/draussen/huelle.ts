// Die Hülle der Seite Draußen. Sie tritt an die Stelle von src/lib/huelle.ts (siehe vite.seite.ts) und beantwortet dieselben
// Befehle: Den Himmel rechnet der Kern als WebAssembly, die Einstellungen liegen im Speicher des Browsers.
import karteAdresse from "../../daten/karte.json?url";
import kernAdresse from "../../daten/kern.wasm?url";
import sterneAdresse from "../../daten/sterne.bin?url";
import { melden } from "../../../src/lib/meldungen.svelte";
import type { Anfang } from "../../../src/vertrag/Anfang";
import type { Bestand } from "../../../src/vertrag/Bestand";
import type { Einstellungen } from "../../../src/vertrag/Einstellungen";
import type { Instrument } from "../../../src/vertrag/Instrument";
import type { Objekt } from "../../../src/vertrag/Objekt";
import type { Objektfilter } from "../../../src/vertrag/Objektfilter";
import type { Ort } from "../../../src/vertrag/Ort";
import type { Sichtfeld } from "../../../src/vertrag/Sichtfeld";
import type { Zeile } from "../../../src/vertrag/Zeile";
import { VERSION } from "../angaben";
import { kernLaden } from "./kern";
import { wetter } from "./wetter";

const SCHLUESSEL = "sternenwarte-draussen";
/** Berlin, bis der Standort bekannt ist */
const ORT: Ort = { breite: 52.52, laenge: 13.41 };

async function datei(adresse: string): Promise<ArrayBuffer> {
  const antwort = await fetch(adresse);
  if (!antwort.ok) throw new Error(`Die Himmelsdaten ließen sich nicht laden (${antwort.status})`);
  return antwort.arrayBuffer();
}
const kern = datei(kernAdresse).then(kernLaden);
const karte = datei(karteAdresse).then((b) => JSON.parse(new TextDecoder().decode(b)) as Pick<Anfang, "sternnamen" | "sternbilder">);
kern.catch(() => {});
karte.catch(() => {});

function gemerkt(): Partial<Einstellungen> {
  try {
    return (JSON.parse(localStorage.getItem(SCHLUESSEL) ?? "{}") ?? {}) as Partial<Einstellungen>;
  } catch {
    return {};
  }
}
/** Ob schon jemand gesagt hat, wo er steht */
export const ortBekannt = () => gemerkt().ort !== undefined;

async function anfang(): Promise<Anfang> {
  const [rechnen, namen] = await Promise.all([kern, karte]);
  const instrumente = rechnen<Instrument[]>("instrumente");
  const [, filter] = rechnen<[Sichtfeld, Objektfilter]>("optik", { instrument: instrumente[0] });
  const vorgabe: Einstellungen = {
    arbeitsordner: null, quelle: null, modus: "dunkel", rotlicht: false, schrift: 0, seitenleiste: true, lesespalte: false, ort: ORT,
    instrument: instrumente[0]!, filter, nurSichtbare: true, karte: "himmel", sterne: true, sternbilder: true, gitter: true, aufnahmen: false,
    ausrichtungen: {}, bilder: {}, verweise: {}, notizen: {},
  };
  return { version: VERSION, einstellungen: { ...vorgabe, ...gemerkt() }, instrumente, stile: [], objekte: [], ...namen };
}

/** Sterne ohne Eintrag im Katalog haben hier keinen Steckbrief. */
async function stern(nummer: number, ort: Ort): Promise<Objekt | null> {
  const [rechnen, { sternnamen }] = await Promise.all([kern, karte]);
  const name = sternnamen.find(([n]) => n === nummer)?.[1];
  if (!name) return null;
  const filter = rechnen<[Sichtfeld, Objektfilter]>("optik", { instrument: rechnen<Instrument[]>("instrumente")[0] })[1];
  const treffer = rechnen<Zeile[]>("zeilen", { suche: name, filter, zeit: Date.now(), ort, wolken: null });
  return treffer.find((t) => t.objekt.name === name)?.objekt ?? null;
}

const LEER: Bestand = { aufnahmen: [], panoramen: [], leer: null };
const eigene: Record<string, (werte: never) => unknown> = {
  anfang,
  bestand: () => LEER,
  einstellungen_setzen: ({ werte }: { werte: Einstellungen }) => {
    // Der Ort steht erst fest, wenn ihn jemand gesetzt hat
    const { ort, ...rest } = werte;
    const fest = ortBekannt() || ort.breite !== ORT.breite || ort.laenge !== ORT.laenge;
    localStorage.setItem(SCHLUESSEL, JSON.stringify(fest ? werte : rest));
  },
  wetter: ({ ort }: { ort: Ort }) => wetter(ort),
  stern: ({ nummer }: { nummer: number }) => stern(nummer, ORT),
};

export async function fragen<T>(befehl: string, werte: Record<string, unknown> = {}): Promise<T> {
  const selbst = eigene[befehl];
  if (selbst) return (await selbst(werte as never)) as T;
  return (await kern)<T>(befehl, werte);
}
export async function versuchen<T>(befehl: string, werte?: Record<string, unknown>): Promise<T | undefined> {
  try {
    return await fragen<T>(befehl, werte);
  } catch (grund) {
    melden(grund instanceof Error ? grund.message : String(grund));
    return undefined;
  }
}
/** Lange Vorgänge gibt es nur auf dem Mac. */
export const mitFortschritt = <T>(befehl: string, werte: Record<string, unknown>) => fragen<T>(befehl, werte);
export const sterne = async () => new Float32Array(await datei(sterneAdresse));
