<script lang="ts">
  // Die Karte der Mac-App: mit den Bildern aus der Wikipedia und den eigenen Aufnahmen an ihrer Stelle
  import { Bildvorrat } from "../lib/bildvorrat.svelte";
  import { DREHUNG, h } from "../lib/himmel.svelte";
  import { vorschauadresse, wissensadresse } from "../lib/huelle";
  import type { Himmelsbild } from "../lib/karte";
  import { w } from "../lib/wissen.svelte";
  import { z } from "../lib/zustand.svelte";
  import Himmelskarte from "./Himmelskarte.svelte";

  const vorrat = new Bildvorrat();
  const e = $derived(z.einstellungen);
  // Was sich nicht laden ließ, bekommt nach einer Änderung am Wissen noch eine Gelegenheit
  const bildZu = (artikel: string) =>
    w.vorhanden.has(artikel) ? vorrat.holen(`${artikel}|${w.bildstand}`, wissensadresse(artikel, 400, "-", w.bildstand)) : null;

  /** Eigene Aufnahmen mit bekannter Stelle; Mond und Planeten sind längst weitergewandert. Je Objekt zählt die neueste. */
  const aufnahmen = $derived.by(() => {
    if (!e.aufnahmen || !h.felder) return [];
    const je = new Map<string, (typeof z.bestand.aufnahmen)[number]>();
    for (const a of z.bestand.aufnahmen) {
      const k = a.objekt?.id ?? a.aufnahme.kennung;
      if (!a.nah && a.aufnahme.ra !== null && a.aufnahme.dec !== null && !je.has(k)) je.set(k, a);
    }
    return [...je.values()].reverse();
  });
  const eigene = (): Himmelsbild[] =>
    aufnahmen.map(({ aufnahme: a, objekt }) => {
      const mitte = new Date(a.beginn.replace(" ", "T")).getTime() + ((a.sekunden ?? 0) * a.bilder * 1000) / 2;
      return {
        objekt: objekt?.id ?? null, ra: a.ra!, dec: a.dec!, sternzeit: h.sternzeit + (mitte - h.zeit) * DREHUNG,
        feld: h.felder![a.kamera === "WIDE" ? 1 : 0]!, bild: vorrat.holen(`eigen|${a.kennung}`, vorschauadresse(a.kennung)),
      };
    });
</script>

<Himmelskarte {bildZu} {eigene} />
