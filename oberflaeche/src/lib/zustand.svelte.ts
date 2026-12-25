// Was für die ganze App gilt: Einstellungen, Bestand, laufende Vorgänge und welcher Bereich offen ist

import type { Anfang } from "../vertrag/Anfang";
import type { Ausrichtung } from "../vertrag/Ausrichtung";
import type { Bestand } from "../vertrag/Bestand";
import type { Einstellungen } from "../vertrag/Einstellungen";
import type { Fortschritt } from "../vertrag/Fortschritt";
import type { Vorgang } from "../vertrag/Vorgang";
import { fragen, mitFortschritt, versuchen } from "./huelle";
import { melden } from "./meldungen.svelte";

export type Bereich = "dunkelkammer" | "sternkompass" | "wissen" | "draussen";
export type Blatt = "einstellungen" | "import" | "sammeln" | "hilfe";

class Zustand {
  // `beginnen` füllt beide, bevor die Oberfläche entsteht
  fest = $state.raw<Anfang>(null!);
  einstellungen = $state<Einstellungen>(null!);
  bestand = $state.raw<Bestand>({ aufnahmen: [], panoramen: [], leer: null });
  bereich = $state<Bereich>("dunkelkammer");
  blatt = $state<Blatt | null>(null);
  vollbild = $state(false);
  /** Ob das System gerade dunkel ist; zählt nur beim Modus System */
  systemDunkel = $state(true);
  dunkel = $derived(this.einstellungen?.rotlicht || (this.einstellungen?.modus === "system" ? this.systemDunkel : this.einstellungen?.modus === "dunkel"));
  vorgaenge = $state<Partial<Record<Vorgang, Fortschritt & { seit: number; halt?: boolean }>>>({});
}
export const z = new Zustand();

export async function beginnen(): Promise<void> {
  z.fest = await fragen<Anfang>("anfang");
  z.einstellungen = z.fest.einstellungen;
  await bestandLesen();
}

export async function bestandLesen(): Promise<void> {
  const neu = await versuchen<Bestand>("bestand");
  if (neu) z.bestand = neu;
}

let wartet: ReturnType<typeof setTimeout> | undefined;

/** Gilt sofort; gesichert wird kurz danach, damit ein gezogener Regler nicht hundertmal schreibt. */
export function einstellen(neu: Partial<Einstellungen>): void {
  Object.assign(z.einstellungen, neu);
  clearTimeout(wartet);
  wartet = setTimeout(einstellungenSichern, 250);
}

export async function einstellungenSichern(): Promise<void> {
  clearTimeout(wartet);
  await versuchen("einstellungen_setzen", { werte: $state.snapshot(z.einstellungen) });
}

export const GERADE: Ausrichtung = { viertel: 0, gespiegelt: false };
export const ausrichtung = (kennung: string): Ausrichtung => z.einstellungen.ausrichtungen[kennung] ?? GERADE;
export function ausrichten(kennung: string, neu: Ausrichtung): void {
  const alle = { ...z.einstellungen.ausrichtungen, [kennung]: neu };
  if (!neu.viertel && !neu.gespiegelt) delete alle[kennung];
  einstellen({ ausrichtungen: alle });
}

/** Führt einen langen Vorgang aus. Abbrechen ist keine Störung und wird nicht gemeldet. */
export async function vorgang<T>(art: Vorgang, befehl: string, werte: Record<string, unknown>): Promise<T | undefined> {
  const seit = Date.now();
  z.vorgaenge[art] = { was: "Beginnt", anteil: 0, seit };
  try {
    return await mitFortschritt<T>(befehl, werte, (f) => {
      const lauf = z.vorgaenge[art];
      if (!lauf) return;
      // Wer sofort abbricht, ist schneller als der Vorgang; dann gilt es, sobald er läuft
      if (lauf.halt) void versuchen("abbrechen", { vorgang: art });
      z.vorgaenge[art] = { ...f, seit, halt: lauf.halt };
    });
  } catch (grund) {
    if (String(grund) !== "Abgebrochen") melden(String(grund));
    return undefined;
  } finally {
    delete z.vorgaenge[art];
  }
}
export function abbrechen(art: Vorgang): void {
  const lauf = z.vorgaenge[art];
  if (lauf) lauf.halt = true;
  void versuchen("abbrechen", { vorgang: art });
}
