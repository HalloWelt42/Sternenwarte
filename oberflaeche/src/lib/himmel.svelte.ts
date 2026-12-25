// Zustand des Sternkompasses: Zeit, Himmel darüber, Liste und Ziel

import type { Himmelslage } from "../vertrag/Himmelslage";
import type { Instrument } from "../vertrag/Instrument";
import type { Kartenart } from "../vertrag/Kartenart";
import type { Nacht } from "../vertrag/Nacht";
import type { Nachtplan } from "../vertrag/Nachtplan";
import type { Objekt } from "../vertrag/Objekt";
import type { Objektfilter } from "../vertrag/Objektfilter";
import type { Ort } from "../vertrag/Ort";
import type { Sichtfeld } from "../vertrag/Sichtfeld";
import type { Wetter } from "../vertrag/Wetter";
import type { Zeile } from "../vertrag/Zeile";
import { untrack } from "svelte";
import { mittagVor } from "./format";
import { fragen } from "./huelle";
import { neueste } from "./neueste";
import { RUHELAGE, type Haltung } from "./kugel";
import { ANSICHTEN, azimutVon, drehung, hoeheVon, richtungsvektor, type Ansicht } from "./projektion";
import { abgespielt, tempoZu } from "./zeitraffer";
import { einstellen, z } from "./zustand.svelte";

/** So weit darf eine Angabe zum Wetter vom gefragten Augenblick entfernt sein. */
const WETTER_GILT = 45 * 60_000;
/** Grad, um die sich der Himmel je Millisekunde dreht */
export const DREHUNG = 360.985_647_366_29 / 86_400_000;

/** Sonne und Mond wandern; ihre Stelle kommt aus der Himmelslage. */
const wandernd = (name: "Sonne" | "Mond", art: string): Objekt => ({
  id: name, name, bezeichnung: "", namen: [name], art, sternbild: "", ra: 0, dec: 0,
  mag: null, groesse: name === "Sonne" ? 32 : 31, artikel: name,
});
export const SONNE = wandernd("Sonne", "Stern");
export const MOND = wandernd("Mond", "Mond der Erde");

class Himmel {
  zeit = $state(Date.now());
  /** Die Zeit läuft mit der Uhr. */
  jetzt = $state(true);
  /** Der Zeitraffer läuft. */
  spielt = $state(false);
  tempo = $state("nacht");
  lage = $state.raw<Himmelslage | null>(null);
  private lagezeit = 0;
  katalog = $state.raw<Zeile[]>([]);
  treffer = $state.raw<Zeile[] | null>(null);
  suche = $state("");
  liste = $state<"objekte" | "nacht" | "sternbilder">("objekte");
  ziel = $state.raw<Objekt | null>(null);
  sternbild = $state<string | null>(null);
  nacht = $state.raw<Nacht | null>(null);
  wetter = $state.raw<Wetter | null>(null);
  wetterfehler = $state<string | null>(null);
  sichtfeld = $state.raw<Sichtfeld | null>(null);
  passend = $state.raw<Objektfilter | null>(null);
  /** Sichtfelder der beiden Kameras des Teleskops, Tele und Weitwinkel */
  felder = $state.raw<Sichtfeld[] | null>(null);
  ansichten = $state<Record<Kartenart, Ansicht>>(structuredClone(ANSICHTEN));

  /** Wie die drei Orientierungskugeln gerade gedreht sind */
  haltung = $state.raw<Haltung>({ ...RUHELAGE });

  mittag = $derived(mittagVor(this.zeit));
  wolken = $derived(this.wolkenUm(this.zeit));
  plan = $state.raw<Nachtplan | null>(null);
  /** Zwischen zwei Antworten des Kerns dreht sich der Himmel hier weiter. */
  sternzeit = $derived(this.lage ? this.lage.sternzeit + (this.zeit - this.lagezeit) * DREHUNG : 0);
  sichtbare = $derived((this.treffer ?? this.katalog).filter((r) => this.zeigen(r)));
  passende = $derived(this.katalog.filter((r) => r.grund === null));
  /** Gewähltes Ziel mit seiner Stelle zu dieser Zeit */
  stelle = $derived(
    this.ziel === null ? null : this.ziel.id === "Sonne" ? (this.lage?.sonne ?? null)
      : this.ziel.id === "Mond" ? (this.lage?.mond ?? null) : { ra: this.ziel.ra, dec: this.ziel.dec },
  );
  sternbilder = $derived.by(() => {
    const drehen = drehung(this.sternzeit, z.einstellungen.ort);
    return z.fest.sternbilder
      .map((s) => ({ name: s.name, hoehe: hoeheVon(drehen(richtungsvektor(s.ra, s.dec))) }))
      .sort((a, b) => b.hoehe - a.hoehe);
  });

  /** Bedeckung zu einer Zeit: gemessen für jetzt, sonst aus der Vorhersage */
  wolkenUm(zeit: number): number | null {
    if (!this.wetter) return null;
    if (Math.abs(zeit - this.wetter.geholt) < WETTER_GILT && this.wetter.wolken !== null) return this.wetter.wolken;
    return this.wetter.stunden.find(([t]) => Math.abs(zeit - t) <= 30 * 60_000)?.[1] ?? null;
  }
  /** Mittlere Bedeckung in einem Zeitraum */
  wolkenVon(von: number, bis: number): number | null {
    const werte = this.wetter?.stunden.filter(([t]) => t >= von - 30 * 60_000 && t <= bis + 30 * 60_000) ?? [];
    return werte.length ? werte.reduce((s, [, w]) => s + w, 0) / werte.length : null;
  }

  private zeigen(r: Zeile): boolean {
    // Wer sucht, bekommt alles, was so heißt
    if (this.treffer) return true;
    return r.grund === null && (!z.einstellungen.nurSichtbare || r.aussicht !== "unten");
  }

  private lageHolen = neueste(async (zeit: number, ort: object) => {
    const lage = await fragen<Himmelslage>("himmelslage", { zeit, ort });
    this.lagezeit = zeit;
    this.lage = lage;
  });
  private zeilenHolen = neueste(async (suche: string, werte: Record<string, unknown>) => {
    const zeilen = await fragen<Zeile[]>("zeilen", { suche: "", ...werte });
    const treffer = suche ? await fragen<Zeile[]>("zeilen", { suche, ...werte }) : null;
    this.katalog = zeilen;
    this.treffer = treffer;
  });
  private nachtHolen = neueste(async (werte: Record<string, unknown> | null) => {
    this.nacht = werte ? await fragen<Nacht>("nacht", werte) : null;
  });

  /** Läuft als Effekt: Jede Änderung von Zeit, Ort, Filter oder Suche holt nach, was davon abhängt. */
  folgen(): void {
    const [ort, filter] = $state.snapshot([z.einstellungen.ort, z.einstellungen.filter]) as [Ort, Objektfilter];
    this.lageHolen(this.zeit, ort);
    this.zeilenHolen(this.suche.trim(), { filter, zeit: this.zeit, ort, wolken: this.wolken });
  }
  private planHolen = neueste(async (werte: Record<string, unknown>) => {
    this.plan = await fragen<Nachtplan>("nachtplan", werte);
  });
  /** Der Plan gilt immer ab der wirklichen Zeit; ein verstellter Zeitregler ändert ihn nur, wenn er in einer anderen Nacht steht. */
  planFolgen(): void {
    if (this.liste !== "nacht" && z.bereich !== "draussen") return;
    const { filter, instrument, ort } = z.einstellungen;
    const heute = mittagVor(Date.now());
    const zeit = this.mittag > heute + 86_400_000 || this.mittag < heute ? this.mittag : Date.now();
    this.planHolen($state.snapshot({ filter, instrument, ort, mittag: mittagVor(zeit), zeit }));
  }
  nachtFolgen(): void {
    const o = this.ziel;
    const ziel = !o ? null : o.id === "Sonne" ? { art: "sonne" } : o.id === "Mond" ? { art: "mond" }
      : { art: "fest", ra: o.ra, dec: o.dec };
    this.nachtHolen(ziel && { ziel, ort: $state.snapshot(z.einstellungen.ort), von: this.mittag, zeit: this.zeit });
  }
  async felderHolen(): Promise<void> {
    const alle = z.fest.instrumente.map((instrument) => fragen<[Sichtfeld, Objektfilter]>("optik", { instrument }));
    this.felder = (await Promise.all(alle)).map(([feld]) => feld);
  }
  optikFolgen(): void {
    void fragen<[Sichtfeld, Objektfilter]>("optik", { instrument: $state.snapshot(z.einstellungen.instrument) })
      .then(([feld, filter]) => ([this.sichtfeld, this.passend] = [feld, filter]));
  }
  async wetterHolen(): Promise<void> {
    try {
      this.wetter = await fragen<Wetter>("wetter", { ort: $state.snapshot(z.einstellungen.ort) });
      this.wetterfehler = null;
    } catch (grund) {
      this.wetter = null;
      this.wetterfehler = String(grund);
    }
  }

  weiter(): void {
    if (this.jetzt) this.zeit = Date.now();
  }
  aufJetzt(): void {
    this.spielt = false;
    this.jetzt = true;
    this.zeit = Date.now();
  }
  stellen(zeit: number): void {
    this.jetzt = false;
    this.zeit = zeit;
  }
  /** Läuft als Effekt, solange der Sternkompass offen ist: Der Zeitraffer schiebt die Zeit mit jedem Bild weiter. */
  abspielen(): (() => void) | undefined {
    if (!this.spielt) return undefined;
    const tempo = tempoZu(this.tempo);
    let [start, beginn, zuletzt] = [untrack(() => this.zeit), performance.now(), untrack(() => this.zeit)];
    const schritt = () => {
      // Wer unterwegs am Regler zieht, spielt von dort weiter
      if (this.zeit !== zuletzt) [start, beginn] = [this.zeit, performance.now()];
      const neu = abgespielt(start, performance.now() - beginn, tempo);
      if (neu !== zuletzt) this.stellen(neu);
      zuletzt = this.zeit;
      bild = requestAnimationFrame(schritt);
    };
    let bild = requestAnimationFrame(schritt);
    return () => cancelAnimationFrame(bild);
  }

  /** Springt um ganze Tage, über die Zeitumstellung hinweg zur selben Uhrzeit. */
  tage(n: number): void {
    const t = new Date(this.zeit);
    this.stellen(t.setDate(t.getDate() + n));
  }

  waehlen(objekt: Objekt | null): void {
    this.ziel = objekt;
    if (objekt) this.sternbild = null;
  }
  async stern(nummer: number): Promise<void> {
    const o = await fragen<Objekt | null>("stern", { nummer });
    if (o) this.waehlen(o);
  }
  instrument(neu: Instrument): void {
    einstellen({ instrument: neu });
    void fragen<[Sichtfeld, Objektfilter]>("optik", { instrument: neu }).then(([, filter]) => einstellen({ filter }));
  }

  get ansicht(): Ansicht {
    return this.ansichten[z.einstellungen.karte];
  }
  set ansicht(a: Ansicht) {
    this.ansichten[z.einstellungen.karte] = a;
  }
  ansichtZurueck(): void {
    this.ansicht = { ...ANSICHTEN[z.einstellungen.karte] };
  }
  /** Wo das Ziel gerade steht */
  zielblick = $derived.by(() => {
    if (!this.stelle) return null;
    const v = drehung(this.sternzeit, z.einstellungen.ort)(richtungsvektor(this.stelle.ra, this.stelle.dec));
    return { hoehe: hoeheVon(v), azimut: azimutVon(v) };
  });
  aufsZiel(): void {
    if (this.zielblick) this.richten(this.zielblick.hoehe, this.zielblick.azimut);
    else this.ansichtZurueck();
  }
  /** Rückt eine Stelle des Himmels in die Mitte; in der ganzen Kuppel ist ohnehin alles zu sehen. */
  richten(hoehe: number, azimut: number): void {
    if (z.einstellungen.karte === "kuppel") this.ansichtZurueck();
    else this.ansicht = { ...this.ansicht, hoehe: Math.max(5, hoehe), azimut };
  }
}
export const h = new Himmel();
