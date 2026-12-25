// Der Himmel der Projektseite. Sterne, Sonne und Mond kommen fertig aus dem Kern der App (kern/examples/seite.rs), dazwischen
// liegen Stunden; hier wird nur noch zwischen ihnen vermittelt.
import himmelAdresse from "../daten/himmel.json?url";
import sterneAdresse from "../daten/sterne.bin?url";
import type { Kartendaten } from "../../src/lib/karte";
import { azimutVon, drehung, hoeheVon, richtungsvektor, winkel, type Ansicht } from "../../src/lib/projektion";
import type { Himmelslage } from "../../src/vertrag/Himmelslage";
import type { Objekt } from "../../src/vertrag/Objekt";
import type { Ort } from "../../src/vertrag/Ort";
import type { Stelle } from "../../src/vertrag/Stelle";
import type { Sternbild } from "../../src/vertrag/Sternbild";

export interface Himmelsdaten {
  ort: Ort;
  beginn: number;
  schritt: number;
  lagen: Himmelslage[];
  sternnamen: [number, string][];
  sternbilder: Sternbild[];
  objekte: Objekt[];
}
export interface Himmel extends Himmelsdaten {
  sterne: Float32Array;
}

const holen = async (adresse: string) => {
  const antwort = await fetch(adresse);
  if (!antwort.ok) throw new Error(`${adresse}: ${antwort.status}`);
  return antwort;
};
export async function laden(): Promise<Himmel> {
  const [daten, sterne] = await Promise.all([holen(himmelAdresse).then((a) => a.json()), holen(sterneAdresse).then((a) => a.arrayBuffer())]);
  return { ...(daten as Himmelsdaten), sterne: new Float32Array(sterne) };
}

/** Drehung des Himmels je Stunde in Grad */
const JE_STUNDE = 360.98564736629 / 24;
export const spanne = (h: Himmelsdaten) => (h.lagen.length - 1) * h.schritt;

/** Lage zu einer Zeit, gezählt ab dem Beginn der Daten */
export function lageZu(h: Himmelsdaten, seit: number): Himmelslage {
  const i = Math.min(h.lagen.length - 2, Math.max(0, Math.floor(seit / h.schritt)));
  const t = seit / h.schritt - i;
  const [a, b] = [h.lagen[i]!, h.lagen[i + 1]!];
  const zwischen = (x: Stelle, y: Stelle): Stelle => ({ ra: x.ra + winkel(y.ra, x.ra) * t, dec: x.dec + (y.dec - x.dec) * t });
  const sternzeit = a.sternzeit + JE_STUNDE * t;
  const [sonne, mond] = [zwischen(a.sonne, b.sonne), zwischen(a.mond, b.mond)];
  const drehen = drehung(sternzeit, h.ort);
  const blick = (s: Stelle) => {
    const v = drehen(richtungsvektor(s.ra, s.dec));
    return { hoehe: hoeheVon(v), azimut: azimutVon(v) };
  };
  return {
    sternzeit, sonne, mond, sonnenblick: blick(sonne), mondblick: blick(mond),
    phase: { ...a.phase, beleuchtet: a.phase.beleuchtet + (b.phase.beleuchtet - a.phase.beleuchtet) * t },
  };
}

export const kartendaten = (h: Himmel, lage: Himmelslage, ansicht: Ansicht, mond: HTMLImageElement | null): Kartendaten => ({
  art: "himmel", ansicht, ort: h.ort, sternzeit: lage.sternzeit, lage, sterne: h.sterne, sternnamen: h.sternnamen,
  sternbilder: h.sternbilder, objekte: h.objekte.map((objekt) => ({ objekt, aussicht: "gut" })), gitter: false, hervor: null,
  ziel: null, sichtfeld: null, dunkel: null, aufnahmen: [], bild: () => null, mond,
});
