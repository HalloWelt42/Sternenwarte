<script lang="ts">
  // Liste von Objekten mit Richtung und Höhe; ein Klick wählt das Ziel und rückt es in die Mitte
  import type { Stand } from "../lib/draussen.svelte";
  import { richtung, zahl } from "../lib/format";
  import { h } from "../lib/himmel.svelte";
  import type { Objekt } from "../vertrag/Objekt";

  let { zeilen, leer, gewaehlt = () => h.aufsZiel() }: { zeilen: Stand[]; leer: string; gewaehlt?: () => void } = $props();
  function waehlen(o: Objekt) {
    h.waehlen(o);
    gewaehlt();
  }
</script>

{#each zeilen as r (r.objekt.id)}
  <button class="objekt einzeilig" aria-current={h.ziel?.id === r.objekt.id} onclick={() => waehlen(r.objekt)}>
    <b class="kurz">{r.objekt.name}</b><span class="zahl richtung"><span>{richtung(r.blick.azimut)}</span><span>{zahl(r.blick.hoehe)}°</span></span>
  </button>
{:else}<p class="polster leise">{leer}</p>{/each}
