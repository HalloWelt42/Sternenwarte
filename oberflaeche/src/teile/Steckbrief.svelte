<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { Aussicht } from "../vertrag/Aussicht";
  import { d } from "../lib/dunkelkammer.svelte";
  import { ausdehnung, datum, deklination, rektaszension, richtung, uhrzeit, zahl } from "../lib/format";
  import { h } from "../lib/himmel.svelte";
  import { versuchen, wissensadresse } from "../lib/huelle";
  import { azimutVon, drehung, hoeheVon, richtungsvektor } from "../lib/projektion";
  import { wissenAuf } from "../lib/tun.svelte";
  import { w } from "../lib/wissen.svelte";
  import { einstellen, z } from "../lib/zustand.svelte";
  import Artikelpflege from "./Artikelpflege.svelte";
  import Artikeltext from "./Artikeltext.svelte";
  import Notiz from "./Notiz.svelte";
  import Nachtkurve from "./Nachtkurve.svelte";

  const AUSSICHT: Record<Aussicht, [string, string]> = {
    gut: ["gut zu sehen", "gut"], leichtbewoelkt: ["leicht bewölkt", "mittel"], bewoelkt: ["bewölkt", "schlecht"],
    hell: ["noch zu hell", "mittel"], unten: ["steht zu tief", "schlecht"],
  };
  const o = $derived(h.ziel);
  const n = $derived(h.nacht);
  const blick = $derived.by(() => {
    if (!h.stelle) return null;
    const v = drehung(h.sternzeit, z.einstellungen.ort)(richtungsvektor(h.stelle.ra, h.stelle.dec));
    return { hoehe: hoeheVon(v), azimut: azimutVon(v) };
  });
  /** Dieselbe Regel wie im Kern (himmel::aussicht), für Ziele außerhalb der Liste */
  const aussicht = $derived.by<Aussicht>(() => {
    const [hoehe, sonne] = [blick?.hoehe ?? 0, h.lage?.sonnenblick.hoehe ?? 0];
    if (hoehe <= 5) return "unten";
    if (sonne > -6 && o?.id !== "Sonne" && o?.id !== "Mond") return "hell";
    if (h.wolken !== null && h.wolken > 70) return "bewoelkt";
    return h.wolken !== null && h.wolken > 30 ? "leichtbewoelkt" : "gut";
  });
  const aufnahmen = $derived(
    z.bestand.aufnahmen.filter((a) => (o?.id === "Mond" || o?.id === "Sonne" ? a.name === o.name : a.objekt?.id === o?.id)),
  );
  const bild = $derived(o?.artikel && w.vorhanden.has(o.artikel) ? wissensadresse(o.artikel, 800, "-", w.bildstand) : null);
  let kaputt = $state<string | null>(null);
  const passt = $derived.by(() => {
    const feld = h.sichtfeld;
    if (!o?.groesse || !feld) return "";
    return o.groesse > Math.min(feld.breite, feld.hoehe) * 60 ? ", größer als das Sichtfeld" : "";
  });
  const beiname = $derived(
    o ? [o.sternbild ? `${o.art} in ${o.sternbild}` : o.art, ...o.namen.filter((x) => x !== o.name).slice(0, 4)].join(" · ") : "",
  );

  const artikel = $derived(w.schluessel === o?.artikel ? w.stand?.artikel : undefined);
  // Gespeichertes steht gleich beim Ziel; aus dem Netz kommt es erst auf Wunsch
  $effect(() => {
    const artikel = o?.artikel;
    if (artikel) untrack(() => void w.oeffnen(artikel, false));
  });
  let wissensteil = $state<HTMLElement>();
  async function lesen() {
    const auf = !z.einstellungen.lesespalte;
    einstellen({ lesespalte: auf });
    await tick();
    if (auf) wissensteil?.scrollIntoView({ block: "start" });
  }

  function zeigen() {
    d.waehlen(aufnahmen[0]!.aufnahme.kennung);
    z.bereich = "dunkelkammer";
  }
</script>

<aside class="spalte rechts">
  {#if o && blick}
    <div class="rollt">
      {#if bild && bild !== kaputt}<img class="titelbild" src={bild} alt="" onerror={() => (kaputt = bild)} />{/if}
      <div class="polster stapel">
        <div><h1 class="gross">{o.name}</h1><p class="leise">{beiname}</p></div>
        <div class="reihe">
          <button class="taste dehnen" disabled={!aufnahmen.length} onclick={zeigen}><i class="fa-solid fa-images"></i>{aufnahmen.length === 1 ? "1 Aufnahme" : `${aufnahmen.length} Aufnahmen`}</button>
          <button class="taste dehnen" disabled={!o.artikel} aria-pressed={z.einstellungen.lesespalte} title="Breite Spalte zum Lesen" onclick={lesen}><i class="fa-solid fa-book-open"></i>Artikel</button>
        </div>
        <Nachtkurve hinweis={AUSSICHT[aussicht][0]} farbe={AUSSICHT[aussicht][1]} />
        <dl class="werte zahl">
          <dt>Höhe {h.jetzt ? "jetzt" : `um ${uhrzeit(h.zeit)}`}</dt><dd>{zahl(blick.hoehe)}°, Richtung {richtung(blick.azimut)}</dd>
          <dt>Azimut</dt><dd>{zahl(blick.azimut)}°</dd>
          {#if n}
            <dt>Höchststand</dt><dd>{zahl(n.hoechste)}° um {uhrzeit(n.hoechststand)}</dd>
            <dt>Bei Dunkelheit</dt><dd>{n.beste === null ? "nicht zu sehen" : `${zahl(n.beste)}° um ${uhrzeit(n.besteZeit!)}`}</dd>
            {#if n.gehtNieUnter}<dt>Untergang</dt><dd>geht nie unter</dd>
            {:else if n.gehtNieAuf}<dt>Aufgang</dt><dd>geht hier nie auf</dd>
            {:else}
              <dt>Aufgang</dt><dd>{n.aufgang === null ? "-" : uhrzeit(n.aufgang)}</dd>
              <dt>Untergang</dt><dd>{n.untergang === null ? "-" : uhrzeit(n.untergang)}</dd>
            {/if}
            {#if o.id !== "Mond"}<dt>Abstand zum Mond</dt><dd>{zahl(n.mondabstand)}°</dd>{/if}
          {/if}
          {#if o.id === "Mond" && h.lage}<dt>Phase</dt><dd>{h.lage.phase.name}, {zahl(h.lage.phase.beleuchtet * 100)} %</dd>{/if}
          {#if o.mag !== null}<dt>Helligkeit</dt><dd>{zahl(o.mag, 1)} mag</dd>{/if}
          {#if o.groesse}<dt>Größe</dt><dd>{ausdehnung(o.groesse)}{passt}</dd>{/if}
          <dt>Rektaszension</dt><dd>{rektaszension(h.stelle!.ra)}</dd>
          <dt>Deklination</dt><dd>{deklination(h.stelle!.dec)}</dd>
        </dl>
        <Notiz objekt={o.id} />
      </div>
      <section class="wissensteil" bind:this={wissensteil}>
        <div class="reihe">
          <h2 class="dehnen">Wissen</h2>
          {#if w.laedt}<span class="leise"><i class="fa-solid fa-spinner fa-spin"></i> Lädt</span>
          {:else if artikel}<span class="leise zahl">Stand {datum(artikel.geholt)}</span>{/if}
          {#if o.artikel}
            <button class="taste nur flach" title="Neu laden" aria-label="Neu laden" disabled={w.laedt} onclick={() => w.holen()}><i class="fa-solid fa-rotate"></i></button>
            <button class="taste nur flach" title="Im Bereich Wissen öffnen" aria-label="Im Bereich Wissen öffnen" onclick={() => wissenAuf(o.artikel!)}><i class="fa-solid fa-up-right-and-down-left-from-center"></i></button>
            <button class="taste nur flach" title="Im Browser öffnen" aria-label="Im Browser öffnen" disabled={!artikel} onclick={() => versuchen("im_browser", { adresse: artikel!.adresse })}><i class="fa-solid fa-arrow-up-right-from-square"></i></button>
          {/if}
        </div>
        {#if w.fehler}<p class="umbruch"><i class="fa-solid fa-triangle-exclamation mittel"></i> {artikel ? `Auffrischen ging nicht: ${w.fehler}` : w.fehler}</p>{/if}
        {#if !o.artikel}<p class="leise">Kein Artikel verknüpft</p>
        {:else if artikel}<article class="artikel"><Artikeltext {artikel} /></article>
        {:else if !w.laedt}<button class="taste breit" onclick={() => w.holen()}><i class="fa-solid fa-download"></i>Artikel laden</button>{/if}
        {#if o.artikel}
          <details><summary>Bild oder Artikel ändern</summary><div class="stapel"><Artikelpflege /></div></details>
        {/if}
      </section>
    </div>
  {:else}
    <div class="leer"><i class="fa-solid fa-crosshairs"></i><p>Kein Ziel gewählt</p></div>
  {/if}
</aside>
