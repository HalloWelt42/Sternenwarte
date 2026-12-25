<script lang="ts">
  // Wohin die Drehachse für den EQ-Modus zeigen muss, helle Sterne zum Anpeilen und was die Nacht sonst angeht
  import type { Snippet } from "svelte";
  import { draussen } from "../lib/draussen.svelte";
  import { uhrzeit, zahl } from "../lib/format";
  import { h } from "../lib/himmel.svelte";
  import { z } from "../lib/zustand.svelte";
  import Standliste from "./Standliste.svelte";

  let { kippen, gewaehlt }: {
    /** Hilfe zum Kippen, wo das Gerät die Neigung messen kann */
    kippen?: Snippet<[number]>;
    gewaehlt?: () => void;
  } = $props();
  const breite = $derived(z.einstellungen.ort.breite);
  const pol = $derived(breite >= 0 ? "Norden" : "Süden");
</script>

<section class="polster">
  <h1 class="gross">Ausrichten</h1>
  <div class="ablesen zahl">
    <div><b>{breite >= 0 ? "0" : "180"}°</b><span>{pol}</span></div>
    <div><b>{zahl(Math.abs(breite), 1)}°</b><span>hoch</span></div>
  </div>
  <ol class="schritte">
    <li>Stativ gerade stellen.</li>
    <li>Kopf um {zahl(90 - Math.abs(breite))}° nach {pol} kippen. Die Drehachse zeigt dann auf den Himmelspol{breite >= 0 ? ", dicht am Polarstern" : ""}.</li>
    <li>In der App des Teleskops den EQ-Modus wählen und die Ausrichtung prüfen lassen.</li>
  </ol>
  {@render kippen?.(90 - Math.abs(breite))}
  <p class="leise">Ohne EQ-Modus reicht ein gerades Stativ. Ein Kompass zeigt nach magnetisch Nord und liegt ein paar Grad daneben.</p>
</section>
<h2 class="abschnitt">Helle Sterne zum Anpeilen</h2>
<Standliste zeilen={draussen.sterne} leer="Gerade steht kein heller Stern günstig" {gewaehlt} />
<dl class="werte zahl polster">
  <dt>Uhrzeit</dt><dd>{uhrzeit(h.zeit)}</dd>
  {#if h.plan?.dunkel}<dt>Dunkel</dt><dd>{uhrzeit(h.plan.dunkel.von)} bis {uhrzeit(h.plan.dunkel.bis)}</dd>{/if}
  {#if h.lage}<dt>Mond</dt><dd>{zahl(h.lage.phase.beleuchtet * 100)} %, {zahl(h.lage.mondblick.hoehe)}° hoch</dd>{/if}
  {#if h.wolken !== null}<dt>Wolken</dt><dd>{zahl(h.wolken)} %</dd>{/if}
</dl>
