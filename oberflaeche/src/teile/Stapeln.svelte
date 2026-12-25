<script lang="ts">
  import type { Verfahren } from "../vertrag/Verfahren";
  import type { Vorlage } from "../vertrag/Vorlage";
  import { d } from "../lib/dunkelkammer.svelte";
  import { dauer, zahl } from "../lib/format";
  import { z } from "../lib/zustand.svelte";
  import Fortschritt from "./Fortschritt.svelte";
  import Regler from "./Regler.svelte";
  import Taste from "./Taste.svelte";

  const VERFAHREN: Record<Verfahren, [string, string]> = {
    sigma: ["Mittelwert ohne Ausreißer", "Satelliten, Flugzeuge und heiße Pixel fallen heraus."],
    mittelwert: ["Mittelwert", "Alle Bilder zählen gleich viel."],
    schaerfste: ["Nur die schärfsten", "Für Mond und Planeten: wenige Bilder bei ruhiger Luft zeigen mehr als viele unscharfe."],
  };
  const alle = $derived(d.zeile!.aufnahme.bilder);
  const beleg = $derived(d.staende[`stapel/${d.kennung}`]?.beleg);
  const vorlage = (v: Vorlage | null, gewollt: boolean) => (v ? (v.hinweis ?? "passend") : gewollt ? "keines gefunden" : "aus");
</script>

<div class="rollt polster stapel">
  <label class="stapel eng"><span>Verfahren</span>
    <select class="feld" bind:value={d.wahl.verfahren}>
      {#each Object.entries(VERFAHREN) as [k, [name]] (k)}<option value={k}>{name}</option>{/each}
    </select>
    <small class="leise">{VERFAHREN[d.wahl.verfahren][1]}</small>
  </label>
  {#if d.wahl.verfahren === "sigma"}
    <Regler name="Ausreißer ab" wert={d.wahl.kappa} von={1.5} bis={4} schritt={0.1} stellen={1} einheit=" Sigma" vorgabe={2.5} setzen={(w) => (d.wahl.kappa = w)} />
  {:else if d.wahl.verfahren === "schaerfste"}
    <Regler name="Schärfste Bilder" wert={d.wahl.anteil * 100} von={5} bis={100} schritt={5} einheit=" %" vorgabe={30} setzen={(w) => (d.wahl.anteil = w / 100)} />
  {/if}
  <Regler name="Einzelbilder" wert={Math.min(d.wahl.hoechstens ?? alle, alle)} von={Math.min(2, alle)} bis={alle} schritt={1} einheit=" von {alle}" vorgabe={alle} sperre={alle <= 2} setzen={(w) => (d.wahl.hoechstens = w >= alle ? null : w)} />
  <label class="ankreuzen" title="Zieht das Eigenleuchten des Sensors ab"><input type="checkbox" bind:checked={d.wahl.dunkelbild} />Dunkelbild abziehen</label>
  <label class="ankreuzen" title="Gleicht dunkle Ecken und Staub aus"><input type="checkbox" bind:checked={d.wahl.flat} />Flat anwenden</label>

  {#if beleg && !z.vorgaenge.stapeln}
    <h2 class="trenner">Letzter Stapel</h2>
    <dl class="werte zahl">
      <dt>Verfahren</dt><dd>{VERFAHREN[beleg.wahl.verfahren][0]}{beleg.wahl.verfahren === "sigma" ? `, ${zahl(beleg.wahl.kappa, 1)} Sigma` : ""}</dd>
      <dt>Bilder</dt><dd>{beleg.verwendet} von {beleg.von}</dd>
      <dt>Dunkelbild</dt><dd>{vorlage(beleg.dunkelbild, beleg.wahl.dunkelbild)}</dd>
      <dt>Flat</dt><dd>{vorlage(beleg.flat, beleg.wahl.flat)}</dd>
      <dt>Rauschen</dt><dd>{zahl(beleg.rauschenEinzeln, 2)} → {zahl(beleg.rauschenStapel, 2)}</dd>
      <dt>Weniger Rauschen</dt><dd>{zahl((1 - beleg.rauschenStapel / beleg.rauschenEinzeln) * 100)} %</dd>
      <dt>Dauer</dt><dd>{dauer(beleg.sekunden)}</dd>
    </dl>
    {#each beleg.ausgelassen as a (a.datei)}<p class="leise umbruch"><i class="fa-solid fa-triangle-exclamation mittel"></i> {a.datei}: {a.grund}</p>{/each}
  {/if}
</div>
<div class="fuss">
  {#if z.vorgaenge.stapeln}<Fortschritt art="stapeln" />
  {:else}<Taste tat="stapeln" icon="layer-group" text={alle > 1 ? "Stapeln" : "Nur ein Einzelbild"} art="haupt breit" />{/if}
</div>
