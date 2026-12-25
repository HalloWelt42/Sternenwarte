<script lang="ts">
  import { untrack } from "svelte";
  import type { Kartenart } from "../vertrag/Kartenart";
  import { d } from "../lib/dunkelkammer.svelte";
  import { h } from "../lib/himmel.svelte";
  import { standort, tag, uhrzeit, wochentag, zahl } from "../lib/format";
  import { azimutVon, drehung, hoeheVon, richtungsvektor } from "../lib/projektion";
  import { tun } from "../lib/tun.svelte";
  import { TEMPI } from "../lib/zeitraffer";
  import { einstellen, z } from "../lib/zustand.svelte";
  import Filter from "./Filter.svelte";
  import Kompasskarte from "./Kompasskarte.svelte";
  import Kugeln from "./Kugeln.svelte";
  import Nachtliste from "./Nachtliste.svelte";
  import Steckbrief from "./Steckbrief.svelte";
  import Taste from "./Taste.svelte";

  const KARTEN: [Kartenart, string, string][] = [
    ["kuppel", "Kuppel", "Der ganze Himmel von unten gesehen"],
    ["panorama", "Panorama", "Rundblick über den Horizont"],
    ["himmel", "Himmel 3D", "Blick vom Standort nach draußen"],
  ];
  const TAGESLAENGE = 24 * 60;
  let filter = $state(false);
  const e = $derived(z.einstellungen);
  const hoehenfarbe = (grad: number) => (grad > 30 ? "gut" : grad > 5 ? "mittel" : "schlecht");
  const mond = $derived(h.lage);
  const aufgenommen = $derived(new Set(z.bestand.aufnahmen.map((a) => a.objekt?.id)));

  // Wer von einer Aufnahme kommt, meint deren Objekt
  $effect(() => {
    const objekt = d.zeile?.objekt;
    if (!h.ziel && objekt) untrack(() => h.waehlen(objekt));
  });

  $effect(() => h.abspielen());
  // Wer den Sternkompass verlässt, hält den Zeitraffer an
  $effect(() => () => void (h.spielt = false));

  /** Hebt ein Sternbild hervor und dreht die Karte dorthin; ein zweiter Klick hebt es wieder auf. */
  function sternbild(name: string) {
    h.sternbild = h.sternbild === name ? null : name;
    const b = z.fest.sternbilder.find((s) => s.name === h.sternbild);
    if (!b) return;
    const v = drehung(h.sternzeit, e.ort)(richtungsvektor(b.ra, b.dec));
    if (hoeheVon(v) > 0) h.richten(hoeheVon(v), azimutVon(v));
  }

  function tippen(k: KeyboardEvent) {
    if (k.key === "Escape") h.suche = "";
    if (k.key === "Enter" && h.sichtbare[0]) h.waehlen(h.sichtbare[0].objekt);
  }
</script>

<div class={["bereich", { schmal: !e.seitenleiste, lesen: e.lesespalte }]}>
  <aside class="spalte links">
    <Kugeln />
    <div class="tabs voll" role="tablist">
      <button role="tab" aria-selected={h.liste === "objekte"} onclick={() => (h.liste = "objekte")}>Objekte</button>
      <button role="tab" aria-selected={h.liste === "nacht"} title="Was sich in dieser Nacht lohnt" onclick={() => (h.liste = "nacht")}>Nacht</button>
      <button role="tab" aria-selected={h.liste === "sternbilder"} onclick={() => (h.liste = "sternbilder")}>Sternbilder</button>
    </div>
    {#if h.liste === "objekte"}
      <div class="polster reihe">
        <input class="feld" type="search" placeholder="Name, M 31, HD 48915" bind:value={h.suche} onkeydown={tippen} spellcheck="false" />
        <button class="taste nur" title="Instrument und Filter" aria-label="Instrument und Filter" aria-pressed={filter} onclick={() => (filter = !filter)}><i class="fa-solid fa-sliders"></i></button>
      </div>
      {#if filter}<Filter />
      {:else}
        <div class="polster reihe ohne-oben">
          <label class="ankreuzen dehnen"><input type="checkbox" checked={e.nurSichtbare} disabled={h.treffer !== null} onchange={(x) => einstellen({ nurSichtbare: x.currentTarget.checked })} />Nur jetzt sichtbare</label>
          <span class="zahl leise">{h.sichtbare.length}</span>
        </div>
        <div class="rollt">
          {#each h.sichtbare as r (r.objekt.id)}
            <button class="objekt" aria-current={h.ziel?.id === r.objekt.id} title={r.grund ?? undefined} onclick={() => h.waehlen(r.objekt)}>
              <b class="kurz">{r.objekt.name}{#if aufgenommen.has(r.objekt.id)}<i class="fa-solid fa-camera leise" title="Schon aufgenommen"></i>{/if}</b><span class="zahl {hoehenfarbe(r.blick.hoehe)}">{zahl(r.blick.hoehe)}°</span>
              <small class="kurz">{r.objekt.art}</small><small class="zahl">{r.objekt.mag === null ? "" : `${zahl(r.objekt.mag, 1)} mag`}</small>
            </button>
          {:else}
            <p class="polster leise">{h.treffer ? "Nichts gefunden" : "Gerade steht nichts Passendes hoch genug"}</p>
          {/each}
        </div>
      {/if}
    {:else if h.liste === "nacht"}<Nachtliste />
    {:else}
      <div class="rollt oben-frei">
        {#each h.sternbilder as s (s.name)}
          <button class="objekt einzeilig" aria-current={h.sternbild === s.name} onclick={() => sternbild(s.name)}>
            <b class="kurz">{s.name}</b><span class="zahl {hoehenfarbe(s.hoehe)}">{zahl(s.hoehe)}°</span>
          </button>
        {/each}
      </div>
    {/if}
    <div class="fuss reihe">
      <button class="taste flach dehnen ort" title="Standort ändern" onclick={() => tun("einstellungen")}><i class="fa-solid fa-location-dot"></i><span class="kurz zahl">{standort(e.ort.breite, e.ort.laenge)}</span></button>
      <button class="taste flach zahl" title={h.wetterfehler ? `Wetter: ${h.wetterfehler}` : h.wetter ? `Bedeckung um ${uhrzeit(h.wetter.geholt)}${h.wetter.temperatur === null ? "" : `, ${zahl(h.wetter.temperatur)} °C`}` : "Wetter"} onclick={() => h.wetterHolen()}>
        <i class="fa-solid fa-cloud"></i>{h.wetter?.wolken == null ? "-" : zahl(h.wetter.wolken)} %
      </button>
    </div>
  </aside>

  <main class="mitte">
    <div class="leiste">
      <div class="tabs dehnen" role="tablist">
        {#each KARTEN as [art, name, hinweis] (art)}
          <button role="tab" aria-selected={e.karte === art} title={hinweis} onclick={() => tun(`karte_${art}`)}>{name}</button>
        {/each}
      </div>
      <div class="gruppe">
        <Taste tat="sterne" icon="star" titel="Sterne" />
        <Taste tat="sternbilder" icon="draw-polygon" titel="Sternbilder" />
        <Taste tat="gitter" icon="border-all" titel="Gitter" />
        <Taste tat="aufnahmen" icon="camera" titel="Eigene Aufnahmen" />
        <Taste tat="zentrieren" icon="crosshairs" titel="Auf das Ziel richten" art="flach" />
        <Taste tat="zoom_alles" icon="arrows-to-circle" titel="Ansicht zurücksetzen" art="flach" />
        <Taste tat="vollbild" icon={z.vollbild ? "compress" : "expand"} titel="Vollbild" art="flach" />
      </div>
    </div>
    <Kompasskarte />
    <div class="leiste">
      <Taste tat="jetzt" text="Jetzt" titel="Mit der Uhr laufen" />
      <button class="taste nur flach" title="Einen Tag zurück" aria-label="Einen Tag zurück" onclick={() => h.tage(-1)}><i class="fa-solid fa-chevron-left"></i></button>
      <span class="zahl zeitpunkt">{wochentag(h.zeit)} {tag(h.zeit)} {uhrzeit(h.zeit)}</span>
      <button class="taste nur flach" title="Einen Tag weiter" aria-label="Einen Tag weiter" onclick={() => h.tage(1)}><i class="fa-solid fa-chevron-right"></i></button>
      <Taste tat="abspielen" icon={h.spielt ? "pause" : "play"} titel="Zeitraffer" art="flach" />
      <select class="feld tempo" aria-label="Tempo" title="Tempo des Zeitraffers" bind:value={h.tempo}>
        {#each TEMPI as t (t.kennung)}<option value={t.kennung}>{t.name}</option>{/each}
      </select>
      <input type="range" class="dehnen" aria-label="Uhrzeit" min="0" max={TAGESLAENGE - 1} step="1" value={(h.zeit - h.mittag) / 60_000} oninput={(x) => h.stellen(h.mittag + x.currentTarget.valueAsNumber * 60_000)} />
      {#if mond}<span class="zahl leise" title={mond.phase.name}><i class="fa-solid fa-moon"></i> {zahl(mond.phase.beleuchtet * 100)} %, {zahl(mond.mondblick.hoehe)}°</span>{/if}
    </div>
  </main>

  <Steckbrief />
</div>
