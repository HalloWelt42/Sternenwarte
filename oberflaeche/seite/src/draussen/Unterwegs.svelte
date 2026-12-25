<script lang="ts">
  // Draußen auf Handy und iPad: die Karte groß, darunter oder daneben Ziel, Ausrichten und Standort
  import { MediaQuery } from "svelte/reactivity";
  import { begleiten } from "../../../src/lib/begleiten.svelte";
  import { draussen } from "../../../src/lib/draussen.svelte";
  import { h } from "../../../src/lib/himmel.svelte";
  import { einstellen, z } from "../../../src/lib/zustand.svelte";
  import Ausrichten from "../../../src/teile/Ausrichten.svelte";
  import Himmelskarte from "../../../src/teile/Himmelskarte.svelte";
  import Meldungen from "../../../src/teile/Meldungen.svelte";
  import Standliste from "../../../src/teile/Standliste.svelte";
  import Ziellage from "../../../src/teile/Ziellage.svelte";
  import type { Kartenart } from "../../../src/vertrag/Kartenart";
  import { ortBekannt } from "./huelle";
  import Neigung from "./Neigung.svelte";
  import { s } from "./sensoren.svelte";
  import Standort from "./Standort.svelte";
  import Steuerung from "./Steuerung.svelte";

  const KARTEN: [Kartenart, string][] = [["kuppel", "Kuppel"], ["panorama", "Panorama"], ["himmel", "Himmel"]];
  const REITER = [["ziel", "Ziel"], ["ausrichten", "Ausrichten"], ["standort", "Standort"]] as const;

  begleiten();
  const breit = new MediaQuery("min-width: 64rem");
  // Beim ersten Mal zählt zuerst, wo du stehst
  let reiter = $state<(typeof REITER)[number][0]>(ortBekannt() ? "ziel" : "standort");
  let feld = $state<HTMLElement>();
  const e = $derived(z.einstellungen);

  function karte(art: Kartenart) {
    if (art !== "himmel") s.loslassen();
    einstellen({ karte: art });
  }
  function gewaehlt() {
    if (!s.folgt) h.aufsZiel();
    h.suche = "";
    reiter = "ziel";
    feld?.scrollTo(0, 0);
  }
</script>

{#snippet kippen(soll: number)}<Neigung {soll} />{/snippet}
{#snippet ziel()}
  <div class="polster suche"><input class="feld" type="search" placeholder="Ziel suchen" aria-label="Ziel suchen" autocomplete="off" bind:value={h.suche} /></div>
  {#if h.suche.trim()}
    <Standliste zeilen={h.treffer ?? []} leer="Nichts gefunden" {gewaehlt} />
  {:else}
    <Ziellage leer="Unten eines wählen oder in der Karte antippen" />
    <h2 class="abschnitt">Jetzt hoch genug</h2>
    <Standliste zeilen={draussen.jetzt} leer="Gerade steht nichts Passendes hoch genug" {gewaehlt} />
  {/if}
{/snippet}

<div class={["unterwegs draussen", { breit: breit.current }]}>
  {#if breit.current}<aside class="spalte"><div class="rollt" bind:this={feld}>{@render ziel()}</div></aside>{/if}

  <main class="mitte">
    <div class="leiste">
      <div class="tabs dehnen" role="tablist">
        {#each KARTEN as [art, name] (art)}
          <button role="tab" aria-selected={e.karte === art} onclick={() => karte(art)}>{name}</button>
        {/each}
      </div>
      <div class="gruppe">
        <button class="taste nur flach" title="Auf das Ziel richten" aria-label="Auf das Ziel richten" disabled={!h.ziel || s.folgt} onclick={() => h.aufsZiel()}><i class="fa-solid fa-crosshairs"></i></button>
        <button class="taste nur" title="Rotlicht" aria-label="Rotlicht" aria-pressed={e.rotlicht} onclick={() => einstellen({ rotlicht: !e.rotlicht })}><i class="fa-solid fa-lightbulb"></i></button>
      </div>
    </div>
    <div class="kartenfeld">
      <Himmelskarte mond="../mond.png" folgt={s.folgt} />
      <Steuerung />
    </div>
  </main>

  <aside class="spalte">
    {#if breit.current}
      <div class="rollt"><Ausrichten {kippen} {gewaehlt} /><Standort /></div>
    {:else}
      <div class="tabs voll" role="tablist">
        {#each REITER as [r, name] (r)}<button role="tab" aria-selected={reiter === r} onclick={() => (reiter = r)}>{name}</button>{/each}
      </div>
      <div class="rollt" bind:this={feld}>
        {#if reiter === "ziel"}{@render ziel()}
        {:else if reiter === "ausrichten"}<Ausrichten {kippen} {gewaehlt} />
        {:else}<Standort />{/if}
      </div>
    {/if}
  </aside>
</div>
<Meldungen />
