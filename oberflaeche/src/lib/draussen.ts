// Was man am Teleskop wissen will, gerechnet aus dem, was Himmel und Nacht schon hergeben

import type { Nacht } from "../vertrag/Nacht";
import type { Zeile } from "../vertrag/Zeile";

/** Ab hier stören Dunst, Dächer und Bäume kaum noch; dieselbe Grenze wie im Kern (himmel::vorschlag) */
export const HOCH_GENUG = 25;
/** Eine Faust am ausgestreckten Arm deckt etwa so viel Himmel ab. */
const FAUST = 10;

export interface Verlauf {
  steigt: boolean;
  hoch: boolean;
  /** Wann das Ziel die Grenze das nächste Mal kreuzt; `null`, wenn es bis zum Mittag so bleibt */
  wechsel: number | null;
}

/** Wie es mit dem Ziel ab `zeit` weitergeht */
export function verlauf(n: Nacht, zeit: number, grenze = HOCH_GENUG): Verlauf {
  const letzter = n.ziel.length - 1;
  const stelle = Math.min(letzter - 0.001, Math.max(0, (zeit - n.von) / n.schritt));
  const i = Math.floor(stelle);
  const jetzt = n.ziel[i]! + (n.ziel[i + 1]! - n.ziel[i]!) * (stelle - i);
  const hoch = jetzt >= grenze;
  let wechsel: number | null = null;
  let [a, ab] = [jetzt, stelle];
  for (let k = i + 1; k <= letzter && wechsel === null; k += 1) {
    const b = n.ziel[k]!;
    if (b >= grenze !== hoch) wechsel = n.von + (ab + ((grenze - a) / (b - a)) * (k - ab)) * n.schritt;
    [a, ab] = [b, k];
  }
  return { steigt: n.ziel[i + 1]! > n.ziel[i]!, hoch, wechsel };
}

/** Helle Sterne in bequemer Höhe, der hellste zuerst: gut zum Scharfstellen und um die Richtung zu prüfen */
export const anpeilbar = (zeilen: Zeile[], wieviele = 5) =>
  zeilen
    .filter((r) => r.objekt.art === "Stern" && r.objekt.mag !== null && r.objekt.mag < 2.2 && r.blick.hoehe >= 20 && r.blick.hoehe <= 75)
    .sort((a, b) => a.objekt.mag! - b.objekt.mag!)
    .slice(0, wieviele);

export const faeuste = (hoehe: number) => Math.max(0, Math.round(hoehe / FAUST));
