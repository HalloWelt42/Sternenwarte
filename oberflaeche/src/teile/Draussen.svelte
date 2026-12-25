<script lang="ts">
  // Für die Nacht am Teleskop: wohin es zeigen muss, was jetzt lohnt, alles groß und auf Wunsch in Rot
  import { draussen } from "../lib/draussen.svelte";
  import { h } from "../lib/himmel.svelte";
  import { tun } from "../lib/tun.svelte";
  import { z } from "../lib/zustand.svelte";
  import type { Kartenart } from "../vertrag/Kartenart";
  import Ausrichten from "./Ausrichten.svelte";
  import Kompasskarte from "./Kompasskarte.svelte";
  import Standliste from "./Standliste.svelte";
  import Taste from "./Taste.svelte";
  import Ziellage from "./Ziellage.svelte";

  const KARTEN: [Kartenart, string][] = [["kuppel", "Kuppel"], ["panorama", "Panorama"], ["himmel", "Himmel 3D"]];

  // Draußen gilt immer, was jetzt am Himmel steht
  $effect(() => h.aufJetzt());
</script>

<div class="bereich draussen">
  <aside class="spalte links">
    <div class="rollt">
      <Ziellage leer="Unten eines wählen" />
      <h2 class="abschnitt">Jetzt hoch genug</h2>
      <Standliste zeilen={draussen.jetzt} leer="Gerade steht nichts Passendes hoch genug" />
    </div>
  </aside>

  <main class="mitte">
    <div class="leiste">
      <div class="tabs dehnen" role="tablist">
        {#each KARTEN as [art, name] (art)}
          <button role="tab" aria-selected={z.einstellungen.karte === art} onclick={() => tun(`karte_${art}`)}>{name}</button>
        {/each}
      </div>
      <div class="gruppe">
        <Taste tat="rotlicht" icon="lightbulb" text="Rotlicht" titel="Alles in Rot, schont die Augen im Dunkeln" />
        <Taste tat="zentrieren" icon="crosshairs" titel="Auf das Ziel richten" art="flach" />
        <Taste tat="vollbild" icon={z.vollbild ? "compress" : "expand"} titel="Vollbild" art="flach" />
      </div>
    </div>
    <Kompasskarte />
  </main>

  <aside class="spalte rechts"><div class="rollt"><Ausrichten /></div></aside>
</div>
