<script lang="ts">
  // Ein gespeicherter Artikel mit Überschriften und Bildern, im Wissen wie im Steckbrief
  import type { Artikel } from "../vertrag/Artikel";
  import { wissensadresse } from "../lib/huelle";
  import { w } from "../lib/wissen.svelte";

  let { artikel }: { artikel: Artikel } = $props();
  const name = (pfad: string) => pfad.split("/").at(-1)!;
</script>

{#each artikel.absaetze as p, i (i)}
  {#if p.art === "bild"}<img src={wissensadresse(artikel.schluessel, 1200, name(p.datei), w.bildstand)} alt="" loading="lazy" onerror={(e) => (e.currentTarget as HTMLElement).remove()} />
  {:else if p.art === "titel"}
    {#if p.stufe <= 2}<h2>{p.text}</h2>{:else}<h3>{p.text}</h3>{/if}
  {:else}<p>{p.text}</p>{/if}
{/each}
<p class="leise quelle">Text: Wikipedia, CC BY-SA 4.0. Autoren und Bildnachweise stehen beim Original.</p>
