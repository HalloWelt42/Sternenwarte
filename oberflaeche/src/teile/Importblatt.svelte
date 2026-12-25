<script lang="ts">
  import type { Importbericht } from "../vertrag/Importbericht";
  import { groesse } from "../lib/format";
  import { fragen } from "../lib/huelle";
  import { arbeitsordnerWaehlen, quelleWaehlen } from "../lib/tun.svelte";
  import { bestandLesen, einstellen, vorgang, z } from "../lib/zustand.svelte";
  import Blatt from "./Blatt.svelte";
  import Fortschritt from "./Fortschritt.svelte";

  let bericht = $state.raw<Importbericht | null>(null);
  let gefunden = $state<string | null>(null);
  const quelle = $derived(z.einstellungen.quelle ?? gefunden);
  $effect(() => {
    void fragen<string | null>("teleskop_suchen").then((p) => (gefunden = p));
  });
  async function los() {
    bericht = null;
    bericht = (await vorgang<Importbericht>("import", "importieren", { quelle })) ?? null;
    await bestandLesen();
  }
  const laeuft = $derived(!!z.vorgaenge.import);
</script>

<Blatt titel="Vom Teleskop importieren">
  <div class="stapel">
    <div class="ordnerwahl">
      <span>Von</span><span class="umbruch waehlbar">{quelle ?? "Kein Teleskop angeschlossen"}</span>
      <div class="reihe">
        {#if z.einstellungen.quelle}<button class="taste nur flach" title="Quelle vergessen" aria-label="Quelle vergessen" disabled={laeuft} onclick={() => einstellen({ quelle: null })}><i class="fa-solid fa-xmark"></i></button>{/if}
        <button class="taste" disabled={laeuft} onclick={quelleWaehlen}>Wählen</button>
      </div>
      <span>Nach</span><span class="umbruch waehlbar">{z.einstellungen.arbeitsordner}</span>
      <button class="taste" disabled={laeuft} onclick={arbeitsordnerWaehlen}>Wählen</button>
    </div>
    <p class="leise">Kopiert Aufnahmen, Panoramen, Dunkelbilder und Flats. Was schon da ist, wird übersprungen; auf dem Teleskop bleibt alles, wie es ist.</p>
    {#if bericht}
      <dl class="werte zahl">
        <dt>Neu</dt><dd>{bericht.neu}</dd><dt>Ergänzt</dt><dd>{bericht.ergaenzt}</dd><dt>Schon da</dt><dd>{bericht.schonDa}</dd>
        <dt>Kopiert</dt><dd>{bericht.dateien ? `${bericht.dateien} Dateien, ${groesse(bericht.bytes)}` : "nichts"}</dd>
      </dl>
      {#each bericht.fehler as f (f)}<p class="leise umbruch"><i class="fa-solid fa-triangle-exclamation mittel"></i> {f}</p>{/each}
    {/if}
  </div>
  {#snippet fuss()}
    {#if laeuft}<div class="dehnen"><Fortschritt art="import" /></div>
    {:else}<span class="dehnen"></span><button class="taste haupt" disabled={!quelle} onclick={los}><i class="fa-solid fa-file-import"></i>Importieren</button>{/if}
  {/snippet}
</Blatt>
