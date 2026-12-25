// Alles, was man tun kann: für Tasten, Tastatur und Menüleiste dieselbe Liste mit denselben Kennungen
// (app/src-tauri/src/menue.rs). `geht` sagt, ob es gerade wirkt; sonst sind Taste und Menüpunkt gesperrt. `an` setzt
// den Haken.

import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Kartenart } from "../vertrag/Kartenart";
import type { Modus } from "../vertrag/Modus";
import { d } from "./dunkelkammer.svelte";
import { h } from "./himmel.svelte";
import { fragen, versuchen } from "./huelle";
import { azimutVon, drehung, gezoomt, hoeheVon, richtungsvektor } from "./projektion";
import { w } from "./wissen.svelte";
import { bestandLesen, einstellen, einstellungenSichern, z, type Bereich } from "./zustand.svelte";

export interface Tat {
  tu: () => unknown;
  geht?: () => boolean;
  an?: () => boolean;
}

export async function arbeitsordnerWaehlen(): Promise<void> {
  const pfad = await versuchen<string | null>("ordner_waehlen", { art: "arbeitsordner" });
  if (!pfad) return;
  einstellen({ arbeitsordner: pfad });
  await einstellungenSichern();
  [d.kennung, d.staende] = [null, {}];
  await Promise.all([bestandLesen(), w.lesen()]);
}
export async function quelleWaehlen(): Promise<void> {
  const pfad = await versuchen<string | null>("ordner_waehlen", { art: "quelle" });
  if (pfad) einstellen({ quelle: pfad });
}

export async function vollbild(an: boolean): Promise<void> {
  z.vollbild = an;
  await getCurrentWindow().setFullscreen(an);
}

export function kompassAuf(objekt: Parameters<typeof h.waehlen>[0]): void {
  z.bereich = "sternkompass";
  h.waehlen(objekt);
}
export function wissenAuf(schluessel: string): void {
  z.bereich = "wissen";
  void w.oeffnen(schluessel);
}

function aufsZielRichten(): void {
  if (!h.stelle) return h.ansichtZurueck();
  const v = drehung(h.sternzeit, z.einstellungen.ort)(richtungsvektor(h.stelle.ra, h.stelle.dec));
  h.richten(hoeheVon(v), azimutVon(v));
}

const bild = () => z.bereich === "dunkelkammer" && !!d.stand;
const kompass = () => z.bereich === "sternkompass";
const himmel = () => kompass() || z.bereich === "draussen";
/** Artikel haben nichts zum Vergrößern. */
const flaeche = () => bild() || himmel();
const zoom = (faktor: number) => {
  if (!himmel()) return d.zoomen(faktor);
  const a = document.querySelector(".schirm")?.getBoundingClientRect();
  if (a) h.ansicht = gezoomt(z.einstellungen.karte, h.ansicht, faktor, { x: a.width / 2, y: a.height / 2 }, a.width, a.height);
};

const bereich = (b: Bereich): Tat => ({ tu: () => (z.bereich = b), an: () => z.bereich === b });
const thema = (m: Modus): Tat => ({ tu: () => einstellen({ modus: m }), an: () => z.einstellungen.modus === m });
const karte = (k: Kartenart): Tat => ({
  tu: () => einstellen({ karte: k }), geht: himmel, an: () => z.einstellungen.karte === k,
});
const schalter = (name: "sterne" | "sternbilder" | "gitter" | "aufnahmen"): Tat => ({
  tu: () => einstellen({ [name]: !z.einstellungen[name] }), geht: himmel, an: () => z.einstellungen[name],
});

export const taten: Record<string, Tat> = {
  einstellungen: { tu: () => (z.blatt = "einstellungen") },
  hilfe: { tu: () => (z.blatt = "hilfe") },
  arbeitsordner: { tu: arbeitsordnerWaehlen },
  importieren: { tu: () => (z.blatt = "import"), geht: () => !!z.einstellungen.arbeitsordner },
  neu_lesen: { tu: bestandLesen, geht: () => !!z.einstellungen.arbeitsordner },
  exportieren: { tu: () => d.exportieren(), geht: bild },
  im_finder: {
    tu: () => versuchen("im_finder", { pfad: d.zeile?.aufnahme.ordner ?? d.panorama?.ordner }),
    geht: () => z.bereich === "dunkelkammer" && d.kennung !== null,
  },
  stapeln: { tu: () => d.stapeln(), geht: () => z.bereich === "dunkelkammer" && d.stapelbar },
  vergleichen: { tu: () => (d.vergleich = !d.vergleich), geht: bild, an: () => d.vergleich },
  vorher_merken: { tu: () => d.merken(), geht: bild },
  drehen_links: { tu: () => d.drehen(3), geht: bild },
  drehen_rechts: { tu: () => d.drehen(1), geht: bild },
  spiegeln: { tu: () => d.spiegeln(), geht: bild, an: () => d.lage.gespiegelt },
  ausrichtung_zurueck: { tu: () => d.geradestellen(), geht: () => bild() && d.ausgerichtet },
  ueberbelichtung: { tu: () => (d.marken = !d.marken), geht: bild, an: () => d.marken },
  entwicklung_zurueck: { tu: () => d.zuruecksetzen(), geht: () => bild() && d.veraendert },
  abspielen: { tu: () => (h.spielt = !h.spielt), geht: kompass, an: () => h.spielt },
  jetzt: { tu: () => h.aufJetzt(), geht: kompass, an: () => h.jetzt },
  zentrieren: { tu: aufsZielRichten, geht: () => himmel() && h.ziel !== null },
  karte_kuppel: karte("kuppel"),
  karte_panorama: karte("panorama"),
  karte_himmel: karte("himmel"),
  sterne: schalter("sterne"),
  sternbilder: schalter("sternbilder"),
  gitter: schalter("gitter"),
  aufnahmen: schalter("aufnahmen"),
  dunkelkammer: bereich("dunkelkammer"),
  sternkompass: bereich("sternkompass"),
  wissen: bereich("wissen"),
  draussen: bereich("draussen"),
  rotlicht: { tu: () => einstellen({ rotlicht: !z.einstellungen.rotlicht }), an: () => z.einstellungen.rotlicht },
  thema_dunkel: thema("dunkel"),
  thema_hell: thema("hell"),
  thema_system: thema("system"),
  schrift_groesser: { tu: () => einstellen({ schrift: z.einstellungen.schrift + 1 }), geht: () => z.einstellungen.schrift < 2 },
  schrift_kleiner: { tu: () => einstellen({ schrift: z.einstellungen.schrift - 1 }), geht: () => z.einstellungen.schrift > -1 },
  zoom_rein: { tu: () => zoom(1.4), geht: flaeche },
  zoom_raus: { tu: () => zoom(1 / 1.4), geht: flaeche },
  zoom_alles: { tu: () => (himmel() ? h.ansichtZurueck() : d.einpassen()), geht: flaeche },
  seitenleiste: {
    tu: () => einstellen({ seitenleiste: !z.einstellungen.seitenleiste }), an: () => z.einstellungen.seitenleiste,
  },
  vollbild: { tu: () => vollbild(!z.vollbild), geht: () => flaeche() || z.vollbild, an: () => z.vollbild },
};

export const geht = (kennung: string) => taten[kennung]?.geht?.() ?? true;
export function tun(kennung: string): void {
  if (geht(kennung)) void taten[kennung]?.tu();
}

/** Läuft als Effekt: Die Menüleiste zeigt immer, was gerade geht. */
export function menueFolgen(): void {
  const alle = Object.keys(taten);
  // Hinter einem Blatt ist alles gesperrt, was nur im Fenster dahinter etwas ändert
  const gesperrt = alle.filter((k) => !geht(k) || (z.blatt !== null && !/^(thema_|schrift_|rotlicht)/.test(k)));
  void fragen("menue_stand", { gesperrt, haken: alle.filter((k) => taten[k]!.an?.()) });
}

const MODI: Modus[] = ["dunkel", "hell", "system"];
export const naechsterModus = () => MODI[(MODI.indexOf(z.einstellungen.modus) + 1) % MODI.length]!;
