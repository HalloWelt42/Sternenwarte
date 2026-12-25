// Zustand des Bereichs Wissen: Titelliste, offener Artikel, Gespeichertes

import type { Artikelstand } from "../vertrag/Artikelstand";
import type { Eintrag } from "../vertrag/Eintrag";
import type { Sammelbericht } from "../vertrag/Sammelbericht";
import { fragen, versuchen } from "./huelle";
import { neueste } from "./neueste";
import { melden } from "./meldungen.svelte";
import { einstellen, einstellungenSichern, vorgang, z } from "./zustand.svelte";

/** Kürzere Eingaben finden online nur Rauschen */
export const ONLINE_AB = 3;
const TIPPPAUSE = 350;

class Wissen {
  liste = $state<"titel" | "gespeichert">("titel");
  titel = $state.raw<string[]>([]);
  gespeichert = $state.raw<Eintrag[]>([]);
  suche = $state("");
  online = $state.raw<string[]>([]);
  onlinefehler = $state<string | null>(null);
  /** Die Wikipedia hat zur Suche noch nicht geantwortet */
  onlinesucht = $state(false);
  schluessel = $state<string | null>(null);
  stand = $state.raw<Artikelstand | null>(null);
  laedt = $state(false);
  fehler = $state<string | null>(null);
  /** Zählt hoch, wenn sich Bilder geändert haben */
  bildstand = $state(0);

  vorhanden = $derived(new Set(this.gespeichert.map((e) => e.schluessel)));
  belegt = $derived(this.gespeichert.reduce((summe, e) => summe + e.bytes, 0));
  hier = $derived.by(() => {
    const s = this.suche.trim().toLocaleLowerCase("de");
    return s ? this.titel.filter((t) => t.toLocaleLowerCase("de").includes(s)) : this.titel;
  });
  /** Online gefunden und nicht schon in der Liste */
  dazu = $derived(this.online.filter((t) => !this.hier.includes(t)));

  async lesen(): Promise<void> {
    const [titel, gespeichert] = await Promise.all([
      versuchen<string[]>("wissenstitel"),
      versuchen<Eintrag[]>("artikel_liste"),
    ]);
    if (titel) this.titel = titel;
    if (gespeichert) this.gespeichert = gespeichert;
  }

  private uhr: ReturnType<typeof setTimeout> | undefined;
  private onlineSuchen = neueste(async (suche: string) => {
    try {
      const gefunden = await fragen<string[]>("wissen_suchen", { suche });
      if (suche !== this.suche.trim()) return;
      this.online = gefunden;
      this.onlinefehler = null;
      this.onlinesucht = false;
    } catch (grund) {
      if (suche !== this.suche.trim()) return;
      this.onlinefehler = String(grund);
      this.onlinesucht = false;
    }
  });
  suchen(text: string): void {
    this.suche = text;
    clearTimeout(this.uhr);
    const kurz = text.trim();
    this.onlinefehler = null;
    this.onlinesucht = kurz.length >= ONLINE_AB;
    if (kurz.length < ONLINE_AB) this.online = [];
    else this.uhr = setTimeout(() => this.onlineSuchen(kurz), TIPPPAUSE);
  }

  /** Öffnet einen Artikel. Gespeichertes steht sofort da, Altes wird aufgefrischt; Fehlendes nur geholt, wenn gewollt. */
  async oeffnen(schluessel: string, fehlendesHolen = true): Promise<void> {
    if (this.schluessel !== schluessel) this.stand = null;
    this.schluessel = schluessel;
    this.fehler = null;
    const stand = await versuchen<Artikelstand>("artikel", { schluessel, holen: false });
    if (this.schluessel !== schluessel || !stand) return;
    this.stand = stand;
    if (stand.artikel ? stand.alt : fehlendesHolen) await this.holen();
  }

  async holen(): Promise<void> {
    const schluessel = this.schluessel;
    if (schluessel === null) return;
    this.laedt = true;
    this.fehler = null;
    try {
      const stand = await fragen<Artikelstand>("artikel", { schluessel, holen: true });
      this.bildstand += 1;
      if (this.schluessel === schluessel) this.stand = stand;
      this.gespeichert = (await versuchen<Eintrag[]>("artikel_liste")) ?? this.gespeichert;
    } catch (grund) {
      if (this.schluessel === schluessel) this.fehler = String(grund);
    } finally {
      if (this.schluessel === schluessel) this.laedt = false;
    }
  }

  async entfernen(schluessel: string): Promise<void> {
    await versuchen("artikel_entfernen", { schluessel });
    this.gespeichert = (await versuchen<Eintrag[]>("artikel_liste")) ?? this.gespeichert;
    this.bildstand += 1;
    if (this.schluessel === schluessel) [this.schluessel, this.stand] = [null, null];
  }

  /** Anderer Artikel für diesen Eintrag, aus einem Titel oder einer Adresse; leer stellt den eigenen wieder her. */
  async verweisen(eingabe: string): Promise<void> {
    const schluessel = this.schluessel;
    if (schluessel === null) return;
    const titel = eingabe.trim() ? await fragen<string>("artikel_verweis", { eingabe }) : "";
    const verweise = { ...z.einstellungen.verweise };
    if (titel && titel !== schluessel) verweise[schluessel] = titel;
    else delete verweise[schluessel];
    einstellen({ verweise });
    // Die Hülle liest den Verweis aus den Einstellungen
    await einstellungenSichern();
    await this.holen();
  }

  async bildWaehlen(datei: string): Promise<void> {
    if (this.schluessel === null) return;
    einstellen({ bilder: { ...z.einstellungen.bilder, [this.schluessel]: datei } });
    await einstellungenSichern();
    this.bildstand += 1;
  }

  async bildLaden(adresse: string): Promise<boolean> {
    const schluessel = this.schluessel;
    if (schluessel === null) return false;
    const datei = await versuchen<string>("artikel_bild", { schluessel, adresse });
    if (!datei) return false;
    await this.bildWaehlen(datei);
    this.stand = (await versuchen<Artikelstand>("artikel", { schluessel, holen: false })) ?? this.stand;
    return true;
  }

  async titelNachladen(): Promise<void> {
    const vorher = this.titel.length;
    const titel = await vorgang<string[]>("titel", "wissenstitel_nachladen", {});
    if (!titel) return;
    this.titel = titel;
    melden(`${titel.length - vorher} neue Titel`, "fertig");
  }

  async sammeln(jeArt: number | null): Promise<Sammelbericht | undefined> {
    const bericht = await vorgang<Sammelbericht>("sammeln", "artikel_sammeln", { jeArt });
    this.bildstand += 1;
    await this.lesen();
    return bericht;
  }
}
export const w = new Wissen();
