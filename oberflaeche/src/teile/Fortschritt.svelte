<script lang="ts">
  // Ein laufender Vorgang: was gerade geschieht, wie weit, seit wann, und die Taste zum Abbrechen
  import { dauer } from "../lib/format";
  import { abbrechen, z } from "../lib/zustand.svelte";
  import type { Vorgang } from "../vertrag/Vorgang";

  let { art }: { art: Vorgang } = $props();
  const lauf = $derived(z.vorgaenge[art]);
  let jetzt = $state(Date.now());
  $effect(() => {
    const uhr = setInterval(() => (jetzt = Date.now()), 100);
    return () => clearInterval(uhr);
  });
</script>

{#if lauf}
  <div class="stapel fortschritt">
    <div class="reihe"><span class="dehnen kurz">{lauf.was}</span><span class="zahl leise">{dauer(Math.max(0, jetzt - lauf.seit) / 1000)}</span></div>
    <div class="balken"><div style:width="{lauf.anteil * 100}%"></div></div>
    <button class="taste breit" disabled={lauf.halt} onclick={() => abbrechen(art)}><i class="fa-solid fa-xmark"></i>Abbrechen</button>
  </div>
{/if}
