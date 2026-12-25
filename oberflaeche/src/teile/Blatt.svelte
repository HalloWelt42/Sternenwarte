<script lang="ts">
  // Ein Blatt über dem Fenster: Titel, Inhalt, der bei Bedarf rollt, und Tasten am Fuß
  import type { Snippet } from "svelte";
  import { z } from "../lib/zustand.svelte";

  let { titel, breite = "36rem", children, fuss }: { titel: string; breite?: string; children: Snippet; fuss?: Snippet } = $props();
  let blatt: HTMLElement;
  const zu = () => (z.blatt = null);
  $effect(() => blatt.focus());
</script>

<div class="schleier" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && zu()}>
  <div class="blatt" style:width={breite} role="dialog" aria-modal="true" aria-label={titel} tabindex="-1" bind:this={blatt}>
    <div class="leiste">
      <h1 class="dehnen kurz">{titel}</h1>
      <button class="taste nur flach" title="Schließen" aria-label="Schließen" onclick={zu}><i class="fa-solid fa-xmark"></i></button>
    </div>
    <div class="rollt polster">{@render children()}</div>
    {#if fuss}<div class="fuss reihe">{@render fuss()}</div>{/if}
  </div>
</div>
