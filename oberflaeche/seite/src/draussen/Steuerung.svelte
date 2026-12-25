<script lang="ts">
  // Liegt unten auf der Karte: mit dem Gerät schauen und die Richtung an einem hellen Stern nachstellen
  import { draussen } from "../../../src/lib/draussen.svelte";
  import { h, MOND } from "../../../src/lib/himmel.svelte";
  import { melden } from "../../../src/lib/meldungen.svelte";
  import type { Blick } from "../../../src/vertrag/Blick";
  import { s } from "./sensoren.svelte";

  let stellt = $state(false);
  let gewaehlt = $state("");
  const marken = $derived.by(() => {
    const alle: { name: string; wen?: string; blick: Blick }[] = draussen.sterne.map((r) => ({ name: r.objekt.name, blick: r.blick }));
    const mond = h.lage?.mondblick;
    if (mond && mond.hoehe > 15 && mond.hoehe < 75) alle.unshift({ name: MOND.name, wen: "den Mond", blick: mond });
    return alle;
  });
  const marke = $derived(marken.find((m) => m.name === gewaehlt) ?? marken[0]);

  function sitzt() {
    if (!marke || !s.nachstellen(marke.name, marke.blick)) return;
    stellt = false;
    melden("Richtung und Höhe stimmen jetzt", "fertig");
  }
  function aus() {
    stellt = false;
    s.loslassen();
  }
</script>

{#if s.folgt}<div class="fadenkreuz"></div>{/if}
{#if s.vorhanden}
  <div class="steuerung">
    {#if !s.folgt}
      <button class="taste haupt" onclick={() => s.folgen()}><i class="fa-solid fa-mobile-screen"></i>Mit dem Gerät schauen</button>
    {:else if stellt && marke}
      <p>Verdecke {marke.wen ?? marke.name} am Himmel mit der Mitte des Geräts.</p>
      <div class="reihe">
        <select class="feld" aria-label="Stern" value={marke.name} onchange={(e) => (gewaehlt = e.currentTarget.value)}>
          {#each marken as m (m.name)}<option>{m.name}</option>{/each}
        </select>
        <button class="taste haupt" onclick={sitzt}>Sitzt</button>
        <button class="taste" onclick={() => (stellt = false)}>Abbrechen</button>
      </div>
    {:else}
      {#if s.norden === null}<p>Halte das Gerät kurz flach, dann findet der Kompass Norden.</p>{/if}
      <div class="reihe">
        <button class="taste" disabled={!marke} title={marke ? "" : "Gerade steht kein heller Stern günstig"} onclick={() => (stellt = true)}>
          <i class="fa-solid fa-star"></i>An Stern nachstellen
        </button>
        <button class="taste" onclick={aus}><i class="fa-solid fa-hand"></i>Anhalten</button>
      </div>
    {/if}
  </div>
{/if}
