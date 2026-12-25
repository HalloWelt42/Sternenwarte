// Zustand der Dunkelkammer: welches Bild offen ist, wie es entwickelt und womit es verglichen wird

import type { Aufnahmezeile } from "../vertrag/Aufnahmezeile";
import type { Bildstand } from "../vertrag/Bildstand";
import type { Entwicklung } from "../vertrag/Entwicklung";
import type { Panorama } from "../vertrag/Panorama";
import type { Stapelwahl } from "../vertrag/Stapelwahl";
import type { Bildflaeche } from "./bildflaeche";
import { beginn } from "./format";
import { fragen } from "./huelle";
import { melden } from "./meldungen.svelte";
import { ausrichten, ausrichtung, vorgang, z } from "./zustand.svelte";

export interface Fassung {
  quelle: string;
  werte: Entwicklung;
  name: string;
}
export type Reiter = "entwickeln" | "stapeln" | "info";
type Ansicht = { massstab: number | null; x: number; y: number };
/** `massstab: null` passt das Bild ein. */
const EINGEPASST: Ansicht = { massstab: null, x: 0, y: 0 };

class Dunkelkammer {
  kennung = $state<string | null>(null);
  seite = $state<"geraet" | "stapel">("geraet");
  reiter = $state<Reiter>("entwickeln");
  /** Geladene Bilder nach Quelle */
  staende = $state<Record<string, Bildstand>>({});
  /** Entwicklung je Aufnahme; Gerätestapel und eigener Stapel teilen sie sich, damit der Vergleich gerecht ist */
  private je = $state<Record<string, Entwicklung>>({});
  vergleich = $state(false);
  teiler = $state(0.5);
  /** Selbst gemerkter Stand; ohne ihn gibt es eine sinnvolle Vorgabe */
  gemerkt = $state<Fassung | null>(null);
  marken = $state(false);
  ansicht = $state<Ansicht>({ ...EINGEPASST });
  verteilung = $state.raw<Float32Array | null>(null);
  ueberbelichtet = $state(0);
  laedt = $state(false);
  fehler = $state<string | null>(null);
  /** Zählt hoch, wenn sich hinter derselben Quelle ein neues Bild verbirgt */
  anstoss = $state(0);
  wahl = $state<Stapelwahl>({ verfahren: "sigma", dunkelbild: true, flat: true, kappa: 2.5, anteil: 0.3, hoechstens: null });
  /** Größe der Zeichenfläche in Punkten des Schirms; Bild.svelte misst sie */
  flaeche = $state({ breite: 1, hoehe: 1 });
  zeichner: Bildflaeche | null = null;

  zeile = $derived<Aufnahmezeile | undefined>(z.bestand.aufnahmen.find((a) => a.aufnahme.kennung === this.kennung));
  panorama = $derived<Panorama | undefined>(z.bestand.panoramen.find((p) => p.kennung === this.kennung));
  quelle = $derived(this.panorama ? `panorama/${this.kennung}` : this.zeile ? `${this.seite}/${this.kennung}` : null);
  stand = $derived(this.quelle ? this.staende[this.quelle] : undefined);
  hatStapel = $derived(this.kennung !== null && `stapel/${this.kennung}` in this.staende);
  werte = $derived(this.kennung === null ? undefined : (this.je[this.kennung] ?? this.vorgabe));
  lage = $derived(ausrichtung(this.kennung ?? ""));

  /** Stil, mit dem ein Bild anfängt */
  private get stil(): string {
    if (this.panorama || this.zeile?.aufnahme.kamera === "WIDE") return "linear";
    if (this.zeile?.nah) return "mond";
    const art = this.zeile?.objekt?.art ?? "";
    if (art === "Galaxie") return "galaxie";
    return /nebel|überrest|wolke/i.test(art) ? "nebel" : "sternhaufen";
  }
  get vorgabe(): Entwicklung {
    return z.fest.stile.find((s) => s.kennung === this.stil)!.werte;
  }
  get stilname(): string | undefined {
    const jetzt = JSON.stringify(this.werte);
    return z.fest.stile.find((s) => JSON.stringify(s.werte) === jetzt)?.kennung;
  }
  get veraendert(): boolean {
    return JSON.stringify(this.werte) !== JSON.stringify(this.vorgabe);
  }

  entwickeln(neu: Partial<Entwicklung>): void {
    if (this.kennung !== null && this.werte) this.je[this.kennung] = { ...$state.snapshot(this.werte), ...neu };
  }
  zuruecksetzen(): void {
    if (this.kennung !== null) delete this.je[this.kennung];
  }

  waehlen(kennung: string): void {
    if (kennung === this.kennung) return;
    this.kennung = kennung;
    this.seite = this.hatStapel ? "stapel" : "geraet";
    this.gemerkt = null;
    this.vergleich = false;
    this.fehler = null;
    this.verteilung = null;
    this.einpassen();
    if (this.panorama && this.reiter === "stapeln") this.reiter = "entwickeln";
    const nah = this.zeile?.nah ?? false;
    this.wahl.verfahren = nah ? "schaerfste" : "sigma";
    this.wahl.hoechstens = null;
  }

  /** Was links steht, wenn verglichen wird */
  vorher = $derived.by<Fassung | null>(() => {
    if (!this.vergleich || !this.quelle || !this.werte) return null;
    if (this.gemerkt) return this.gemerkt;
    if (this.seite === "stapel" && this.zeile?.aufnahme.stapel) {
      return { quelle: `geraet/${this.kennung}`, werte: this.werte, name: "Gerät" };
    }
    const linear = z.fest.stile[0]!;
    return { quelle: this.quelle, werte: linear.werte, name: linear.name };
  });
  get name(): string {
    return this.seite === "stapel" ? "Eigener Stapel" : this.panorama ? "Panorama" : "Gerät";
  }
  merken(): void {
    if (!this.quelle || !this.werte) return;
    this.gemerkt = { quelle: this.quelle, werte: $state.snapshot(this.werte), name: "Gemerkt" };
    this.vergleich = true;
  }

  drehen(viertel: number): void {
    if (this.kennung === null) return;
    // Im gespiegelten Bild dreht es sich sonst andersherum als auf der Taste
    const schritt = this.lage.gespiegelt ? 4 - viertel : viertel;
    ausrichten(this.kennung, { ...this.lage, viertel: (this.lage.viertel + schritt) % 4 });
    this.einpassen();
  }
  spiegeln(): void {
    if (this.kennung !== null) ausrichten(this.kennung, { ...this.lage, gespiegelt: !this.lage.gespiegelt });
  }
  geradestellen(): void {
    if (this.kennung !== null) ausrichten(this.kennung, { viertel: 0, gespiegelt: false });
  }
  get ausgerichtet(): boolean {
    return this.lage.viertel !== 0 || this.lage.gespiegelt;
  }

  // Vergrößerung

  /** Maßstab, bei dem das ganze Bild hineinpasst */
  passend = $derived.by(() => {
    if (!this.stand) return 1;
    const quer = this.lage.viertel % 2 === 1;
    const [b, h] = quer ? [this.stand.hoehe, this.stand.breite] : [this.stand.breite, this.stand.hoehe];
    return Math.min(this.flaeche.breite / b, this.flaeche.hoehe / h);
  });
  massstab = $derived(this.ansicht.massstab ?? this.passend);

  einpassen(): void {
    this.ansicht = { ...EINGEPASST };
  }
  /** Vergrößert um eine Stelle, gemessen von der Mitte der Fläche. */
  zoomen(faktor: number, x = 0, y = 0): void {
    const neu = Math.min(Math.max(this.passend * 24, 8), this.massstab * faktor);
    if (neu <= this.passend * 1.001) return this.einpassen();
    const f = neu / this.massstab;
    this.ansicht = { massstab: neu, x: x - (x - this.ansicht.x) * f, y: y - (y - this.ansicht.y) * f };
    this.schieben(0, 0);
  }
  schieben(dx: number, dy: number): void {
    if (this.ansicht.massstab === null || !this.stand) return;
    const quer = this.lage.viertel % 2 === 1;
    const [b, h] = quer ? [this.stand.hoehe, this.stand.breite] : [this.stand.breite, this.stand.hoehe];
    // Das Bild lässt sich nie ganz hinausschieben
    const grenze = (bild: number, flaeche: number) => Math.max(0, (bild * this.massstab - flaeche) / 2);
    const [gx, gy] = [grenze(b, this.flaeche.breite), grenze(h, this.flaeche.hoehe)];
    this.ansicht.x = Math.min(gx, Math.max(-gx, this.ansicht.x + dx));
    this.ansicht.y = Math.min(gy, Math.max(-gy, this.ansicht.y + dy));
  }

  // Stapeln und Exportieren

  get stapelbar(): boolean {
    return (this.zeile?.aufnahme.bilder ?? 0) > 1 && !z.vorgaenge.stapeln;
  }
  async stapeln(): Promise<void> {
    const kennung = this.kennung;
    if (kennung === null || !this.stapelbar) return;
    const stand = await vorgang<Bildstand>("stapeln", "stapeln", { kennung, wahl: $state.snapshot(this.wahl) });
    if (!stand) return;
    const quelle = `stapel/${kennung}`;
    this.zeichner?.vergessen(quelle);
    this.staende[quelle] = stand;
    this.anstoss += 1;
    if (this.kennung === kennung) {
      this.seite = "stapel";
      this.gemerkt = null;
      this.vergleich = !!this.zeile?.aufnahme.stapel;
    } else {
      melden(`Stapel fertig: ${z.bestand.aufnahmen.find((a) => a.aufnahme.kennung === kennung)?.name ?? kennung}`, "fertig");
    }
  }

  titel = $derived(this.panorama ? `Panorama ${this.panorama.zeilen} x ${this.panorama.spalten}` : (this.zeile?.name ?? ""));

  async exportieren(): Promise<void> {
    if (!this.quelle || !this.werte) return;
    const wann = beginn(this.zeile?.aufnahme.beginn ?? this.panorama?.beginn ?? "", false).split(".").reverse().join("-");
    const name = [this.titel, wann, this.seite === "stapel" ? "eigener Stapel" : ""].filter(Boolean).join(" ");
    try {
      const ziel = await fragen<string | null>("exportieren", {
        bild: this.quelle, werte: $state.snapshot(this.werte), ausrichtung: $state.snapshot(this.lage), name,
      });
      if (ziel) melden(`Gesichert: ${ziel.split("/").at(-1)}`, "fertig", ziel);
    } catch (grund) {
      melden(String(grund));
    }
  }
}
export const d = new Dunkelkammer();
