<script lang="ts">
  import { untrack } from "svelte";
  import { d } from "../lib/dunkelkammer.svelte";
  import { beginn, dauer, zahl } from "../lib/format";
  import { vorschauadresse } from "../lib/huelle";
  import { arbeitsordnerWaehlen, tun } from "../lib/tun.svelte";
  import { z } from "../lib/zustand.svelte";
  import Bild from "./Bild.svelte";
  import Bildinfo from "./Bildinfo.svelte";
  import Entwickeln from "./Entwickeln.svelte";
  import Stapeln from "./Stapeln.svelte";
  import Taste from "./Taste.svelte";

  const objekt = $derived(d.zeile?.objekt);
  const beiname = $derived(
    objekt ? [objekt.bezeichnung !== objekt.name && objekt.bezeichnung, objekt.sternbild ? `${objekt.art} in ${objekt.sternbild}` : objekt.art].filter(Boolean).join(" · ")
      : d.panorama ? `${d.panorama.kacheln} Kacheln` : "",
  );
  const beleg = $derived(d.stand?.beleg);
  const text = $derived(
    beleg
      ? `${beleg.verwendet} von ${beleg.von} Bildern · Rauschen ${zahl(beleg.rauschenEinzeln, 2)} → ${zahl(beleg.rauschenStapel, 2)} · ${dauer(beleg.sekunden)}`
      : d.stand ? `${d.stand.breite} x ${d.stand.hoehe} · ${d.stand.datei}` : "",
  );
  const kurz = (b: string) => beginn(b, false).replace(/\d{4}$/, "");

  // Nach dem Einlesen steht das neueste Bild gleich da.
  $effect(() => {
    if (d.kennung !== null && (d.zeile || d.panorama)) return;
    const erste = z.bestand.aufnahmen[0]?.aufnahme.kennung ?? z.bestand.panoramen[0]?.kennung;
    if (erste) untrack(() => d.waehlen(erste));
  });
</script>

<div class={["bereich", { schmal: !z.einstellungen.seitenleiste }]}>
  <aside class="spalte links">
    <div class="rollt">
      <h2 class="abschnitt">Aufnahmen <span class="zahl">{z.bestand.aufnahmen.length}</span></h2>
      {#each z.bestand.aufnahmen as a (a.aufnahme.kennung)}
        <button class="eintrag" aria-current={d.kennung === a.aufnahme.kennung} onclick={() => d.waehlen(a.aufnahme.kennung)}>
          <img src={vorschauadresse(a.aufnahme.kennung)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLImageElement).style.visibility = "hidden")} />
          <span class="kurz">
            <b class="kurz">{a.name}</b>
            <small class="kurz zahl">{a.aufnahme.bilder} x {a.aufnahme.belichtung.replace(".", ",")} s · {kurz(a.aufnahme.beginn)}</small>
          </span>
        </button>
      {/each}
      {#if z.bestand.panoramen.length}
        <h2 class="abschnitt">Panoramen <span class="zahl">{z.bestand.panoramen.length}</span></h2>
        {#each z.bestand.panoramen as p (p.kennung)}
          <button class="eintrag" aria-current={d.kennung === p.kennung} onclick={() => d.waehlen(p.kennung)}>
            <img src={vorschauadresse(p.kennung)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLImageElement).style.visibility = "hidden")} />
            <span class="kurz">
              <b class="kurz">Panorama {p.zeilen} x {p.spalten}</b>
              <small class="kurz zahl">{p.kacheln} Kacheln · {kurz(p.beginn)}</small>
            </span>
          </button>
        {/each}
      {/if}
    </div>
  </aside>

  <main class="mitte">
    {#if d.quelle}
      <div class="leiste">
        <h1 class="kurz">{d.titel}</h1>
        <span class="leise dehnen kurz">{beiname}</span>
        {#if !d.panorama}
          <div class="tabs" role="tablist">
            <button role="tab" aria-selected={d.seite === "geraet"} title="Stapel, den das Teleskop gerechnet hat" onclick={() => (d.seite = "geraet")}>Gerät</button>
            <button role="tab" aria-selected={d.seite === "stapel"} disabled={!d.hatStapel} title={d.hatStapel ? "Hier gestapelt" : "Noch nicht gestapelt"} onclick={() => (d.seite = "stapel")}>Eigener Stapel</button>
          </div>
        {/if}
        <Taste tat="vergleichen" icon="circle-half-stroke" titel="Vergleichen" />
        <Taste tat="vorher_merken" icon="thumbtack" titel="Als Vorher merken" />
      </div>
      <Bild />
      <div class="leiste">
        <Taste tat="drehen_links" icon="rotate-left" titel="Nach links drehen" art="flach" />
        <Taste tat="drehen_rechts" icon="rotate-right" titel="Nach rechts drehen" art="flach" />
        <Taste tat="spiegeln" icon="left-right" titel="Spiegeln" art="flach" />
        <Taste tat="ausrichtung_zurueck" icon="arrow-up" titel="Ausrichtung zurücksetzen" art="flach" />
        <span class="dehnen leise zahl kurz mittig">{text}</span>
        <Taste tat="zoom_raus" icon="minus" titel="Kleiner" art="flach" />
        <button class="taste flach zahl prozent" title="Einpassen" onclick={() => tun("zoom_alles")}>{zahl(d.massstab * 100)} %</button>
        <Taste tat="zoom_rein" icon="plus" titel="Größer" art="flach" />
        <Taste tat="vollbild" icon={z.vollbild ? "compress" : "expand"} titel="Vollbild" art="flach" />
      </div>
    {:else}
      <div class="leer">
        <i class="fa-solid fa-star"></i>
        {#if z.einstellungen.arbeitsordner}
          <p>{z.bestand.leer ?? "Nichts gewählt"}</p>
          <div class="reihe">
            <button class="taste" onclick={arbeitsordnerWaehlen}><i class="fa-solid fa-folder-open"></i>Anderer Ordner</button>
            <Taste tat="importieren" icon="file-import" text="Vom Teleskop importieren" art="haupt" />
          </div>
        {:else}
          <p>In welchem Ordner liegen die Aufnahmen?</p>
          <button class="taste haupt" onclick={arbeitsordnerWaehlen}><i class="fa-solid fa-folder-open"></i>Arbeitsordner wählen</button>
        {/if}
      </div>
    {/if}
  </main>

  <aside class="spalte rechts">
    {#if d.quelle}
      <div class="tabs voll" role="tablist">
        <button role="tab" aria-selected={d.reiter === "entwickeln"} onclick={() => (d.reiter = "entwickeln")}>Entwickeln</button>
        <button role="tab" aria-selected={d.reiter === "stapeln"} disabled={!!d.panorama} onclick={() => (d.reiter = "stapeln")}>Stapeln</button>
        <button role="tab" aria-selected={d.reiter === "info"} onclick={() => (d.reiter = "info")}>Info</button>
      </div>
      {#if d.reiter === "entwickeln"}<Entwickeln />
      {:else if d.reiter === "stapeln"}<Stapeln />
      {:else}<Bildinfo />{/if}
    {/if}
  </aside>
</div>
