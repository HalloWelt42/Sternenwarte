<script lang="ts">
  // Was sich in dieser Nacht lohnt, das Beste zuerst. Ein Klick wählt das Ziel und stellt seine beste Zeit ein.
  import type { Vorschlag } from "../vertrag/Vorschlag";
  import { h } from "../lib/himmel.svelte";
  import { tag, uhrzeit, zahl } from "../lib/format";
  import { tun } from "../lib/tun.svelte";
  import { z } from "../lib/zustand.svelte";

  const HOECHSTENS = 40;
  const p = $derived(h.plan);
  const wolken = $derived(p?.dunkel ? h.wolkenVon(p.dunkel.von, p.dunkel.bis) : null);
  const aufgenommen = $derived(new Set(z.bestand.aufnahmen.map((a) => a.objekt?.id)));
  const note = (n: number) => (n >= 60 ? "gut" : n >= 35 ? "mittel" : "leise");

  function waehlen(v: Vorschlag) {
    h.waehlen(v.objekt);
    h.stellen(v.zeit);
    void tun("zentrieren");
  }
</script>

{#if p}
  <div class="polster nachtkopf">
    <b>Nacht zum {tag(p.mittag + 86_400_000)}</b>
    {#if p.dunkel}
      <span class="zahl leise">dunkel {uhrzeit(p.dunkel.von)} bis {uhrzeit(p.dunkel.bis)}{#if wolken !== null}, {zahl(wolken)} % Wolken{/if}</span>
      {#if wolken !== null && wolken > 70}<span class="schlecht">Voraussichtlich bewölkt</span>{/if}
    {:else}<span class="leise">Es wird nicht dunkel</span>{/if}
  </div>
  <div class="rollt">
    {#each p.ziele.slice(0, HOECHSTENS) as v (v.objekt.id)}
      <button
        class="objekt" aria-current={h.ziel?.id === v.objekt.id} onclick={() => waehlen(v)}
        title="Note {zahl(v.note)} von 100. {zahl(v.minuten / 60, 1)} h hoch genug, {zahl(v.mondabstand)}° neben dem Mond"
      >
        <b class="kurz">{v.objekt.name}{#if aufgenommen.has(v.objekt.id)}<i class="fa-solid fa-camera leise" title="Schon aufgenommen"></i>{/if}</b>
        <span class="zahl {note(v.note)}">{zahl(v.note)}</span>
        <small class="kurz">{v.objekt.art}{#if v.mondlicht}<i class="fa-solid fa-moon" title="Der Mond stört"></i>{/if}</small>
        <small class="zahl">{uhrzeit(v.zeit)}, {zahl(v.hoehe)}°</small>
      </button>
    {:else}<p class="polster leise">Nichts Passendes steht hoch genug</p>{/each}
  </div>
{:else}<div class="rollt"></div>{/if}
