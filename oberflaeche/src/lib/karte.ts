// Zeichnet den Himmel und findet, was unter dem Zeiger liegt

import type { Aussicht } from "../vertrag/Aussicht";
import type { Himmelslage } from "../vertrag/Himmelslage";
import type { Kartenart } from "../vertrag/Kartenart";
import type { Objekt } from "../vertrag/Objekt";
import type { Ort } from "../vertrag/Ort";
import type { Sichtfeld } from "../vertrag/Sichtfeld";
import type { Sternbild } from "../vertrag/Sternbild";
import { azimutVon, blickvektor, drehung, hoeheVon, projektion, richtungsvektor } from "./projektion";
import type { Ansicht, Projektion, Stelle, Vektor } from "./projektion";

const GRAD = Math.PI / 180;
const SCHRIFT = '"Barlow", sans-serif';
const FARBE = { ziel: "#ffd479", linie: "143, 184, 255", objekt: "#6fd6a0", feld: "#ff9d8a", sonne: "#ffd34d", aufnahme: "#c9b3ff" };

export interface Kartendaten {
  art: Kartenart;
  ansicht: Ansicht;
  ort: Ort;
  sternzeit: number;
  lage: Himmelslage;
  objekte: { objekt: Objekt; aussicht: Aussicht }[];
  /** Je Stern Rektaszension, Deklination, Helligkeit, Farbe; der hellste zuerst */
  sterne: Float32Array | null;
  sternnamen: [number, string][];
  sternbilder: Sternbild[] | null;
  gitter: boolean;
  hervor: string | null;
  ziel: { objekt: Objekt; ra: number; dec: number } | null;
  sichtfeld: Sichtfeld | null;
  /** Zeitraum, in dem es dunkel ist, als Sternzeit in Grad */
  dunkel: { von: number; bis: number; stunden: { sternzeit: number; text: string }[] } | null;
  /** Eigene Aufnahmen, die neueste zuletzt */
  aufnahmen: Himmelsbild[];
  bild(artikel: string): HTMLImageElement | null;
  mond: HTMLImageElement | null;
}

/** Eine eigene Aufnahme am Himmel. Das Teleskop hält die Kamera waagerecht, deshalb zählt auch, wann sie entstand. */
export interface Himmelsbild {
  objekt: string | null;
  ra: number;
  dec: number;
  /** Sternzeit in Grad in der Mitte der Aufnahme */
  sternzeit: number;
  feld: Sichtfeld;
  bild: HTMLImageElement | null;
}

export type Fund =
  | { art: "objekt"; objekt: Objekt }
  | { art: "stern"; nummer: number }
  | { art: "sonne" }
  | { art: "mond" };

/** Richtungen der Sterne, einmal gerechnet */
let gerechnet: { aus: Float32Array; vektoren: Float32Array } | null = null;
function sternvektoren(sterne: Float32Array): Float32Array {
  if (gerechnet?.aus !== sterne) {
    const vektoren = new Float32Array((sterne.length / 4) * 3);
    for (let i = 0; i < sterne.length / 4; i += 1) vektoren.set(richtungsvektor(sterne[i * 4]!, sterne[i * 4 + 1]!), i * 3);
    gerechnet = { aus: sterne, vektoren };
  }
  return gerechnet.vektoren;
}

/** Je enger der Blick, desto schwächere Sterne */
const grenze = (massstab: number) => Math.min(9.5, 5.4 + 1.9 * Math.log2(massstab / 4));

function bisHelligkeit(sterne: Float32Array, mag: number): number {
  let [von, bis] = [0, sterne.length / 4];
  while (von < bis) {
    const m = (von + bis) >> 1;
    if (sterne[m * 4 + 2]! <= mag) von = m + 1;
    else bis = m;
  }
  return von;
}

const sternfarbe = (ci: number) =>
  ci < 0 ? "#b9d0ff" : ci < 0.3 ? "#e4edff" : ci < 0.6 ? "#fffdf0" : ci < 1 ? "#ffebc4" : ci < 1.4 ? "#ffd3a2" : "#ffb98a";

const mische = (a: number[], b: number[], t: number) => `rgb(${a.map((w, i) => Math.round(w + (b[i]! - w) * t)).join(" ")})`;
/** Farben am Horizont und im Zenit, je nach Stand der Sonne */
function himmelsfarben(sonne: number): [string, string] {
  // 0 ist Nacht, 1 heller Tag
  const t = Math.min(1, Math.max(0, (sonne + 18) / 24)) ** 1.6;
  return [mische([20, 34, 65], [88, 128, 178], t), mische([10, 18, 38], [38, 74, 128], t)];
}

export class Karte {
  private p: Projektion;
  private drehen: (v: ArrayLike<number>, i?: number) => Vektor;
  /** Umrisse der gezeichneten eigenen Bilder */
  private fotos: Stelle[][] = [];
  private belegt: [number, number, number, number][] = [];

  constructor(private g: CanvasRenderingContext2D, private breite: number, private hoehe: number, private k: Kartendaten) {
    this.p = projektion(k.art, k.ansicht, breite, hoehe);
    this.drehen = drehung(k.sternzeit, k.ort);
  }

  private stelle = (ra: number, dec: number) => {
    const v = this.drehen(richtungsvektor(ra, dec));
    const p = this.p.hin(v);
    return p && { ...p, unten: v[2] < -0.002 };
  };
  private draussen = (p: Stelle, rand = 40) =>
    p.x < -rand || p.y < -rand || p.x > this.breite + rand || p.y > this.hoehe + rand;

  zeichnen(): void {
    const { g, k } = this;
    g.clearRect(0, 0, this.breite, this.hoehe);
    this.belegt = [];
    g.save();
    this.grund();
    if (k.gitter) this.gitter();
    if (k.sternbilder) this.linien(k.sternbilder);
    this.eigene();
    if (k.ziel) this.bahn(k.ziel);
    if (k.sterne) this.sternfeld(k.sterne);
    if (k.ziel) this.rahmen(k.ziel);
    this.gestirne();
    // Das Ziel zuerst, damit sein Name Platz hat
    if (k.ziel && k.ziel.objekt.id !== "Sonne" && k.ziel.objekt.id !== "Mond") this.zielmarke(k.ziel);
    if (k.ziel) this.stunden(k.ziel);
    this.objektmarken();
    if (k.sterne) this.namen(k.sterne);
    if (k.sternbilder) this.bildnamen(k.sternbilder);
    this.boden();
    g.restore();
    this.richtungen();
  }

  /** Himmel; in der Kuppel zugleich der Ausschnitt, über den nichts hinausragt */
  private grund(): void {
    const { g, k } = this;
    const [rand, mitte] = himmelsfarben(k.lage.sonnenblick.hoehe);
    if (k.art === "kuppel") {
      const m = this.p.hin([0, 0, 1])!;
      const r = this.p.massstab * 90;
      const f = g.createRadialGradient(m.x, m.y, 0, m.x, m.y, r);
      f.addColorStop(0, mitte);
      f.addColorStop(1, rand);
      g.fillStyle = f;
      g.beginPath();
      g.arc(m.x, m.y, r, 0, 7);
      g.fill();
      g.clip();
      return;
    }
    const [oben, unten] = [80, 0].map((hoehe) => this.p.hin(blickvektor(hoehe, k.ansicht.azimut)));
    const f = g.createLinearGradient(0, Math.min(oben?.y ?? 0, this.hoehe), 0, Math.max(unten?.y ?? this.hoehe, 1));
    f.addColorStop(0, mitte);
    f.addColorStop(1, rand);
    g.fillStyle = f;
    g.fillRect(0, 0, this.breite, this.hoehe);
  }

  /** Erde vor dem Himmel; was darunter liegt, schimmert nur durch. */
  private boden(): void {
    const { g, k } = this;
    if (k.art === "kuppel") return;
    g.fillStyle = "rgba(14, 16, 18, 0.88)";
    g.strokeStyle = "rgba(200, 210, 225, 0.5)";
    g.lineWidth = 1.2;
    if (k.art === "panorama") {
      const y = this.p.hin(blickvektor(0, k.ansicht.azimut))!.y;
      g.fillRect(0, y, this.breite, Math.max(0, this.hoehe - y));
      return this.zug([{ x: 0, y }, { x: this.breite, y }]);
    }
    // Der Horizont ist in dieser Abbildung ein Kreis um eine Stelle senkrecht über oder unter der Mitte
    const neigung = (Math.abs(k.ansicht.hoehe) < 0.3 ? 0.3 : k.ansicht.hoehe) * GRAD;
    const f = this.p.massstab / GRAD;
    const mitte = this.hoehe / 2 - (2 * f) / Math.tan(neigung);
    const r = Math.abs((2 * f) / Math.sin(neigung));
    g.beginPath();
    if (neigung > 0) g.rect(0, 0, this.breite, this.hoehe);
    g.arc(this.breite / 2, mitte, r, 0, 2 * Math.PI, neigung > 0);
    g.fill("evenodd");
    g.beginPath();
    g.arc(this.breite / 2, mitte, r, 0, 2 * Math.PI);
    g.stroke();
  }

  private zug(punkte: (Stelle | null)[]): void {
    const { g } = this;
    g.beginPath();
    let vorher: Stelle | null = null;
    for (const p of punkte) {
      // Im Panorama springt eine Linie am Rand auf die andere Seite
      if (p && vorher && Math.abs(p.x - vorher.x) < this.breite * 0.8) g.lineTo(p.x, p.y);
      else if (p) g.moveTo(p.x, p.y);
      vorher = p;
    }
    g.stroke();
  }

  private gitter(): void {
    const { g } = this;
    g.lineWidth = 1;
    const reihe = (n: number, f: (i: number) => Vektor) => Array.from({ length: n + 1 }, (_, i) => this.p.hin(f(i)));
    for (let hoehe = 10; hoehe < 90; hoehe += 10) {
      g.strokeStyle = `rgba(255, 255, 255, ${hoehe % 30 ? 0.05 : 0.13})`;
      this.zug(reihe(120, (i) => blickvektor(hoehe, i * 3)));
    }
    for (let azimut = 0; azimut < 360; azimut += 15) {
      g.strokeStyle = `rgba(255, 255, 255, ${azimut % 45 ? 0.05 : 0.13})`;
      this.zug(reihe(30, (i) => blickvektor(azimut % 45 ? i * (80 / 30) : i * 3, azimut)));
    }
    g.fillStyle = "rgba(255, 255, 255, 0.5)";
    g.font = `500 13px ${SCHRIFT}`;
    for (const hoehe of [30, 60]) {
      const p = this.p.hin(blickvektor(hoehe, this.k.art === "kuppel" ? 0 : this.k.ansicht.azimut));
      if (p) this.schreiben(`${hoehe}°`, p.x + 5, p.y - 5, "left", true);
    }
  }

  private linien(bilder: Sternbild[]): void {
    const { g, k } = this;
    for (const b of bilder) {
      const an = k.hervor === b.name;
      g.strokeStyle = `rgba(${FARBE.linie}, ${k.hervor ? (an ? 0.95 : 0.16) : 0.42})`;
      g.lineWidth = an ? 2 : 1.2;
      for (const l of b.linien) this.zug(l.map(([ra, dec]) => this.stelle(ra, dec)));
    }
  }

  private bildnamen(bilder: Sternbild[]): void {
    const { g, k } = this;
    for (const b of bilder) {
      const an = k.hervor === b.name;
      const p = this.stelle(b.ra, b.dec);
      if (!p || p.unten || this.draussen(p, 0)) continue;
      g.font = `${an ? 600 : 500} ${an ? 16 : 14}px ${SCHRIFT}`;
      g.fillStyle = `rgba(170, 198, 245, ${k.hervor ? (an ? 1 : 0.3) : 0.75})`;
      this.schreiben(b.name, p.x, p.y, "center", an);
    }
  }

  /** Beschriftet, wenn der Platz noch frei ist. */
  private schreiben(text: string, x: number, y: number, seite: "left" | "center", immer = false): boolean {
    const { g } = this;
    const b = g.measureText(text).width;
    const [von, bis] = this.platz(y - 5);
    // Mittige Namen rücken am Rand nach innen
    const links = seite === "center" ? Math.max(von, Math.min(x - b / 2, bis - b)) : x;
    const feld: [number, number, number, number] = [links - 3, y - 14, links + b + 3, y + 5];
    if (!immer && this.belegt.some((f) => f[0] < feld[2] && f[2] > feld[0] && f[1] < feld[3] && f[3] > feld[1])) return false;
    this.belegt.push(feld);
    g.textAlign = "left";
    g.textBaseline = "alphabetic";
    g.fillText(text, links, y);
    return true;
  }

  /** Von wo bis wo in dieser Zeile etwas stehen kann; die Kuppel ist rund. */
  private platz(y: number): [number, number] {
    if (this.k.art !== "kuppel") return [4, this.breite - 4];
    const m = this.p.hin([0, 0, 1])!;
    const halb = Math.sqrt(Math.max(0, (this.p.massstab * 90) ** 2 - (Math.abs(y - m.y) + 8) ** 2));
    return [Math.max(4, m.x - halb + 4), Math.min(this.breite, m.x + halb) - 4];
  }

  /** Beschriftet etwas rechts daneben, am rechten Rand links davon. */
  private daneben(text: string, p: Stelle, r: number, immer = false): boolean {
    const b = this.g.measureText(text).width;
    const [von, bis] = this.platz(p.y);
    if (p.x + r + 5 + b < bis) return this.schreiben(text, p.x + r + 5, p.y + 4, "left", immer);
    if (p.x - r - 5 - b > von) return this.schreiben(text, p.x - r - 5 - b, p.y + 4, "left", immer);
    // Passt es auf keiner Seite, steht es darunter
    return this.schreiben(text, p.x, p.y + r + 17, "center", immer);
  }

  private sternfeld(sterne: Float32Array): void {
    const { g } = this;
    const v = sternvektoren(sterne);
    const mag = grenze(this.p.massstab);
    const n = bisHelligkeit(sterne, mag);
    // Schwache Sterne zuerst, damit helle oben liegen
    for (let i = n - 1; i >= 0; i -= 1) {
      const r = this.drehen(v, i * 3);
      if (r[2] < 0) continue;
      const p = this.p.hin(r);
      if (!p || this.draussen(p, 4)) continue;
      const m = sterne[i * 4 + 2]!;
      const s = Math.max(0.45, (mag - m) * 0.42 + 0.3);
      g.globalAlpha = Math.min(1, 0.35 + (mag - m) * 0.22);
      g.fillStyle = sternfarbe(sterne[i * 4 + 3]!);
      if (s < 1.1) g.fillRect(p.x - s, p.y - s, s * 2, s * 2);
      else {
        g.beginPath();
        g.arc(p.x, p.y, Math.min(s, 5), 0, 7);
        g.fill();
      }
    }
    g.globalAlpha = 1;
  }

  private namen(sterne: Float32Array): void {
    const { g, k } = this;
    g.font = `500 13px ${SCHRIFT}`;
    g.fillStyle = "rgba(241, 243, 246, 0.72)";
    const bis = grenze(this.p.massstab) - 4.4;
    for (const [i, name] of k.sternnamen) {
      if (sterne[i * 4 + 2]! > bis || k.ziel?.objekt.name === name) continue;
      const p = this.stelle(sterne[i * 4]!, sterne[i * 4 + 1]!);
      if (p && !p.unten && !this.draussen(p, 0)) this.daneben(name, p, 3);
    }
  }

  private eigene(): void {
    const { g, k } = this;
    for (const a of k.aufnahmen) {
      const m = this.stelle(a.ra, a.dec);
      if (!m || m.unten || this.draussen(m, 400)) continue;
      const breite = a.feld.breite * this.p.massstab;
      if (breite < 9) {
        g.fillStyle = FARBE.aufnahme;
        g.fillRect(m.x - 4, m.y - 3, 8, 6);
        continue;
      }
      const ecken = this.ecken(a);
      if (!ecken) continue;
      const [lo, ro, ru, lu] = ecken;
      if (a.bild) {
        // Drei Ecken legen die Abbildung fest; über so kleine Felder ist der Himmel eben
        const { naturalWidth: b, naturalHeight: h } = a.bild;
        g.save();
        g.globalAlpha = 0.9;
        g.transform((ro.x - lo.x) / b, (ro.y - lo.y) / b, (lu.x - lo.x) / h, (lu.y - lo.y) / h, lo.x, lo.y);
        g.drawImage(a.bild, 0, 0);
        g.restore();
        this.fotos.push(ecken);
      }
      g.strokeStyle = FARBE.aufnahme;
      g.lineWidth = 1.2;
      this.zug([lo, ro, ru, lu, lo]);
    }
  }

  /** Ecken einer Aufnahme auf dem Schirm, links oben beginnend: damals waagerecht, seither mit dem Himmel gedreht */
  private ecken(a: Himmelsbild): [Stelle, Stelle, Stelle, Stelle] | null {
    const e = richtungsvektor(a.ra, a.dec);
    const damals = drehung(a.sternzeit, this.k.ort);
    const v = damals(e);
    const [azimut, hoehe] = [azimutVon(v), hoeheVon(v)];
    const rechts: Vektor = [Math.cos(azimut * GRAD), -Math.sin(azimut * GRAD), 0];
    const oben = blickvektor(hoehe + 90, azimut);
    // Die Drehung zurück zum Äquator: ihre Spalten sind die Bilder der drei Achsen
    const achsen = ([[1, 0, 0], [0, 1, 0], [0, 0, 1]] as Vektor[]).map((x) => damals(x));
    const zurueck = (w: Vektor) => achsen.map((s) => s[0] * w[0] + s[1] * w[1] + s[2] * w[2]) as Vektor;
    const [b, h] = [Math.tan((a.feld.breite * GRAD) / 2), Math.tan((a.feld.hoehe * GRAD) / 2)];
    const punkte = ([[-1, 1], [1, 1], [1, -1], [-1, -1]] as const).map(([x, y]) => {
      const w = [0, 1, 2].map((j) => v[j]! + rechts[j]! * x * b + oben[j]! * y * h) as Vektor;
      const l = Math.hypot(...w);
      return this.p.hin(this.drehen(zurueck(w.map((c) => c / l) as Vektor)));
    });
    return punkte.every((p) => p !== null) ? (punkte as [Stelle, Stelle, Stelle, Stelle]) : null;
  }
  /** Liegt die Stelle in einem eigenen Bild? Dann ist dort schon das Echte zu sehen. */
  private imFoto = (p: Stelle) =>
    this.fotos.some((ecken) => {
      const seiten = ecken.map((a, i) => {
        const b = ecken[(i + 1) % ecken.length]!;
        return (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) > 0;
      });
      return seiten.every((s) => s === seiten[0]);
    });

  /** Halbmesser auf dem Schirm */
  private halbmesser = (minuten: number) => (minuten / 120) * this.p.massstab;

  private objektmarken(): void {
    const { g, k } = this;
    for (const { objekt: o } of k.objekte) {
      if (k.ziel?.objekt.id === o.id || o.groesse === null) continue;
      const p = this.stelle(o.ra, o.dec);
      if (!p || p.unten || this.draussen(p)) continue;
      const r = this.halbmesser(o.groesse);
      if (r > 14 && !this.imFoto(p) && this.rundbild(o, p, r)) continue;
      g.strokeStyle = FARBE.objekt;
      g.lineWidth = 1.4;
      g.beginPath();
      g.arc(p.x, p.y, Math.max(4, r), 0, 7);
      g.stroke();
      if (!this.draussen(p, 0) && (this.p.massstab > 12 || (o.mag ?? 99) < 4.2)) {
        g.font = `500 13px ${SCHRIFT}`;
        g.fillStyle = "rgba(150, 226, 188, 0.9)";
        this.daneben(o.name, p, Math.max(4, r));
      }
    }
  }

  /** Das Bild aus dem Artikel an seiner Stelle, wenn es da ist */
  private rundbild(o: Objekt, p: Stelle, r: number): boolean {
    const b = o.artikel ? this.k.bild(o.artikel) : null;
    if (!b) return false;
    const { g } = this;
    g.save();
    g.beginPath();
    g.arc(p.x, p.y, r, 0, 7);
    g.clip();
    const f = (r * 2) / Math.min(b.naturalWidth, b.naturalHeight);
    g.drawImage(b, p.x - (b.naturalWidth * f) / 2, p.y - (b.naturalHeight * f) / 2, b.naturalWidth * f, b.naturalHeight * f);
    g.restore();
    return true;
  }

  private zielmarke({ objekt, ra, dec }: { objekt: Objekt; ra: number; dec: number }): void {
    const { g } = this;
    const p = this.stelle(ra, dec);
    if (!p || p.unten || this.draussen(p, 0)) return;
    const echt = this.halbmesser(objekt.groesse ?? 0);
    const mitBild = objekt.groesse !== null && this.k.art !== "kuppel" && !this.imFoto(p) && this.rundbild(objekt, p, Math.max(20, echt));
    const r = mitBild ? Math.max(20, echt) : Math.max(11, echt);
    g.strokeStyle = FARBE.ziel;
    g.lineWidth = 2;
    g.beginPath();
    g.arc(p.x, p.y, r, 0, 7);
    g.stroke();
    this.zielname(objekt.name, p, r);
  }
  private zielname(name: string, p: Stelle, r: number): void {
    const { g } = this;
    g.font = `600 16px ${SCHRIFT}`;
    g.fillStyle = FARBE.ziel;
    this.daneben(name, p, r + 2, true);
  }

  /** Weg des Ziels über den Himmel; kräftig, solange es dunkel ist, mit vollen Stunden */
  private bahn({ ra, dec }: { ra: number; dec: number }): void {
    const { g, k } = this;
    const zu = (sternzeit: number) => {
      const v = drehung(sternzeit, k.ort)(richtungsvektor(ra, dec));
      return v[2] < 0 ? null : this.p.hin(v);
    };
    const bogen = (von: number, bis: number) =>
      this.zug(Array.from({ length: 121 }, (_, i) => zu(von + ((bis - von) * i) / 120)));
    g.lineWidth = 1.2;
    g.strokeStyle = "rgba(255, 212, 121, 0.28)";
    bogen(k.sternzeit - 180, k.sternzeit + 180);
    if (!k.dunkel) return;
    g.lineWidth = 2;
    g.strokeStyle = "rgba(255, 212, 121, 0.7)";
    bogen(k.dunkel.von, k.dunkel.bis);
  }

  private stunden({ ra, dec }: { ra: number; dec: number }): void {
    const { g, k } = this;
    if (!k.dunkel) return;
    g.font = `500 13px ${SCHRIFT}`;
    g.fillStyle = "rgba(255, 212, 121, 0.85)";
    for (const s of k.dunkel.stunden) {
      const v = drehung(s.sternzeit, k.ort)(richtungsvektor(ra, dec));
      const p = v[2] < 0 ? null : this.p.hin(v);
      if (!p || this.draussen(p, 0)) continue;
      g.beginPath();
      g.arc(p.x, p.y, 2.5, 0, 7);
      g.fill();
      this.daneben(s.text, { x: p.x, y: p.y - 9 }, 1);
    }
  }

  /** Was das Instrument auf einmal sieht, waagerecht ausgerichtet */
  private rahmen({ ra, dec }: { ra: number; dec: number }): void {
    const { g, k } = this;
    if (!k.sichtfeld) return;
    const v = this.drehen(richtungsvektor(ra, dec));
    if (v[2] < 0) return;
    const [azimut, hoehe] = [azimutVon(v), hoeheVon(v)];
    const rechts: Vektor = [Math.cos(azimut * GRAD), -Math.sin(azimut * GRAD), 0];
    const oben = blickvektor(hoehe + 90, azimut);
    const [b, h] = [Math.tan((k.sichtfeld.breite * GRAD) / 2), Math.tan((k.sichtfeld.hoehe * GRAD) / 2)];
    const kante = (x0: number, y0: number, x1: number, y1: number) => Array.from({ length: 9 }, (_, i) => {
      const [x, y] = [(x0 + ((x1 - x0) * i) / 8) * b, (y0 + ((y1 - y0) * i) / 8) * h];
      const q = [0, 1, 2].map((j) => v[j]! + rechts[j]! * x + oben[j]! * y) as Vektor;
      const l = Math.hypot(...q);
      return this.p.hin(q.map((w) => w / l) as Vektor);
    });
    g.strokeStyle = FARBE.feld;
    g.lineWidth = 1.6;
    this.zug([...kante(-1, -1, 1, -1), ...kante(1, -1, 1, 1), ...kante(1, 1, -1, 1), ...kante(-1, 1, -1, -1)]);
  }

  private gestirne(): void {
    const { g, k } = this;
    const gewaehlt = k.ziel?.objekt.id;
    const setzen = (name: string, ra: number, dec: number, malen: (p: Stelle, r: number, v: Vektor) => void) => {
      const v = this.drehen(richtungsvektor(ra, dec));
      const p = v[2] < -0.01 ? null : this.p.hin(v);
      if (!p || this.draussen(p)) return;
      const r = Math.max(11, this.halbmesser(31));
      malen(p, r, v);
      if (gewaehlt === name) return this.zielname(name, p, r);
      g.font = `600 15px ${SCHRIFT}`;
      g.fillStyle = "#fff";
      this.daneben(name, p, r + 1, true);
    };
    setzen("Sonne", k.lage.sonne.ra, k.lage.sonne.dec, (p, r) => {
      g.fillStyle = FARBE.sonne;
      g.beginPath();
      g.arc(p.x, p.y, r, 0, 7);
      g.fill();
    });
    setzen("Mond", k.lage.mond.ra, k.lage.mond.dec, (p, r, v) => {
      // Die helle Seite zeigt zur Sonne
      const s = this.drehen(richtungsvektor(k.lage.sonne.ra, k.lage.sonne.dec));
      const zu = v[0] * s[0] + v[1] * s[1] + v[2] * s[2];
      const q = v.map((w, i) => w + 0.01 * (s[i]! - zu * w)) as Vektor;
      const l = Math.hypot(...q);
      const daneben = this.p.hin(q.map((w) => w / l) as Vektor);
      mondscheibe(g, k.mond, p, r, k.lage.phase.beleuchtet, daneben ? Math.atan2(daneben.y - p.y, daneben.x - p.x) : 0);
    });
  }

  private richtungen(): void {
    const { g, k } = this;
    const alle = ["N", "NO", "O", "SO", "S", "SW", "W", "NW"];
    g.textAlign = "center";
    g.textBaseline = "middle";
    alle.forEach((text, i) => {
      const haupt = i % 2 === 0;
      g.font = `600 ${haupt ? 17 : 14}px ${SCHRIFT}`;
      g.fillStyle = haupt ? "#fff" : "rgba(255, 255, 255, 0.65)";
      if (k.art === "kuppel") {
        const m = this.p.hin([0, 0, 1])!;
        const p = this.p.hin(blickvektor(0, i * 45))!;
        const r = this.p.massstab * 90;
        g.fillText(text, p.x + ((p.x - m.x) / r) * 15, p.y + ((p.y - m.y) / r) * 15);
      } else {
        const p = this.p.hin(blickvektor(0, i * 45));
        if (p && !this.draussen(p, 0)) g.fillText(text, p.x, p.y + 15);
      }
    });
  }

  /** Was der Nutzer mit einem Klick meint: das nächste Objekt, sonst der nächste Stern */
  finden(p: Stelle): Fund | null {
    const { k } = this;
    let bester: Fund | null = null;
    let weg = Infinity;
    const pruefen = (ra: number, dec: number, reicht: number, fund: Fund) => {
      const q = this.stelle(ra, dec);
      const e = q && !q.unten ? Math.hypot(q.x - p.x, q.y - p.y) : Infinity;
      if (e < reicht && e < weg) [bester, weg] = [fund, e];
    };
    pruefen(k.lage.sonne.ra, k.lage.sonne.dec, 16, { art: "sonne" });
    pruefen(k.lage.mond.ra, k.lage.mond.dec, 16, { art: "mond" });
    for (const { objekt: o } of k.objekte) {
      if (o.groesse !== null) pruefen(o.ra, o.dec, Math.max(12, Math.min(40, this.halbmesser(o.groesse))), { art: "objekt", objekt: o });
    }
    if (bester || !k.sterne) return bester;
    const n = bisHelligkeit(k.sterne, grenze(this.p.massstab));
    let wertung = Infinity;
    for (let i = 0; i < n; i += 1) {
      const q = this.stelle(k.sterne[i * 4]!, k.sterne[i * 4 + 1]!);
      const e = q && !q.unten ? Math.hypot(q.x - p.x, q.y - p.y) : Infinity;
      // Von zwei nahen Sternen ist eher der helle gemeint
      const neu = e + k.sterne[i * 4 + 2]!;
      if (e < 11 && neu < wertung) [bester, wertung] = [{ art: "stern", nummer: i }, neu];
    }
    return bester;
  }
}

/** Mond mit seiner Phase; `winkel` zeigt zur hellen Seite. */
export function mondscheibe(
  g: CanvasRenderingContext2D, bild: HTMLImageElement | null, p: Stelle, r: number, beleuchtet: number, winkel: number,
): void {
  g.save();
  g.translate(p.x, p.y);
  g.beginPath();
  g.arc(0, 0, r, 0, 7);
  g.clip();
  g.fillStyle = "#d9d9d4";
  g.fillRect(-r, -r, 2 * r, 2 * r);
  if (bild) g.drawImage(bild, -r, -r, 2 * r, 2 * r);
  g.rotate(winkel);
  const b = r * (1 - 2 * beleuchtet);
  g.fillStyle = "rgba(10, 13, 22, 0.86)";
  g.beginPath();
  g.arc(0, 0, r + 1, Math.PI / 2, (3 * Math.PI) / 2);
  g.ellipse(0, 0, Math.abs(b), r + 1, 0, -Math.PI / 2, Math.PI / 2, b < 0);
  g.fill();
  g.restore();
}
