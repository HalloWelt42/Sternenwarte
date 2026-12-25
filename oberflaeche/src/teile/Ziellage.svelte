<script lang="ts">
  // Das gewählte Ziel mit Richtung und Höhe in großen Zahlen
  import { faeuste } from "../lib/draussen";
  import { draussen } from "../lib/draussen.svelte";
  import { richtung, zahl } from "../lib/format";
  import { h } from "../lib/himmel.svelte";

  let { leer }: { leer: string } = $props();
  const blick = $derived(h.zielblick);
  const hoch = $derived(blick ? faeuste(blick.hoehe) : 0);
</script>

<section class="polster ziellage">
  <h1 class="gross kurz">{h.ziel?.name ?? "Kein Ziel"}</h1>
  {#if blick}
    <div class="ablesen zahl">
      <div><b>{zahl(blick.azimut)}°</b><span>{richtung(blick.azimut)}</span></div>
      <div><b>{zahl(Math.abs(blick.hoehe))}°</b><span>{blick.hoehe > 0 ? "hoch" : "unter dem Horizont"}</span></div>
    </div>
    <p>{draussen.lage}</p>
    {#if hoch > 0}<p class="leise">{hoch} {hoch === 1 ? "Faust" : "Fäuste"} über dem Horizont</p>{/if}
  {:else}<p class="leise">{leer}</p>{/if}
</section>
