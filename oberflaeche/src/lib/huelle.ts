// Der Weg zur Hülle: Befehle, Bilder und Werte. Namen wie in app/src-tauri/src/befehle.rs und medien.rs.

import { Channel, invoke } from "@tauri-apps/api/core";
import type { Fortschritt } from "../vertrag/Fortschritt";
import { melden } from "./meldungen.svelte";

export const fragen = <T>(befehl: string, werte?: Record<string, unknown>) => invoke<T>(befehl, werte);

/** Wie `fragen`, aber eine Störung wird gemeldet und das Ergebnis ist `undefined`. */
export async function versuchen<T>(befehl: string, werte?: Record<string, unknown>): Promise<T | undefined> {
  try {
    return await invoke<T>(befehl, werte);
  } catch (grund) {
    melden(String(grund));
    return undefined;
  }
}

/** Ein Vorgang, der unterwegs meldet, wie weit er ist */
export function mitFortschritt<T>(
  befehl: string,
  werte: Record<string, unknown>,
  weiter: (f: Fortschritt) => void,
): Promise<T> {
  const kanal = new Channel<Fortschritt>();
  kanal.onmessage = weiter;
  return invoke<T>(befehl, { ...werte, kanal });
}

/**
 * Für alles, was beim Ziehen eines Reglers ständig neu gefragt wird: Es läuft höchstens eine Anfrage, und danach zählt
 * nur die neueste. So überholt keine alte Antwort eine neue.
 */
export function neueste<A extends unknown[]>(tun: (...werte: A) => Promise<void>): (...werte: A) => void {
  let laeuft = false;
  let naechste: A | null = null;
  return async (...werte) => {
    naechste = werte;
    if (laeuft) return;
    laeuft = true;
    while (naechste) {
      const dran: A = naechste;
      naechste = null;
      await tun(...dran).catch((grund: unknown) => melden(String(grund)));
    }
    laeuft = false;
  };
}

const ADRESSE = "sternenwarte://localhost";
const weg = (...teile: string[]) => `${ADRESSE}/${teile.map(encodeURIComponent).join("/")}`;

/** `quelle` ist "geraet/...", "stapel/..." oder "panorama/..." */
export const bildadresse = (quelle: string) => weg("bild", ...quelle.split("/"));
export const stiladresse = (quelle: string, stil: string, stand: number) =>
  `${weg("stil", stil, ...quelle.split("/"))}?${stand}`;
export const vorschauadresse = (kennung: string) => weg("vorschau", kennung);
/** Ohne `datei` das gewählte oder erste Bild; `stand` ändert die Adresse, wenn sich dahinter etwas geändert hat. */
export const wissensadresse = (artikel: string, breite: number, datei = "-", stand: number | string = 0) =>
  `${weg("wissen", String(breite), artikel, datei)}?${stand}`;

export async function rohdaten(adresse: string): Promise<ArrayBuffer> {
  const antwort = await fetch(adresse);
  if (!antwort.ok) throw new Error("Das Bild ist nicht mehr da");
  return antwort.arrayBuffer();
}
export const sterne = async () => new Float32Array(await rohdaten(weg("sterne")));
