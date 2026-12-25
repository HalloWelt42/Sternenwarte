<script lang="ts">
  import type { Instrument } from "../vertrag/Instrument";
  import type { Modus } from "../vertrag/Modus";
  import { h } from "../lib/himmel.svelte";
  import { zahl } from "../lib/format";
  import { arbeitsordnerWaehlen, quelleWaehlen } from "../lib/tun.svelte";
  import { einstellen, z } from "../lib/zustand.svelte";
  import Blatt from "./Blatt.svelte";

  const EIGENES = "Eigenes Instrument";
  const MODI: [Modus, string][] = [["system", "Wie das System"], ["hell", "Hell"], ["dunkel", "Dunkel"]];
  const WERTE: [keyof Omit<Instrument, "name">, string, string, number][] = [
    ["brennweite", "Brennweite", "mm", 0.1], ["oeffnung", "Öffnung", "mm", 0.1], ["pixel", "Pixelgröße", "µm", 0.01],
    ["breite", "Sensorbreite", "px", 1], ["hoehe", "Sensorhöhe", "px", 1],
  ];
  const e = $derived(z.einstellungen);
  const vorgabe = $derived(z.fest.instrumente.some((v) => v.name === e.instrument.name));

  function grad(feld: "breite" | "laenge", ziel: HTMLInputElement, grenze: number) {
    const wert = ziel.valueAsNumber;
    if (Number.isFinite(wert) && Math.abs(wert) <= grenze) einstellen({ ort: { ...e.ort, [feld]: wert } });
    else ziel.value = String(e.ort[feld]);
  }
  function instrument(feld: keyof Instrument, ziel: HTMLInputElement) {
    const wert = ziel.valueAsNumber;
    if (wert > 0) h.instrument({ ...e.instrument, [feld]: wert });
    else ziel.value = String(e.instrument[feld]);
  }
</script>

<Blatt titel="Einstellungen">
  <div class="formular">
    <h2>Ordner</h2>
    <span>Arbeitsordner</span>
    <div class="reihe"><span class="dehnen kurz waehlbar" title={e.arbeitsordner}>{e.arbeitsordner ?? "Keiner"}</span><button class="taste" onclick={arbeitsordnerWaehlen}>Wählen</button></div>
    <span>Teleskop</span>
    <div class="reihe">
      <span class="dehnen kurz waehlbar" title={e.quelle}>{e.quelle ?? "Wird von selbst gefunden"}</span>
      {#if e.quelle}<button class="taste nur flach" title="Vergessen" aria-label="Vergessen" onclick={() => einstellen({ quelle: null })}><i class="fa-solid fa-xmark"></i></button>{/if}
      <button class="taste" onclick={quelleWaehlen}>Wählen</button>
    </div>

    <h2>Standort</h2>
    <label for="breite">Breite</label>
    <div class="reihe"><input id="breite" class="feld zahl" type="number" min="-90" max="90" step="0.01" value={e.ort.breite} onchange={(x) => grad("breite", x.currentTarget, 90)} /><span class="leise">° Nord, Süden negativ</span></div>
    <label for="laenge">Länge</label>
    <div class="reihe"><input id="laenge" class="feld zahl" type="number" min="-180" max="180" step="0.01" value={e.ort.laenge} onchange={(x) => grad("laenge", x.currentTarget, 180)} /><span class="leise">° Ost, Westen negativ</span></div>

    <h2>Instrument</h2>
    <label for="profil">Profil</label>
    <select id="profil" class="feld" value={e.instrument.name} onchange={(x) => {
      const name = x.currentTarget.value;
      h.instrument(z.fest.instrumente.find((v) => v.name === name) ?? { ...e.instrument, name });
    }}>
      {#each z.fest.instrumente as v (v.name)}<option>{v.name}</option>{/each}
      <option>{EIGENES}</option>
    </select>
    {#each WERTE as [feld, name, einheit, schritt] (feld)}
      <label for={feld + "wert"}>{name}</label>
      <div class="reihe"><input id={feld + "wert"} class="feld zahl" type="number" min="0" step={schritt} disabled={vorgabe} value={e.instrument[feld]} onchange={(x) => instrument(feld, x.currentTarget)} /><span class="leise">{einheit}</span></div>
    {/each}
    <span>Sichtfeld</span><span class="zahl">{h.sichtfeld ? `${zahl(h.sichtfeld.breite, 2)}° x ${zahl(h.sichtfeld.hoehe, 2)}°, f/${zahl(h.sichtfeld.blende, 1)}` : ""}</span>

    <h2>Darstellung</h2>
    <label for="modus">Farben</label>
    <select id="modus" class="feld" value={e.modus} onchange={(x) => einstellen({ modus: x.currentTarget.value as Modus })}>
      {#each MODI as [k, name] (k)}<option value={k}>{name}</option>{/each}
    </select>
    <label for="schrift">Schrift</label>
    <select id="schrift" class="feld" value={String(e.schrift)} onchange={(x) => einstellen({ schrift: Number(x.currentTarget.value) })}>
      {#each [["-1", "Klein"], ["0", "Normal"], ["1", "Groß"], ["2", "Sehr groß"]] as [k, name] (k)}<option value={k}>{name}</option>{/each}
    </select>

    <h2>Über</h2>
    <span>Version</span><span class="zahl waehlbar">{z.fest.version}</span>
    <span>Mondfoto</span><span>Gregory H. Revera, CC BY-SA 3.0</span>
    <span>Sterne</span><span>HYG-Verzeichnis, David Nash, CC BY-SA</span>
    <span>Wetter</span><span>Bright Sky, Daten des Deutschen Wetterdienstes</span>
    <span>Artikel</span><span>Wikipedia, CC BY-SA 4.0</span>
  </div>
</Blatt>
