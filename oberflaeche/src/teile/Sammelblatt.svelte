<script lang="ts">
  import type { Sammelbericht } from "../vertrag/Sammelbericht";
  import { w } from "../lib/wissen.svelte";
  import { z } from "../lib/zustand.svelte";
  import Blatt from "./Blatt.svelte";
  import Fortschritt from "./Fortschritt.svelte";

  const PAUSE = 5;
  let jeArt = $state<number | null>(5);
  let bericht = $state.raw<Sammelbericht | null>(null);
  /** Artikel zu den gewählten Objekten, die noch fehlen */
  const offen = $derived.by(() => {
    const je = new Map<string, Set<string>>();
    for (const o of z.fest.objekte) {
      const menge = je.get(o.art) ?? je.set(o.art, new Set()).get(o.art)!;
      if (o.artikel && (jeArt === null || menge.size < jeArt)) menge.add(o.artikel);
    }
    return [...je.values()].flatMap((m) => [...m]).filter((t) => !w.vorhanden.has(t)).length;
  });
  async function los() {
    bericht = null;
    bericht = (await w.sammeln(jeArt)) ?? null;
  }
</script>

<Blatt titel="Artikel zu allen Objekten laden" breite="32rem">
  <div class="stapel">
    <label class="zeile"><span>Je Art</span>
      <select class="feld" bind:value={jeArt} disabled={!!z.vorgaenge.sammeln}>
        {#each [3, 5, 10, 20] as n (n)}<option value={n}>die ersten {n}</option>{/each}
        <option value={null}>alle</option>
      </select>
    </label>
    <p class="leise">{offen ? `${offen} fehlen noch, das dauert etwa ${Math.max(1, Math.round((offen * (PAUSE + 1)) / 60))} min. Zwischen zwei Artikeln liegen ${PAUSE} Sekunden, um die Wikipedia zu schonen.` : "Alles schon da. Älteres als 30 Tage wird aufgefrischt."}</p>
    {#if bericht}
      {#if bericht.abgebrochen}<p>Abgebrochen. Was geladen ist, bleibt.</p>{/if}
      <dl class="werte zahl">
        <dt>Geladen</dt><dd>{bericht.geladen}</dd><dt>Schon da</dt><dd>{bericht.schonDa}</dd><dt>Nicht geladen</dt><dd>{bericht.fehler}</dd>
      </dl>
      <b>Verlauf</b>
      <dl class="werte verlauf">{#each bericht.verlauf as [titel, ergebnis] (titel)}<dt>{titel}</dt><dd>{ergebnis}</dd>{/each}</dl>
    {/if}
  </div>
  {#snippet fuss()}
    {#if z.vorgaenge.sammeln}<div class="dehnen"><Fortschritt art="sammeln" /></div>
    {:else}<span class="dehnen"></span><button class="taste haupt" onclick={los}><i class="fa-solid fa-download"></i>Laden</button>{/if}
  {/snippet}
</Blatt>
