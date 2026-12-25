<script lang="ts">
  import { naechsterModus, tun } from "../lib/tun.svelte";
  import { einstellen, z, type Bereich } from "../lib/zustand.svelte";
  import Taste from "./Taste.svelte";

  const BEREICHE: [Bereich, string, string][] = [
    ["dunkelkammer", "Dunkelkammer", "wand-magic-sparkles"],
    ["sternkompass", "Sternkompass", "compass"],
    ["wissen", "Wissen", "book-open"],
    ["draussen", "Draußen", "campground"],
  ];
  const MODI = { dunkel: ["moon", "Dunkel"], hell: ["sun", "Hell"], system: ["circle-half-stroke", "Wie das System"] } as const;
  const modus = $derived(MODI[z.einstellungen.modus]);
  const importiert = $derived(z.vorgaenge.import);
</script>

<header class="kopf" data-tauri-drag-region>
  <Taste tat="seitenleiste" icon="table-columns" titel="Seitenleiste" art="flach" />
  <div class="tabs" role="tablist">
    {#each BEREICHE as [kennung, name, icon] (kennung)}
      <button role="tab" aria-selected={z.bereich === kennung} title={name} onclick={() => tun(kennung)}><i class="fa-solid fa-{icon}"></i><span>{name}</span></button>
    {/each}
  </div>
  <Taste tat="importieren" icon="file-import" titel="Vom Teleskop importieren" text={importiert ? `Import ${Math.round(importiert.anteil * 100)} %` : "Importieren"} />
  <Taste tat="arbeitsordner" icon="folder-open" titel="Arbeitsordner wählen" art="flach" />
  <button class="taste nur flach" title="Schrift kleiner" disabled={z.einstellungen.schrift <= -1} onclick={() => tun("schrift_kleiner")}>A-</button>
  <button class="taste nur flach" title="Schrift größer" disabled={z.einstellungen.schrift >= 2} onclick={() => tun("schrift_groesser")}>A+</button>
  <button class="taste nur flach" title={modus[1]} aria-label="Hell, Dunkel oder System" onclick={() => einstellen({ modus: naechsterModus() })}><i class="fa-solid fa-{modus[0]}"></i></button>
  <Taste tat="einstellungen" icon="gear" titel="Einstellungen" art="flach" />
</header>
