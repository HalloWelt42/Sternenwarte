<script lang="ts">
  // Für die Nacht am Teleskop: wohin es zeigen muss, was jetzt lohnt, alles groß und auf Wunsch in Rot
  import { anpeilbar, faeuste, HOCH_GENUG, verlauf } from "../lib/draussen";
  import { h } from "../lib/himmel.svelte";
  import { richtung, uhrzeit, zahl } from "../lib/format";
  import { azimutVon, drehung, hoeheVon, richtungsvektor } from "../lib/projektion";
  import { tun } from "../lib/tun.svelte";
  import { z } from "../lib/zustand.svelte";
  import type { Kartenart } from "../vertrag/Kartenart";
  import type { Objekt } from "../vertrag/Objekt";
  import Himmelskarte from "./Himmelskarte.svelte";
  import Taste from "./Taste.svelte";

  const KARTEN: [Kartenart, string][] = [["kuppel", "Kuppel"], ["panorama", "Panorama"], ["himmel", "Himmel 3D"]];
  const VORSCHLAEGE = 8;

  // Draußen gilt immer, was jetzt am Himmel steht
  $effect(() => h.aufJetzt());

  const breite = $derived(z.einstellungen.ort.breite);
  const pol = $derived(breite >= 0 ? "Norden" : "Süden");
  const blick = $derived.by(() => {
    if (!h.stelle) return null;
    const v = drehung(h.sternzeit, z.einstellungen.ort)(richtungsvektor(h.stelle.ra, h.stelle.dec));
    return { hoehe: hoeheVon(v), azimut: azimutVon(v) };
  });
  const weiter = $derived(h.nacht ? verlauf(h.nacht, h.zeit) : null);
  const lage = $derived.by(() => {
    if (!blick || !weiter) return "";
    const was = weiter.steigt ? "Steigt" : "Sinkt";
    if (weiter.wechsel === null) return weiter.hoch ? `${was}, bleibt hoch genug` : `${was}, wird nicht mehr hoch genug`;
    return `${was}, ${weiter.hoch ? "hoch genug bis" : "hoch genug ab"} ${uhrzeit(weiter.wechsel)}`;
  });
  const sterne = $derived(anpeilbar(h.katalog));
  const jetzt = $derived.by(() => {
    const hoehen = new Map(h.katalog.map((r) => [r.objekt.id, r.blick]));
    return (h.plan?.ziele ?? [])
      .map((v) => ({ objekt: v.objekt, blick: hoehen.get(v.objekt.id) }))
      .filter((v): v is { objekt: Objekt; blick: NonNullable<typeof v.blick> } => (v.blick?.hoehe ?? 0) >= HOCH_GENUG)
      .slice(0, VORSCHLAEGE);
  });
  function waehlen(o: Objekt) {
    h.waehlen(o);
    tun("zentrieren");
  }
</script>

{#snippet liste(zeilen: { objekt: Objekt; blick: { hoehe: number; azimut: number } }[], leer: string)}
  {#each zeilen as r (r.objekt.id)}
    <button class="objekt einzeilig" aria-current={h.ziel?.id === r.objekt.id} onclick={() => waehlen(r.objekt)}>
      <b class="kurz">{r.objekt.name}</b><span class="zahl richtung"><span>{richtung(r.blick.azimut)}</span><span>{zahl(r.blick.hoehe)}°</span></span>
    </button>
  {:else}<p class="polster leise">{leer}</p>{/each}
{/snippet}

<div class="bereich draussen">
  <aside class="spalte links">
    <div class="rollt">
      <section class="polster">
        <h1 class="gross kurz">{h.ziel?.name ?? "Kein Ziel"}</h1>
        {#if blick}
          <div class="ablesen zahl">
            <div><b>{zahl(blick.azimut)}°</b><span>{richtung(blick.azimut)}</span></div>
            <div><b>{zahl(Math.abs(blick.hoehe))}°</b><span>{blick.hoehe > 0 ? "hoch" : "unter dem Horizont"}</span></div>
          </div>
          <p>{lage}</p>
          {#if faeuste(blick.hoehe) > 0}<p class="leise">{faeuste(blick.hoehe)} {faeuste(blick.hoehe) === 1 ? "Faust" : "Fäuste"} über dem Horizont</p>{/if}
        {:else}<p class="leise">Unten eines wählen</p>{/if}
      </section>
      <h2 class="abschnitt">Jetzt hoch genug</h2>
      {@render liste(jetzt, "Gerade steht nichts Passendes hoch genug")}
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
    <Himmelskarte />
  </main>

  <aside class="spalte rechts">
    <div class="rollt">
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
        <p class="leise">Ohne EQ-Modus reicht ein gerades Stativ. Ein Kompass zeigt nach magnetisch Nord und liegt ein paar Grad daneben.</p>
      </section>
      <h2 class="abschnitt">Helle Sterne zum Anpeilen</h2>
      {@render liste(sterne, "Gerade steht kein heller Stern günstig")}
      <dl class="werte zahl polster">
        <dt>Uhrzeit</dt><dd>{uhrzeit(h.zeit)}</dd>
        {#if h.plan?.dunkel}<dt>Dunkel</dt><dd>{uhrzeit(h.plan.dunkel.von)} bis {uhrzeit(h.plan.dunkel.bis)}</dd>{/if}
        {#if h.lage}<dt>Mond</dt><dd>{zahl(h.lage.phase.beleuchtet * 100)} %, {zahl(h.lage.mondblick.hoehe)}° hoch</dd>{/if}
        {#if h.wolken !== null}<dt>Wolken</dt><dd>{zahl(h.wolken)} %</dd>{/if}
      </dl>
    </div>
  </aside>
</div>
