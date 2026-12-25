<script lang="ts">
  import { d } from "../lib/dunkelkammer.svelte";
  import { zahl } from "../lib/format";
  import { stiladresse } from "../lib/huelle";
  import { z } from "../lib/zustand.svelte";
  import Kurve from "./Kurve.svelte";
  import Regler from "./Regler.svelte";
  import Taste from "./Taste.svelte";

  const e = $derived(d.werte!);
  const v = $derived(d.vorgabe);
</script>

<div class="rollt polster stapel">
  <div class="stile">
    {#each z.fest.stile as s (s.kennung)}
      <button aria-pressed={d.stilname === s.kennung} title={s.hinweis} onclick={() => d.entwickeln(structuredClone(s.werte))}>
        {#if d.stand}<img src={stiladresse(d.quelle!, s.kennung, d.anstoss)} alt="" />{:else}<span class="platz"></span>{/if}
        {s.name}
      </button>
    {/each}
  </div>
  <Kurve />
  <label class="ankreuzen"><input type="checkbox" checked={e.strecken} onchange={(x) => d.entwickeln({ strecken: x.currentTarget.checked })} />Automatisch strecken</label>
  <Regler name="Hintergrund" wert={e.hintergrund} von={0.02} bis={0.6} schritt={0.01} stellen={2} sperre={!e.strecken} vorgabe={v.hintergrund} setzen={(hintergrund) => d.entwickeln({ hintergrund })} />
  <Regler name="Schwarzpunkt" wert={e.schwarz} von={0} bis={0.5} schritt={0.005} stellen={3} vorgabe={v.schwarz} setzen={(w) => d.entwickeln({ schwarz: Math.min(w, e.weiss - 0.02) })} />
  <Regler name="Weißpunkt" wert={e.weiss} von={0.2} bis={1} schritt={0.005} stellen={3} vorgabe={v.weiss} setzen={(w) => d.entwickeln({ weiss: Math.max(w, e.schwarz + 0.02) })} />
  <Regler name="Gamma" wert={e.gamma} von={0.3} bis={3} schritt={0.05} stellen={2} vorgabe={v.gamma} setzen={(gamma) => d.entwickeln({ gamma })} />
  {#if d.stand?.farbig !== false}
    <Regler name="Farbe" wert={e.farbe} von={0} bis={3} schritt={0.05} stellen={2} vorgabe={v.farbe} setzen={(farbe) => d.entwickeln({ farbe })} />
    <label class="ankreuzen"><input type="checkbox" checked={e.weissabgleich} onchange={(x) => d.entwickeln({ weissabgleich: x.currentTarget.checked })} />Weißabgleich</label>
  {/if}
  <label class="ankreuzen">
    <input type="checkbox" bind:checked={d.marken} /><span class="dehnen">Überbelichtung zeigen</span>
    <span class="zahl leise">{zahl(d.ueberbelichtet * 100, 2)} %</span>
  </label>
</div>
<div class="fuss reihe">
  <Taste tat="entwicklung_zurueck" icon="arrow-rotate-left" text="Zurücksetzen" />
  <Taste tat="exportieren" icon="file-export" text="Exportieren" art="haupt dehnen" />
</div>
