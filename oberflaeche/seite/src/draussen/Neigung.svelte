<script lang="ts">
  // Misst, wie weit der Stativkopf schon gekippt ist: Das Gerät liegt dafür flach auf.
  import { zahl } from "../../../src/lib/format";
  import { s } from "./sensoren.svelte";

  let { soll }: { soll: number } = $props();
  const GENAU = 0.5;
  let misst = $state(false);
  const rest = $derived(s.neigung === null ? 0 : soll - s.neigung);

  async function umschalten() {
    if (misst) {
      misst = false;
      if (!s.folgt) s.beenden();
    } else misst = await s.starten();
  }
</script>

{#if s.vorhanden}
  {#if misst && s.neigung !== null}
    <div class="ablesen zahl">
      <div><b class={{ gut: Math.abs(rest) <= GENAU }}>{zahl(s.neigung, 1)}°</b><span>gekippt</span></div>
      <div>
        <b>{zahl(Math.abs(rest), 1)}°</b><span>{Math.abs(rest) <= GENAU ? "passt" : rest > 0 ? "weiter kippen" : "zurück"}</span>
      </div>
    </div>
    <p class="leise">Lege das Gerät flach auf den gekippten Kopf.</p>
  {/if}
  <button class="taste" aria-pressed={misst} onclick={umschalten}><i class="fa-solid fa-ruler-combined"></i>{misst ? "Fertig" : "Neigung messen"}</button>
{/if}
