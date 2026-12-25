// Eine Orientierungskugel: der Himmel als kleine Kugel um den Standort, darin ein Gestirn mit Sichtlinie, Fußpunkt und
// seinem Weg an diesem Tag. Ein Drahtgestell ohne Füllung: Man sieht hindurch, die Rückseite ist nur schwächer.

import { mondscheibe } from "./karte";
import { azimutVon, blickvektor, drehung, hoeheVon, richtungsvektor, type Stelle, type Vektor } from "./projektion";
import type { Ort } from "../vertrag/Ort";

const GRAD = Math.PI / 180;
/** Blick von Süden, leicht von oben: Norden liegt hinten */
export const RUHELAGE = { drehen: 0, neigen: 24 };
export type Haltung = typeof RUHELAGE;

export interface Kugeldaten {
  haltung: Haltung;
  farbe: string;
  /** Farbe des Gestells, passend zum Hintergrund */
  draht: string;
  sternzeit: number;
  ort: Ort;
  stelle: { ra: number; dec: number } | null;
  /** Wohin die Karte blickt, mit halber Breite des Blickfelds in Grad */
  blick: { azimut: number; halb: number } | null;
  phase: { beleuchtet: number; zunehmend: boolean } | null;
  mond: HTMLImageElement | null;
}

type Punkt = Stelle & { vorn: boolean };

export function kugel(haltung: Haltung, breite: number, hoehe: number): { r: number; hin: (v: Vektor) => Punkt } {
  const r = Math.min(breite, hoehe) / 2 - 13;
  const [cd, sd] = [Math.cos(haltung.drehen * GRAD), Math.sin(haltung.drehen * GRAD)];
  const [cn, sn] = [Math.cos(haltung.neigen * GRAD), Math.sin(haltung.neigen * GRAD)];
  return {
    r,
    hin([o, n, h]) {
      const [quer, weg] = [o * cd + n * sd, n * cd - o * sd];
      return { x: breite / 2 + quer * r, y: hoehe / 2 - (h * cn + weg * sn) * r, vorn: h * sn - weg * cn >= -1e-9 };
    },
  };
}

export function kugelZeichnen(g: CanvasRenderingContext2D, breite: number, hoehe: number, k: Kugeldaten): void {
  const { r, hin } = kugel(k.haltung, breite, hoehe);
  const mitte = { x: breite / 2, y: hoehe / 2 };
  g.clearRect(0, 0, breite, hoehe);

  /** Zieht eine Linie über die Kugel, hinten schwächer und unter dem Horizont gestrichelt. */
  const zug = (n: number, an: (i: number) => Vektor, farbe: string, dicke: number, kraft: number) => {
    g.strokeStyle = farbe;
    g.lineWidth = dicke;
    let vorher = an(0);
    for (let i = 1; i <= n; i += 1) {
      const v = an(i);
      const [a, b] = [hin(vorher), hin(v)];
      vorher = v;
      if (v[2] < -0.01 && i % 2) continue;
      g.globalAlpha = kraft * (b.vorn ? 1 : 0.45) * (v[2] < -0.01 ? 0.7 : 1);
      g.beginPath();
      g.moveTo(a.x, a.y);
      g.lineTo(b.x, b.y);
      g.stroke();
    }
    g.globalAlpha = 1;
  };

  if (k.blick) {
    const { azimut, halb } = k.blick;
    g.beginPath();
    g.moveTo(mitte.x, mitte.y);
    for (let i = -8; i <= 8; i += 1) {
      const p = hin(blickvektor(0, azimut + (i / 8) * halb));
      g.lineTo(p.x, p.y);
    }
    g.globalAlpha = 0.2;
    g.fillStyle = k.draht;
    g.fill();
    g.globalAlpha = 1;
  }
  for (let a = 0; a < 180; a += 45) zug(72, (i) => blickvektor(i * 5, a), k.draht, 1, a % 90 ? 0.2 : 0.34);
  for (const hoch of [-60, -30, 30, 60]) zug(72, (i) => blickvektor(hoch, i * 5), k.draht, 1, 0.2);
  zug(72, (i) => blickvektor(0, i * 5), k.draht, 1.4, 0.85);
  // Umriss der Kugel
  g.globalAlpha = 0.45;
  g.strokeStyle = k.draht;
  g.lineWidth = 1;
  kreis(g, mitte, r);
  g.stroke();
  g.globalAlpha = 1;

  if (k.stelle) {
    const e = richtungsvektor(k.stelle.ra, k.stelle.dec);
    // Weg an diesem Tag
    zug(120, (i) => drehung(k.sternzeit + i * 3, k.ort)(e), k.farbe, 1.3, 0.65);
    const v = drehung(k.sternzeit, k.ort)(e);
    const [p, fuss, ring] = [hin(v), hin([v[0], v[1], 0]), hin(blickvektor(0, azimutVon(v)))];
    const unten = hoeheVon(v) < 0;
    g.globalAlpha = unten ? 0.55 : 1;
    g.fillStyle = `${k.farbe}38`;
    g.beginPath();
    for (const q of [mitte, p, fuss]) g.lineTo(q.x, q.y);
    g.fill();
    g.strokeStyle = k.farbe;
    g.lineWidth = 1.5;
    g.setLineDash(unten ? [3, 3] : []);
    linie(g, mitte, p);
    g.setLineDash([]);
    g.lineWidth = 0.8;
    linie(g, p, fuss);
    linie(g, mitte, ring);
    g.globalAlpha = 1;
    g.fillStyle = k.farbe;
    kreis(g, ring, 2);
    g.fill();
    if (k.phase && !unten) {
      // Zunehmend ist rechts hell
      mondscheibe(g, k.mond, p, 7, k.phase.beleuchtet, k.phase.zunehmend ? 0 : Math.PI);
    } else {
      kreis(g, p, 4.5);
      if (unten) {
        g.lineWidth = 1.5;
        g.stroke();
      } else g.fill();
    }
  }
  g.fillStyle = k.draht;
  kreis(g, mitte, 2.2);
  g.fill();

  g.font = '600 13px "Barlow", sans-serif';
  g.textAlign = "center";
  g.textBaseline = "middle";
  for (const [text, a] of [["N", 0], ["O", 90], ["S", 180], ["W", 270]] as const) {
    const [p, v] = [hin(blickvektor(0, a)), blickvektor(0, a)];
    const weit = hin([v[0] * 1.17, v[1] * 1.17, 0]);
    g.globalAlpha = p.vorn ? 1 : 0.65;
    g.fillText(text, weit.x, weit.y);
  }
  g.globalAlpha = 1;
}

function kreis(g: CanvasRenderingContext2D, p: Stelle, r: number): void {
  g.beginPath();
  g.arc(p.x, p.y, r, 0, 7);
}
function linie(g: CanvasRenderingContext2D, a: Stelle, b: Stelle): void {
  g.beginPath();
  g.moveTo(a.x, a.y);
  g.lineTo(b.x, b.y);
  g.stroke();
}
