// Was der Bereich Draußen zeigt, auf dem Mac und auf der Seite für unterwegs

import type { Blick } from "../vertrag/Blick";
import type { Objekt } from "../vertrag/Objekt";
import { anpeilbar, HOCH_GENUG, verlauf } from "./draussen";
import { uhrzeit } from "./format";
import { h } from "./himmel.svelte";

const VORSCHLAEGE = 8;
export interface Stand {
  objekt: Objekt;
  blick: Blick;
}

class Draussen {
  /** Wie es mit dem Ziel weitergeht, in einem Satz */
  lage = $derived.by(() => {
    if (!h.zielblick || !h.nacht) return "";
    const weiter = verlauf(h.nacht, h.zeit);
    const was = weiter.steigt ? "Steigt" : "Sinkt";
    if (weiter.wechsel === null) return weiter.hoch ? `${was}, bleibt hoch genug` : `${was}, wird nicht mehr hoch genug`;
    return `${was}, ${weiter.hoch ? "hoch genug bis" : "hoch genug ab"} ${uhrzeit(weiter.wechsel)}`;
  });
  sterne = $derived<Stand[]>(anpeilbar(h.katalog));
  /** Lohnende Ziele der Nacht, die gerade hoch genug stehen */
  jetzt = $derived.by<Stand[]>(() => {
    const blicke = new Map(h.katalog.map((r) => [r.objekt.id, r.blick]));
    return (h.plan?.ziele ?? [])
      .map((v) => ({ objekt: v.objekt, blick: blicke.get(v.objekt.id) }))
      .filter((v): v is Stand => (v.blick?.hoehe ?? 0) >= HOCH_GENUG)
      .slice(0, VORSCHLAEGE);
  });
}
export const draussen = new Draussen();
