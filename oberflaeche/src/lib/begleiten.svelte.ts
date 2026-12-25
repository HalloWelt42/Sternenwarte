// Was läuft, solange die Oberfläche offen ist: Aussehen, Uhr, Himmel und Wetter. Gilt für die Mac-App und die Seite Draußen.
import { h } from "./himmel.svelte";
import { z } from "./zustand.svelte";

const UHR = 5_000;
const WETTER = 20 * 60_000;

/** Beim Aufbau der obersten Komponente aufrufen */
export function begleiten(): void {
  const system = matchMedia("(prefers-color-scheme: dark)");
  $effect(() => {
    const folgen = () => (z.systemDunkel = system.matches);
    folgen();
    system.addEventListener("change", folgen);
    return () => system.removeEventListener("change", folgen);
  });
  $effect(() => {
    const wurzel = document.documentElement.dataset;
    wurzel.modus = z.dunkel ? "dunkel" : "hell";
    wurzel.licht = z.einstellungen.rotlicht ? "rot" : "normal";
    wurzel.schrift = String(z.einstellungen.schrift);
  });
  $effect(() => h.folgen());
  $effect(() => h.nachtFolgen());
  $effect(() => h.planFolgen());
  $effect(() => h.optikFolgen());
  $effect(() => {
    void z.einstellungen.ort.breite;
    void z.einstellungen.ort.laenge;
    void h.wetterHolen();
    const uhr = setInterval(() => h.wetterHolen(), WETTER);
    return () => clearInterval(uhr);
  });
  $effect(() => {
    const uhr = setInterval(() => h.weiter(), UHR);
    return () => clearInterval(uhr);
  });
}
