// Von Himmelskoordinaten auf den Schirm. Gerechnet wird mit Richtungen als Einheitsvektoren [Osten, Norden, oben].

import type { Kartenart } from "../vertrag/Kartenart";
import type { Ort } from "../vertrag/Ort";

export type Vektor = [number, number, number];
export type Stelle = { x: number; y: number };
const GRAD = Math.PI / 180;

export const klemmen = (w: number, von: number, bis: number) => Math.min(bis, Math.max(von, w));
const rund = (w: number) => ((w % 360) + 360) % 360;
/** Kürzester Weg von b nach a, -180 bis 180 */
export const winkel = (a: number, b: number) => rund(a - b + 180) - 180;

export function richtungsvektor(ra: number, dec: number): Vektor {
  const c = Math.cos(dec * GRAD);
  return [c * Math.cos(ra * GRAD), c * Math.sin(ra * GRAD), Math.sin(dec * GRAD)];
}

/** Dreht vom Äquator auf den Horizont des Standorts. */
export function drehung(sternzeit: number, ort: Ort): (v: ArrayLike<number>, i?: number) => Vektor {
  const [cl, sl] = [Math.cos(sternzeit * GRAD), Math.sin(sternzeit * GRAD)];
  const [cb, sb] = [Math.cos(ort.breite * GRAD), Math.sin(ort.breite * GRAD)];
  return (v, i = 0) => {
    const [x, y, z] = [v[i]!, v[i + 1]!, v[i + 2]!];
    const c = cl * x + sl * y;
    return [cl * y - sl * x, cb * z - sb * c, sb * z + cb * c];
  };
}

export const blickvektor = (hoehe: number, azimut: number): Vektor => {
  const c = Math.cos(hoehe * GRAD);
  return [c * Math.sin(azimut * GRAD), c * Math.cos(azimut * GRAD), Math.sin(hoehe * GRAD)];
};
export const hoeheVon = (v: Vektor) => Math.asin(klemmen(v[2], -1, 1)) / GRAD;
export const azimutVon = (v: Vektor) => rund(Math.atan2(v[0], v[1]) / GRAD);

/** Wohin der Nutzer schaut. In der Kuppel zählen Vergrößerung und Verschiebung, sonst Richtung und Weite. */
export interface Ansicht {
  zoom: number;
  x: number;
  y: number;
  azimut: number;
  hoehe: number;
  /** Grad von Rand zu Rand über die kürzere Seite */
  weite: number;
  /** Wie schräg das Gerät gehalten wird, in Grad; ohne Angabe liegt der Horizont waagerecht */
  rolle?: number;
}
export const WEITE = { kuppel: [1, 40], panorama: [4, 100], himmel: [3, 130] } as const;
export const ANSICHTEN: Record<Kartenart, Ansicht> = {
  kuppel: { zoom: 1, x: 0, y: 0, azimut: 0, hoehe: 90, weite: 180 },
  panorama: { zoom: 1, x: 0, y: 0, azimut: 180, hoehe: 40, weite: 92 },
  himmel: { zoom: 1, x: 0, y: 0, azimut: 180, hoehe: 35, weite: 75 },
};

export const mal = (p: Vektor, q: Vektor) => p[0] * q[0] + p[1] * q[1] + p[2] * q[2];

/** Wohin der Blick geht und was dabei auf dem Schirm rechts und oben ist */
export interface Achsen {
  vorn: Vektor;
  rechts: Vektor;
  oben: Vektor;
}
export function achsen(a: Pick<Ansicht, "azimut" | "hoehe" | "rolle">): Achsen {
  const waagerecht: Vektor = [Math.cos(a.azimut * GRAD), -Math.sin(a.azimut * GRAD), 0];
  const senkrecht = blickvektor(a.hoehe + 90, a.azimut);
  const [c, s] = [Math.cos((a.rolle ?? 0) * GRAD), Math.sin((a.rolle ?? 0) * GRAD)];
  const mische = (f: number, g: number) => [0, 1, 2].map((i) => waagerecht[i]! * f + senkrecht[i]! * g) as Vektor;
  return { vorn: blickvektor(a.hoehe, a.azimut), rechts: mische(c, -s), oben: mische(s, c) };
}

export interface Projektion {
  /** `null`, wenn die Stelle hinter dem Betrachter oder in der Kuppel unter dem Horizont liegt */
  hin(v: Vektor): Stelle | null;
  zurueck(p: Stelle): Vektor | null;
  /** Punkte je Grad in der Mitte */
  massstab: number;
}

export function projektion(art: Kartenart, a: Ansicht, breite: number, hoehe: number): Projektion {
  const [mx, my] = [breite / 2, hoehe / 2];
  const kurz = Math.min(breite, hoehe);
  if (art === "kuppel") {
    // Von unten gesehen: Norden oben, Osten links
    const r = (kurz / 2 - 28) * a.zoom;
    const [cx, cy] = [mx + a.x, my + a.y];
    return {
      massstab: r / 90,
      hin([o, n, h]) {
        if (h < -0.002) return null;
        const weg = (Math.acos(klemmen(h, -1, 1)) / (Math.PI / 2)) * r;
        const s = Math.hypot(o, n) || 1;
        return { x: cx - (o / s) * weg, y: cy - (n / s) * weg };
      },
      zurueck(p) {
        const [dx, dy] = [cx - p.x, cy - p.y];
        const weg = Math.hypot(dx, dy) / r;
        return weg > 1 ? null : blickvektor(90 - weg * 90, Math.atan2(dx, dy) / GRAD);
      },
    };
  }
  if (art === "panorama") {
    const je = hoehe / a.weite;
    return {
      massstab: je,
      hin: (v) => ({ x: mx + winkel(azimutVon(v), a.azimut) * je, y: my - (hoeheVon(v) - a.hoehe) * je }),
      zurueck(p) {
        const h = a.hoehe + (my - p.y) / je;
        return Math.abs(h) > 90 ? null : blickvektor(h, a.azimut + (p.x - mx) / je);
      },
    };
  }
  // Winkeltreu wie ein Blick nach draußen
  const { vorn, rechts, oben } = achsen(a);
  const f = kurz / 2 / (2 * Math.tan((a.weite * GRAD) / 4));
  return {
    massstab: f * GRAD,
    hin(v) {
      const z = mal(v, vorn);
      if (z < -0.6) return null;
      const s = (2 * f) / (1 + z);
      return { x: mx + mal(v, rechts) * s, y: my - mal(v, oben) * s };
    },
    zurueck(p) {
      const [x, y] = [(p.x - mx) / f, (my - p.y) / f];
      const q = x * x + y * y;
      const [r, o, z] = [(4 * x) / (4 + q), (4 * y) / (4 + q), (4 - q) / (4 + q)];
      return [0, 1, 2].map((i) => r * rechts[i]! + o * oben[i]! + z * vorn[i]!) as Vektor;
    },
  };
}

/** Verschiebt die Ansicht so, wie der Zeiger zieht. */
export function geschoben(art: Kartenart, a: Ansicht, dx: number, dy: number, breite: number, hoehe: number): Ansicht {
  if (art === "kuppel") {
    const grenze = Math.max(0, (Math.min(breite, hoehe) / 2) * (a.zoom - 0.6));
    return { ...a, x: klemmen(a.x + dx, -grenze, grenze), y: klemmen(a.y + dy, -grenze, grenze) };
  }
  const je = projektion(art, a, breite, hoehe).massstab;
  const [unten, oben] = art === "panorama" ? [-10, 90] : [-30, 89.5];
  // Nahe am Zenit dreht sich mehr Azimut in dieselbe Strecke
  const enge = art === "himmel" ? Math.max(0.15, Math.cos(a.hoehe * GRAD)) : 1;
  return { ...a, azimut: rund(a.azimut - dx / je / enge), hoehe: klemmen(a.hoehe + dy / je, unten, oben) };
}

/** Vergrößert um die Stelle unter dem Zeiger. */
export function gezoomt(art: Kartenart, a: Ansicht, faktor: number, p: Stelle, breite: number, hoehe: number): Ansicht {
  const [min, max] = WEITE[art];
  if (art === "kuppel") {
    const zoom = klemmen(a.zoom * faktor, min, max);
    const f = zoom / a.zoom;
    if (zoom === 1) return { ...a, zoom, x: 0, y: 0 };
    const [dx, dy] = [p.x - breite / 2, p.y - hoehe / 2];
    return geschoben(art, { ...a, zoom, x: dx - (dx - a.x) * f, y: dy - (dy - a.y) * f }, 0, 0, breite, hoehe);
  }
  const vorher = projektion(art, a, breite, hoehe).zurueck(p);
  let neu = { ...a, weite: klemmen(a.weite / faktor, min, max) };
  if (!vorher) return neu;
  // Auf der Kugel trifft ein Schritt nur ungefähr; nach wenigen sitzt die Stelle wieder unter dem Zeiger
  for (let i = 0; i < 4; i += 1) {
    const jetzt = projektion(art, neu, breite, hoehe).hin(vorher);
    if (!jetzt) break;
    neu = geschoben(art, neu, p.x - jetzt.x, p.y - jetzt.y, breite, hoehe);
  }
  return neu;
}
