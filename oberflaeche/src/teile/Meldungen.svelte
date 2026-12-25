<script lang="ts">
  import { versuchen } from "../lib/huelle";
  import { meldungen, schliessen } from "../lib/meldungen.svelte";
</script>

<div class="meldungen" role="status">
  {#each meldungen as m (m.id)}
    <div class="meldung">
      <i class={["fa-solid", m.art === "fertig" ? "fa-circle-check gut" : "fa-triangle-exclamation mittel"]}></i>
      <span class="dehnen">{m.text}</span>
      {#if m.pfad}<button class="taste" onclick={() => versuchen("im_finder", { pfad: m.pfad })}>Im Finder</button>{/if}
      <button class="taste nur flach" title="Schließen" aria-label="Schließen" onclick={() => schliessen(m.id)}><i class="fa-solid fa-xmark"></i></button>
    </div>
  {/each}
</div>
